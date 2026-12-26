//! The Energizer and the Enervator (`actuallyadditions:energizer` /
//! `actuallyadditions:enervator`, slice 67 / 0.2.67).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityEnergizer.java`,
//! `TileEntityEnervator.java`, `BlockEnergizer.java`, `ItemBattery.java`,
//! `ItemEnergy.java`, `ContainerEnergizer.java`, `ContainerEnervator.java`): one stateless
//! machine block each (stone-copied pick props at 2.0/10.0, metal sound), two slots (the
//! chargeable input and the machine's output), and a 50,000 FE block buffer that is a real
//! `horizon:energy` capability. The Energizer's buffer (`insert 1,000 / extract 0`) fills the
//! energy item in slot 0; the Enervator's (`insert 0 / extract 1,000`) is filled from that item
//! and shares its FE to its neighbours. The battery's own FE is an item capability
//! (`horizon:item_energy`) over the `actuallyadditions:energy` component, upstream's
//! `ActuallyComponents.ENERGY`.
//!
//! Deviations, each recorded in `notes.md`: no GUI (the pin cannot show a single-player mod
//! screen), so a right click feeds slot 0 and `/actuallyadditions info` is the readout; the
//! Enervator's sharing is the port's adjacency push at `level_tick_post` (as the Coal
//! Generator's is); and a broken machine loses its buffer, which is upstream's own loot table
//! (it copies no component).

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Component, ComponentId, Compound,
    HostTransaction, InteractionResult, ItemPlace, ItemResource, ItemStack, LevelRef, LevelSide,
    ModContainer, ModEnergyBuffer, Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    BATTERY_CAPACITY, BATTERY_TRANSFER, ENERGIZER_CAPACITY, ENERGIZER_MAX_INSERT,
    ENERVATOR_CAPACITY, ENERVATOR_MAX_EXTRACT, energizer_hands_off, energizer_offer,
    enervator_hands_off, enervator_offer, restored_charger,
};

/// The Energizer block (`ActuallyBlocks.ENERGIZER`).
pub(crate) const ENERGIZER: &str = "actuallyadditions:energizer";
/// The Enervator block (`ActuallyBlocks.ENERVATOR`, the same block class with `isEnergizer`
/// false).
pub(crate) const ENERVATOR: &str = "actuallyadditions:enervator";
/// The Energizer's block entity type, qualified by the mod's namespace at registration.
const ENERGIZER_ENTITY: &str = "energizer_block_entity";
/// The Enervator's block entity type.
const ENERVATOR_ENTITY: &str = "enervator_block_entity";
/// The one battery item this slice carries (`ActuallyItems.SINGLE_BATTERY`,
/// `new ItemBattery(200000, 1000)`). Its four bigger siblings' recipes key on
/// `actuallyadditions:target_nbt`, which 26.3 cannot express, so they are not carried.
pub(crate) const BATTERY: &str = "actuallyadditions:single_battery";
/// The component the battery's charge lives in (`ActuallyComponents.ENERGY`).
pub(crate) const BATTERY_ENERGY: &str = "actuallyadditions:energy";
/// The component the battery's enabled flag lives in (`ActuallyComponents.ENABLED`): an
/// enabled battery may push its FE out, a disabled one may take it in.
pub(crate) const BATTERY_ENABLED: &str = "actuallyadditions:enabled";
/// The chargeable input slot.
const INPUT_SLOT: usize = 0;
/// The machine's output slot (a charged battery, or a drained one).
const OUTPUT_SLOT: usize = 1;
/// Two slots, as `super(..., 2)` declares.
const SLOT_COUNT: usize = 2;
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// The battery's stored FE, as upstream's `ActuallyComponents.ENERGY` int component.
pub(crate) struct BatteryEnergy;

impl Component for BatteryEnergy {
    type Value = i32;

    fn id(&self) -> &str {
        BATTERY_ENERGY
    }

    fn decode(&self, value: &Tag) -> Option<i32> {
        match value {
            Tag::Int(energy) => Some((*energy).max(0)),
            _ => None,
        }
    }

    fn encode(&self, value: i32) -> Tag {
        Tag::Int(value.max(0))
    }
}

/// The battery's enabled flag, as upstream's `ActuallyComponents.ENABLED` boolean component:
/// absent reads false (`ItemUtil.isEnabled`'s `getOrDefault(…, false)`), so a fresh battery is
/// disabled and can receive.
pub(crate) struct BatteryEnabled;

impl Component for BatteryEnabled {
    type Value = bool;

    fn id(&self) -> &str {
        BATTERY_ENABLED
    }

    fn decode(&self, value: &Tag) -> Option<bool> {
        match value {
            Tag::Byte(flag) => Some(*flag != 0),
            _ => None,
        }
    }

