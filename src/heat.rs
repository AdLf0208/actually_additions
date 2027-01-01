//! The Heat Collector (`actuallyadditions:heat_collector`, slice 77 / 0.2.77).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityHeatCollector.java`,
//! `BlockHeatCollector.java`, `WorldUtil.getDirectionBySidesInOrder`,
//! `TileEntityBase.serverTick`, `ISharingEnergyProvider`, `ActuallyBlocks.HEAT_COLLECTOR`, the
//! jar's blockstate/model/textures/loot/recipe): a block entity with a 30,000 FE buffer that
//! takes nothing in and gives 80 FE a call (`CustomEnergyStorage(30000, 0, 80)`), no slots, and
//! the 38-box `HEAT_COLLECTOR_SHAPE`. Its `serverTick` counts five neighbour cells —
//! `getDirectionBySidesInOrder(1..=5)` is DOWN, NORTH, EAST, SOUTH, WEST (the cell above is not
//! counted) — that hold `#minecraft:lava` fluid or `minecraft:magma_block`; with at least
//! `BLOCKS_NEEDED = 4` and room for `ENERGY_PRODUCE = 40` FE it adds 40 FE a tick and advances
//! `disappearTime`, which on reaching 1,000 resets and rolls `nextInt(200) == 0` to clear one
//! counted cell to air. In the base class's `serverTick` the tile also shares its stored FE to
//! all six neighbours (`ISharingEnergyProvider`: a sixth of the buffer per side, capped by the
//! buffer's 80 FE extract a call). Because a block entity is out of the world during its own
//! tick, the port shares at `level_tick_post` through the push queue, as the Coal Generator and
//! Enervator do.
//!
//! Deviations, recorded in `notes.md`: there is no GUI (`blocked(no-single-player-mod-screen)`),
//! so an empty-hand click reads the status and `/actuallyadditions info` is the readout; the
//! 1-in-200 random removal is unit-tested, not exercised in the e2e; the block carries no FE on
//! its broken item (upstream's `AABlockItem` has no `BlockEntityEnergyItem`).

use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityShapes, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, BlockUpdateFlags, Compound, ENERGY,
    Host, HostTransaction, InteractionResult, LevelRef, LevelSide, ModEnergyBuffer, RandomSource,
    Registrar, ServerHost, Tag, Text, move_energy,
};

use crate::runtime::{
    HEAT_CAPACITY, HEAT_COUNTED_DIRECTIONS, HEAT_MAX_EXTRACT, HEAT_MAX_INSERT, HeatCollector,
    clamp_energy, heat_neighbour_counts, heat_shape_boxes, heat_share_amount, heat_tick,
};

/// The Heat Collector block (`ActuallyBlocks.HEAT_COLLECTOR`).
pub(crate) const HEAT: &str = "actuallyadditions:heat_collector";
/// Its block entity type, qualified by the mod's namespace at registration.
const HEAT_ENTITY: &str = "heat_collector_block_entity";
/// The saved marker the shape publish leaves in the block entity's compound.
const SHAPE_MARKER: &str = "shape_published";

/// Declare the Heat Collector: its block entity type and Part, and its output-only buffer.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(HEAT_ENTITY)
        .blocks(&["heat_collector"])
        .build();
    let block = r.block_key(HEAT);
    r.block_energy(&block, buffer());
    if let Err(error) = r.block_entity_part(&kind, HeatPart) {
        // There is no `context` here; a refusal is raised at load by the registrar itself.
        let _ = error;
    }
}

/// Upstream's `CustomEnergyStorage(30000, 0, 80)`: takes nothing in, gives 80 FE a call out.
#[must_use]
pub fn buffer() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: HEAT_CAPACITY,
        max_insert: HEAT_MAX_INSERT,
        max_extract: HEAT_MAX_EXTRACT,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
    }
}

// ---------------------------------------------------------------------------
// The saved state (FE and the disappear timer as ints)
// ---------------------------------------------------------------------------

/// A saved int, 0 when absent or of another type.
fn int(saved: &Tag, key: &str) -> i32 {
    match saved.get(key) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

/// Write one int into a saved compound.
fn set_int(saved: &mut Tag, key: &str, value: i32) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::Int(value));
    }
}

