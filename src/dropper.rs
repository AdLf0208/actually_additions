//! The Automatic Precision Dropper (`actuallyadditions:dropper`, slice 30 / 0.2.32).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityDropper.java`,
//! `BlockDropper.java`, `FullyDirectionalBlock`, `WorldUtil.dropItemAtSide`, the
//! jar's blockstate, models, loot table and recipe, and the booklet's `dropper`
//! chapter). Nine slots and **no FE storage** (`TileEntityDropper` extends
//! `TileEntityInventoryBase` with no `CustomEnergyStorage`): in level mode it
//! free-runs a `currentTime` cycle that reloads to 5 and fires every sixth tick
//! while unpowered, dropping **one** item — a count-1 copy of the first filled
//! slot's stack — at the centre of the faced cell with zero velocity, and
//! shrinking that slot by one. Its redstone toggle (`isRedstoneToggle() == true`)
//! switches pulse mode, where a rising neighbour edge fires `doWork` once instead
//! (`activateOnPulse`); a held signal freezes the level cycle. The facing is the
//! full six-direction property, opposite the nearest looking direction on
//! placement. Automation feeds and takes from every slot: the shared inventory
//! tile's acceptor and remover are `ACCEPT_TRUE`/`REMOVE_TRUE` here and this tile
//! does not override them (unlike the Auto-Breaker's manual-only acceptor).
//!
//! Deviations, each recorded in `notes.md`: the firing drops one item, not the
//! whole stack — a count-3 stack loses exactly one item per firing, slot after
//! the first filled one until it empties (the brief's "exactly its first slot's
//! stack" wording is the count-1 case of the same rule, which the in-game leg
//! proves separately). There is no GUI (`blocked(no-single-player-mod-screen)`):
//! a right click inserts, a held redstone torch flips the mode, an empty hand
//! reads the status, and `/actuallyadditions take` is the harness slot route. A
//! broken dropper does not carry its pulse mode on its item: upstream's loot
//! copies the `actuallyadditions:pulse_mode` component, which this package does
//! not register, so the `copy_components` modifier is stripped from the carried
//! loot table exactly as for the breaker pair (slice 26); the restored cycle
//! clamp is unit-tested and ready. Its own craft keys `advanced_coil` and
//! `palis_crystal`, which this package does not ship, so it is not carried.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Host, InteractionResult,
    ItemPart, ItemPlace, ItemStack, LevelHost, LevelRef, LevelSide, ModContainer,
    OnBlockPlacedByEvent, Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    DROPPER_CYCLE_TICKS, Dropper, Signal, dropper_first_filled, inventory_fill_signal,
    restored_dropper,
};

/// The dropper block (`ActuallyBlocks.DROPPER`, "Automatic Precision Dropper").
pub(crate) const DROPPER: &str = "actuallyadditions:dropper";
/// Its block entity type, qualified by the mod's namespace at registration.
const DROPPER_ENTITY: &str = "dropper_block_entity";
/// `TileEntityDropper`'s nine slots.
const SLOTS: usize = 9;
/// Upstream's `redstoneConfigureItem` default (`CommonConfig.Other`), the click that
/// toggles pulse mode — the breaker pair's route, exactly as there.
const REDSTONE_CONFIGURATOR: &str = "minecraft:redstone_torch";
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// Declare it: a block entity type and Part, nine slots automation feeds and takes
/// from (`ACCEPT_TRUE`/`REMOVE_TRUE`, no override on this tile), and the placed-clamp
/// Part on its item. No energy buffer: upstream declares none.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(DROPPER_ENTITY)
        .blocks(&["dropper"])
        .build();
    let block = r.block_key(DROPPER);
    r.block_container(&block, dropper_container());
    let item = r.item_key(DROPPER);
    r.item_part(item, DropperItemPart);
    if let Err(error) = r.block_entity_part(&kind, DropperPart) {
        let _ = error;
    }
}