    fn encode(&self, value: bool) -> Tag {
        Tag::Byte(if value { 1 } else { 0 })
    }
}

/// Declare both machines: their block entity types and Parts, the shared two-slot container,
/// the two buffers, and the battery's own item energy capability.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let energizer_kind = r
        .block_entity_type(ENERGIZER_ENTITY)
        .blocks(&["energizer"])
        .build();
    let enervator_kind = r
        .block_entity_type(ENERVATOR_ENTITY)
        .blocks(&["enervator"])
        .build();
    let energizer = r.block_key(ENERGIZER);
    let enervator = r.block_key(ENERVATOR);
    r.block_container(&energizer, container());
    r.block_container(&enervator, container());
    r.block_energy(&energizer, energizer_battery());
    r.block_energy(&enervator, enervator_battery());
    // The battery's FE, as NeoForge 26.3's `Capabilities.Energy.ITEM`: `ItemEnergy`'s
    // `CustomEnergyStorage(maxPower, transfer, transfer)` over the saved component.
    r.item_capability(&mod_api::ITEM_ENERGY, BATTERY, |_host, place| {
        Some(Box::new(mod_api::ItemComponentEnergy::new(
            place.clone(),
            ComponentId::new(BatteryEnergy.id())?,
            u32::try_from(BATTERY_CAPACITY).ok()?,
            u32::try_from(BATTERY_TRANSFER).ok()?,
            u32::try_from(BATTERY_TRANSFER).ok()?,
        )))
    });
    if let Err(error) = r.block_entity_part(&energizer_kind, EnergizerPart) {
        // There is no `context` here; a refusal is raised at load by the registrar itself.
        let _ = error;
    }
    if let Err(error) = r.block_entity_part(&enervator_kind, EnervatorPart) {
        let _ = error;
    }
}

/// Declare the battery's energy component (its stack codec needs it before content loads).
pub(crate) fn declare_component(types: &mut Vec<String>) {
    types.push(BATTERY_ENERGY.to_owned());
    types.push(BATTERY_ENABLED.to_owned());
}

/// Two slots every face reaches: the chargeable input 0, the output 1. Upstream's acceptor
/// takes slot 0 from automation only for an energy item and its remover gives slot 1; the
/// tick's capability check is the per-item rule the face list cannot express.
#[must_use]
pub fn container() -> ModContainer {
    ModContainer {
        slots: SLOT_COUNT,
        faces: std::array::from_fn(|_| vec![INPUT_SLOT, OUTPUT_SLOT]),
        inputs: vec![INPUT_SLOT],
        outputs: vec![OUTPUT_SLOT],
        menu: None,
    }
}

/// Upstream's `CustomEnergyStorage(50000, 1000, 0)`: takes 1,000 FE a call, gives none out.
#[must_use]
pub fn energizer_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: ENERGIZER_CAPACITY,
        max_insert: ENERGIZER_MAX_INSERT,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// Upstream's `CustomEnergyStorage(50000, 0, 1000)`: takes nothing by capability, gives 1,000
/// FE a call (the sharing handler's route).
#[must_use]
pub fn enervator_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: ENERVATOR_CAPACITY,
        max_insert: 0,
        max_extract: ENERVATOR_MAX_EXTRACT,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
    }
}

// ---------------------------------------------------------------------------
// The saved buffer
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

/// The buffer a saved compound holds, clamped into `capacity`.
pub(crate) fn read_buffer(saved: &Tag, capacity: i32) -> i32 {
    restored_charger(int(saved, "energy"), capacity)
}

// ---------------------------------------------------------------------------
// The item energy
// ---------------------------------------------------------------------------

/// One move through an item's own energy handler: what moved, the item afterwards, and what the
/// handler holds and can hold.
struct ItemMove {
    moved: u32,
    after: ItemStack,
    amount: u32,
    capacity: u32,
}

