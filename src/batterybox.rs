//! The Battery Box (`actuallyadditions:battery_box`, slice 68 / 0.2.68).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityBatteryBox.java`,
//! `BlockBatteryBox.java`, `ItemBattery.java`, `ItemUtil.java`): one slot holding a
//! battery, and the block's energy capability *is* that battery's own item
//! capability (`getEnergyStorage` returns `stack.getCapability(EnergyStorage.ITEM)`).
//! Each tick a charged, enabled battery is pushed into the batteries of the
//! neighbouring battery boxes that are disabled, split evenly over them; a
//! redstone pulse toggles the slot battery's enabled flag; the comparator steps the
//! battery's charge over its capacity; a right click inserts a battery and an empty
//! hand takes it back.
//!
//! The pin's block energy capability is static per block and lives in the block
//! entity's saved `energy`, so this port declares the battery's own buffer
//! (200,000 FE, 1,000 a call each way) on the block and mirrors it to the slot
//! battery every tick: `last` is the battery's charge at the previous mirror, so
//! `energy - last` is what another mod's cable inserted or took. The deviation
//! (one tick of lag, and a capability that exists with no battery in the slot) is
//! recorded in `notes.md`.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Direction, Host,
    HostTransaction, InteractionResult, ItemPlace, ItemResource, ItemStack, LevelHost, LevelRef,
    LevelSide, ModContainer, ModEnergyBuffer, Registrar, ServerHost, Tag, Text,
};

use crate::charger::{BATTERY, BatteryEnabled, BatteryEnergy};
use crate::runtime::{
    BATTERY_BOX_CAPACITY, BATTERY_BOX_CHAIN_MAX, BATTERY_TRANSFER, battery_box_offer,
    battery_box_reconcile,
};

/// The Battery Box block (`ActuallyBlocks.BATTERY_BOX`).
pub(crate) const BATTERY_BOX: &str = "actuallyadditions:battery_box";
/// Its block entity type, qualified by the mod's namespace at registration.
const BATTERY_BOX_ENTITY: &str = "battery_box_block_entity";
/// The one slot: a battery (`super(..., 1)`).
const SLOT: usize = 0;
/// One slot, as the container declares.
const SLOT_COUNT: usize = 1;

/// Declare the box: its block entity type and Part, its one-slot container and the
/// mirrored battery buffer.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(BATTERY_BOX_ENTITY)
        .blocks(&["battery_box"])
        .build();
    let block = r.block_key(BATTERY_BOX);
    r.block_container(&block, container());
    r.block_energy(&block, buffer());
    if let Err(error) = r.block_entity_part(&kind, BatteryBoxPart) {
        // There is no `context` here; a refusal is raised at load by the registrar itself.
        let _ = error;
    }
}

/// One slot every face reaches, as upstream's acceptor and remover are the slot itself.
#[must_use]
pub fn container() -> ModContainer {
    ModContainer {
        slots: SLOT_COUNT,
        faces: std::array::from_fn(|_| vec![SLOT]),
        inputs: vec![SLOT],
        outputs: vec![SLOT],
        menu: None,
        facing: None,
    }
}

/// The slot battery's buffer as the block's own: 200,000 FE, 1,000 a call in and out, every
/// face (`ItemBattery(200000, 1000)`; upstream returns the item's handler).
#[must_use]
pub fn buffer() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: BATTERY_BOX_CAPACITY,
        max_insert: BATTERY_TRANSFER,
        max_extract: BATTERY_TRANSFER,
        insert_faces: [true; 6],
        extract_faces: [true; 6],
        facing: None,
    }
}

// ---------------------------------------------------------------------------
// The saved compound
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

/// A saved flag, false when absent (`Tag::Byte(1)` is NBT's true).
fn flag(saved: &Tag, key: &str) -> bool {
    matches!(saved.get(key), Some(Tag::Byte(1)))
}