/// The dropper's nine slots: automation feeds and takes from every slot (the shared
/// inventory tile's defaults, unoverridden on this tile — unlike the breaker's
/// manual-only acceptor); a player inserts by right click.
#[must_use]
pub fn dropper_container() -> ModContainer {
    let all: Vec<usize> = (0..SLOTS).collect();
    ModContainer {
        slots: SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: (0..SLOTS).collect(),
        outputs: all,
        menu: None,
    }
}

// ---------------------------------------------------------------------------
// The saved state (cycle/pulse/signal as ints, the slots in the entity's items)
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

/// The dropper a saved compound holds.
pub(crate) fn read_rd(saved: &Tag) -> Dropper {
    Dropper {
        cycle: int(saved, "cycle").max(0) as u32,
        pulse: int(saved, "pulse") != 0,
        signal: Signal::of(int(saved, "redstone") != 0),
    }
}

/// Write the dropper back into a saved compound.
pub(crate) fn write_rd(saved: &mut Tag, state: &Dropper) {
    set_int(saved, "cycle", state.cycle as i32);
    set_int(saved, "pulse", i32::from(state.pulse));
    set_int(saved, "redstone", i32::from(state.signal == Signal::On));
}

/// The report line the harness parses: the filled slots as `item xN@slot`, the
/// inventory-fill comparator (`TileEntityInventoryBase.getComparatorStrength`), the
/// cycle, the mode and the powered read.
pub(crate) fn line(
    pos: [i32; 3],
    state: &Dropper,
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
        "Automatic Precision Dropper at {},{},{}: inv {inv} (comparator {}, cycle {}/{}, mode {}, powered {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        inventory_fill_signal(&counts, DEFAULT_STACK),
        state.cycle,
        DROPPER_CYCLE_TICKS,
        if state.pulse { "Pulse" } else { "Deactivation" },
        if powered { "on" } else { "off" },
    )
}

// ---------------------------------------------------------------------------
// The tick: one firing drops one item at the faced cell (`doWork`)
// ---------------------------------------------------------------------------

/// `TileEntityDropper.doWork` (`:82-91`): take a count-1 copy of the first filled
/// slot's stack, spawn it at the faced cell's centre with zero velocity
/// (`WorldUtil.dropItemAtSide`: `setDeltaMovement(0,0,0)`, no pickup-delay call
/// upstream), then shrink that slot by one. The spawn's success is ignored
/// upstream — `dropItemAtSide`'s bool is dropped and the slot shrinks either way
/// (unloaded chunk; unreachable in a loaded rig) — and so is it here. True when a
/// drop fired.
fn drop_work(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    items: &mut [Option<ItemStack>],
) -> bool {
    let Some((level, target)) = crate::breakerplacer::faced_cell(&*host, level, pos) else {
        return false;
    };
    let held: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| crate::breakerplacer::slot_text(&*host, items, index))
        .collect();
    let held_refs: Vec<Option<(&str, u32)>> = held
        .iter()
        .map(|slot| slot.as_ref().map(|(item, count)| (item.as_str(), *count)))
        .collect();
    let Some(index) = dropper_first_filled(&held_refs) else {
        return false;
    };
    let Some(stack) = items[index].clone() else {
        return false;
    };
    let mut drop = stack.clone();
    if drop.set_count(1).is_err() {
        return false;
    }
    let _ = level.spawn_item_with_motion(
        &mut *host,
        f64::from(target[0]) + 0.5,
        f64::from(target[1]) + 0.5,
        f64::from(target[2]) + 0.5,
        drop,
        [0.0, 0.0, 0.0],
        0,
    );
    items[index] = stack.shrink(1);
    true
}

/// One server tick of the dropper: the cycle/pulse decision, then `doWork` when it
/// fires. True when the saved state or a slot changed.
fn tick_rd(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let before = read_rd(saved);
    let mut state = before.clone();
    let slots_before: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| crate::breakerplacer::slot_text(&*host, items, index))
        .collect();
    let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
    let fired = state.tick(Signal::of(powered));
    if fired && let Some(level) = level {
        drop_work(host, level, pos, items);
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
    // The cycle and the remembered signal move on most ticks, firing or not (the
    // countdown is saved state, upstream's `currentTime`/`isRedstonePowered`):
    // answering `Unchanged` on a quiet tick would discard it and the dropper
    // would never fire — the breaker pair's lesson, kept.
    let slots_after: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| crate::breakerplacer::slot_text(&*host, items, index))
        .collect();
    let changed = state != before || slots_after != slots_before;
    write_rd(saved, &state);
    changed
}

