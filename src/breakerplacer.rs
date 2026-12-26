//! The Auto-Breaker and the Auto-Placer (`actuallyadditions:breaker` /
//! `actuallyadditions:placer`, slice 26 / 0.2.28).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityBreaker.java`, `TileEntityPlacer.java`,
//! `BlockBreaker.java`, the jar's blockstates, models, loot tables and recipes). One shared
//! tile class with nine slots: a 15-tick `currentTime` cycle that fires `doWork` on the faced
//! cell while unpowered, and the redstone toggle both machines share (`isRedstoneToggle() =
//! true`) — pulse mode fires once per rising edge instead. The placer variant sets `isPlacer`.
//! Neither machine has an energy buffer upstream: the tile extends `TileEntityInventoryBase`
//! with no `CustomEnergyStorage`, so a firing costs no FE. The breaker accepts items manually
//! only (`getAcceptor: !automation`); the placer accepts automation too. Both remove freely.
//!
//! The gate at pin `11cd443` (notes.md): the non-player break surface is open —
//! `LevelRef::destroy_block` destroys in place and returns the dropped stacks with `collect`,
//! and `LevelRef::block_drops` previews them for the `canAddAll` room check, both rolled with
//! the tool the fake player's netherite AIOT carries upstream; `BlockStates::destroy_speed`
//! keeps unbreakable blocks standing. Placing rides `item_block` + `block_state_default` +
//! `LevelRef::set_block`.
//!
//! Deviations, each recorded in `notes.md`: upstream computes the breaker's drops with
//! `Block.getDrops(state, level, pos, be)` — no tool — so tool-gated drops (stone ->
//! cobblestone) roll empty although its own fake-AIOT harvest check promises them; the port
//! passes the netherite pickaxe as the tool, so the promised drop is the collected one. The
//! placer's fake-player `useItemOn` (which orients stateful blocks and returns crafting
//! remainders) has no fake-player creation surface at this pin
//! (`blocked(no-fake-player-creation)`): the port places the item's block at its default
//! state into a replaceable cell and spends one item. There is no GUI (the pin cannot show a
//! single-player mod screen), so an empty-hand click reads the status and `/actuallyadditions
//! take` is the harness slot route. A broken machine does not carry its pulse mode on its
//! item (the loot table's `copy_components` is stripped, as for the fluid pair); the restored
//! clamp is unit-tested and ready. Their own crafts key on `void_crystal` / `palis_crystal`,
//! which this package does not ship, so they are not carried — but the fluid pair's crafts,
//! keyed on these two blocks, now resolve and are carried.

use std::sync::OnceLock;

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, BlockUpdateFlags, Compound, Host,
    HostBlockStates, HostTransaction, InteractionResult, ItemKey, ItemPart, ItemPlace,
    ItemResource, ItemStack, LevelHost, LevelRef, LevelSide, ModContainer, OnBlockPlacedByEvent,
    Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    BreakerPlacer, FLUID_CYCLE_TICKS, breaker_can_add, inventory_fill_signal,
    restored_breakerplacer,
};

