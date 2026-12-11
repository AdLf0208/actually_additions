//! The Coffee Machine (`actuallyadditions:coffee_machine`, slice 18 / 0.2.19).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityCoffeeMachine.java`,
//! `BlockCoffeeMachine.java`, `ContainerCoffeeMachine.java`, `recipe/coffee_ingredient/*.json`).
//! Eleven slots (0 beans, 1 empty cup, 2 output, 3-10 ingredients), one
//! `CustomEnergyStorage(300000, 250, 0)`, one fill-only 4,000 mB tank whose `isFluidValid`
//! accepts **only `minecraft:water`**, 150 FE/tick for 500 ticks and 500 mB of water per cup.
//! The cache takes two points per coffee bean (`COFFEE_CACHE_MAX_AMOUNT` 300, `CACHE_USE` 35).
//!
//! The gate this slice required is measured in `notes.md`: upstream's tank is water-only, so
//! the pin's `native_fluid_insert` (water/lava only) can seed it through the real
//! `horizon:fluids` capability — unlike the Fermenting Barrel's mod-fluid input, which is
//! `blocked(fluid-insert-water-lava-only)`. The `coffee_ingredient` effect family (item →
//! potion effect on the cup) and the block's own craft (needs `void_crystal`) are not carried.

use std::sync::OnceLock;

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, FLUIDS, FluidResource,
    FluidStack, HostTransaction, InteractionResult, ItemKey, ItemPart, ItemPlace, ItemResource,
    ItemStack, LevelRef, LevelSide, ModContainer, ModEnergyBuffer, ModFluidTanks,
    OnBlockPlacedByEvent, Registrar, ServerHost, Tag, Text,
};

use mod_api::Identifier;

use crate::runtime::{
    COFFEE_CACHE_MAX, COFFEE_CAPACITY, COFFEE_MAX_INSERT, COFFEE_TANK_CAPACITY_MB, COFFEE_TICKS,
    CoffeeMachine, Step, clamp_energy, restored_coffee_machine,
};

/// The Coffee Machine block (`ActuallyBlocks.COFFEE_MACHINE`).
pub(crate) const COFFEE_MACHINE: &str = "actuallyadditions:coffee_machine";
/// Its block entity type, qualified by the mod's namespace at registration.
const COFFEE_ENTITY: &str = "coffee_machine_block_entity";
/// Slot 0: coffee beans (the cache source).
const SLOT_BEANS: usize = 0;
/// Slot 1: the empty cup that becomes the output.
const SLOT_CUP: usize = 1;
/// Slot 2: the finished coffee cup.
const SLOT_OUTPUT: usize = 2;
/// Slots 3-10: optional `coffee_ingredient` additives (not ported; kept for slot parity).
const SLOT_INGREDIENT_START: usize = 3;
/// Upstream `super(..., 11)` in the tile entity constructor.
const COFFEE_SLOTS: usize = 11;
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;
/// The one item that may enter slot 0 (`ActuallyTags.Items.COFFEE_BEANS`).
const BEANS: &str = "actuallyadditions:coffee_beans";
/// The one item that may enter slot 1 (`ActuallyItems.EMPTY_CUP`).
const CUP: &str = "actuallyadditions:empty_cup";
/// The output (`ActuallyItems.COFFEE_CUP`).
const COFFEE_CUP: &str = "actuallyadditions:coffee_cup";

/// Declare the Coffee Machine: its block entity type and Part, eleven slots, a 300,000 FE
/// buffer and a fill-only 4,000 mB water tank on every face.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(COFFEE_ENTITY)
        .blocks(&["coffee_machine"])
        .build();
    let block = r.block_key(COFFEE_MACHINE);
    r.block_container(&block, container());
    r.block_energy(&block, battery());
    r.block_fluids(&block, fluids());

    let item = r.item_key(COFFEE_MACHINE);
    r.item_part(item, CoffeeItemPart);
    let _ = COFFEE_ITEM.set(item);

    if let Err(error) = r.block_entity_part(&kind, CoffeePart) {
        let _ = error;
    }
}

