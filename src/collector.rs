//! The Ranged Collector (`actuallyadditions:ranged_collector`, slice 28 / 0.2.30).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityRangedCollector.java`,
//! `BlockRangedCollector.java`, `ContainerRangedCollector.java`, `FilterSettings.java`, the
//! jar's blockstate, models, loot table and recipe, and the booklet's `rangedCollector`
//! chapter). Six slots and no FE storage: every tick while unpowered in level mode (there is
//! no cycle counter on this tile) it sweeps the ±6 box for alive item entities with no pickup
//! delay whose filter accepts them and whose whole stack its slots hold, adding the stack and
//! discarding the entity; in pulse mode it sweeps once per rising edge. The filter defaults are
//! upstream's `FilterSettings(12, true, false, false, false)`: twelve slots in whitelist mode,
//! so a fresh collector (empty filter) accepts nothing until its filter is set.
//!
//! The gate at pin `11cd443` (notes.md slice 28): every core surface is open — entity listing
//! in a box (`LevelRef::entities_in`, the XP Solidifier's route), narrowing to a dropped item
//! (`Host::item_entity`, the reconstructor's route), its complete stack and signed pickup
//! delay (`ItemEntityRef::stack` / `pickup_delay`), removal without loot
//! (`EntityRef::discard`), the powered read (`LevelRef::has_neighbor_signal`) and the
//! inventory add (`breakerplacer::add_drops` as an all-or-nothing trial). No energy buffer is
//! declared: upstream's tile extends `TileEntityInventoryBase` with no `CustomEnergyStorage`,
//! so a collected item costs no FE.
//!
//! Deviations, each recorded in `notes.md`: the filter screen (twelve `SlotFilter` slots and
//! the four mode buttons) is `blocked(no-single-player-mod-screen)`, so the filter rule is
//! stored on the block entity and set through the harness `/actuallyadditions filter` command
//! (the auto-split command's precedent: a GUI control this port cannot show); the mod/damage/
//! NBT matching flags stay at upstream's defaults (false), so the filter matches on the item
//! alone; upstream's cloud particles at a collected item are not ported; a broken collector
//! keeps nothing on its item — upstream's loot table for this block is a plain self-drop with
//! no component copy — so its slots spill and its filter/pulse mode are lost, upstream's own
//! behaviour; the restored clamp below is unit-tested and ready. Its own craft keys on
//! `iron_casing`, `c:ender_pearls`, a hopper and `void_crystal`, which this package does not
//! ship, so it is not carried.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Host, HostTransaction,
    InteractionResult, ItemPart, ItemPlace, ItemResource, ItemStack, LevelHost, LevelRef,
    LevelSide, ModContainer, OnBlockPlacedByEvent, Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    RangedCollector, Signal, collector_delay_clear, inventory_fill_signal, ranged_collector_box,
    restored_ranged_collector,
};

/// The collector block (`ActuallyBlocks.RANGED_COLLECTOR`, "Ranged Collector").
pub(crate) const RANGED_COLLECTOR: &str = "actuallyadditions:ranged_collector";
/// Its block entity type, qualified by the mod's namespace at registration.
const COLLECTOR_ENTITY: &str = "ranged_collector_block_entity";
/// `TileEntityRangedCollector`'s six inventory slots (`super(..., 6)`, `:46`).
const SLOTS: usize = 6;
/// Upstream's `redstoneConfigureItem` default, the click that toggles pulse mode.
const REDSTONE_CONFIGURATOR: &str = "minecraft:redstone_torch";
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// Declare it: a block entity type and Part, its six manual-only slots, and the
/// placed-clamp Part on its item. No energy buffer: upstream declares none.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(COLLECTOR_ENTITY)
        .blocks(&["ranged_collector"])
        .build();
    let block = r.block_key(RANGED_COLLECTOR);
    r.block_container(&block, collector_container());
    let item = r.item_key(RANGED_COLLECTOR);
    r.item_part(item, CollectorItemPart);
    if let Err(error) = r.block_entity_part(&kind, CollectorPart) {
        let _ = error;
    }
}

/// The six slots: automation takes from every slot but feeds none (upstream's acceptor is
/// `!automation`, `TileEntityRangedCollector:111`); a player inserts by right click.
#[must_use]
pub fn collector_container() -> ModContainer {
    let all: Vec<usize> = (0..SLOTS).collect();
    ModContainer {
        slots: SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: Vec::new(),
        outputs: all,
        menu: None,
        facing: None,
    }
}

// ---------------------------------------------------------------------------
// The saved state (pulse/signal/blacklist as ints, the filter as count + strings)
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

