//! The Long-Range Breaker (`actuallyadditions:long_range_breaker`, slice 27 / 0.2.29).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityLongRangeBreaker.java`,
//! `BlockLongRangeBreaker.java`, `ContainerDirectionalBreaker.java`, the jar's blockstate,
//! models, loot table and recipe, and the booklet's `longRangeBreaker` chapter). It shares
//! the Auto-Breaker's nine-slot tile and redstone toggle, but its `doWork` walks the eight
//! cells in front of it (`RANGE = 8`), breaking every breakable one whose drops fit and
//! charging `ENERGY_USE = 5` FE for that block alone — and the whole firing is gated on
//! holding at least `ENERGY_USE * RANGE = 40` FE first. Its buffer is upstream's
//! `CustomEnergyStorage(10000, 20, 0)`. The booklet's own line: "Per block broken, it uses
//! <rf> CF". The walk steps over air and unbreakable cells without charging; it does not
//! stop at them.
//!
//! The gate at pin `11cd443` (notes.md slice 27): the non-player break surface slice 26
//! proved (`LevelRef::destroy_block` with `collect`, `LevelRef::block_drops` preview,
//! `BlockStates::destroy_speed`) reused per walked cell, and the FE buffer declared through
//! `Registrar::block_energy` like every other machine in this port. The fired cycle and
//! pulse toggle are slice 26's `BreakerPlacer` rule; the range walk and its FE cost are
//! `runtime::long_range_walk`.
//!
//! Deviations, each recorded in `notes.md`: upstream computes each cell's drops with
//! `Block.getDrops(state, level, pos, be)` — no tool — so tool-gated drops roll empty while
//! its own fake-AIOT harvest gate promises them; the port passes the netherite pickaxe (the
//! AIOT's mining half) as the tool, so the promised drop is the collected one, exactly as
//! slice 26 fixed for the Auto-Breaker. Liquids are left standing (slice 26's deviation),
//! and there is no GUI (`blocked(no-single-player-mod-screen)`): a right click inserts, a
//! torch toggles, an empty hand reads the status, and `/actuallyadditions take` is the
//! harness slot route. A broken machine keeps nothing on its item — upstream's loot table
//! for this block is a plain self-drop with no component copy — so its FE is lost on break,
//! upstream's own behaviour; the restored clamp below is unit-tested and ready.

use std::sync::OnceLock;

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Host, HostBlockStates,
    InteractionResult, ItemKey, ItemPart, ItemStack, LevelHost, LevelRef, LevelSide,
    ModEnergyBuffer, OnBlockPlacedByEvent, Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    BreakerPlacer, FLUID_CYCLE_TICKS, LONG_RANGE_BLOCKS, LONG_RANGE_CAPACITY,
    LONG_RANGE_ENERGY_USE, LONG_RANGE_MAX_INSERT, LongRangeCell, clamp_energy,
    inventory_fill_signal, long_range_walk, restored_breakerplacer, restored_long_range_energy,
};

/// The Long-Range Breaker block (`ActuallyBlocks.LONG_RANGE_BREAKER`, "Long-Range Breaker").
pub(crate) const LONG_RANGE_BREAKER: &str = "actuallyadditions:long_range_breaker";
/// Its block entity type, qualified by the mod's namespace at registration.
const LONG_RANGE_ENTITY: &str = "long_range_breaker_block_entity";
/// `TileEntityLongRangeBreaker`'s nine slots (the shared inventory tile).
const SLOTS: usize = 9;
/// Upstream's `redstoneConfigureItem` default, the click that toggles pulse mode.
const REDSTONE_CONFIGURATOR: &str = "minecraft:redstone_torch";
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// Declare it: a block entity type and Part, the breaker's nine manual-only slots, the
/// 10,000 FE buffer (20 a call in, nothing out, every face — upstream's
/// `CustomEnergyStorage(10000, 20, 0)`), the placed-clamp Part on its item, and the AIOT's
/// mining half resolved for the walk's tool.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(LONG_RANGE_ENTITY)
        .blocks(&["long_range_breaker"])
        .build();
    let block = r.block_key(LONG_RANGE_BREAKER);
    r.block_container(&block, crate::breakerplacer::breaker_container());
    r.block_energy(&block, long_range_battery());
    let item = r.item_key(LONG_RANGE_BREAKER);
    r.item_part(item, LongBreakerItemPart);
    let _ = PICKAXE_ITEM.set(r.item_key("minecraft:netherite_pickaxe"));
    if let Err(error) = r.block_entity_part(&kind, LongBreakerPart) {
        let _ = error;
    }
}