/// Resolved once in `register`: the break hook runs with a read-only host.
static COFFEE_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Upstream's eleven slots: automation may feed beans, the cup and the four additive slots;
/// only the finished cup is an output.
#[must_use]
pub fn container() -> ModContainer {
    let inputs: Vec<usize> = (0..COFFEE_SLOTS)
        .filter(|&slot| slot != SLOT_OUTPUT)
        .collect();
    ModContainer {
        slots: COFFEE_SLOTS,
        faces: std::array::from_fn(|_| inputs.clone()),
        inputs,
        outputs: vec![SLOT_OUTPUT],
        menu: None,
    }
}

/// Upstream's `CustomEnergyStorage(300000, 250, 0)`.
#[must_use]
pub fn battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: COFFEE_CAPACITY,
        max_insert: COFFEE_MAX_INSERT,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// Upstream's `AATank(4000)` whose `drain` always answers `FluidStack.EMPTY`: a fill-only
/// water tank, shared with every neighbour (`ISharingFluidHandler`).
#[must_use]
pub fn fluids() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![COFFEE_TANK_CAPACITY_MB];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    tanks.inputs = vec![0];
    tanks.outputs = Vec::new();
    tanks
}

// ---------------------------------------------------------------------------
// The saved state (FE/cache/time as ints, the tank in the engine's `fluids` list)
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

/// The one tank from the entity's `fluids` (the pin's shape: one `{Fluid, Amount}`).
fn read_tank(saved: &Tag) -> (String, i32) {
    let Some(Tag::List(entries)) = saved.get("fluids") else {
        return ("minecraft:empty".to_owned(), 0);
    };
    let Some(Tag::Compound(entry)) = entries.first() else {
        return ("minecraft:empty".to_owned(), 0);
    };
    let fluid = match entry.get(&"Fluid".into()) {
        Some(Tag::String(fluid)) if fluid.to_string_lossy() != "minecraft:empty" => {
            fluid.to_string_lossy()
        }
        _ => return ("minecraft:empty".to_owned(), 0),
    };
    let mb = match entry.get(&"Amount".into()) {
        Some(Tag::Int(amount)) => *amount,
        _ => 0,
    };
    (fluid, mb.clamp(0, COFFEE_TANK_CAPACITY_MB))
}

/// The tank back in the pin's shape.
fn write_tank(saved: &mut Tag, fluid: &str, mb: i32) {
    let mut entry = Compound::new();
    entry.insert(
        "Fluid".into(),
        Tag::String(if mb <= 0 {
            "minecraft:empty".into()
        } else {
            fluid.into()
        }),
    );
    entry.insert(
        "Amount".into(),
        Tag::Int(mb.clamp(0, COFFEE_TANK_CAPACITY_MB)),
    );
    if let Tag::Compound(nbt) = saved {
        nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
    }
}

/// The Coffee Machine a saved compound holds.
pub(crate) fn read_coffee(saved: &Tag) -> CoffeeMachine {
    let (fluid, mb) = read_tank(saved);
    CoffeeMachine {
        energy: clamp_energy(int(saved, "energy"), COFFEE_CAPACITY),
        cache: int(saved, "cache").clamp(0, COFFEE_CACHE_MAX),
        water_fluid: fluid,
        water_mb: mb,
        brew_time: int(saved, "time").max(0) as u32,
    }
}

/// Write the machine back into a saved compound.
pub(crate) fn write_coffee(saved: &mut Tag, state: &CoffeeMachine) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "cache", state.cache);
    set_int(saved, "time", state.brew_time as i32);
    write_tank(saved, &state.water_fluid, state.water_mb);
}