/// Write one flag into a saved compound.
fn set_flag(saved: &mut Tag, key: &str, value: bool) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::Byte(if value { 1 } else { 0 }));
    }
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// One server tick: mirror the block buffer into the slot battery (or empty the buffer
/// when there is none), toggle the battery's enabled flag on a redstone rising edge, and
/// queue the box for its push. True when the buffer or a slot changed.
fn tick_box(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let buffer = int(saved, "energy");
    let last = int(saved, "last");
    let mut changed = false;
    let energy = match items[SLOT].clone() {
        Some(stack) => {
            let battery = stack.get(&BatteryEnergy).unwrap_or(0);
            let energy = battery_box_reconcile(battery, buffer, last, BATTERY_BOX_CAPACITY);
            if energy != battery {
                let mut after = stack;
                if after.set(&BatteryEnergy, energy).is_ok() {
                    items[SLOT] = Some(after);
                    changed = true;
                }
            }
            changed = changed || buffer != last;
            energy
        }
        None => {
            changed = buffer != 0 || last != 0;
            0
        }
    };
    set_int(saved, "energy", energy);
    set_int(saved, "last", energy);
    if let Some(level) = level {
        // `BlockContainerBase.neighborChanged` calls `activateOnPulse` on a rising edge; the
        // tick reads the same signal, so the edge is the tick's own previous sample.
        let powered = level.has_neighbor_signal(&*host, pos);
        let was = flag(saved, "powered");
        if powered
            && !was
            && let Some(stack) = items[SLOT].clone()
        {
            let enabled = stack.get(&BatteryEnabled).unwrap_or(false);
            let mut after = stack;
            if after.set(&BatteryEnabled, !enabled).is_ok() {
                items[SLOT] = Some(after);
                changed = true;
            }
        }
        if powered != was {
            set_flag(saved, "powered", powered);
            changed = true;
        }
        if items[SLOT].is_some() {
            crate::support::queue_push(level, pos);
        }
    }
    changed
}

// ---------------------------------------------------------------------------
// The push
// ---------------------------------------------------------------------------

/// Walk the battery boxes around `from`, upstream's `energyPushOffLoop`: the six neighbours
/// in direction order, depth first, at most fifteen boxes, `from` itself never added.
fn walk_boxes(host: &dyn Host, level: LevelRef, from: [i32; 3], found: &mut Vec<[i32; 3]>) {
    if found.len() >= BATTERY_BOX_CHAIN_MAX {
        return;
    }
    for side in Direction::ALL {
        let [dx, dy, dz] = side.normal();
        let next = [from[0] + dx, from[1] + dy, from[2] + dz];
        if found.contains(&next) {
            continue;
        }
        if crate::support::block_id(host, level, next).as_deref() != Some(BATTERY_BOX) {
            continue;
        }
        found.push(next);
        walk_boxes(host, level, next, found);
        if found.len() >= BATTERY_BOX_CHAIN_MAX {
            return;
        }
    }
}