/// The breaker block (`ActuallyBlocks.BREAKER`, "Auto-Breaker").
pub(crate) const BREAKER: &str = "actuallyadditions:breaker";
/// The placer block (`ActuallyBlocks.PLACER`, "Auto-Placer").
pub(crate) const PLACER: &str = "actuallyadditions:placer";
/// Their block entity types, qualified by the mod's namespace at registration.
const BREAKER_ENTITY: &str = "breaker_block_entity";
const PLACER_ENTITY: &str = "placer_block_entity";
/// `TileEntityBreaker`'s nine slots.
const SLOTS: usize = 9;
/// Upstream's `redstoneConfigureItem` default (`CommonConfig.Other`), the click that toggles
/// pulse mode. This port has no config surface, so the default is the one it accepts, exactly
/// as for the fluid pair and the reconstructor.
const REDSTONE_CONFIGURATOR: &str = "minecraft:redstone_torch";
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// Declare the pair: a block entity type and Part each, nine slots each (the breaker manual-
/// only in, the placer accepting automation; both give every slot out), the placed-clamp Part
/// on each block item, and the AIOT's mining half resolved for the breaker's tool. No energy
/// buffer on either: upstream declares none.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let breaker = r
        .block_entity_type(BREAKER_ENTITY)
        .blocks(&["breaker"])
        .build();
    let placer = r
        .block_entity_type(PLACER_ENTITY)
        .blocks(&["placer"])
        .build();
    let breaker_block = r.block_key(BREAKER);
    r.block_container(&breaker_block, breaker_container());
    let placer_block = r.block_key(PLACER);
    r.block_container(&placer_block, placer_container());

    let breaker_item = r.item_key(BREAKER);
    r.item_part(breaker_item, BreakerItemPart);
    let placer_item = r.item_key(PLACER);
    r.item_part(placer_item, PlacerItemPart);
    let _ = PICKAXE_ITEM.set(r.item_key("minecraft:netherite_pickaxe"));

    if let Err(error) = r.block_entity_part(&breaker, BreakerPart) {
        let _ = error;
    }
    if let Err(error) = r.block_entity_part(&placer, PlacerPart) {
        let _ = error;
    }
}

/// Resolved once in `register`: the breaker breaks with this tool in the fake player's hand
/// (upstream's `NETHERITE_AIOT`, `WorldUtil.fireFakeHarvestEventsForDropChance`).
static PICKAXE_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// The breaker's nine slots: automation takes from every slot but feeds none (upstream's
/// manual-only acceptor); a player inserts by right click.
#[must_use]
pub fn breaker_container() -> ModContainer {
    let all: Vec<usize> = (0..SLOTS).collect();
    ModContainer {
        slots: SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: Vec::new(),
        outputs: all,
        menu: None,
    }
}

/// The placer's nine slots: automation feeds and takes from every slot.
#[must_use]
pub fn placer_container() -> ModContainer {
    let all: Vec<usize> = (0..SLOTS).collect();
    ModContainer {
        slots: SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: (0..SLOTS).collect(),
        outputs: (0..SLOTS).collect(),
        menu: None,
    }
}

// ---------------------------------------------------------------------------
// The saved state (cycle/pulse/signal as ints, the slots in the entity's items)
// ---------------------------------------------------------------------------

/// A saved int, 0 when absent or of another type.
pub(crate) fn int(saved: &Tag, key: &str) -> i32 {
    match saved.get(key) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

/// Write one int into a saved compound.
pub(crate) fn set_int(saved: &mut Tag, key: &str, value: i32) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::Int(value));
    }
}

/// The breaker/placer a saved compound holds. `placer` is the block's own bit, never saved.
pub(crate) fn read_bp(saved: &Tag, placer: bool) -> BreakerPlacer {
    BreakerPlacer {
        placer,
        cycle: int(saved, "cycle").max(0) as u32,
        pulse: int(saved, "pulse") != 0,
        signal: crate::runtime::Signal::of(int(saved, "redstone") != 0),
    }
}

/// Write the machine back into a saved compound.
pub(crate) fn write_bp(saved: &mut Tag, state: &BreakerPlacer) {
    set_int(saved, "cycle", state.cycle as i32);
    set_int(saved, "pulse", i32::from(state.pulse));
    set_int(
        saved,
        "redstone",
        i32::from(state.signal == crate::runtime::Signal::On),
    );
}

/// The report line the harness parses: the filled slots as `item xN@slot`, the inventory-fill
/// comparator (`TileEntityInventoryBase.getComparatorStrength`), the cycle and the mode.
pub(crate) fn line(
    pos: [i32; 3],
    state: &BreakerPlacer,
    slots: &[Option<(&str, u32)>],
    powered: bool,
    t: i64,
) -> String {
    let name = if state.placer {
        "Auto-Placer"
    } else {
        "Auto-Breaker"
    };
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
        "{name} at {},{},{}: inv {inv} (comparator {}, cycle {}/{}, mode {}, powered {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        inventory_fill_signal(&counts, DEFAULT_STACK),
        state.cycle,
        FLUID_CYCLE_TICKS,
        if state.pulse { "Pulse" } else { "Deactivation" },
        if powered { "on" } else { "off" },
    )
}

