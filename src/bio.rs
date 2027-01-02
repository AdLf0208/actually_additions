//! The Bio Reactor (`actuallyadditions:bio_reactor`, slice 79 / 0.2.79).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityBioReactor.java`, `BlockBioReactor.java`,
//! `TileEntityBase.serverTick`, `ISharingEnergyProvider`, `ActuallyBlocks.BIOREACTOR`, the jar's
//! blockstate/model/textures/loot/recipe): a horizontal-facing block entity with eight slots
//! (`super(..., 8)`) and a 200,000 FE buffer that takes nothing in and gives 800 FE a call
//! (`CustomEnergyStorage(200000, 0, 800)`). While `burnTime <= 0`, if unpowered and below the
//! cap, it takes one item from each occupied slot holding a valid organic fuel (`Food`
//! component, or a `BlockItem` whose block is a `SpecialPlantable`/`BonemealableBlock`),
//! counting the distinct types `amount`, and sets `producePerTick = (amount * 2)^2` and
//! `maxBurnTime = 200 - (int) Math.pow(1.8, amount)` (1 type: 4 FE/t for 199 ticks; 3 types:
//! 36 FE/t for 195 ticks); while burning it decrements `burnTime` and adds `producePerTick` FE.
//! It shares a sixth of its buffer to all six neighbours every tick (`ISharingEnergyProvider`,
//! capped by the 800 FE extract a call) and reports `floor(FE / 200000 * 15)` to a comparator.
//!
//! Deviations, recorded in `notes.md`: there is no GUI (`blocked(no-single-player-mod-screen)`),
//! so a right click inserts organic fuel and an empty-hand click reads the status, and
//! `/actuallyadditions info` is the readout; NeoForge's `SpecialPlantable` has no equivalent at
//! this pin (no vanilla block implements it), so the block half is `BlockStates::is_bonemealable`
//! (every vanilla crop and sapling); the loot table drops only the block, so no FE travels on
//! the broken item.

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, ComponentId, Compound, ENERGY, Host,
    HostBlockStates, HostTransaction, InteractionResult, ItemPlace, ItemResource, ItemStack,
    LevelHost, LevelRef, LevelSide, ModContainer, ModEnergyBuffer, Registrar, ServerHost, Tag,
    Text, move_energy,
};

use crate::runtime::{
    BIO_CAPACITY, BIO_MAX_EXTRACT, BIO_MAX_INSERT, BIO_SLOTS, BioReactor, bio_share_amount,
    bio_tick, bio_valid_fuel, clamp_energy,
};

/// The Bio Reactor block (`ActuallyBlocks.BIOREACTOR`).
pub(crate) const BIO: &str = "actuallyadditions:bio_reactor";
/// Its block entity type, qualified by the mod's namespace at registration.
const BIO_ENTITY: &str = "bio_reactor_block_entity";

/// Declare the Bio Reactor: its block entity type and Part, its eight-slot container and its
/// output-only buffer.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(BIO_ENTITY)
        .blocks(&["bio_reactor"])
        .build();
    let block = r.block_key(BIO);
    r.block_container(&block, container());
    r.block_energy(&block, buffer());
    if let Err(error) = r.block_entity_part(&kind, BioPart) {
        // There is no `context` here; a refusal is raised at load by the registrar itself.
        let _ = error;
    }
}

/// Upstream's eight slots: `getAcceptor` takes any slot whose stack is organic fuel and
/// `getRemover` refuses automation, so every face reaches all eight for inserts and none is an
/// automation output. The per-item filter is enforced by the click and the tick (a container
/// declaration has no slot predicate).
#[must_use]
pub fn container() -> ModContainer {
    let all: Vec<usize> = (0..BIO_SLOTS).collect();
    ModContainer {
        slots: BIO_SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: all,
        outputs: Vec::new(),
        menu: None,
    }
}

/// Upstream's `CustomEnergyStorage(200000, 0, 800)`: takes nothing in, gives 800 FE a call out.
#[must_use]
pub fn buffer() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: BIO_CAPACITY,
        max_insert: BIO_MAX_INSERT,
        max_extract: BIO_MAX_EXTRACT,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
    }
}

// ---------------------------------------------------------------------------
// The saved state (FE, burn counter and maximum, and the rate as ints)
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

/// The Bio Reactor a saved compound holds (`energy`, `burn`, `burn_max`, `produce`).
pub(crate) fn read_bio(saved: &Tag) -> BioReactor {
    BioReactor {
        energy: clamp_energy(int(saved, "energy"), BIO_CAPACITY),
        burn: int(saved, "burn").max(0),
        burn_max: int(saved, "burn_max").max(0),
        produce: int(saved, "produce").max(0),
    }
}