/// Run the item energy handler on a scratch copy of `stack` inside one transaction: charge a
/// battery from `offer`, or drain it toward the buffer's room. `None` when the item has no
/// energy handler or nothing could move.
fn move_item_energy(
    host: &mut dyn ServerHost,
    stack: ItemStack,
    energizer: bool,
    energy: i32,
    output_occupied: bool,
) -> Option<ItemMove> {
    let run = host.transaction(|host, tx| -> Result<Option<ItemMove>, ()> {
        let Ok(Some(place)) = host.scratch_stack(tx, stack) else {
            return Ok(None);
        };
        let Some(handler) = place.capability(&mut *host, &mod_api::ITEM_ENERGY) else {
            return Ok(None);
        };
        let amount = handler.amount(&mut *host);
        let capacity = handler.capacity(&mut *host);
        let offer = if energizer {
            energizer_offer(energy, amount as i32, capacity as i32, output_occupied)
        } else {
            enervator_offer(energy, amount as i32, capacity as i32, output_occupied)
        };
        let Ok(offer) = u32::try_from(offer) else {
            return Ok(None);
        };
        let moved = if energizer {
            handler.insert(&mut *host, tx, offer)
        } else {
            handler.extract(&mut *host, tx, offer)
        };
        let amount = handler.amount(&mut *host);
        let Some(after) = host.scratch_take(tx, &place) else {
            return Err(());
        };
        Ok(Some(ItemMove {
            moved,
            after,
            amount,
            capacity,
        }))
    });
    run.ok().flatten()
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// One server tick of either machine: the item in slot 0 moves energy with the buffer, and is
/// handed to slot 1 when it is full (Energizer) or empty (Enervator). True when the buffer or a
/// slot changed.
fn tick_charger(
    host: &mut dyn ServerHost,
    energizer: bool,
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let capacity = if energizer {
        ENERGIZER_CAPACITY
    } else {
        ENERVATOR_CAPACITY
    };
    let before = int(saved, "energy");
    let mut energy = restored_charger(before, capacity);
    let occupied = items[OUTPUT_SLOT].is_some();
    let mut changed = false;
    if let Some(stack) = items[INPUT_SLOT].clone()
        && stack.count() > 0
        && let Some(run) = move_item_energy(host, stack, energizer, energy, occupied)
    {
        energy = if energizer {
            energy.saturating_sub(run.moved as i32)
        } else {
            energy.saturating_add(run.moved as i32)
        };
        let handed_off = if energizer {
            energizer_hands_off(run.amount as i32, run.capacity as i32, energy)
        } else {
            enervator_hands_off(run.amount as i32, energy)
        };
        let charged = run.after;
        if handed_off {
            items[OUTPUT_SLOT] = Some(charged.clone());
            items[INPUT_SLOT] = charged.shrink(1);
        } else {
            items[INPUT_SLOT] = Some(charged);
        }
        changed = run.moved > 0 || handed_off;
    }
    set_int(saved, "energy", energy);
    changed || energy != before
}

// ---------------------------------------------------------------------------
// The readout
// ---------------------------------------------------------------------------

/// One slot as the readout prints it: its stack, and for an item carrying an energy handler its
/// own stored and maximum FE.
fn slot_text(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], index: usize) -> String {
    let stack = host
        .block_entity(level, pos)
        .and_then(|entity| entity.item_slot(&*host, index as u32).ok().flatten());
    let Some(stack) = stack else {
        return "empty".to_owned();
    };
    let item = stack.item().id(&*host);
    let count = stack.count();
    let place = ItemPlace::BlockEntity {
        level,
        pos,
        side: None,
        slot: index,
    };
    let charge = place
        .capability(host, &mod_api::ITEM_ENERGY)
        .and_then(|cap| {
            let amount = cap.amount(host);
            let capacity = cap.capacity(host);
            (capacity > 0).then_some((amount, capacity))
        });
    match charge {
        Some((amount, capacity)) => format!("{item} x{count} {amount}/{capacity} FE"),
        None => format!("{item} x{count}"),
    }
}

/// The report line the harness parses: the buffer, both slots and the item's own charge.
pub(crate) fn line(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    name: &str,
    capacity: i32,
    t: i64,
) -> String {
    let saved = host
        .block_entity(level, pos)
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    let energy = read_buffer(&Tag::Compound(saved), capacity);
    let slot0 = slot_text(host, level, pos, INPUT_SLOT);
    let slot1 = slot_text(host, level, pos, OUTPUT_SLOT);
    format!(
        "{name} at {},{},{}: {energy}/{capacity} FE (slot0 {slot0}, slot1 {slot1}, t={t})",
        pos[0], pos[1], pos[2]
    )
}

// ---------------------------------------------------------------------------
// The click
// ---------------------------------------------------------------------------