// ---------------------------------------------------------------------------
// The tick: one firing against the faced cell (`doWork`)
// ---------------------------------------------------------------------------

/// What slot `index` holds, as the readout and the room check name it.
pub(crate) fn slot_text(
    host: &dyn Host,
    items: &[Option<ItemStack>],
    index: usize,
) -> Option<(String, u32)> {
    items
        .get(index)
        .and_then(Option::as_ref)
        .map(|stack| (stack.item().id(host), stack.count()))
}

/// The faced cell of the machine at `pos` (upstream's `facing` state property).
pub(crate) fn faced_cell(
    host: &dyn Host,
    level: LevelRef,
    pos: [i32; 3],
) -> Option<(LevelRef, [i32; 3])> {
    let facing = level
        .block_property(host, pos, "facing")
        .and_then(|name| crate::runtime::Facing::from_name(&name))?;
    let step = facing.offset();
    Some((
        level,
        [pos[0] + step[0], pos[1] + step[1], pos[2] + step[2]],
    ))
}

/// Add `drops` to the slot stacks, merging stackable-with stacks first (components included),
/// then empty slots. Returns whatever did not fit, as stacks.
pub(crate) fn add_drops(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    drops: Vec<ItemStack>,
) -> Vec<ItemStack> {
    let mut leftovers = Vec::new();
    for drop in drops {
        let mut rest = Some(drop);
        for slot in items.iter_mut() {
            let Some(held) = rest.as_ref() else {
                break;
            };
            if held.count() == 0 {
                rest = None;
                break;
            }
            let Some(existing) = slot.as_mut() else {
                continue;
            };
            if !existing.is_stackable_with(held) {
                continue;
            }
            let limit = host
                .max_stack_size(held.item())
                .unwrap_or(DEFAULT_STACK)
                .min(DEFAULT_STACK);
            let room = limit.saturating_sub(existing.count());
            let moved = room.min(held.count());
            if moved == 0 {
                continue;
            }
            let mut merged = existing.clone();
            if merged.grow(moved).is_err() {
                continue;
            }
            *existing = merged;
            rest = rest.take().and_then(|held| held.shrink(moved));
        }
        if let Some(held) = rest.take() {
            if held.count() > 0
                && let Some(empty) = items.iter_mut().find(|slot| slot.is_none())
            {
                *empty = Some(held);
            } else if held.count() > 0 {
                leftovers.push(held);
            }
        }
    }
    leftovers
}

/// `TileEntityBreaker.doWork`'s breaker branch: the faced block breaks when it is breakable
/// and the nine slots hold its drops; the drops are collected into the inventory, never
/// spawned. True when a block broke.
fn break_work(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    items: &mut [Option<ItemStack>],
) -> bool {
    let Some((level, target)) = faced_cell(&*host, level, pos) else {
        return false;
    };
    break_at(host, level, target, items)
}

