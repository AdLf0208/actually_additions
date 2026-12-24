//! The Lava Factory Controller (`actuallyadditions:lava_factory_controller`, slice 24 /
//! 0.2.26).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityLavaFactoryController.java`,
//! `BlockLavaFactoryController.java`, `ActuallyBlocks.java:44,58`, the jar's blockstates,
//! models, loot tables and recipes). A 300,000 FE buffer that takes 2,000 FE a call and
//! gives nothing out (`CustomEnergyStorage(300000, 2000, 0)`), no tank and no item slots.
//! Its shape is four `lava_factory_casing` blocks around the cell above it —
//! `(+1,+1,0)`, `(-1,+1,0)`, `(0,+1,+1)`, `(0,+1,-1)` — and while that shape is complete,
//! the cell above is empty and the buffer holds at least 150,000 FE, its work counter
//! climbs; on the 200th tick it spends the 150,000 FE and sets a lava block above itself.
//! Any other tick — a casing missing, lava already above, or less than 150,000 FE — zeroes
//! the counter. Upstream has no redstone mode here (`isRedstoneToggle` keeps
//! `TileEntityBase`'s false) and its comparator is the base default 0, so neither is
//! declared; the readout names both facts instead.
//!
//! The gate at pin `11cd443` (notes.md): every surface this needs is open and precedented —
//! the block-entity tick and the `block_energy` insert (the oil generator), block reads for
//! the casing scan (`level.block`, the fluid machines), and `LevelRef::set_block` from a tick
//! for the lava (the fluid placer's placed source). FE onto the buffer rides the declared
//! energy capability: the `/actuallyadditions charge` harness command is the same route a
//! cable uses, exactly as for the reconstructor.
//!
//! Deviations, each recorded in `notes.md`: there is no GUI or HUD (the pin cannot show a
//! single-player mod screen, and upstream's HUD is a client readout of the same shape the
//! `/actuallyadditions info` line prints), so an empty-hand click reads the status; a
//! broken controller does not carry its FE or work on its item (the break allowlist in
//! `support::on_block_drops` covers only the earlier machines, as for press/coffee/barrel/
//! oil/fluid); and its own craft and the casing's craft are not carried, because they key on
//! ids this package does not ship (`advanced_coil`, `empowered_enori_crystal_block`,
//! `enori_crystal_block`).

use std::sync::OnceLock;

use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, BlockUpdateFlags, Compound, InteractionResult, ItemKey,
    ItemPart, LevelSide, ModEnergyBuffer, OnBlockPlacedByEvent, Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    FactoryAbove, FactoryShape, LAVA_FACTORY_CAPACITY, LAVA_FACTORY_MAX_INSERT,
    LAVA_FACTORY_WORK_TICKS, LavaFactory, clamp_energy, factory_shape, restored_lava_factory,
};

/// The controller block (`ActuallyBlocks.LAVA_FACTORY_CONTROLLER`).
pub(crate) const CONTROLLER: &str = "actuallyadditions:lava_factory_controller";
/// The casing block the shape scans for (`ActuallyBlocks.LAVA_FACTORY_CASING`).
pub(crate) const CASING: &str = "actuallyadditions:lava_factory_casing";
/// Its block entity type, qualified by the mod's namespace at registration.
const CONTROLLER_ENTITY: &str = "lava_factory_controller_block_entity";
/// The four casing offsets around the cell above (`isMultiblock`, `:88`).
const CASING_OFFSETS: [[i32; 3]; 4] = [[1, 1, 0], [-1, 1, 0], [0, 1, 1], [0, 1, -1]];

/// Declare the controller: its block entity type and Part and its 300,000 FE buffer
/// (2,000 FE a call in, nothing out, every face — upstream's `getEnergyStorage` answers the
/// one storage on every side). No container, no tank: upstream declares neither.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(CONTROLLER_ENTITY)
        .blocks(&["lava_factory_controller"])
        .build();
    let block = r.block_key(CONTROLLER);
    r.block_energy(&block, battery());

    let item = r.item_key(CONTROLLER);
    r.item_part(item, LavaFactoryItemPart);
    let _ = LAVA_FACTORY_ITEM.set(item);

    if let Err(error) = r.block_entity_part(&kind, LavaFactoryPart) {
        let _ = error;
    }
}

/// Resolved once in `register`: `block_drops` runs with a read-only host that cannot name an item.
static LAVA_FACTORY_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Upstream's `CustomEnergyStorage(300000, 2000, 0)`: it stores, takes 2,000 FE a call and
/// gives nothing out, on every face.
#[must_use]
pub fn battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: LAVA_FACTORY_CAPACITY,
        max_insert: LAVA_FACTORY_MAX_INSERT,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
        facing: None,
    }
}

// ---------------------------------------------------------------------------
// The saved state (FE and work as ints)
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

/// The Lava Factory a saved compound holds.
pub(crate) fn read_lava_factory(saved: &Tag) -> LavaFactory {
    LavaFactory {
        energy: clamp_energy(int(saved, "energy"), LAVA_FACTORY_CAPACITY),
        work: int(saved, "work").max(0) as u32,
    }
}

/// Write the factory back into a saved compound.
pub(crate) fn write_lava_factory(saved: &mut Tag, state: &LavaFactory) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "work", state.work as i32);
}