/// The buffer declaration: upstream's `CustomEnergyStorage(10000, 20, 0)`.
#[must_use]
pub fn long_range_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: LONG_RANGE_CAPACITY,
        max_insert: LONG_RANGE_MAX_INSERT,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// Resolved once in `register`: the walk breaks with this tool in the fake player's hand
/// (upstream's `NETHERITE_AIOT`, `WorldUtil.fireFakeHarvestEventsForDropChance`).
static PICKAXE_ITEM: OnceLock<ItemKey> = OnceLock::new();

// ---------------------------------------------------------------------------
// The saved state (cycle/pulse/signal like slice 26, plus the `energy` int)
// ---------------------------------------------------------------------------

/// The machine a saved compound holds: slice 26's cycle state (never the placer variant)
/// and the buffer clamped into its capacity.
pub(crate) fn read_lb(saved: &Tag) -> (BreakerPlacer, i32) {
    (
        crate::breakerplacer::read_bp(saved, false),
        restored_long_range_energy(crate::breakerplacer::int(saved, "energy")),
    )
}

/// Write the machine and its buffer back into a saved compound.
pub(crate) fn write_lb(saved: &mut Tag, state: &BreakerPlacer, energy: i32) {
    crate::breakerplacer::write_bp(saved, state);
    crate::breakerplacer::set_int(saved, "energy", clamp_energy(energy, LONG_RANGE_CAPACITY));
}