/// The breaker's `doWork` against one explicit cell (the Phantom Breaker's bound
/// cell, slice 38): breakable and room-checked exactly as the faced cell is.
pub(crate) fn break_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: [i32; 3],
    items: &mut [Option<ItemStack>],
) -> bool {
    let target_id = level
        .block(&*host, target)
        .map(|key| key.id(&*host))
        .unwrap_or_default();
    if target_id.is_empty() || target_id == "minecraft:air" {
        return false;
    }
    let Some(state) = level.block_state(&*host, target) else {
        return false;
    };
    // Upstream's `getDestroySpeed >= 0` gate: bedrock (-1) and its kin stay standing. A
    // liquid block's speed is 0 there, but `Block.getDrops` of a liquid is empty and removing
    // it would drain the cell; the port leaves liquids alone (recorded deviation).
    let breakable = host
        .block_states()
        .destroy_speed(state)
        .is_some_and(|speed| speed >= 0.0);
    if !breakable
        || target_id == "minecraft:water"
        || target_id == "minecraft:lava"
        || target_id == "minecraft:bubble_column"
    {
        return false;
    }
    let Some(tool) = PICKAXE_ITEM.get().and_then(|key| ItemStack::new(*key, 1)) else {
        return false;
    };
    // The room check upstream runs before the break (`StackUtil.canAddAll`): preview the
    // drops with the AIOT's tool, and leave the block standing when they do not fit.
    let preview = match level.block_drops(&mut *host, target, Some(&tool), None) {
        Ok(Some(drops)) => drops,
        _ => return false,
    };
    let held: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| slot_text(&*host, items, index))
        .collect();
    let held_refs: Vec<Option<(&str, u32)>> = held
        .iter()
        .map(|slot| slot.as_ref().map(|(item, count)| (item.as_str(), *count)))
        .collect();
    let drop_refs: Vec<(String, u32)> = preview
        .iter()
        .map(|stack| (stack.item().id(&*host), stack.count()))
        .collect();
    let drop_refs: Vec<(&str, u32)> = drop_refs
        .iter()
        .map(|(item, count)| (item.as_str(), *count))
        .collect();
    if !breaker_can_add(&held_refs, &drop_refs, DEFAULT_STACK) {
        return false;
    }
    let collected = match level.destroy_block(&mut *host, target, true, Some(&tool), true) {
        Ok(Some(drops)) => drops,
        _ => return false,
    };
    let leftovers = add_drops(&*host, items, collected);
    // The collected roll is the breaker's second roll of the same table; anything the preview
    // promised room for but the components refuse merges here rather than vanishing.
    for stack in leftovers {
        let centre = [
            f64::from(target[0]) + 0.5,
            f64::from(target[1]) + 0.5,
            f64::from(target[2]) + 0.5,
        ];
        let _ = level.spawn_item(&mut *host, centre[0], centre[1], centre[2], stack, 10);
    }
    true
}

/// `TileEntityBreaker.doWork`'s placer branch: the first filled slot's block item places its
/// block at its default state into a replaceable faced cell, spending one item. True when a
/// block was placed.
fn place_work(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    items: &mut [Option<ItemStack>],
) -> bool {
    let Some((level, target)) = faced_cell(&*host, level, pos) else {
        return false;
    };
    place_at(host, level, target, items)
}

/// The placer's `doWork` against one explicit cell (the Phantom Placer's
/// bound-plus-side cell, slice 38): the first filled slot's block item at its
/// default state into a replaceable cell, spending one item.
pub(crate) fn place_at(
    host: &mut dyn ServerHost,
    level: LevelRef,
    target: [i32; 3],
    items: &mut [Option<ItemStack>],
) -> bool {
    let Some(index) = items
        .iter()
        .position(|slot| slot.as_ref().is_some_and(|stack| stack.count() > 0))
    else {
        return false;
    };
    let Some(stack) = items[index].clone() else {
        return false;
    };
    let Some(block) = host.item_block(stack.item()) else {
        return false;
    };
    let Some(placed) = host.block_state_default(block) else {
        return false;
    };
    let replaceable = level
        .block_state(&*host, target)
        .and_then(|state| host.block_states().replaceable(state))
        .unwrap_or(false);
    if !replaceable {
        return false;
    }
    let placed_now = level
        .set_block(&mut *host, target, placed, BlockUpdateFlags::CLIENTS)
        .unwrap_or(false);
    if !placed_now {
        return false;
    }
    items[index] = stack.shrink(1);
    true
}