/// Write the reactor back into a saved compound.
pub(crate) fn write_bio(saved: &mut Tag, state: &BioReactor) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "burn", state.burn);
    set_int(saved, "burn_max", state.burn_max);
    set_int(saved, "produce", state.produce);
}

// ---------------------------------------------------------------------------
// The organic-fuel test, the tick, the share and the readout
// ---------------------------------------------------------------------------

/// `DataComponents.FOOD`: the stack's effective `minecraft:food` component (its own patch or
/// the item's default).
fn food_component() -> ComponentId {
    ComponentId::new("minecraft:food").expect("a namespaced component id")
}

/// `TileEntityBioReactor.isValidItem`: the `Food` component, or a `BlockItem` whose block is
/// `SpecialPlantable` or `BonemealableBlock`. NeoForge's `SpecialPlantable` has no equivalent
/// at this pin, so the block half is `BlockStates::is_bonemealable` — every vanilla crop and
/// sapling.
fn is_organic_fuel(host: &dyn Host, stack: &ItemStack) -> bool {
    if stack.count() == 0 {
        return false;
    }
    let food = ItemResource::of(stack)
        .value(host, &food_component())
        .is_some();
    if food {
        return true;
    }
    let bonemealable = host
        .item_block(stack.item())
        .and_then(|block| host.block_state_default(block))
        .and_then(|state| host.block_states().is_bonemealable(state))
        .unwrap_or(false);
    bio_valid_fuel(food, bonemealable)
}

/// One server tick: let the pure rule take one item of each distinct organic fuel type while
/// unpowered, below the cap and not burning (plain `StackUtil.shrink` on each taken slot — no
/// container remainder), then burn. Queues the end-of-tick share while the buffer holds FE.
/// True when the saved state or a slot changed.
fn tick_bio(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
    let before = read_bio(saved);
    let mut state = before.clone();
    let mut view: Vec<Option<(String, bool)>> = Vec::with_capacity(items.len());
    for slot in items.iter() {
        if let Some(stack) = slot {
            let id = stack.item().id(&*host);
            let valid = is_organic_fuel(&*host, stack);
            view.push(Some((id, valid)));
        } else {
            view.push(None);
        }
    }
    let mut slots: Vec<Option<(&str, bool)>> = Vec::with_capacity(view.len());
    for entry in &view {
        let slot = entry.as_ref().map(|(id, valid)| (id.as_str(), *valid));
        slots.push(slot);
    }
    let taken = bio_tick(&mut state, powered, &slots);
    for index in &taken {
        let after = items
            .get(*index)
            .and_then(Option::as_ref)
            .and_then(|stack| stack.clone().shrink(1));
        if let Some(slot) = items.get_mut(*index) {
            *slot = after;
        }
    }
    write_bio(saved, &state);
    if state.energy > 0
        && let Some(level) = level
    {
        crate::support::queue_push(level, pos);
    }
    state != before || !taken.is_empty()
}

/// The Bio Reactor's share (`TileEntityBase.serverTick` over `ISharingEnergyProvider`): every
/// tick, while the buffer holds FE, offer each of the six neighbours a sixth of it
/// (`bio_share_amount`), capped by the buffer's 800 FE extract a call and the neighbour's own
/// insert limit. Runs at `level_tick_post`, where this block entity is back in the world.
pub(crate) fn share_energy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) {
    let total = {
        let Some(entity) = host.block_entity(level, pos) else {
            return;
        };
        let Some(saved) = entity.data(&*host) else {
            return;
        };
        int(&Tag::Compound(saved), "energy").clamp(0, BIO_CAPACITY)
    };
    let amount = bio_share_amount(total);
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

/// The report line the harness parses: the buffer, its comparator step, the burn counter and
/// maximum, the FE rate and the eight slots.
pub(crate) fn line(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], t: i64) -> String {
    let entity = host.block_entity(level, pos);
    let saved = entity
        .and_then(|entity| entity.data(&*host))
        .unwrap_or_default();
    let state = read_bio(&Tag::Compound(saved));
    let slot = |index: usize| {
        entity
            .and_then(|entity| entity.item_slot(&*host, index as u32).ok().flatten())
            .map(|stack| format!("{} x{}", stack.item().id(&*host), stack.count()))
            .unwrap_or_else(|| "empty".to_owned())
    };
    let slots: Vec<String> = (0..BIO_SLOTS).map(slot).collect();
    format!(
        "Bio Reactor at {},{},{}: {}/{} FE (comparator {}, burning {}/{}, produce {}/t, slots {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        BIO_CAPACITY,
        crate::runtime::comparator_strength(state.energy, BIO_CAPACITY),
        state.burn,
        state.burn_max,
        state.produce,
        slots.join(" | "),
    )
}

// ---------------------------------------------------------------------------
// The click
// ---------------------------------------------------------------------------