/// The report line the harness parses: the filled slots as `item xN@slot`, the
/// inventory-fill comparator (`TileEntityInventoryBase.getComparatorStrength`), the cycle,
/// the mode and the buffer the walk spends from.
pub(crate) fn line(
    pos: [i32; 3],
    state: &BreakerPlacer,
    energy: i32,
    slots: &[Option<(&str, u32)>],
    powered: bool,
    t: i64,
) -> String {
    let inv = if slots.iter().all(Option::is_none) {
        "empty".to_owned()
    } else {
        slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| {
                slot.map(|(item, count)| format!("{item} x{count}@{index}"))
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let counts: Vec<u32> = slots
        .iter()
        .map(|slot| slot.map_or(0, |(_, count)| count))
        .collect();
    format!(
        "Long-Range Breaker at {},{},{}: inv {inv} (comparator {}, cycle {}/{}, mode {}, powered {}, energy {}/{} FE, t={t})",
        pos[0],
        pos[1],
        pos[2],
        inventory_fill_signal(&counts, DEFAULT_STACK),
        state.cycle,
        FLUID_CYCLE_TICKS,
        if state.pulse { "Pulse" } else { "Deactivation" },
        if powered { "on" } else { "off" },
        clamp_energy(energy, LONG_RANGE_CAPACITY),
        LONG_RANGE_CAPACITY,
    )
}

// ---------------------------------------------------------------------------
// The tick: survey the eight faced cells, then break what the walk allows
// ---------------------------------------------------------------------------

// The survey (inside `range_work` below) classifies each cell empty / standing / breakable
// with the drops its netherite-pickaxe preview rolled — the AIOT half, as slice 26 fixed
// for the Auto-Breaker's no-tool drop defect.

/// `TileEntityLongRangeBreaker.doWork`: survey the eight cells ahead, let the pure walk
/// judge the firing (the 40 FE gate upstream, then the room gate as drops land), and break
/// the cells it chose, charging `LONG_RANGE_ENERGY_USE` per block actually destroyed.
/// True when a block broke or the buffer moved.
fn range_work(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    items: &mut [Option<ItemStack>],
    energy: &mut i32,
) -> bool {
    let Some(facing) = level
        .block_property(&*host, pos, "facing")
        .and_then(|name| crate::runtime::Facing::from_name(&name))
    else {
        return false;
    };
    let Some(tool) = PICKAXE_ITEM.get().and_then(|key| ItemStack::new(*key, 1)) else {
        return false;
    };
    let step = facing.offset();
    // Survey first (upstream previews each cell's drops just before breaking it; the cells
    // ahead are untouched by an earlier break in the e2e's stone wall, and the fall-through
    // is recorded in notes.md).
    let mut owned_cells: Vec<Vec<(String, u32)>> = Vec::with_capacity(LONG_RANGE_BLOCKS);
    let mut kinds: Vec<u8> = Vec::with_capacity(LONG_RANGE_BLOCKS); // 0 empty, 1 standing, 2 drops
    for distance in 1..=LONG_RANGE_BLOCKS as i32 {
        let target = [
            pos[0] + step[0] * distance,
            pos[1] + step[1] * distance,
            pos[2] + step[2] * distance,
        ];
        let target_id = level
            .block(&*host, target)
            .map(|key| key.id(&*host))
            .unwrap_or_default();
        if target_id.is_empty() || target_id == "minecraft:air" {
            owned_cells.push(Vec::new());
            kinds.push(0);
            continue;
        }
        let standing = match level.block_state(&*host, target) {
            None => true,
            Some(state) => {
                let breakable = host
                    .block_states()
                    .destroy_speed(state)
                    .is_some_and(|speed| speed > -1.0);
                !breakable
                    || target_id == "minecraft:water"
                    || target_id == "minecraft:lava"
                    || target_id == "minecraft:bubble_column"
            }
        };
        if standing {
            owned_cells.push(Vec::new());
            kinds.push(1);
            continue;
        }
        match level.block_drops(&mut *host, target, Some(&tool), None) {
            Ok(Some(drops)) => {
                owned_cells.push(
                    drops
                        .iter()
                        .map(|stack| (stack.item().id(&*host), stack.count()))
                        .collect(),
                );
                kinds.push(2);
            }
            _ => {
                owned_cells.push(Vec::new());
                kinds.push(1);
            }
        }
    }
    let drop_refs: Vec<Vec<(&str, u32)>> = owned_cells
        .iter()
        .map(|owned| {
            owned
                .iter()
                .map(|(item, count)| (item.as_str(), *count))
                .collect()
        })
        .collect();
    let cells: Vec<LongRangeCell<'_>> = drop_refs
        .iter()
        .zip(&kinds)
        .map(|(refs, kind)| match kind {
            0 => LongRangeCell::Empty,
            2 => LongRangeCell::Drops(refs),
            _ => LongRangeCell::Standing,
        })
        .collect();
    let held: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| crate::breakerplacer::slot_text(&*host, items, index))
        .collect();
    let held_refs: Vec<Option<(&str, u32)>> = held
        .iter()
        .map(|slot| slot.as_ref().map(|(item, count)| (item.as_str(), *count)))
        .collect();
    let walk = long_range_walk(*energy, &held_refs, &cells, DEFAULT_STACK);
    let mut broke_any = false;
    for index in walk.broken {
        let distance = index as i32 + 1;
        let target = [
            pos[0] + step[0] * distance,
            pos[1] + step[1] * distance,
            pos[2] + step[2] * distance,
        ];
        let collected = match level.destroy_block(&mut *host, target, true, Some(&tool), true) {
            Ok(Some(drops)) => drops,
            _ => continue,
        };
        let leftovers = crate::breakerplacer::add_drops(&*host, items, collected);
        for stack in leftovers {
            let _ = level.spawn_item(
                &mut *host,
                f64::from(target[0]) + 0.5,
                f64::from(target[1]) + 0.5,
                f64::from(target[2]) + 0.5,
                stack,
                10,
            );
        }
        *energy = clamp_energy(*energy - LONG_RANGE_ENERGY_USE, LONG_RANGE_CAPACITY);
        broke_any = true;
    }
    broke_any
}

/// One server tick: the cycle/pulse decision, then the range walk when it fires (level
/// mode's countdown, or a pulse rising edge — `activateOnPulse` calls the same `doWork`).
/// True when the saved state, a slot or the buffer changed.
fn tick_lb(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let (before, energy_before) = read_lb(saved);
    let mut state = before.clone();
    let mut energy = energy_before;
    let slots_before: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| crate::breakerplacer::slot_text(&*host, items, index))
        .collect();
    let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
    let fired = state.tick(crate::runtime::Signal::of(powered));
    if fired && let Some(level) = level {
        range_work(host, level, pos, items, &mut energy);
    }
    if let Some(level) = level {
        let counts: Vec<u32> = (0..items.len())
            .map(|index| {
                crate::breakerplacer::slot_text(&*host, items, index).map_or(0, |(_, count)| count)
            })
            .collect();
        crate::support::publish_analog_value(
            host,
            level,
            pos,
            inventory_fill_signal(&counts, DEFAULT_STACK),
        );
    }
    let slots_after: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| crate::breakerplacer::slot_text(&*host, items, index))
        .collect();
    let changed = state != before || energy != energy_before || slots_after != slots_before;
    write_lb(saved, &state, energy);
    changed
}

/// `BlockContainerBase.tryToggleRedstone` on this machine: flip the pulse mode and write it
/// back through the block entity's own saved data, keeping the buffer. Answers the mode.
fn toggle_pulse(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
    let entity = host.block_entity(level, pos)?;
    let mut saved = Tag::Compound(entity.data(&*host)?);
    let (mut state, energy) = read_lb(&saved);
    state.pulse = !state.pulse;
    write_lb(&mut saved, &state, energy);
    let Tag::Compound(nbt) = saved else {
        return None;
    };
    entity.replace_data(host, nbt).ok()?;
    Some(state.pulse)
}

