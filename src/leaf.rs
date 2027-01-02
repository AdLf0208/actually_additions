//! The Leaf Generator (`actuallyadditions:leaf_generator`, slice 78 / 0.2.78).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityLeafGenerator.java`,
//! `BlockLeafGenerator.java`, `ActuallyBlocks.LEAF_GENERATOR`, `TileEntityBase.serverTick`,
//! `ISharingEnergyProvider`, `CommonConfig`'s leaf defaults, the jar's blockstate, model,
//! textures, loot table and recipe): a horizontal-facing block entity with a 35,000 FE buffer
//! that takes nothing in and gives 450 FE a call (`CustomEnergyStorage(35000, 0, 450)`), no
//! slots, a 5-tick cooldown (`LEAF_GENERATOR_COOLDOWN` default 5: five idle ticks, so one leaf
//! every sixth tick), 300 FE a leaf (`LEAF_GENERATOR_CF_PER_LEAF` default 300) and a 7x7x7
//! harvesting cube (`LEAF_GENERATOR_AREA` default 7, documented as "7x7x7, must be an odd
//! number"; upstream's raw `pos.offset(-range..=range)` would scan 15x15x15 — the port follows
//! the documented cube, recorded in `notes.md` under "Upstream defects fixed"). While no
//! neighbour signal powers it, every cycle tick it picks a random leaf block in the cube, plays
//! the block-break effect, sets it to air and adds 300 FE when the buffer has room for a whole
//! leaf. In the base class's `serverTick` the tile also shares its stored FE to all six
//! neighbours (`ISharingEnergyProvider`: a sixth of the buffer per side, capped by the buffer's
//! 450 FE extract a call). Because a block entity is out of the world during its own tick, the
//! port shares at `level_tick_post` through the push queue, as the Coal Generator and Heat
//! Collector do.
//!
//! Deviations, recorded in `notes.md`: there is no GUI (`blocked(no-single-player-mod-screen)`),
//! so an empty-hand click reads the status and `/actuallyadditions info` is the readout; the
//! laser particle packet (`PacketHelperServer.spawnLaserWithTimeServer`) is client-only and not
//! sent; the leaf test is the pin's `minecraft:leaves` block tag (upstream's `instanceof
//! LeavesBlock || is(BlockTags.LEAVES)`, equivalent for vanilla's leaves); the cooldown counter
//! is saved in the block entity compound so a reloaded generator resumes where it was (upstream
//! keeps it only in memory).

use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, BlockUpdateFlags, Compound, ENERGY, Host, HostTransaction,
    InteractionResult, ItemPart, LevelRef, LevelSide, ModEnergyBuffer, OnBlockPlacedByEvent,
    RandomSource, Registrar, ServerHost, Tag, Text, move_energy,
};

use crate::runtime::{
    LEAF_AREA, LEAF_CAPACITY, LEAF_COOLDOWN, LEAF_MAX_EXTRACT, LEAF_MAX_INSERT, LeafGenerator,
    clamp_energy, leaf_half, leaf_in_area, leaf_share_amount, leaf_tick, restored_leaf_energy,
};

/// The Leaf Generator block (`ActuallyBlocks.LEAF_GENERATOR`).
pub(crate) const LEAF: &str = "actuallyadditions:leaf_generator";
/// Its block entity type, qualified by the mod's namespace at registration.
const LEAF_ENTITY: &str = "leaf_generator_block_entity";
/// The block tag the harvesting cube scans (`BlockTags.LEAVES`).
const LEAVES_TAG: &str = "minecraft:leaves";

/// Declare the Leaf Generator: its block entity type and Part, its output-only buffer and the
/// placed-clamp Part on its item.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(LEAF_ENTITY)
        .blocks(&["leaf_generator"])
        .build();
    let block = r.block_key(LEAF);
    r.block_energy(&block, buffer());
    let item = r.item_key(LEAF);
    r.item_part(item, LeafItemPart);
    crate::support::note_leaf_item(item);
    if let Err(error) = r.block_entity_part(&kind, LeafPart) {
        // There is no `context` here; a refusal is raised at load by the registrar itself.
        let _ = error;
    }
}