/// One server tick of either machine: the cycle/pulse decision, then `doWork` when it fires.
/// True when the saved state or a slot changed.
fn tick_bp(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
    placer: bool,
) -> bool {
    let before = read_bp(saved, placer);
    let mut state = before.clone();
    let slots_before: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| slot_text(&*host, items, index))
        .collect();
    let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
    let fired = state.tick(crate::runtime::Signal::of(powered));
    if fired && let Some(level) = level {
        if placer {
            place_work(host, level, pos, items);
        } else {
            break_work(host, level, pos, items);
        }
    }
    if let Some(level) = level {
        let counts: Vec<u32> = (0..items.len())
            .map(|index| slot_text(&*host, items, index).map_or(0, |(_, count)| count))
            .collect();
        crate::support::publish_analog_value(
            host,
            level,
            pos,
            inventory_fill_signal(&counts, DEFAULT_STACK),
        );
    }
    // The cycle and the remembered signal move on most ticks, firing or not (the countdown
    // is saved state, upstream's `currentTime`/`isRedstonePowered`): answering `Unchanged`
    // on a quiet tick would discard the countdown and the machine would never fire.
    let slots_after: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| slot_text(&*host, items, index))
        .collect();
    let changed = state != before || slots_after != slots_before;
    write_bp(saved, &state);
    changed
}

/// `BlockContainerBase.tryToggleRedstone` on this machine: flip the pulse mode and write it
/// back through the block entity's own saved data. Answers the mode now in force.
fn toggle_pulse(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    placer: bool,
) -> Option<bool> {
    let entity = host.block_entity(level, pos)?;
    let mut saved = Tag::Compound(entity.data(&*host)?);
    let mut state = read_bp(&saved, placer);
    state.pulse = !state.pulse;
    write_bp(&mut saved, &state);
    let Tag::Compound(nbt) = saved else {
        return None;
    };
    entity.replace_data(host, nbt).ok()?;
    Some(state.pulse)
}

/// Insert `held` into the first slot that takes it, keeping the caller's own stack
/// (components included) and taking the amount from the hand first so a slot never gains
/// items that were not paid for (the XP Solidifier's route).
pub(crate) fn insert_from_hand(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        let limit = host
            .max_stack_size(held.item())
            .unwrap_or(DEFAULT_STACK)
            .min(DEFAULT_STACK);
        for index in 0..SLOTS {
            let existing = entity.item_slot(&*host, index as u32).map_err(|_| ())?;
            let (inserted, after) = match existing {
                None => {
                    let count = held.count().min(limit);
                    if count == 0 {
                        continue;
                    }
                    let mut after = held.clone();
                    after.set_count(count).map_err(|_| ())?;
                    (count, after)
                }
                Some(existing) if existing.is_stackable_with(held) => {
                    let room = limit.saturating_sub(existing.count());
                    let count = held.count().min(room);
                    if count == 0 {
                        continue;
                    }
                    let mut after = existing;
                    let merged = after.count().saturating_add(count);
                    after.set_count(merged).map_err(|_| ())?;
                    (count, after)
                }
                Some(_) => continue,
            };
            let taken = hand.extract(&mut *host, tx, &ItemResource::of(held), inserted);
            if taken != inserted {
                return Err(());
            }
            entity
                .set_item_slot(&mut *host, tx, index as u32, Some(after))
                .map_err(|_| ())?;
            let _ = entity.set_changed(&mut *host);
            return Ok(inserted);
        }
        Ok(0)
    })
    .unwrap_or(0)
}