/// A right click on the Bio Reactor: an empty hand reads the status; a held item that is not
/// organic fuel is refused with an action-bar line; organic fuel goes into the first empty
/// slot, else the first stackable slot, else the machine is full. The click is always claimed,
/// so the furnace template never opens its own menu and a refused item is never placed.
fn bio_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    if crate::support::block_id(&*host, level, click.pos).as_deref() != Some(BIO) {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, click.pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    if !is_organic_fuel(&*host, held) {
        let line = format!("{} is not organic fuel", held.item().id(&*host));
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    }
    let target = bio_input_slot(host, level, click.pos, held);
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    let inserted = crate::support::insert_from_hand(host, level, click.pos, held, &hand, target);
    if inserted == 0
        && let Some(player) = host.player(click.player)
    {
        let _ = player.action_bar(host, Text::literal("the Bio Reactor is full"));
    }
    Some(InteractionResult::Success)
}

/// Which of the eight slots a click fills: the first empty one, else the first holding a
/// stackable item, else slot 0 (the insert then finds no room and refuses).
fn bio_input_slot(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
) -> usize {
    let slot = |index: usize| {
        host.block_entity(level, pos)
            .and_then(|entity| entity.item_slot(host, index as u32).ok().flatten())
    };
    for index in 0..BIO_SLOTS {
        if slot(index).is_none() {
            return index;
        }
    }
    for index in 0..BIO_SLOTS {
        if slot(index).is_some_and(|stack| stack.is_stackable_with(held)) {
            return index;
        }
    }
    0
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The Bio Reactor: it ticks, inserts organic fuel on a click, publishes its comparator
/// strength and reads its status on an empty-hand click.
pub(crate) struct BioPart;

#[mod_api::horizon_part]
impl BlockPart for BioPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        bio_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        bio_click(host, event.click, None)
    }

    /// `TileEntityBioReactor.getComparatorStrength`: `floor(energy / 200000 * 15)`.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level
            .state_block(event.state)
            .and_then(crate::runtime::ComparatorMachine::from_block)
            .is_some()
        {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level
            .state_block(event.state)
            .and_then(crate::runtime::ComparatorMachine::from_block)
            .is_some()
        {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for BioPart {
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
        let level = crate::support::in_place_level(host);
        let pos = event.pos;
        if event.entity.items.len() != BIO_SLOTS {
            event.entity.items.resize(BIO_SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let items = &mut event.entity.items;
        let changed = tick_bio(host, level, pos, &mut saved, items);
        if let Some(level) = level {
            crate::support::publish_analog(
                host,
                level,
                pos,
                crate::runtime::ComparatorMachine::BioReactor,
                &saved,
            );
        }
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
    fn the_bio_reactor_buffer_is_upstreams_storage() {
        let buffer = buffer();
        assert_eq!(buffer.capacity, BIO_CAPACITY);
        assert_eq!(buffer.capacity, 200_000);
        assert_eq!(buffer.max_insert, BIO_MAX_INSERT);
        assert_eq!(buffer.max_insert, 0);
        assert_eq!(buffer.max_extract, BIO_MAX_EXTRACT);
        assert_eq!(buffer.max_extract, 800);
        assert_eq!(buffer.insert_faces, [false; 6]);
        assert_eq!(buffer.extract_faces, [true; 6]);
    }

    #[test]
    fn the_bio_reactor_container_has_eight_insert_slots_and_no_automation_output() {
        let container = container();
        assert_eq!(container.slots, 8);
        assert_eq!(container.inputs, (0..8usize).collect::<Vec<_>>());
        assert!(
            container.outputs.is_empty(),
            "getRemover refuses automation"
        );
        assert_eq!(container.faces[0], (0..8usize).collect::<Vec<_>>());
        assert!(container.menu.is_none());
    }

    #[test]
    fn the_bio_reactor_state_reads_and_writes_its_saved_compound() {
        let mut saved = Tag::Compound(Compound::new());
        assert_eq!(read_bio(&saved), BioReactor::default());
        let state = BioReactor {
            energy: 14_040,
            burn: 195,
            burn_max: 195,
            produce: 36,
        };
        write_bio(&mut saved, &state);
        assert_eq!(read_bio(&saved), state);
        let mut stale = Compound::new();
        stale.insert("energy".into(), Tag::Int(250_000));
        stale.insert("burn".into(), Tag::Int(-4));
        stale.insert("burn_max".into(), Tag::Int(-2));
        stale.insert("produce".into(), Tag::Int(-1));
        let clamped = read_bio(&Tag::Compound(stale));
        assert_eq!(
            clamped,
            BioReactor {
                energy: BIO_CAPACITY,
                burn: 0,
                burn_max: 0,
                produce: 0,
            }
        );
    }
}