/// Upstream's `CustomEnergyStorage(35000, 0, 450)`: takes nothing in, gives 450 FE a call out.
#[must_use]
pub fn buffer() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: LEAF_CAPACITY,
        max_insert: LEAF_MAX_INSERT,
        max_extract: LEAF_MAX_EXTRACT,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
    }
}

// ---------------------------------------------------------------------------
// The saved state (FE and the cooldown counter as ints)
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

/// The Leaf Generator a saved compound holds (`energy` and `cooldown`).
pub(crate) fn read_leaf(saved: &Tag) -> LeafGenerator {
    LeafGenerator {
        energy: clamp_energy(int(saved, "energy"), LEAF_CAPACITY),
        cooldown: u32::try_from(int(saved, "cooldown"))
            .unwrap_or(0)
            .min(LEAF_COOLDOWN),
    }
}

/// Write the generator back into a saved compound.
pub(crate) fn write_leaf(saved: &mut Tag, state: &LeafGenerator) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "cooldown", state.cooldown as i32);
}

// ---------------------------------------------------------------------------
// The harvesting cube, the tick and the share
// ---------------------------------------------------------------------------

/// The leaf candidates in the generator's harvesting cube, in a fixed scan order (x, then y,
/// then z), so the random pick index is deterministic across calls. A block counts when it is
/// in `#minecraft:leaves` (upstream's `LeavesBlock` or `BlockTags.LEAVES`).
fn leaf_candidates(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Vec<[i32; 3]> {
    let half = leaf_half(LEAF_AREA);
    let mut out = Vec::new();
    for dx in -half..=half {
        for dy in -half..=half {
            for dz in -half..=half {
                if !leaf_in_area([dx, dy, dz], LEAF_AREA) {
                    continue;
                }
                let at = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
                let Some(key) = level.block(host, at) else {
                    continue;
                };
                if host.block_in_tag(key, LEAVES_TAG).unwrap_or(false) {
                    out.push(at);
                }
            }
        }
    }
    out
}

/// One server tick: freeze on a redstone signal, otherwise run the pure rule over the cube's
/// leaf candidates and, when it picks one, play the block-break effect and set the leaf to air
/// (`level.levelEvent(2001, …)` then `level.setBlockAndUpdate(coord, AIR)`). Queues the
/// end-of-tick share while the buffer holds FE. True when the saved state changed.
fn tick_leaf(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], saved: &mut Tag) -> bool {
    let before = read_leaf(saved);
    let mut state = before;
    let powered = level.has_neighbor_signal(&*host, pos);
    let candidates = if powered {
        Vec::new()
    } else {
        leaf_candidates(&*host, level, pos)
    };
    let picked = leaf_tick(&mut state, powered, candidates.len(), |bound| {
        let bound_i32 = i32::try_from(bound).unwrap_or(i32::MAX);
        level
            .with_random(&mut *host, |random| random.next_int_bound(bound_i32).ok())
            .flatten()
            .map_or(bound, |roll| u32::try_from(roll).unwrap_or(bound))
    });
    if let Some(index) = picked
        && let Some(&target) = candidates.get(index)
    {
        if let Some(state_at) = level.block_state(&*host, target) {
            let _ = level.block_break_effect(host, target, state_at);
        }
        if let Some(air) = host.block_state_id("minecraft:air") {
            let _ = level.set_block(host, target, air, BlockUpdateFlags::CLIENTS);
        }
    }
    write_leaf(saved, &state);
    if state.energy > 0 {
        crate::support::queue_push(level, pos);
    }
    state != before
}