/// The click both machines share: a held redstone configurator flips the pulse mode and the
/// click is claimed (the torch is never placed); any other held stack inserts into the first
/// slot that takes it (the breaker's manual acceptor, the placer's feed); an empty hand
/// reads the status. There is no GUI at this pin (`blocked(no-single-player-mod-screen)`).
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    let placer = match kind.as_str() {
        BREAKER => false,
        PLACER => true,
        _ => return None,
    };
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    if held.item().id(&*host) == REDSTONE_CONFIGURATOR {
        if let Some(pulse) = toggle_pulse(host, level, pos, placer)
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
    insert_from_hand(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

/// `/actuallyadditions take <pos> <slot>`: move a whole stack out of a breaker/placer slot
/// into the acting player's inventory, components intact (the GUI slot, which
/// `blocked(no-single-player-mod-screen)` keeps closed). One transaction: the slot pays the
/// full stack or nothing moves.
pub(crate) fn take_block(host: &mut dyn ServerHost, pos: [i32; 3], slot: u32) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return "no level".to_owned();
    };
    let Some(kind) = level.block(&*host, pos).map(|key| key.id(&*host)) else {
        return "no block".to_owned();
    };
    if kind != BREAKER
        && kind != PLACER
        && kind != crate::phantomworker::PHANTOM_PLACER
        && kind != crate::phantomworker::PHANTOM_BREAKER
        && kind != crate::longbreaker::LONG_RANGE_BREAKER
        && kind != crate::collector::RANGED_COLLECTOR
        && kind != crate::digger::VERTICAL_DIGGER
        && kind != crate::dropper::DROPPER
        && kind != crate::charger::ENERGIZER
        && kind != crate::charger::ENERVATOR
        && kind != crate::batterybox::BATTERY_BOX
    {
        return format!(
            "{kind} at {},{},{} has no take slot",
            pos[0], pos[1], pos[2]
        );
    }
    let Some(player) = host.players().acting_player() else {
        return "no acting player".to_owned();
    };
    let source = ItemPlace::BlockEntity {
        level,
        pos,
        side: None,
        slot: slot as usize,
    };
    let Some(resource) = source.resource(&mut *host) else {
        return format!("slot {slot} at {},{},{} is empty", pos[0], pos[1], pos[2]);
    };
    let count = source.amount(&mut *host);
    let taken_id = resource
        .to_stack(1)
        .map(|stack| stack.item().id(&*host))
        .unwrap_or_default();
    let uuid = player.uuid();
    let moved = host.transaction(|host, tx| -> Result<i32, ()> {
        if source.extract(host, tx, &resource, count) != count {
            return Err(());
        }
        for slot in 0..36 {
            let place = ItemPlace::PlayerSlot { player: uuid, slot };
            if place.insert(host, tx, &resource, count) == count {
                return Ok(slot);
            }
        }
        Err(())
    });
    match moved {
        Ok(player_slot) => format!(
            "took {taken_id} x{count} from {kind} at {},{},{} slot {slot} into player slot {player_slot}",
            pos[0], pos[1], pos[2]
        ),
        _ => format!(
            "could not take slot {slot} at {},{},{} into the player's inventory",
            pos[0], pos[1], pos[2]
        ),
    }
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// Shared BlockPart surface: placement facing (`FullyDirectionalBlock.getStateForPlacement`),
/// the click, and the comparator (the inventory fill signal).
fn bp_state_for_placement(
    kind: &str,
    level: &dyn LevelHost,
    event: &mut mod_api::StateForPlacementEvent<'_>,
) -> Option<Option<mod_api::BlockState>> {
    let block = level.state_block(event.state)?;
    if block != kind {
        return None;
    }
    let facing = crate::support::placement_facing(event.context);
    Some(Some(level.block_state_id(&format!(
        "{block}[facing={}]",
        facing.name()
    ))?))
}

fn bp_use_item_on(
    host: &mut dyn ServerHost,
    event: &mut mod_api::UseItemOnEvent<'_>,
) -> Option<InteractionResult> {
    click(host, event.click, event.click.stack)
}

fn bp_use_without_item(
    host: &mut dyn ServerHost,
    event: &mut mod_api::UseWithoutItemEvent<'_>,
) -> Option<InteractionResult> {
    click(host, event.click, None)
}

fn bp_has_analog_output(
    kind: &str,
    level: &dyn LevelHost,
    event: &mut mod_api::HasAnalogOutputEvent,
) {
    if level.state_block(event.state) == Some(kind) {
        event.output = true;
    }
}

fn bp_analog_output(kind: &str, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
    if level.state_block(event.state) == Some(kind) {
        event.output = crate::support::analog_at(
            event.dimension.key().id(),
            [event.pos.x, event.pos.y, event.pos.z],
        );
    }
}

fn bp_block_entity_tick(
    host: &mut dyn ServerHost,
    placer: bool,
    event: &mut BlockEntityTickEvent<'_>,
) {
    if event.entity.items.len() != SLOTS {
        event.entity.items.resize(SLOTS, None);
    }
    let pos = event.pos;
    let level = crate::support::in_place_level(host);
    let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
    let changed = tick_bp(
        host,
        level,
        pos,
        &mut saved,
        &mut event.entity.items,
        placer,
    );
    if let Tag::Compound(nbt) = saved {
        event.entity.nbt = nbt;
    }
    if !changed {
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}

/// The Auto-Breaker: it ticks, faces away from whoever placed it, toggles on a held redstone
/// torch, and publishes its inventory-fill comparator signal.
pub(crate) struct BreakerPart;

#[mod_api::horizon_part]
impl BlockPart for BreakerPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut mod_api::StateForPlacementEvent<'_>,
    ) -> Option<Option<mod_api::BlockState>> {
        bp_state_for_placement(BREAKER, level, event)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        bp_use_item_on(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        bp_use_without_item(host, event)
    }

    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        bp_has_analog_output(BREAKER, level, event);
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        bp_analog_output(BREAKER, level, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BreakerPart {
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
        bp_block_entity_tick(host, false, event);
    }
}

/// The Auto-Placer: the same surface with the placer's `doWork` branch.
pub(crate) struct PlacerPart;

#[mod_api::horizon_part]
impl BlockPart for PlacerPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut mod_api::StateForPlacementEvent<'_>,
    ) -> Option<Option<mod_api::BlockState>> {
        bp_state_for_placement(PLACER, level, event)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        bp_use_item_on(host, event)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        bp_use_without_item(host, event)
    }

    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        bp_has_analog_output(PLACER, level, event);
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        bp_analog_output(PLACER, level, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PlacerPart {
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
        bp_block_entity_tick(host, true, event);
    }
}

/// One machine item's Part: clamp the cycle an edited item tries to restore.
fn bp_on_block_placed_by(
    host: &mut dyn ServerHost,
    placer: bool,
    kind_wanted: &str,
    event: &mut OnBlockPlacedByEvent<'_>,
) {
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
    if kind != kind_wanted {
        return;
    }
    let mut saved = Tag::Compound(data);
    let current = read_bp(&saved, placer);
    let restored = restored_breakerplacer(placer, current.cycle as i32, current.pulse);
    if restored.cycle != current.cycle {
        write_bp(&mut saved, &restored);
        if let Tag::Compound(data) = saved {
            let _ = entity.replace_data(host, data);
        }
    }
}

// The breaker item's Part.
pub(crate) struct BreakerItemPart;

#[mod_api::horizon_part]
impl ItemPart for BreakerItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        bp_on_block_placed_by(host, false, BREAKER, event);
    }
}