/// The battery in a box's slot, `None` when the slot is empty.
fn slot_stack(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<ItemStack> {
    host.block_entity(level, pos)
        .and_then(|entity| entity.item_slot(&*host, SLOT as u32).ok().flatten())
}

/// A charged, enabled battery pushes into the disabled batteries of the boxes beside it,
/// split evenly (`TileEntityBatteryBox.serverTick`). Runs at `level_tick_post`, where every
/// block entity is in the world again.
pub(crate) fn push_battery(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let Some(source) = slot_stack(host, level, pos) else {
        return;
    };
    if !source.get(&BatteryEnabled).unwrap_or(false) {
        return;
    }
    let mut source = source;
    if source.get(&BatteryEnergy).unwrap_or(0) <= 0 {
        return;
    }
    let mut found = Vec::new();
    walk_boxes(&*host, level, pos, &mut found);
    if found.is_empty() {
        return;
    }
    // Upstream filters the chain afterwards: a target must hold a battery that is
    // disabled (an enabled one never receives).
    let mut targets = Vec::new();
    for at in found {
        let Some(stack) = slot_stack(host, level, at) else {
            continue;
        };
        if stack.get(&BatteryEnabled).unwrap_or(false) {
            continue;
        }
        targets.push((at, stack));
    }
    if targets.is_empty() {
        return;
    }
    let stored = source.get(&BatteryEnergy).unwrap_or(0);
    let offer = battery_box_offer(stored, targets.len(), BATTERY_TRANSFER);
    if offer <= 0 {
        return;
    }
    for (at, target) in targets {
        let run = host.transaction(|host, tx| -> Result<Option<(ItemStack, ItemStack)>, ()> {
            let Ok(Some(source_place)) = host.scratch_stack(tx, source.clone()) else {
                return Ok(None);
            };
            let Ok(Some(target_place)) = host.scratch_stack(tx, target.clone()) else {
                return Ok(None);
            };
            let Some(source_handler) = source_place.capability(&mut *host, &mod_api::ITEM_ENERGY)
            else {
                return Ok(None);
            };
            let Some(target_handler) = target_place.capability(&mut *host, &mod_api::ITEM_ENERGY)
            else {
                return Ok(None);
            };
            let target_amount = target_handler.amount(&mut *host);
            let target_capacity = target_handler.capacity(&mut *host);
            let give = crate::runtime::battery_box_received(
                offer,
                i32::try_from(target_amount).unwrap_or(i32::MAX),
                i32::try_from(target_capacity).unwrap_or(i32::MAX),
                BATTERY_TRANSFER,
            );
            let Ok(give) = u32::try_from(give) else {
                return Ok(None);
            };
            if give == 0 {
                return Ok(None);
            }
            let taken = source_handler.extract(&mut *host, tx, give);
            let put = target_handler.insert(&mut *host, tx, taken);
            if put < taken {
                // Put back what the target could not take: the move never invents FE.
                let _ = source_handler.insert(&mut *host, tx, taken - put);
            }
            let Some(source_after) = host.scratch_take(tx, &source_place) else {
                return Err(());
            };
            let Some(target_after) = host.scratch_take(tx, &target_place) else {
                return Err(());
            };
            let source_entity = host.block_entity(level, pos).ok_or(())?;
            source_entity
                .set_item_slot(&mut *host, tx, SLOT as u32, Some(source_after.clone()))
                .map_err(|_| ())?;
            let _ = source_entity.set_changed(&mut *host);
            let target_entity = host.block_entity(level, at).ok_or(())?;
            target_entity
                .set_item_slot(&mut *host, tx, SLOT as u32, Some(target_after.clone()))
                .map_err(|_| ())?;
            let _ = target_entity.set_changed(&mut *host);
            Ok(Some((source_after, target_after)))
        });
        if let Ok(Some((source_after, _))) = run {
            source = source_after;
            if source.get(&BatteryEnergy).unwrap_or(0) <= 0 {
                break;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The readout
// ---------------------------------------------------------------------------

/// The slot as the readout prints it: the battery's own charge and enabled flag.
fn slot_text(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> String {
    let Some(stack) = slot_stack(host, level, pos) else {
        return "empty".to_owned();
    };
    let item = stack.item().id(&*host);
    let count = stack.count();
    let energy = stack.get(&BatteryEnergy).unwrap_or(0);
    let enabled = stack.get(&BatteryEnabled).unwrap_or(false);
    format!("{item} x{count} {energy}/{BATTERY_BOX_CAPACITY} FE enabled={enabled}")
}

/// The report line the harness parses: the mirrored buffer, the slot battery and its state.
pub(crate) fn line(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], t: i64) -> String {
    let saved = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    let energy = crate::charger::read_buffer(&Tag::Compound(saved), BATTERY_BOX_CAPACITY);
    let slot = slot_text(host, level, pos);
    format!(
        "Battery Box at {},{},{}: {energy}/{BATTERY_BOX_CAPACITY} FE (slot0 {slot}, t={t})",
        pos[0], pos[1], pos[2]
    )
}

// ---------------------------------------------------------------------------
// The click
// ---------------------------------------------------------------------------

/// Put the hand's battery into the empty slot, taking it from the hand first so the slot
/// never gains what the player did not pay.
fn insert_from_hand(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        if entity
            .item_slot(&*host, SLOT as u32)
            .map_err(|_| ())?
            .is_some()
        {
            return Ok(0);
        }
        let taken = hand.extract(&mut *host, tx, &ItemResource::of(held), held.count());
        if taken == 0 {
            return Err(());
        }
        let mut after = held.clone();
        after.set_count(taken).map_err(|_| ())?;
        entity
            .set_item_slot(&mut *host, tx, SLOT as u32, Some(after))
            .map_err(|_| ())?;
        // A new battery replaces whatever the buffer mirrored before it.
        let mut saved = entity.data(&*host).unwrap_or_default();
        saved.insert("energy".into(), Tag::Int(0));
        saved.insert("last".into(), Tag::Int(0));
        entity.merge_data(&mut *host, saved).map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(taken)
    })
    .unwrap_or(0)
}

/// Move the slot's battery into the player's hand (or their inventory when the hand is
/// full, vanilla's `ItemAccess.insert` rule), emptying the mirror with it.
fn take_from_slot(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    hand: &ItemPlace,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        let Some(stack) = entity.item_slot(&*host, SLOT as u32).map_err(|_| ())? else {
            return Ok(0);
        };
        let taken = hand.insert(&mut *host, tx, &ItemResource::of(&stack), stack.count());
        if taken == 0 {
            return Err(());
        }
        entity
            .set_item_slot(&mut *host, tx, SLOT as u32, stack.shrink(taken))
            .map_err(|_| ())?;
        let mut saved = entity.data(&*host).unwrap_or_default();
        saved.insert("energy".into(), Tag::Int(0));
        saved.insert("last".into(), Tag::Int(0));
        entity.merge_data(&mut *host, saved).map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(taken)
    })
    .unwrap_or(0)
}

/// A right click: a battery goes into the empty slot, an empty hand takes it back (or reads
/// the status when the slot is empty). A non-battery item is left to the game, as upstream's
/// `PASS_TO_DEFAULT_BLOCK_INTERACTION`.
fn battery_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    if crate::support::block_id(&*host, level, pos).as_deref() != Some(BATTERY_BOX) {
        return None;
    }
    let held = held.filter(|stack| stack.count() > 0);
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    if let Some(stack) = held {
        if stack.item().id(&*host) == BATTERY
            && insert_from_hand(host, level, pos, stack, &hand) > 0
        {
            return Some(InteractionResult::Success);
        }
        return None;
    }
    if slot_stack(host, level, pos).is_some() {
        take_from_slot(host, level, pos, &hand);
    } else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
    }
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The Part
// ---------------------------------------------------------------------------