/// The collector a saved compound holds. The whitelist flag is saved as its negation
/// (`filter_blacklist`), so a fresh compound (no keys) reads upstream's default whitelist.
pub(crate) fn read_rc(saved: &Tag) -> RangedCollector {
    let count = int(saved, "filter_count")
        .clamp(0, crate::runtime::RANGED_COLLECTOR_FILTER_SLOTS as i32) as usize;
    let mut filter = Vec::with_capacity(count);
    for index in 0..count {
        let key = format!("filter_{index}");
        if let Some(Tag::String(item)) = saved.get(&key) {
            filter.push(item.to_string_lossy());
        }
    }
    RangedCollector {
        pulse: int(saved, "pulse") != 0,
        signal: Signal::of(int(saved, "redstone") != 0),
        whitelist: int(saved, "filter_blacklist") == 0,
        filter,
    }
}

/// Write the collector back into a saved compound. Entries past the count are left in the
/// compound but never read (the count is the authority).
pub(crate) fn write_rc(saved: &mut Tag, state: &RangedCollector) {
    set_int(saved, "pulse", i32::from(state.pulse));
    set_int(saved, "redstone", i32::from(state.signal == Signal::On));
    set_int(saved, "filter_blacklist", i32::from(!state.whitelist));
    set_int(saved, "filter_count", state.filter.len() as i32);
    if let Tag::Compound(nbt) = saved {
        for (index, item) in state.filter.iter().enumerate() {
            let key = format!("filter_{index}");
            nbt.insert(key.as_str().into(), Tag::String(item.as_str().into()));
        }
    }
}

/// The report line the harness parses: the filled slots as `item xN@slot`, the
/// inventory-fill comparator (`TileEntityInventoryBase.getComparatorStrength`), the mode,
/// the powered read and the filter.
pub(crate) fn line(
    pos: [i32; 3],
    state: &RangedCollector,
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
    let mode = if state.whitelist {
        "whitelist"
    } else {
        "blacklist"
    };
    let filter = if state.filter.is_empty() {
        "none".to_owned()
    } else {
        state.filter.join(",")
    };
    format!(
        "Ranged Collector at {},{},{}: inv {inv} (comparator {}, mode {}, powered {}, filter {mode} {filter}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        inventory_fill_signal(&counts, DEFAULT_STACK),
        if state.pulse { "Pulse" } else { "Deactivation" },
        if powered { "on" } else { "off" },
    )
}

// ---------------------------------------------------------------------------
// The tick: one sweep of the +-6 box (`activateOnPulse`)
// ---------------------------------------------------------------------------

/// What slot `index` holds, as the readout names it.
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

/// `TileEntityRangedCollector.activateOnPulse`: every alive item entity in the ±6 box with no
/// pickup delay whose stack the filter accepts and the slots can hold whole is added and its
/// entity discarded (`canAddAll` + `addAll` + `discard`, `:70-83`). The add is tried on a
/// clone first, so an entity is discarded only when its whole stack landed (components
/// included); a refused discard restores the slots instead of duplicating the stack.
fn sweep(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &RangedCollector,
    items: &mut [Option<ItemStack>],
) {
    let (min, max) = ranged_collector_box(pos);
    let Some(entities) = level.entities_in(&*host, min, max) else {
        return;
    };
    for entity in entities {
        let Some(item) = host.item_entity(entity) else {
            continue;
        };
        let Some(stack) = item.stack(&*host) else {
            continue;
        };
        if stack.count() == 0 || !collector_delay_clear(item.pickup_delay(&*host)) {
            continue;
        }
        if !state.accepts(&stack.item().id(&*host)) {
            continue;
        }
        let before: Vec<Option<ItemStack>> = items.to_vec();
        let mut trial: Vec<Option<ItemStack>> = before.clone();
        if !crate::breakerplacer::add_drops(&*host, &mut trial, vec![stack]).is_empty() {
            continue;
        }
        if entity.discard(&mut *host) {
            items.clone_from_slice(&trial);
        } else {
            items.clone_from_slice(&before);
        }
    }
}

/// One server tick: the level/pulse decision, then the sweep when it fires. True when the
/// saved state or a slot changed.
fn tick_rc(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let before = read_rc(saved);
    let mut state = before.clone();
    let slots_before: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| slot_text(&*host, items, index))
        .collect();
    let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
    let fired = state.tick(Signal::of(powered));
    if fired && let Some(level) = level {
        sweep(host, level, pos, &state, items);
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
    let slots_after: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| slot_text(&*host, items, index))
        .collect();
    let changed = state != before || slots_after != slots_before;
    write_rc(saved, &state);
    changed
}

/// `BlockContainerBase.tryToggleRedstone` on this machine: flip the pulse mode and write it
/// back through the block entity's own saved data, keeping the filter. Answers the mode.
fn toggle_pulse(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
    let entity = host.block_entity(level, pos)?;
    let mut saved = Tag::Compound(entity.data(&*host)?);
    let mut state = read_rc(&saved);
    state.pulse = !state.pulse;
    write_rc(&mut saved, &state);
    let Tag::Compound(nbt) = saved else {
        return None;
    };
    entity.replace_data(host, nbt).ok()?;
    Some(state.pulse)
}