/// The Leaf Generator's share (`TileEntityBase.serverTick` over `ISharingEnergyProvider`): every
/// tick, while the buffer holds FE, offer each of the six neighbours a sixth of it
/// (`leaf_share_amount`), capped by the buffer's 450 FE extract a call and the neighbour's own
/// insert limit. Runs at `level_tick_post`, where this block entity is back in the world.
pub(crate) fn share_energy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let total = {
        let Some(entity) = host.block_entity(level, pos) else {
            return;
        };
        let Some(saved) = entity.data(&*host) else {
            return;
        };
        int(&Tag::Compound(saved), "energy").clamp(0, LEAF_CAPACITY)
    };
    let amount = leaf_share_amount(total);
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

/// The report line the harness parses: the buffer, the leaves standing in the cube and the
/// cooldown counter.
pub(crate) fn line(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], t: i64) -> String {
    let saved = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    let state = read_leaf(&Tag::Compound(saved));
    let leaves = leaf_candidates(&*host, level, pos).len();
    format!(
        "Leaf Generator at {},{},{}: {}/{} FE (leaves {leaves}, cooldown {}/{}, t={t})",
        pos[0], pos[1], pos[2], state.energy, LEAF_CAPACITY, state.cooldown, LEAF_COOLDOWN,
    )
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The Leaf Generator: it ticks and shares; an empty-hand click reads the status.
pub(crate) struct LeafPart;

#[mod_api::horizon_part]
impl BlockPart for LeafPart {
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
impl BlockEntityPart for LeafPart {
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
        let changed = tick_leaf(host, level, pos, &mut saved);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The Leaf Generator item's Part: clamp the buffer a stale or edited item tries to restore
/// (upstream's loot carries only the `actuallyadditions:energy` component; the port carries the
/// saved compound as vanilla `minecraft:block_entity_data`).
pub(crate) struct LeafItemPart;

#[mod_api::horizon_part]
impl ItemPart for LeafItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let Some(entity) = host.block_entity(level, event.pos) else {
            return;
        };
        let Some(data) = entity.data(&*host) else {
            return;
        };
        let kind = level
            .block(&*host, event.pos)
            .map(|key| key.id(&*host))
            .unwrap_or_default();
        if kind != LEAF {
            return;
        }
        let mut saved = Tag::Compound(data);
        let current = read_leaf(&saved);
        let energy = restored_leaf_energy(current.energy);
        if energy != current.energy {
            if let Tag::Compound(nbt) = &mut saved {
                nbt.insert("energy".into(), Tag::Int(energy));
            }
            if let Tag::Compound(data) = saved {
                let _ = entity.replace_data(host, data);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_leaf_generator_buffer_is_upstreams_storage() {
        let buffer = buffer();
        assert_eq!(buffer.capacity, LEAF_CAPACITY);
        assert_eq!(buffer.capacity, 35_000);
        assert_eq!(buffer.max_insert, LEAF_MAX_INSERT);
        assert_eq!(buffer.max_insert, 0);
        assert_eq!(buffer.max_extract, LEAF_MAX_EXTRACT);
        assert_eq!(buffer.max_extract, 450);
        assert_eq!(buffer.insert_faces, [false; 6]);
        assert_eq!(buffer.extract_faces, [true; 6]);
    }

    #[test]
    fn the_leaf_generator_state_reads_and_writes_its_saved_compound() {
        let mut saved = Tag::Compound(Compound::new());
        assert_eq!(read_leaf(&saved), LeafGenerator::default());
        let state = LeafGenerator {
            energy: 12_900,
            cooldown: 3,
        };
        write_leaf(&mut saved, &state);
        assert_eq!(read_leaf(&saved), state);
        let mut stale = Compound::new();
        stale.insert("energy".into(), Tag::Int(40_000));
        stale.insert("cooldown".into(), Tag::Int(99));
        let clamped = read_leaf(&Tag::Compound(stale));
        assert_eq!(clamped.energy, 35_000);
        assert_eq!(clamped.cooldown, LEAF_COOLDOWN);
    }
}