/// `BlockContainerBase.tryToggleRedstone` on this machine: flip the pulse mode and
/// write it back through the block entity's own saved data. Answers the mode now
/// in force.
fn toggle_pulse(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
    let entity = host.block_entity(level, pos)?;
    let mut saved = Tag::Compound(entity.data(&*host)?);
    let mut state = read_rd(&saved);
    state.pulse = !state.pulse;
    write_rd(&mut saved, &state);
    let Tag::Compound(nbt) = saved else {
        return None;
    };
    entity.replace_data(host, nbt).ok()?;
    Some(state.pulse)
}

/// The click: a held redstone configurator flips the pulse mode and the click is
/// claimed (the torch is never placed); any other held stack inserts into the
/// first slot that takes it; an empty hand reads the status. There is no GUI at
/// this pin (`blocked(no-single-player-mod-screen)`).
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != DROPPER {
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
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    crate::breakerplacer::insert_from_hand(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The dropper's Part surface: placement facing (the full six-direction property,
/// opposite the nearest looking direction — `FullyDirectionalBlock`), the click,
/// and the inventory-fill comparator.
pub(crate) struct DropperPart;

#[mod_api::horizon_part]
impl BlockPart for DropperPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut mod_api::StateForPlacementEvent<'_>,
    ) -> Option<Option<mod_api::BlockState>> {
        let block = level.state_block(event.state)?;
        if block != DROPPER {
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
        if level.state_block(event.state) == Some(DROPPER) {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level.state_block(event.state) == Some(DROPPER) {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for DropperPart {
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
        let changed = tick_rd(host, level, pos, &mut saved, &mut event.entity.items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The dropper item's Part: clamp the cycle an edited item tries to restore.
pub(crate) struct DropperItemPart;

#[mod_api::horizon_part]
impl ItemPart for DropperItemPart {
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
        if kind != DROPPER {
            return;
        }
        let mut saved = Tag::Compound(data);
        let current = read_rd(&saved);
        let restored = restored_dropper(current.cycle as i32, current.pulse);
        if restored.cycle != current.cycle {
            write_rd(&mut saved, &restored);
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
    fn the_dropper_takes_automation_everywhere_unlike_the_breaker() {
        let container = dropper_container();
        assert_eq!(container.slots, SLOTS);
        assert_eq!(
            container.inputs,
            (0..SLOTS).collect::<Vec<_>>(),
            "the shared inventory tile's acceptor is ACCEPT_TRUE on this tile"
        );
        assert_eq!(container.outputs, (0..SLOTS).collect::<Vec<_>>());
        assert!(container.faces.iter().all(|face| face.len() == SLOTS));
        // The breaker's manual-only acceptor is the deliberate contrast (slice 26).
        assert!(crate::breakerplacer::breaker_container().inputs.is_empty());
    }

    #[test]
    fn the_dropper_state_reads_back_from_its_compound() {
        let state = Dropper {
            cycle: 3,
            pulse: true,
            signal: Signal::On,
        };
        let mut tag = Tag::Compound(Compound::new());
        write_rd(&mut tag, &state);
        assert_eq!(read_rd(&tag), state);
        let slots: [Option<(&str, u32)>; SLOTS] = [
            Some(("minecraft:cobblestone", 1)),
            None,
            None,
            None,
            None,
            None,
            None,
            None,
            None,
        ];
        let line = line([1, 100, 2], &state, &slots, false, 51);
        assert!(
            line.contains("Automatic Precision Dropper at 1,100,2: inv minecraft:cobblestone x1@0")
        );
        assert!(line.contains("comparator 1"));
        assert!(line.contains("cycle 3/5"));
        assert!(line.contains("mode Pulse"));
        assert!(line.contains("powered off"));
        assert!(line.contains("t=51"));
    }
}