/// The Heat Collector a saved compound holds (`energy` and `disappear_time`).
pub(crate) fn read_heat(saved: &Tag) -> HeatCollector {
    HeatCollector {
        energy: clamp_energy(int(saved, "energy"), HEAT_CAPACITY),
        disappear_time: int(saved, "disappear_time").max(0) as u32,
    }
}

/// Write the collector back into a saved compound.
pub(crate) fn write_heat(saved: &mut Tag, state: &HeatCollector) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "disappear_time", state.disappear_time as i32);
}

/// Whether the shape publish already ran, from the block entity's saved compound.
fn saved_shape_published(nbt: &Compound) -> bool {
    let Tag::String(key) = Tag::String(SHAPE_MARKER.into()) else {
        return false;
    };
    matches!(nbt.get(&key), Some(Tag::Byte(1)))
}

// ---------------------------------------------------------------------------
// The counted neighbours, the tick, the share and the shape
// ---------------------------------------------------------------------------

/// The counted neighbour cells that hold lava or magma, as indices into
/// `HEAT_COUNTED_DIRECTIONS` (upstream's `blocksAround` list of side indices).
fn counted_sides(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Vec<usize> {
    let mut counted = Vec::new();
    for (index, [dx, dy, dz]) in HEAT_COUNTED_DIRECTIONS.into_iter().enumerate() {
        let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        let lava = level.fluid_state(host, at).is_some_and(|state| {
            if state.is_empty() {
                return false;
            }
            let fluid = state.fluid.id(host);
            host.fluid_in_tag(&fluid, "minecraft:lava") == Some(true)
        });
        let block = level
            .block(host, at)
            .map(|key| key.id(host))
            .unwrap_or_default();
        if heat_neighbour_counts(lava, &block) {
            counted.push(index);
        }
    }
    counted
}

/// Write a block id's default state at `pos` (`Level.setBlockAndUpdate`).
fn set_block_id(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], id: &str) -> bool {
    let Some(state) = host.block_state_id(id) else {
        return false;
    };
    level
        .set_block(host, pos, state, BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
}

/// One server tick: count the five cells, advance the pure rule, clear a cell when the roll
/// picks one, and queue the level's end-of-tick share while the buffer holds FE. True when the
/// saved state changed.
fn tick_heat(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], saved: &mut Tag) -> bool {
    let before = read_heat(saved);
    let mut state = before;
    let counted = counted_sides(&*host, level, pos);
    let remove = heat_tick(&mut state, counted.len(), |bound| {
        let bound_i32 = i32::try_from(bound).unwrap_or(i32::MAX);
        level
            .with_random(&mut *host, |random| random.next_int_bound(bound_i32).ok())
            .flatten()
            .map_or(bound, |roll| u32::try_from(roll).unwrap_or(bound))
    });
    if let Some(index) = remove
        && let Some(&side) = counted.get(index)
        && let Some(&[dx, dy, dz]) = HEAT_COUNTED_DIRECTIONS.get(side)
    {
        let target = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        set_block_id(host, level, target, "minecraft:air");
    }
    write_heat(saved, &state);
    if state.energy > 0 {
        crate::support::queue_push(level, pos);
    }
    state != before
}

/// The Heat Collector's share (`TileEntityBase.serverTick` over `ISharingEnergyProvider`):
/// every tick, while the buffer holds FE, offer each of the six neighbours a sixth of it
/// (`heat_share_amount`), capped by the buffer's 80 FE extract a call and the neighbour's own
/// insert limit. Runs at `level_tick_post`, where this block entity is back in the world.
pub(crate) fn share_energy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let total = {
        let Some(entity) = host.block_entity(level, pos) else {
            return;
        };
        let Some(saved) = entity.data(&*host) else {
            return;
        };
        int(&Tag::Compound(saved), "energy").clamp(0, HEAT_CAPACITY)
    };
    let amount = heat_share_amount(total);
    if amount <= 0 {
        return;
    }
    let limit = u32::try_from(amount).unwrap_or(0);
    for side in mod_api::Direction::ALL {
        let [dx, dy, dz] = side.normal();
        let neighbour = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        if host.block_entity(level, neighbour).is_none() {
            continue;
        }
        let _ = host.transaction(|host, tx| -> Result<u32, ()> {
            let Some(from) = level.capability(&mut *host, &ENERGY, pos, Some(side)) else {
                return Ok(0);
            };
            let Some(to) = level.capability(&mut *host, &ENERGY, neighbour, Some(side.opposite()))
            else {
                return Ok(0);
            };
            Ok(move_energy(&mut *host, &from, &to, limit, tx).unwrap_or(0))
        });
    }
}