/// The Battery Box's Part: the click, the comparator, the block entity and its tick.
pub(crate) struct BatteryBoxPart;

#[mod_api::horizon_part]
impl BlockPart for BatteryBoxPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        battery_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        battery_click(host, event.click, None)
    }

    /// `TileEntityBatteryBox.getComparatorStrength`: the battery's charge over its capacity.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level.state_block(event.state) == Some(BATTERY_BOX) {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level.state_block(event.state) == Some(BATTERY_BOX) {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BatteryBoxPart {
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
        if event.entity.items.len() != SLOT_COUNT {
            event.entity.items.resize(SLOT_COUNT, None);
        }
        let mut state = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let level = host.level(host.dimension());
        let changed = tick_box(host, level, pos, &mut state, &mut event.entity.items);
        if let Some(level) = level {
            crate::support::publish_analog(
                host,
                level,
                pos,
                crate::runtime::ComparatorMachine::BatteryBox,
                &state,
            );
        }
        if let Tag::Compound(nbt) = state {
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
    fn the_box_declares_one_slot_and_the_batterys_buffer() {
        let container = container();
        assert_eq!(container.slots, SLOT_COUNT);
        assert_eq!(container.inputs, vec![SLOT]);
        assert!(container.faces.iter().all(|face| face == &vec![SLOT]));
        let buffer = buffer();
        assert_eq!(buffer.capacity, BATTERY_BOX_CAPACITY);
        assert_eq!(buffer.max_insert, BATTERY_TRANSFER);
        expect_buffer(buffer);
    }

    fn expect_buffer(buffer: ModEnergyBuffer) {
        assert_eq!(buffer.max_extract, BATTERY_TRANSFER);
        assert_eq!(buffer.insert_faces, [true; 6]);
        assert_eq!(buffer.extract_faces, [true; 6]);
    }

    #[test]
    fn the_saved_helpers_round_trip() {
        let mut saved = Tag::Compound(Compound::new());
        set_int(&mut saved, "energy", 4_000);
        assert_eq!(int(&saved, "energy"), 4_000);
        assert_eq!(int(&saved, "missing"), 0);
        set_flag(&mut saved, "powered", true);
        assert!(flag(&saved, "powered"));
        set_flag(&mut saved, "powered", false);
        assert!(!flag(&saved, "powered"));
        assert!(!flag(&saved, "missing"));
    }
}