/// The report line the harness parses. Every field is a parsed value, never an error string.
pub(crate) fn line(
    pos: [i32; 3],
    state: &CoffeeMachine,
    beans: Option<(&str, u32)>,
    cup: Option<(&str, u32)>,
    output: Option<(&str, u32)>,
    t: i64,
) -> String {
    let shown = |slot: Option<(&str, u32)>| match slot {
        Some((item, count)) => format!("{item} x{count}"),
        None => "empty".to_owned(),
    };
    let water = if state.water_mb <= 0 {
        "empty".to_owned()
    } else {
        format!("{} x{}mB", state.water_fluid, state.water_mb)
    };
    format!(
        "Coffee Machine at {},{},{}: {}/{} FE (cache {}/{}, brew {}/{}, beans {}, cup {}, output {}, water {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        COFFEE_CAPACITY,
        state.cache,
        COFFEE_CACHE_MAX,
        state.brew_time,
        COFFEE_TICKS,
        shown(beans),
        shown(cup),
        shown(output),
        water,
    )
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// One server tick: `storeCoffee` first (beans → cache), then `brew()` against the one FE
/// buffer and the water tank. At 500 ticks the output cup is written and paid for.
fn tick_coffee(
    host: &mut dyn ServerHost,
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
    powered: bool,
) -> bool {
    let before = read_coffee(saved);
    let mut state = before.clone();

    let beans = items.get(SLOT_BEANS).and_then(Option::as_ref);
    if state.store(beans.is_some_and(|stack| stack.item().id(&*host) == BEANS))
        && let Some(stack) = items.get_mut(SLOT_BEANS).and_then(Option::take)
        && let Some(left) = stack.shrink(1)
    {
        items[SLOT_BEANS] = Some(left);
    }

    let has_cup = items
        .get(SLOT_CUP)
        .and_then(Option::as_ref)
        .is_some_and(|stack| stack.item().id(&*host) == CUP);
    let output_empty = items
        .get(SLOT_OUTPUT)
        .and_then(Option::as_ref)
        .is_none_or(|stack| stack.count() == 0);
    let step = state.tick(state.can_brew(has_cup, output_empty), powered);
    if step == Step::Finished {
        state.finish();
        if let Some(cup) = items.get_mut(SLOT_CUP).and_then(Option::take)
            && let Some(left) = cup.shrink(1)
        {
            items[SLOT_CUP] = Some(left);
        }
        if let Some(id) = Identifier::parse(COFFEE_CUP).ok()
            && let Some(key) = host.item_key(&id)
            && let Some(output) = ItemStack::new(key, 1)
        {
            items[SLOT_OUTPUT] = Some(output);
        }
    }
    // The ingredient slots are not ported; if a stack is put there it is left untouched.
    debug_assert!(items.len() >= SLOT_INGREDIENT_START);
    write_coffee(saved, &state);
    state != before
}

// ---------------------------------------------------------------------------
// The click
// ---------------------------------------------------------------------------

/// A right click inserts beans (slot 0), an empty cup (slot 1) or an ingredient (slot 3+) from
/// the hand, keeping the caller's own stack and paying for it first, as `press.rs` does. An
/// empty hand reads the status line; a refused item is never placed.
fn coffee_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != COFFEE_MACHINE {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    let id = held.item().id(&*host);
    let slot = if id == BEANS {
        Some(SLOT_BEANS)
    } else if id == CUP {
        Some(SLOT_CUP)
    } else {
        // The ingredient slots exist for parity; an item with no `coffee_ingredient` recipe
        // would be dead weight, so only a recognized additive could enter them. This slice
        // carries no additive recipes, so there is nothing to insert there.
        None
    };
    let Some(slot) = slot else {
        let line = format!("{id} has no use in the Coffee Machine");
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    insert_from_hand(host, level, pos, held, &hand, slot);
    Some(InteractionResult::Success)
}

/// Insert `held` into `slot`, keeping the caller's own stack (components included) and taking
/// the whole amount from the hand first so the slot never gains unpaid items.
fn insert_from_hand(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
    slot: usize,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        let limit = host.max_stack_size(held.item()).unwrap_or(DEFAULT_STACK);
        let existing = entity.item_slot(&*host, slot as u32).ok().flatten();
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
            .set_item_slot(&mut *host, tx, slot as u32, Some(after))
            .map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(inserted)
    })
    .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The Coffee Machine: it ticks, and a click fills one of its slots.
pub(crate) struct CoffeePart;

#[mod_api::horizon_part]
impl BlockPart for CoffeePart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        coffee_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        coffee_click(host, event.click, None)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CoffeePart {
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
        if event.entity.items.len() != COFFEE_SLOTS {
            event.entity.items.resize(COFFEE_SLOTS, None);
        }
        // Upstream `isRedstonePowered`: a neighbour signal at the machine, refreshed as the
        // neighbours change (`BlockContainerBase.updateRedstoneState`).
        let powered = crate::support::in_place_level(host)
            .is_some_and(|level| level.has_neighbor_signal(&*host, event.pos));
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_coffee(host, &mut saved, &mut event.entity.items, powered);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The item's Part: clamp an edited item's restored state on placement.
pub(crate) struct CoffeeItemPart;

#[mod_api::horizon_part]
impl ItemPart for CoffeeItemPart {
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
        if kind != COFFEE_MACHINE {
            return;
        }
        let mut saved = Tag::Compound(data);
        let current = read_coffee(&saved);
        let restored = restored_coffee_machine(
            current.energy,
            current.cache,
            &current.water_fluid,
            current.water_mb,
            current.brew_time as i32,
        );
        if restored != current {
            write_coffee(&mut saved, &restored);
            if let Tag::Compound(data) = saved {
                let _ = entity.replace_data(host, data);
            }
        }
    }
}

// ---------------------------------------------------------------------------
// The harness fill command (the real `horizon:fluids` insert, not a direct NBT write)
// ---------------------------------------------------------------------------

/// `/actuallyadditions fill <pos> <fluid> <amount>`: seed a block's tank through its declared
/// `horizon:fluids` capability, exactly as a bucket empty or a neighbour would. For the Coffee
/// Machine the offered fluid is `minecraft:water`, which the pin's `native_fluid_insert`
/// accepts; a mod-fluid offer would come back untouched (the Fermenting Barrel's blocker).
pub(crate) fn fill_block(
    host: &mut dyn ServerHost,
    pos: [i32; 3],
    fluid: &str,
    amount: i32,
) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return "no level".to_owned();
    };
    let Some(kind) = level.block(&*host, pos).map(|key| key.id(&*host)) else {
        return "no block".to_owned();
    };
    if kind != COFFEE_MACHINE {
        return format!(
            "{kind} at {},{},{} has no fill tank",
            pos[0], pos[1], pos[2]
        );
    }
    let Some(key) = host.fluid_key(fluid) else {
        return format!("unknown fluid {fluid}");
    };
    let resource = FluidResource::of(&FluidStack::new(key, 1));
    let want = u32::try_from(amount.max(0)).unwrap_or(0);
    let mut inserted = 0u32;
    for _ in 0..16 {
        if inserted >= want {
            break;
        }
        let took = host
            .transaction(|host, tx| -> Result<u32, ()> {
                let Some(tanks) = level.capability(host, &FLUIDS, pos, None) else {
                    return Ok(0);
                };
                Ok(tanks.insert(host, tx, 0, &resource, want - inserted))
            })
            .unwrap_or(0);
        if took == 0 {
            break;
        }
        inserted += took;
    }
    let line = crate::support::status_line(host, pos);
    format!(
        "filled {kind} at {},{},{}: {inserted} mB of {fluid}; {line}",
        pos[0], pos[1], pos[2]
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_coffee_machine_declares_eleven_slots_a_300k_fe_buffer_and_a_fill_only_water_tank() {
        let container = container();
        assert_eq!(container.slots, 11);
        assert_eq!(container.inputs, vec![0, 1, 3, 4, 5, 6, 7, 8, 9, 10]);
        assert_eq!(container.outputs, vec![2]);
        assert!(container.faces.iter().all(|face| face.len() == 10));
        let battery = battery();
        assert_eq!(battery.capacity, COFFEE_CAPACITY);
        assert_eq!(battery.max_insert, COFFEE_MAX_INSERT);
        assert_eq!(battery.max_extract, 0);
        let tanks = fluids();
        assert_eq!(tanks.tanks, vec![COFFEE_TANK_CAPACITY_MB]);
        assert_eq!(tanks.inputs, vec![0]);
        assert!(tanks.outputs.is_empty());
    }

    #[test]
    fn the_coffee_state_and_tank_read_back_from_its_compound() {
        let mut tag = Tag::Compound(Compound::new());
        let state = CoffeeMachine {
            energy: 21_000,
            cache: crate::runtime::COFFEE_CACHE_USE,
            water_fluid: "minecraft:water".to_owned(),
            water_mb: 1_000,
            brew_time: 12,
        };
        write_coffee(&mut tag, &state);
        assert_eq!(read_coffee(&tag), state);
        let line = line(
            [1, 100, 2],
            &state,
            Some((BEANS, 1)),
            Some((CUP, 1)),
            None,
            51,
        );
        assert!(line.contains("Coffee Machine at 1,100,2: 21000/300000 FE"));
        assert!(line.contains("cache 35/300"));
        assert!(line.contains("water minecraft:water x1000mB"));
        assert!(line.contains("t=51"));
    }
}
