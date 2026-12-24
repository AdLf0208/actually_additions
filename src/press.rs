//! The Canola Press (`actuallyadditions:canola_press`, slice 17 / 0.2.18).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityCanolaPress.java`, `BlockCanolaPress.java`,
//! `ContainerCanolaPress.java`, `PressingRecipe.java`, `recipe/pressing/canola.json`). One item
//! slot (0), one `CustomEnergyStorage(40000, 100, 0)` shared by the single press track, one
//! output-only tank of 2,000 mB, 35 FE per tick for 30 ticks, and the custom recipe type
//! `actuallyadditions:pressing` (item → fluid). The tank is drained through the pin's
//! `horizon:fluids` capability: `Registrar::block_fluids` declares it, and its contents live in
//! the block entity's saved compound under `fluids`, exactly as `industrialforegoing`'s fluid
//! laser base proved at this pin.
//!
//! Deviations, each recorded in `notes.md`: there is no GUI (the pin cannot show a single-player
//! mod screen), so a right click inserts the recipe input and `/actuallyadditions info` is the
//! readout; the press is not added to the generator's adjacency push (that list stays the
//! machines the earlier slices proved, and the harness charges the buffer through its real
//! capability); and a broken press does not carry its buffer/tank on its item (the break allowlist
//! lives in `support::on_block_drops` and covers only the earlier machines).

use std::sync::{Arc, Mutex, OnceLock};

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, HostTransaction,
    InteractionResult, ItemKey, ItemPart, ItemPlace, ItemResource, ItemStack, LevelRef, LevelSide,
    ModContainer, ModEnergyBuffer, ModFluidTanks, OnBlockPlacedByEvent, Registrar, ServerHost, Tag,
    Text,
};

use crate::runtime::{
    CANOLA_PRESS_CAPACITY, CANOLA_PRESS_MAX_INSERT, CANOLA_PRESS_TANK_CAPACITY_MB,
    CANOLA_PRESS_TICKS, CanolaPress, Json, Step, clamp_energy, restored_canola_press,
};

/// The press block (`ActuallyBlocks.CANOLA_PRESS`).
pub(crate) const PRESS: &str = "actuallyadditions:canola_press";
/// Its block entity type, qualified by the mod's namespace at registration.
const PRESS_ENTITY: &str = "canola_press_block_entity";
/// The custom recipe type (`PressingRecipe.NAME`).
const PRESSING: &str = "actuallyadditions:pressing";
/// The press's one slot.
const INPUT_SLOT: usize = 0;
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;

/// One decoded pressing recipe: an engine-resolved item ingredient, the output fluid id and the
/// millibuckets it adds.
#[derive(Clone, Debug)]
struct Rule {
    ingredient: mod_api::Ingredient,
    fluid: String,
    mb: i32,
}

/// The pressing table, decoded once per table identity so a `/reload` rebuilds it.
#[derive(Debug)]
struct Table {
    fingerprint: Vec<(String, String)>,
    rules: Vec<Rule>,
}

static TABLE: Mutex<Option<Arc<Table>>> = Mutex::new(None);

/// Drop the parsed table (a world opened or closed: its data packs are new).
pub(crate) fn reset_recipes() {
    *TABLE.lock().expect("the press recipe lock is held") = None;
}

/// Declare the press: its custom recipe type and fluid key, its block entity type and Part, one
/// input slot, one 40,000 FE buffer and one drain-only 2,000 mB tank on every face.
pub(crate) fn declare(r: &mut dyn Registrar) {
    // The carried `recipe/pressing/canola.json` declares this type; without a serializer the
    // game refuses the file at load, exactly as the crusher's `crushing` files once did. The
    // port reads the JSON itself, so the serializer only has to accept and keep the object.
    r.register_recipe_type(PRESSING);
    r.register_raw_recipe_serializer(PRESSING, PRESSING);
    // A tank-only fluid in this mod's namespace: 26.3 has no world fluid for it, but a declared
    // key is what lets the engine's `horizon:fluids` capability name what the tank holds.
    let _ = r.declare_fluid("canola_oil");

    let kind = r
        .block_entity_type(PRESS_ENTITY)
        .blocks(&["canola_press"])
        .build();
    let block = r.block_key(PRESS);
    r.block_container(&block, container());
    r.block_energy(&block, battery());
    r.block_fluids(&block, fluids());

    let item = r.item_key(PRESS);
    r.item_part(item, PressItemPart);
    let _ = PRESS_ITEM.set(item);

    if let Err(error) = r.block_entity_part(&kind, PressPart) {
        // There is no `context` here; a refusal is raised at load by the registrar itself.
        let _ = error;
    }
}

/// Resolved once in `register`: `block_drops` runs with a read-only host that cannot name an item.
static PRESS_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// The press's one slot: automation may feed the recipe input from every face; there is no output
/// slot (the product is a fluid in the tank).
#[must_use]
pub fn container() -> ModContainer {
    ModContainer {
        slots: 1,
        faces: std::array::from_fn(|_| vec![INPUT_SLOT]),
        inputs: vec![INPUT_SLOT],
        outputs: Vec::new(),
        menu: None,
        facing: None,
    }
}