/// Insert `held` into the first of the six slots that takes it, keeping the caller's own
/// stack (components included) and taking the amount from the hand first so a slot never
/// gains items that were not paid for (the breaker's route).
fn insert_from_hand(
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

/// The click: a held redstone configurator flips the pulse mode and the click is claimed
/// (the torch is never placed); any other held stack inserts into the first slot that takes
/// it (the manual-only acceptor: a player may feed, automation may not); an empty hand reads
/// the status. There is no GUI at this pin (`blocked(no-single-player-mod-screen)`).
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != RANGED_COLLECTOR {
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
    insert_from_hand(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

/// `/actuallyadditions filter <pos> <item>`: set the collector's filter to whitelist exactly
/// this item (the harness stand-in for the filter screen, which
/// `blocked(no-single-player-mod-screen)` keeps closed; the auto-split command's precedent).
pub(crate) fn filter_block(host: &mut dyn ServerHost, pos: [i32; 3], item: &str) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return "no level".to_owned();
    };
    let Some(kind) = level.block(&*host, pos).map(|key| key.id(&*host)) else {
        return "no block".to_owned();
    };
    if kind != RANGED_COLLECTOR {
        return format!("{kind} at {},{},{} has no filter", pos[0], pos[1], pos[2]);
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return "no block entity".to_owned();
    };
    let Some(data) = entity.data(&*host) else {
        return "no saved data".to_owned();
    };
    let mut saved = Tag::Compound(data);
    let mut state = read_rc(&saved);
    state.set_filter_item(item);
    write_rc(&mut saved, &state);
    let Tag::Compound(nbt) = saved else {
        return "no saved data".to_owned();
    };
    match entity.replace_data(host, nbt) {
        Ok(_) => format!(
            "filter {kind} at {},{},{}: whitelist {item}",
            pos[0], pos[1], pos[2]
        ),
        Err(_) => format!(
            "could not set the filter on {kind} at {},{},{}",
            pos[0], pos[1], pos[2]
        ),
    }
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The collector: it ticks, a click feeds or toggles it, and a comparator reads its
/// inventory fill.
pub(crate) struct CollectorPart;

#[mod_api::horizon_part]
impl BlockPart for CollectorPart {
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
        if level.state_block(event.state) == Some(RANGED_COLLECTOR) {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level.state_block(event.state) == Some(RANGED_COLLECTOR) {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CollectorPart {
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
        let changed = tick_rc(host, level, pos, &mut saved, &mut event.entity.items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The collector item's Part: clamp the mode and filter an edited item tries to restore
/// (upstream's plain loot carries neither, so this guards a carried compound only).
pub(crate) struct CollectorItemPart;

#[mod_api::horizon_part]
impl ItemPart for CollectorItemPart {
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
        if kind != RANGED_COLLECTOR {
            return;
        }
        let mut saved = Tag::Compound(data);
        let current = read_rc(&saved);
        let restored =
            restored_ranged_collector(current.pulse, current.whitelist, current.filter.clone());
        if restored.pulse != current.pulse
            || restored.whitelist != current.whitelist
            || restored.filter != current.filter
        {
            write_rc(&mut saved, &restored);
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
    fn the_ranged_collector_declares_six_manual_slots_and_no_energy_buffer() {
        let container = collector_container();
        assert_eq!(container.slots, SLOTS);
        assert!(
            container.inputs.is_empty(),
            "the acceptor is manual-only (getAcceptor: !automation)"
        );
        assert_eq!(container.outputs, (0..SLOTS).collect::<Vec<_>>());
        assert!(container.faces.iter().all(|face| face.len() == SLOTS));
    }

    #[test]
    fn the_ranged_collector_state_reads_back_from_its_compound() {
        // A fresh compound (no keys) is upstream's default: level mode, whitelist, no filter.
        assert_eq!(
            read_rc(&Tag::Compound(Compound::new())),
            RangedCollector::default()
        );
        let state = RangedCollector {
            pulse: true,
            signal: Signal::On,
            whitelist: true,
            filter: vec![
                "minecraft:cobblestone".to_owned(),
                "minecraft:dirt".to_owned(),
            ],
        };
        let mut tag = Tag::Compound(Compound::new());
        write_rc(&mut tag, &state);
        assert_eq!(read_rc(&tag), state);
        let slots: [Option<(&str, u32)>; SLOTS] = [
            Some(("minecraft:cobblestone", 3)),
            None,
            None,
            None,
            None,
            None,
        ];
        let line = line([1, 100, 2], &state, &slots, false, 51);
        assert!(line.contains("Ranged Collector at 1,100,2: inv minecraft:cobblestone x3@0"));
        assert!(line.contains("comparator 1"));
        assert!(line.contains("mode Pulse"));
        assert!(line.contains("filter whitelist minecraft:cobblestone,minecraft:dirt"));
        assert!(line.contains("t=51"));
    }
}