/// The click: a held redstone configurator flips the pulse mode and the click is claimed
/// (the torch is never placed); any other held stack inserts into the first slot that
/// takes it (the manual-only acceptor: a player may feed, automation may not); an empty
/// hand reads the status. There is no GUI at this pin
/// (`blocked(no-single-player-mod-screen)`).
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != LONG_RANGE_BREAKER {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    if held.item().id(&*host) == REDSTONE_CONFIGURATOR {
        if let Some(pulse) = toggle_pulse(host, level, pos)
            && let Some(player) = host.player(click.player)
        {
            let mode = if pulse { "Pulse" } else { "Deactivation" };
            let _ = player.action_bar(host, Text::literal(format!("Redstone Mode: {mode}")));
        }
        return Some(InteractionResult::Success);
    }
    let hand = mod_api::ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    crate::breakerplacer::insert_from_hand(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The Long-Range Breaker's Part surface: six-way placement facing
/// (`FullyDirectionalBlock.getStateForPlacement`), the click, the inventory-fill
/// comparator, and the tick that walks its range.
pub(crate) struct LongBreakerPart;

#[mod_api::horizon_part]
impl BlockPart for LongBreakerPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut mod_api::StateForPlacementEvent<'_>,
    ) -> Option<Option<mod_api::BlockState>> {
        let block = level.state_block(event.state)?;
        if block != LONG_RANGE_BREAKER {
            return None;
        }
        let facing = crate::runtime::facing_for_placement(event.context.yaw, event.context.pitch);
        Some(Some(level.block_state_id(&format!(
            "{block}[facing={}]",
            facing.name()
        ))?))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        click(host, event.click, None)
    }

    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level.state_block(event.state) == Some(LONG_RANGE_BREAKER) {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level.state_block(event.state) == Some(LONG_RANGE_BREAKER) {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for LongBreakerPart {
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
        if event.entity.items.len() != SLOTS {
            event.entity.items.resize(SLOTS, None);
        }
        let pos = event.pos;
        let level = crate::support::in_place_level(host);
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_lb(host, level, pos, &mut saved, &mut event.entity.items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The machine item's Part: clamp the buffer and cycle an edited item tries to restore
/// (upstream's plain loot carries neither, so this guards a carried compound only).
pub(crate) struct LongBreakerItemPart;

#[mod_api::horizon_part]
impl ItemPart for LongBreakerItemPart {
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
        if kind != LONG_RANGE_BREAKER {
            return;
        }
        let mut saved = Tag::Compound(data);
        let (current, energy) = read_lb(&saved);
        let restored = restored_breakerplacer(false, current.cycle as i32, current.pulse);
        let restored_energy = restored_long_range_energy(energy);
        if restored != current || restored_energy != energy {
            write_lb(&mut saved, &restored, restored_energy);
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
    fn the_long_range_breaker_declares_nine_manual_slots_and_a_10000_fe_buffer() {
        let battery = long_range_battery();
        assert_eq!(battery.capacity, LONG_RANGE_CAPACITY);
        assert_eq!(battery.max_insert, LONG_RANGE_MAX_INSERT);
        assert_eq!(battery.max_extract, 0);
        assert!(battery.insert_faces.iter().all(|face| *face));
        assert!(battery.extract_faces.iter().all(|face| !*face));
        let container = crate::breakerplacer::breaker_container();
        assert_eq!(container.slots, SLOTS);
        assert!(
            container.inputs.is_empty(),
            "the acceptor is manual-only (getAcceptor: !automation)"
        );
        assert_eq!(container.outputs, (0..SLOTS).collect::<Vec<_>>());
    }

    #[test]
    fn the_long_range_state_and_buffer_read_back_from_its_compound() {
        let state = BreakerPlacer {
            placer: false,
            cycle: 3,
            pulse: true,
            signal: crate::runtime::Signal::On,
        };
        let mut tag = Tag::Compound(Compound::new());
        write_lb(&mut tag, &state, 40);
        assert_eq!(read_lb(&tag), (state.clone(), 40));
        let mut stale = Tag::Compound(Compound::new());
        write_lb(&mut stale, &state, 99_999);
        assert_eq!(read_lb(&stale).1, LONG_RANGE_CAPACITY);
        let slots: [Option<(&str, u32)>; SLOTS] = [
            Some(("minecraft:cobblestone", 3)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        let line = line([1, 100, 2], &state, 35, &slots, false, 51);
        assert!(line.contains("Long-Range Breaker at 1,100,2: inv minecraft:cobblestone x3@0"));
        assert!(line.contains("comparator 1"));
        assert!(line.contains("energy 35/10000 FE"));
        assert!(line.contains("mode Pulse"));
        assert!(line.contains("t=51"));
    }
}