/// The report line the harness parses: the buffer, the counted neighbours and the disappear
/// timer.
pub(crate) fn line(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], t: i64) -> String {
    let saved = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    let state = read_heat(&Tag::Compound(saved));
    let counted = counted_sides(&*host, level, pos).len();
    format!(
        "Heat Collector at {},{},{}: {}/{} FE (counted {counted}/5, timer {}/1000, t={t})",
        pos[0], pos[1], pos[2], state.energy, HEAT_CAPACITY, state.disappear_time,
    )
}

/// The body of `/actuallyadditions shape <pos>` for the Heat Collector: its live collision
/// boxes and the union's volume, the readout that proves the published 38-box shape replaced
/// the 16-box declaration (the host's VoxelShape join reports the union as 34 canonical boxes,
/// 1,400 voxels, box sum 108.500).
pub(crate) fn shape_line(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return crate::support::NO_MACHINE.to_owned();
    };
    let Some(state) = level.block_state(&*host, pos) else {
        return crate::support::NO_MACHINE.to_owned();
    };
    let Some(boxes) = level.block_shape(&*host, state, pos, mod_api::BlockShapeKind::Collision)
    else {
        return format!(
            "{HEAT} at {},{},{} has no collision shape",
            pos[0], pos[1], pos[2]
        );
    };
    let volume = crate::runtime::shape_voxels(&boxes);
    let sum: f64 = boxes.iter().flat_map(|b| b.iter()).sum();
    format!(
        "{HEAT} at {},{},{}: facing none, collision {} box(es), {volume} voxel(s), box sum {sum:.3}",
        pos[0],
        pos[1],
        pos[2],
        boxes.len(),
    )
}

/// Publishes the exact 38-box Heat Collector shape, once: the content declaration holds a
/// 16-box subset, so the block entity is where the jar's full union lives
/// (`shapes_from_block_entity` in the block file). The saved marker keeps later ticks quiet.
pub(crate) fn publish_shape(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(entity) = host.block_entity(level, pos) else {
        return;
    };
    let Some(saved) = entity.data(&*host) else {
        return;
    };
    if saved_shape_published(&saved) {
        return;
    }
    let boxes = heat_shape_boxes();
    let shapes = BlockEntityShapes::new(boxes.clone(), boxes);
    if entity.set_shapes(host, Some(shapes)).is_ok() {
        let mut marker = Compound::new();
        marker.insert(SHAPE_MARKER.into(), Tag::Byte(1));
        let _ = entity.merge_data(host, marker);
    }
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The Heat Collector: it ticks and publishes its one shape; an empty-hand click reads the
/// status.
pub(crate) struct HeatPart;

#[mod_api::horizon_part]
impl BlockPart for HeatPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let line = crate::support::status_line(host, event.click.pos);
        if let Some(player) = host.player(event.click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for HeatPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let Some(level) = crate::support::in_place_level(host) else {
            return;
        };
        let pos = event.pos;
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_heat(host, level, pos, &mut saved);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_heat_collector_buffer_is_upstreams_storage() {
        let buffer = buffer();
        assert_eq!(buffer.capacity, HEAT_CAPACITY);
        assert_eq!(buffer.capacity, 30_000);
        assert_eq!(buffer.max_insert, HEAT_MAX_INSERT);
        assert_eq!(buffer.max_insert, 0);
        assert_eq!(buffer.max_extract, HEAT_MAX_EXTRACT);
        assert_eq!(buffer.max_extract, 80);
        assert_eq!(buffer.insert_faces, [false; 6]);
        assert_eq!(buffer.extract_faces, [true; 6]);
    }

    #[test]
    fn the_heat_collector_state_and_shape_marker_read_from_the_saved_compound() {
        let mut saved = Tag::Compound(Compound::new());
        assert_eq!(read_heat(&saved), HeatCollector::default());
        let state = HeatCollector {
            energy: 12_900,
            disappear_time: 734,
        };
        write_heat(&mut saved, &state);
        assert_eq!(read_heat(&saved), state);
        let mut compound = Compound::new();
        assert!(!saved_shape_published(&compound));
        compound.insert(SHAPE_MARKER.into(), Tag::Byte(1));
        assert!(saved_shape_published(&compound));
    }
}