/// Upstream's `CustomEnergyStorage(40000, 100, 0)`: takes 100 FE a call, gives none out.
#[must_use]
pub fn battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: CANOLA_PRESS_CAPACITY,
        max_insert: CANOLA_PRESS_MAX_INSERT,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
        facing: None,
    }
}

/// Upstream's `OutputOnlyFluidTank(2000)` shared to all six faces: a fill may not reach it and a
/// drain may take from tank 0. `ISharingFluidHandler` shares the tank with every neighbour.
#[must_use]
pub fn fluids() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![CANOLA_PRESS_TANK_CAPACITY_MB];
    tanks.faces = std::array::from_fn(|_| vec![0]);
    // No inputs: the tank is output-only, filled by the press itself.
    tanks.outputs = vec![0];
    tanks
}

// ---------------------------------------------------------------------------
// The saved state (FE/timer as ints, the tank in the engine's `fluids` list)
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
    (fluid, mb.clamp(0, CANOLA_PRESS_TANK_CAPACITY_MB))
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
        Tag::Int(mb.clamp(0, CANOLA_PRESS_TANK_CAPACITY_MB)),
    );
    if let Tag::Compound(nbt) = saved {
        nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
    }
}

/// The Canola Press a saved compound holds.
pub(crate) fn read_press(saved: &Tag) -> CanolaPress {
    let (fluid, mb) = read_tank(saved);
    CanolaPress {
        energy: clamp_energy(int(saved, "energy"), CANOLA_PRESS_CAPACITY),
        progress: int(saved, "progress").max(0) as u32,
        fluid,
        mb,
    }
}

/// Write the press back into a saved compound.
pub(crate) fn write_press(saved: &mut Tag, state: &CanolaPress) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "progress", state.progress as i32);
    write_tank(saved, &state.fluid, state.mb);
}

/// The report line the harness parses: `tank` is read back from the capability's own compound.
pub(crate) fn line(
    pos: [i32; 3],
    state: &CanolaPress,
    input: Option<(&str, u32)>,
    t: i64,
) -> String {
    let input = match input {
        Some((item, count)) => format!("{item} x{count}"),
        None => "empty".to_owned(),
    };
    let tank = if state.mb <= 0 {
        "empty".to_owned()
    } else {
        format!("{} x{}mB", state.fluid, state.mb)
    };
    format!(
        "Canola Press at {},{},{}: {}/{} FE (progress {}/{}, input {}, tank {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        CANOLA_PRESS_CAPACITY,
        state.progress,
        CANOLA_PRESS_TICKS,
        input,
        tank,
    )
}

// ---------------------------------------------------------------------------
// The recipe table
// ---------------------------------------------------------------------------

/// The pressing table, decoded once per table identity.
fn recipes(host: &dyn mod_api::Host) -> Arc<Table> {
    let listed = host.recipes_of_type(PRESSING);
    let fingerprint: Vec<(String, String)> = listed
        .iter()
        .map(|recipe| (recipe.id.clone(), recipe.json.to_string()))
        .collect();
    if let Ok(cached) = TABLE.lock()
        && let Some(table) = cached.as_ref()
        && table.fingerprint == fingerprint
    {
        return Arc::clone(table);
    }
    let mut rules = Vec::new();
    for recipe in listed.iter() {
        if let Some(rule) = one(host, &recipe.json.to_string()) {
            rules.push(rule);
        }
    }
    let table = Arc::new(Table { fingerprint, rules });
    if let Ok(mut cached) = TABLE.lock() {
        *cached = Some(Arc::clone(&table));
    }
    table
}

/// One `actuallyadditions:pressing` file (`{ingredient:{item}, fluid:{id,amount}}`). A file whose
// item or fluid this world does not know could never run, so it is left out.
fn one(host: &dyn mod_api::Host, text: &str) -> Option<Rule> {
    let parsed = Json::parse(text)?;
    let ingredient_id = parsed.get("ingredient")?.get("item")?.as_str()?.to_owned();
    let fluid = parsed.get("fluid")?;
    let fluid_id = fluid.get("id")?.as_str()?.to_owned();
    let mb = i32::try_from(fluid.get("amount")?.as_i64()?).ok()?;
    if mb <= 0 {
        return None;
    }
    // Resolve both ids against this world, so a stale recipe cannot feed a press forever.
    // `recipe_ingredient` takes *recipe-file JSON text*, not a bare id: an item key must be
    // JSON-quoted, exactly as the crusher's `Json::String::to_string()` supplies it.
    host.fluid_key(&fluid_id)?;
    let ingredient = host
        .recipe_ingredient(&Json::String(ingredient_id).to_string())
        .ok()
        .flatten()?;
    Some(Rule {
        ingredient,
        fluid: fluid_id,
        mb,
    })
}