// The placer's item Part.
pub(crate) struct PlacerItemPart;

#[mod_api::horizon_part]
impl ItemPart for PlacerItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        bp_on_block_placed_by(host, true, PLACER, event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_breaker_takes_nothing_from_automation_and_the_placer_takes_everything() {
        let breaker = breaker_container();
        assert_eq!(breaker.slots, SLOTS);
        assert!(
            breaker.inputs.is_empty(),
            "the breaker's acceptor is manual-only"
        );
        assert_eq!(breaker.outputs, (0..SLOTS).collect::<Vec<_>>());
        assert!(breaker.faces.iter().all(|face| face.len() == SLOTS));
        let placer = placer_container();
        assert_eq!(placer.inputs, (0..SLOTS).collect::<Vec<_>>());
        assert_eq!(placer.outputs, (0..SLOTS).collect::<Vec<_>>());
        assert!(placer.faces.iter().all(|face| face.len() == SLOTS));
    }

    #[test]
    fn the_breakerplacer_state_reads_back_from_its_compound() {
        let state = BreakerPlacer {
            placer: true,
            cycle: 3,
            pulse: true,
            signal: crate::runtime::Signal::On,
        };
        let mut tag = Tag::Compound(Compound::new());
        write_bp(&mut tag, &state);
        assert_eq!(read_bp(&tag, true), state);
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
        assert!(line.contains("Auto-Placer at 1,100,2: inv minecraft:cobblestone x1@0"));
        assert!(line.contains("comparator 1"));
        assert!(line.contains("cycle 3/15"));
        assert!(line.contains("mode Pulse"));
        assert!(line.contains("powered off"));
        assert!(line.contains("t=51"));
    }
}