/// The report line the harness parses. The comparator is upstream's base default 0
/// (`TileEntityLavaFactoryController` never overrides `getComparatorStrength`); the shape
/// word is the HUD's verdict (`isMultiblock`).
pub(crate) fn line(pos: [i32; 3], state: &LavaFactory, shape: FactoryShape, t: i64) -> String {
    let shape = match shape {
        FactoryShape::HasAir => "HasAir",
        FactoryShape::HasLava => "HasLava",
        FactoryShape::Incomplete => "Incomplete",
    };
    format!(
        "Lava Factory Controller at {},{},{}: {}/{} FE (comparator 0, work {}/{}, shape {shape}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        LAVA_FACTORY_CAPACITY,
        state.work,
        LAVA_FACTORY_WORK_TICKS,
    )
}

// ---------------------------------------------------------------------------
// The shape scan and the tick
// ---------------------------------------------------------------------------

/// `isMultiblock` read from the world: the four casing cells must each hold the casing
/// block, and the cell above decides between `HasAir` (empty), `HasLava` and a shape that
/// cannot work.
pub(crate) fn shape_at(
    host: &mut dyn ServerHost,
    level: mod_api::LevelRef,
    pos: [i32; 3],
) -> FactoryShape {
    let block_at = |at: [i32; 3]| {
        level
            .block(&*host, at)
            .map(|key| key.id(&*host))
            .unwrap_or_default()
    };
    let casings_complete = CASING_OFFSETS
        .iter()
        .all(|off| block_at([pos[0] + off[0], pos[1] + off[1], pos[2] + off[2]]) == CASING);
    let above = match block_at([pos[0], pos[1] + 1, pos[2]]).as_str() {
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air" => FactoryAbove::Air,
        "minecraft:lava" => FactoryAbove::Lava,
        _ => FactoryAbove::Other,
    };
    factory_shape(casings_complete, above)
}

/// Write a lava source block into the cell above (`level.setBlock(above, LAVA, 2)`).
fn place_lava(host: &mut dyn ServerHost, level: mod_api::LevelRef, pos: [i32; 3]) -> bool {
    let Some(state) = host.block_state_id("minecraft:lava") else {
        return false;
    };
    level
        .set_block(
            host,
            [pos[0], pos[1] + 1, pos[2]],
            state,
            BlockUpdateFlags::CLIENTS,
        )
        .unwrap_or(false)
}

/// One server tick: scan the shape, advance the pure state, and on the firing tick set the
/// lava above (spending the buffer's 150,000 FE the pure tick already subtracted). True
/// when the saved state changed.
fn tick_lava_factory(
    host: &mut dyn ServerHost,
    level: Option<mod_api::LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
) -> bool {
    let before = read_lava_factory(saved);
    let mut state = before.clone();
    if let Some(level) = level {
        let shape = shape_at(host, level, pos);
        if state.tick(shape) {
            place_lava(host, level, pos);
        }
    }
    write_lava_factory(saved, &state);
    state != before
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The controller: it ticks. An empty-hand click reads the status; a held item is left to
/// the engine (upstream's block has no item interaction — its HUD is the readout this
/// port's click and `/actuallyadditions info` stand in for). No analog output is declared:
/// upstream's comparator strength is the base default 0 at every buffer level.
pub(crate) struct LavaFactoryPart;

#[mod_api::horizon_part]
impl BlockPart for LavaFactoryPart {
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
impl BlockEntityPart for LavaFactoryPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    fn block_entity_ticks(&self, _host: &dyn mod_api::Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = crate::support::in_place_level(host);
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_lava_factory(host, level, pos, &mut saved);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The controller item's Part: clamp the buffer and work counter an edited item tries to
/// restore.
pub(crate) struct LavaFactoryItemPart;

#[mod_api::horizon_part]
impl ItemPart for LavaFactoryItemPart {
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
        if kind != CONTROLLER {
            return;
        }
        let mut saved = Tag::Compound(data);
        let current = read_lava_factory(&saved);
        let restored = restored_lava_factory(current.energy, current.work as i32);
        if restored != current {
            write_lava_factory(&mut saved, &restored);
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
    fn the_lava_factory_declares_an_insert_only_300000_fe_buffer() {
        let battery = battery();
        assert_eq!(battery.capacity, LAVA_FACTORY_CAPACITY);
        assert_eq!(battery.max_insert, LAVA_FACTORY_MAX_INSERT);
        assert_eq!(battery.max_extract, 0);
        assert!(battery.insert_faces.iter().all(|face| *face));
        assert!(battery.extract_faces.iter().all(|face| !*face));
        assert_eq!(crate::runtime::LAVA_FACTORY_ENERGY_USE, 150_000);
    }

    #[test]
    fn the_lava_factory_state_reads_back_from_its_compound() {
        let state = LavaFactory {
            energy: 150_000,
            work: 137,
        };
        let mut tag = Tag::Compound(Compound::new());
        write_lava_factory(&mut tag, &state);
        assert_eq!(read_lava_factory(&tag), state);
        let line = line([1, 100, 2], &state, FactoryShape::HasAir, 51);
        assert!(line.contains("Lava Factory Controller at 1,100,2: 150000/300000 FE"));
        assert!(line.contains("comparator 0"));
        assert!(line.contains("work 137/200"));
        assert!(line.contains("shape HasAir"));
        assert!(line.contains("t=51"));
    }
}