/// A right click: an item goes into slot 0 when it is empty (the tick then decides whether it can
/// charge); an empty hand reads the status. The click is always claimed, so the furnace template
/// never opens its own menu and a refused item is never placed.
fn charger_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != ENERGIZER && kind != ENERVATOR {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    insert_from_hand(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

/// Insert `held` into slot 0 when it is empty, keeping the caller's own stack (components
/// included) and taking the whole amount from the hand first so the slot never gains items that
/// were not paid for. A second item is refused (the machine's output slot is not a manual inbox).
fn insert_from_hand(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        let limit = host.max_stack_size(held.item()).unwrap_or(DEFAULT_STACK);
        let existing = entity.item_slot(&*host, INPUT_SLOT as u32).ok().flatten();
        let (inserted, after) = match existing {
            None => {
                let count = held.count().min(limit);
                let mut after = held.clone();
                after.set_count(count).map_err(|_| ())?;
                (count, after)
            }
            Some(existing) if existing.is_stackable_with(held) => {
                let room = limit.saturating_sub(existing.count());
                let count = held.count().min(room);
                let mut after = existing;
                let merged = after.count().saturating_add(count);
                after.set_count(merged).map_err(|_| ())?;
                (count, after)
            }
            Some(_) => (0, held.clone()),
        };
        if inserted == 0 {
            return Ok(0);
        }
        let taken = hand.extract(&mut *host, tx, &ItemResource::of(held), inserted);
        if taken != inserted {
            return Err(());
        }
        entity
            .set_item_slot(&mut *host, tx, INPUT_SLOT as u32, Some(after))
            .map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(inserted)
    })
    .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The Energizer: it ticks, and a click feeds its input slot.
pub(crate) struct EnergizerPart;

/// The Enervator: the same, plus queueing its buffer for the level's energy push.
pub(crate) struct EnervatorPart;

#[mod_api::horizon_part]
impl BlockPart for EnergizerPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        charger_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        charger_click(host, event.click, None)
    }
}

#[mod_api::horizon_part]
impl BlockPart for EnervatorPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        charger_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        charger_click(host, event.click, None)
    }
}

/// One machine's tick body, shared by both Parts: move energy between the saved buffer and
/// the item in slot 0, keep the buffer in the saved compound, and queue the Enervator's
/// sharing push for `level_tick_post`.
fn run_tick(host: &mut dyn ServerHost, energizer: bool, event: &mut BlockEntityTickEvent<'_>) {
    let pos = event.pos;
    if event.entity.items.len() != SLOT_COUNT {
        event.entity.items.resize(SLOT_COUNT, None);
    }
    let mut state = Tag::Compound(std::mem::take(&mut event.entity.nbt));
    let changed = tick_charger(host, energizer, &mut state, &mut event.entity.items);
    let energy = int(&state, "energy");
    if let Tag::Compound(nbt) = state {
        event.entity.nbt = nbt;
    }
    // The Enervator shares its FE to its neighbours (upstream's `ISharingEnergyProvider`): a
    // block entity is out of the world during its own tick, so the move runs at
    // `level_tick_post` (the Coal Generator's route).
    if !energizer
        && energy > 0
        && let Some(level) = host.level(host.dimension())
    {
        crate::support::queue_push(level, pos);
    }
    if !changed {
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for EnergizerPart {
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
        run_tick(host, true, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for EnervatorPart {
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
        run_tick(host, false, event);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_charger_declares_two_slots_and_the_two_buffers() {
        let container = container();
        assert_eq!(container.slots, SLOT_COUNT);
        assert_eq!(container.inputs, vec![INPUT_SLOT]);
        assert_eq!(container.outputs, vec![OUTPUT_SLOT]);
        assert!(container.faces.iter().all(|face| face == &vec![0, 1]));
        let energizer = energizer_battery();
        assert_eq!(energizer.capacity, ENERGIZER_CAPACITY);
        assert_eq!(energizer.max_insert, ENERGIZER_MAX_INSERT);
        assert_eq!(energizer.max_extract, 0);
        let enervator = enervator_battery();
        assert_eq!(enervator.capacity, ENERVATOR_CAPACITY);
        assert_eq!(enervator.max_insert, 0);
        assert_eq!(enervator.max_extract, ENERVATOR_MAX_EXTRACT);
        assert_eq!(energizer_battery().capacity, enervator_battery().capacity);
    }

    #[test]
    fn the_battery_component_reads_and_writes_its_charge() {
        let battery = BatteryEnergy;
        assert_eq!(battery.id(), "actuallyadditions:energy");
        assert_eq!(battery.decode(&Tag::Int(4_000)), Some(4_000));
        assert_eq!(battery.decode(&Tag::Int(-1)), Some(0));
        assert_eq!(battery.decode(&Tag::String("x".into())), None);
        assert_eq!(battery.encode(1_234), Tag::Int(1_234));
    }

    #[test]
    fn the_buffer_is_read_back_from_the_saved_compound_and_clamped() {
        let mut saved = Tag::Compound(Compound::new());
        set_int(&mut saved, "energy", 4_000);
        assert_eq!(read_buffer(&saved, ENERGIZER_CAPACITY), 4_000);
        set_int(&mut saved, "energy", 90_000);
        assert_eq!(read_buffer(&saved, ENERGIZER_CAPACITY), ENERGIZER_CAPACITY);
        assert_eq!(
            read_buffer(&Tag::Compound(Compound::new()), ENERVATOR_CAPACITY),
            0
        );
    }
}