/// The first pressing recipe whose ingredient matches the stack (upstream's `.findFirst()`).
fn find(host: &dyn mod_api::Host, input: &ItemStack) -> Option<Rule> {
    recipes(host)
        .rules
        .iter()
        .find(|rule| rule.ingredient.test(host, input))
        .cloned()
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// One server tick: recipe and tank room are decided first (`serverTick:108-125`), then the
/// 30-tick/35-FE state advances. A finished operation shrinks the input by one and adds the
/// recipe's fluid to the tank.
fn tick_press(host: &mut dyn ServerHost, saved: &mut Tag, items: &mut [Option<ItemStack>]) -> bool {
    let before = read_press(saved);
    let mut state = before.clone();
    let recipe = items
        .get(INPUT_SLOT)
        .and_then(Option::as_ref)
        .and_then(|stack| find(&*host, stack));
    let same_fluid = |rule: &Rule| {
        state.mb == 0 || state.fluid == "minecraft:empty" || state.fluid == rule.fluid
    };
    let room = |rule: &Rule| state.mb.saturating_add(rule.mb) <= CANOLA_PRESS_TANK_CAPACITY_MB;
    let can_work = recipe
        .as_ref()
        .is_some_and(|rule| same_fluid(rule) && room(rule));
    let step = state.tick(can_work);
    if step == Step::Finished
        && let Some(rule) = recipe
    {
        if state.mb == 0 || state.fluid == "minecraft:empty" {
            state.fluid = rule.fluid;
        }
        state.mb = state.mb.saturating_add(rule.mb);
        let Some(stack) = items.get_mut(INPUT_SLOT).and_then(Option::take) else {
            return false;
        };
        if let Some(left) = stack.shrink(1) {
            items[INPUT_SLOT] = Some(left);
        }
    }
    write_press(saved, &state);
    state != before
}

// ---------------------------------------------------------------------------
// The click
// ---------------------------------------------------------------------------

/// A right click on the press inserts a matching item into slot 0; an empty hand reads the status.
/// The click is always claimed, so the furnace template never opens its own menu and a refused
/// item is never placed. This mirrors `support::machine_click`'s component-safe hand extraction.
fn press_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != PRESS {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    if find(&*host, held).is_none() {
        let line = format!("{} has no pressing recipe", held.item().id(&*host));
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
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

/// Insert `held` into slot 0, keeping the caller's own stack (components included) and taking the
/// whole amount from the hand first so the slot never gains items that were not paid for.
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

/// The press: it ticks, and a click puts a matching item in its slot.
pub(crate) struct PressPart;

#[mod_api::horizon_part]
impl BlockPart for PressPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        press_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        press_click(host, event.click, None)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PressPart {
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
        if event.entity.items.len() != 1 {
            event.entity.items.resize(1, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_press(host, &mut saved, &mut event.entity.items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The press item's Part: clamp the buffer, timer and tank an edited item tries to restore.
pub(crate) struct PressItemPart;

#[mod_api::horizon_part]
impl ItemPart for PressItemPart {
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
        if kind != PRESS {
            return;
        }
        let mut saved = Tag::Compound(data);
        let current = read_press(&saved);
        let restored = restored_canola_press(
            current.energy,
            current.progress as i32,
            &current.fluid,
            current.mb,
        );
        if restored != current {
            write_press(&mut saved, &restored);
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
    fn the_press_declares_one_input_slot_a_40000_fe_buffer_and_a_drain_only_tank() {
        let container = container();
        assert_eq!(container.slots, 1);
        assert_eq!(container.inputs, vec![INPUT_SLOT]);
        assert!(container.outputs.is_empty());
        assert!(container.faces.iter().all(|face| face == &vec![0]));
        let battery = battery();
        assert_eq!(battery.capacity, CANOLA_PRESS_CAPACITY);
        assert_eq!(battery.max_insert, CANOLA_PRESS_MAX_INSERT);
        assert_eq!(battery.max_extract, 0);
        let tanks = fluids();
        assert_eq!(tanks.tanks, vec![CANOLA_PRESS_TANK_CAPACITY_MB]);
        assert!(tanks.inputs.is_empty());
        assert_eq!(tanks.outputs, vec![0]);
    }

    #[test]
    fn the_press_state_and_tank_read_back_from_its_compound() {
        let saved = Compound::new();
        let state = CanolaPress {
            energy: 21_000,
            progress: 12,
            fluid: "actuallyadditions:canola_oil".to_owned(),
            mb: 160,
        };
        let mut tag = Tag::Compound(saved);
        write_press(&mut tag, &state);
        assert_eq!(read_press(&tag), state);
        let line = line(
            [1, 100, 2],
            &state,
            Some(("actuallyadditions:canola", 1)),
            51,
        );
        assert!(line.contains("Canola Press at 1,100,2: 21000/40000 FE"));
        assert!(line.contains("tank actuallyadditions:canola_oil x160mB"));
        assert!(line.contains("t=51"));
    }
}
