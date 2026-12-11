//! The Empowerer (`actuallyadditions:empowerer`, slice 19 / 0.2.20).
//!
//! Read from `cd9d9c63` (`TileEntityEmpowerer.java`, `EmpowererRecipe.java`,
//! `EmpoweringRecipeGenerator.java`, `BlockDisplayStand.java`). One slot (the base item), **no**
//! energy buffer of its own: a matched recipe is paid for by the four `TileEntityDisplayStand`s
//! three blocks away down the four horizontal directions, each of which holds one modifier item
//! and a `CustomEnergyStorage(80000, 1000, 0)`. Every working tick each stand pays
//! `energy_per_stand / time` FE (integer division), and when the timer reaches `time` the base is
//! replaced by the output and **every** stand loses one modifier.
//!
//! The neighbour read is the gate this slice had to answer first. The pin exposes
//! `BlockEntitiesHost::block_entity(level, pos)` and `BlockEntityRef::data` (both `WorldOnly`), and
//! the port already resolves block entities and reads their saved compounds in `support::on_block_drops`;
//! the evidence is `evidence/actuallyadditions/repin-11cd443/gate-empowerer-stands.log`.
//!
//! Deviations, recorded in `notes.md`: there is no GUI (a right click inserts the base and the rig
//! gives the blocks); the Display Stand is not carried as its own block, so a stand is the
//! Empowerer's own block placed three blocks out and kept chained — the four stands are read from
//! their saved compounds, which is exactly the surface upstream reads. The stand's item display and
//! its timer-driven `IDisplayStandItem` behaviour are not ported.

use std::sync::Mutex;

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockPart, Compound, Host, HostTransaction,
    Ingredient, InteractionResult, ItemPart, ItemPlace, ItemResource, ItemStack, LevelRef,
    LevelSide, ModContainer, ModEnergyBuffer, OnBlockPlacedByEvent, Registrar, ServerHost, Tag,
    Text,
};

use crate::runtime::{
    DISPLAY_STAND_CAPACITY, DISPLAY_STAND_MAX_INSERT, EmpowerStep, Empowerer, EmpoweringRecipe,
    carried_empowering_recipes, empowerer_stand_offsets, restored_empowerer,
};

/// The Empowerer block (`ActuallyBlocks.EMPOWERER`).
pub(crate) const EMPOWERER: &str = "actuallyadditions:empowerer";
/// Its block entity type, qualified by the mod's namespace at registration.
const EMPOWERER_ENTITY: &str = "empowerer_block_entity";
/// `TileEntityEmpowerer`'s one slot: the base item.
const SLOT_BASE: usize = 0;
/// Upstream's `super(..., 1)`.
const EMPOWERER_SLOTS: usize = 1;
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;
/// The stand's saved energy key. Upstream's `CustomEnergyStorage.writeToNBT` writes `Energy`,
/// but in this port a stand is our own block whose FE is the declared `horizon:energy`
/// capability, and that buffer's amount is the saved compound's int `energy` (as on every
/// other machine here). Reading `Energy` would always see 0 after a charge, so an empowered
/// recipe could never start in game.
const STAND_ENERGY: &str = "energy";

/// Declare the Empowerer: its block entity type and Part, one slot, and the stand's energy buffer
/// (**not** the machine's own — upstream's Empowerer has none).
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(EMPOWERER_ENTITY)
        .blocks(&["empowerer"])
        .build();
    let block = r.block_key(EMPOWERER);
    r.block_container(&block, container());
    // A stand three blocks out is this same block, so the energy declaration is what a
    // neighbouring tank charges. Upstream's Empowerer itself holds no FE.
    r.block_energy(&block, stand_battery());

    let item = r.item_key(EMPOWERER);
    r.item_part(item, EmpowererItemPart);

    if let Err(error) = r.block_entity_part(&kind, EmpowererPart) {
        let _ = error;
    }
}

/// One slot, no outputs: the base item is consumed by the recipe, never extracted by automation.
#[must_use]
pub fn container() -> ModContainer {
    ModContainer {
        slots: EMPOWERER_SLOTS,
        faces: std::array::from_fn(|_| vec![SLOT_BASE]),
        inputs: vec![SLOT_BASE],
        outputs: Vec::new(),
        menu: None,
    }
}

/// `TileEntityDisplayStand`'s own `CustomEnergyStorage(80000, 1000, 0)`.
#[must_use]
pub fn stand_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: DISPLAY_STAND_CAPACITY,
        max_insert: DISPLAY_STAND_MAX_INSERT,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

// ---------------------------------------------------------------------------
// The saved state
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

/// The Empowerer a saved compound holds. Upstream saves `ProcessTime` only; the base item is the
/// container's slot 0 and the recipe is re-matched from the four stands on the first tick.
pub(crate) fn read_empowerer(saved: &Tag) -> Empowerer {
    let mut state = restored_empowerer(int(saved, "process_time"));
    state.current_recipe = match saved.get("process_recipe") {
        Some(Tag::String(name)) if !name.to_string_lossy().is_empty() => {
            Some(name.to_string_lossy())
        }
        _ => None,
    };
    state
}

/// Write the machine back into a saved compound.
pub(crate) fn write_empowerer(saved: &mut Tag, state: &Empowerer) {
    set_int(saved, "process_time", state.process_time as i32);
    if let Tag::Compound(nbt) = saved {
        nbt.insert(
            "process_recipe".into(),
            Tag::String(
                state
                    .current_recipe
                    .clone()
                    .unwrap_or_default()
                    .as_str()
                    .into(),
            ),
        );
    }
}

/// The report line the harness parses. `stands` is each of the four stands' `(item, energy)` in
/// direction order; `None` means the position holds no empowerer block entity.
#[must_use]
pub fn line(
    pos: [i32; 3],
    state: &Empowerer,
    base: Option<(&str, u32)>,
    stands: [Option<Option<String>>; 4],
    recipe: Option<&EmpoweringRecipe>,
    t: i64,
) -> String {
    let shown = |slot: Option<(&str, u32)>| match slot {
        Some((item, count)) => format!("{item} x{count}"),
        None => "empty".to_owned(),
    };
    let stands = stands.each_ref().map(|stand| match stand {
        Some(Some(item)) => item.clone(),
        Some(None) => "empty".to_owned(),
        None => "missing".to_owned(),
    });
    let (recipe_name, time, share) = match recipe {
        Some(recipe) => (
            recipe.output.as_str(),
            recipe.time,
            recipe.energy_per_tick(),
        ),
        None => ("none", 0, 0),
    };
    format!(
        "Empowerer at {},{},{}: {}, progress {}/{}, recipe {recipe_name}, stands [{}, {}, {}, {}], share {share} FE, t={t}",
        pos[0],
        pos[1],
        pos[2],
        shown(base),
        state.process_time,
        time,
        stands[0],
        stands[1],
        stands[2],
        stands[3],
    )
}

// ---------------------------------------------------------------------------
// The four stands
// ---------------------------------------------------------------------------

/// What one stand position holds.
#[derive(Clone, Debug, Default)]
struct Stand {
    /// `true` when the position holds an empowerer block entity (upstream's `instanceof` check).
    present: bool,
    item: Option<String>,
    /// The stand's own stack, kept for the recipe lookup's `Ingredient.test` (a `#tag`
    /// modifier accepts by membership, which a bare id cannot express).
    stack: Option<ItemStack>,
    energy: i32,
}

/// Read the four stands three blocks out. A position with no empowerer block entity anywhere makes
/// the whole machine idle, exactly as `getNearbyStands` returns `null` for one missing stand.
fn read_stands(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> [Stand; 4] {
    let offsets = empowerer_stand_offsets();
    let mut stands: [Stand; 4] = Default::default();
    for (index, offset) in offsets.iter().enumerate() {
        let at = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
        let Some(entity) = host.block_entity(level, at) else {
            continue;
        };
        let kind = entity
            .kind(&*host)
            .map(|key| key.id(&*host))
            .unwrap_or_default();
        // Only our own empowerer block stands in for a display stand this package does not ship.
        if !kind.ends_with(EMPOWERER_ENTITY) && !kind.ends_with("empowerer_block_entity") {
            continue;
        }
        let Some(saved) = entity.data(&*host) else {
            continue;
        };
        let saved = Tag::Compound(saved);
        let stack = entity.item_slot(&*host, SLOT_BASE as u32).ok().flatten();
        stands[index] = Stand {
            present: true,
            item: stack.as_ref().map(|stack| stack.item().id(&*host)),
            stack,
            energy: int(&saved, STAND_ENERGY).clamp(0, DISPLAY_STAND_CAPACITY),
        };
    }
    stands
}

/// Drain `amount` FE from the stand at `at`, through its saved compound.
fn drain_stand(host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3], amount: i32) {
    if amount <= 0 {
        return;
    }
    let Some(entity) = host.block_entity(level, at) else {
        return;
    };
    let Some(saved) = entity.data(&*host) else {
        return;
    };
    let current = int(&Tag::Compound(saved), STAND_ENERGY).clamp(0, DISPLAY_STAND_CAPACITY);
    let left = (current - amount).max(0);
    let mut patch = Compound::new();
    patch.insert(STAND_ENERGY.into(), Tag::Int(left));
    let _ = entity.merge_data(host, patch);
}

// ---------------------------------------------------------------------------
// The recipe lookup
// ---------------------------------------------------------------------------

/// The four stands' items as the readout shows them, in direction order. `None` for a position
/// that holds no empowerer block entity, `Some(None)` for one with an empty slot.
pub(crate) fn stand_readout(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
) -> [Option<Option<String>>; 4] {
    let stands = read_stands(host, level, pos);
    std::array::from_fn(|index| {
        if !stands[index].present {
            return None;
        }
        Some(stands[index].item.clone())
    })
}

/// The recipe the machine's base and four stands match, for the readout.
pub(crate) fn matching_public(
    host: &dyn Host,
    base: Option<&str>,
    stands: &[Option<Option<String>>; 4],
) -> Option<EmpoweringRecipe> {
    let base = base?;
    let mut owned: [Stand; 4] = Default::default();
    for (index, stand) in stands.iter().enumerate() {
        let Some(entry) = stand else { return None };
        owned[index] = Stand {
            present: true,
            item: entry.clone(),
            stack: None,
            energy: 0,
        };
    }
    matching(host, base, &owned)
}

/// Pick the recipe whose base and four stands match, in the table's own order (upstream walks
/// `getAllRecipesFor` and takes the first match). A modifier accepts a stand when one of its
/// host-resolved ingredients tests the stand's own stack — upstream's modifiers are
/// `Ingredient`s, so `#c:dyes/red` accepts a red dye (by tag membership, the crusher's route
/// in `support`), where comparing the tag's name against the item id never matches.
fn matching(host: &dyn Host, base: &str, stands: &[Stand; 4]) -> Option<EmpoweringRecipe> {
    let ids: [Option<&str>; 4] = std::array::from_fn(|i| stands[i].item.as_deref());
    for resolved in resolved_recipes(host) {
        let accepts = |modifier: usize, stand_index: usize, id: &str| {
            let ingredients = &resolved.modifiers[modifier];
            match &stands[stand_index].stack {
                // The tick path tests the stand's own stack (predicates included).
                Some(stack) => ingredients
                    .iter()
                    .any(|ingredient| ingredient.test(host, stack)),
                // The readout path carries only item ids: the ingredient's candidate set
                // (`items`, expanded at parse time) is the same membership for plain
                // item/tag ingredients like the carried rows.
                None => ingredients
                    .iter()
                    .any(|ingredient| ingredient.items.contains(id)),
            }
        };
        if resolved.recipe.matches_accepting(base, &ids, &accepts) {
            return Some(resolved.recipe);
        }
    }
    None
}

/// One carried recipe with each modifier entry resolved to a host ingredient.
#[derive(Clone)]
struct ResolvedRecipe {
    recipe: EmpoweringRecipe,
    modifiers: Vec<Vec<Ingredient>>,
}

/// The carried recipes' modifiers resolved once per world load and cached (the crusher
/// cache's shape): `recipe_ingredient` parses the pin's ingredient JSON, `test` runs per tick.
static RESOLVED_RECIPES: Mutex<Option<Vec<ResolvedRecipe>>> = Mutex::new(None);

fn resolved_recipes(host: &dyn Host) -> Vec<ResolvedRecipe> {
    let mut cache = RESOLVED_RECIPES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if cache.is_none() {
        let resolved = carried_empowering_recipes()
            .into_iter()
            .map(|recipe| {
                let modifiers = recipe
                    .modifiers
                    .iter()
                    .map(|modifier| {
                        modifier
                            .iter()
                            .filter_map(|entry| ingredient_for(host, entry))
                            .collect()
                    })
                    .collect();
                ResolvedRecipe { recipe, modifiers }
            })
            .collect();
        *cache = Some(resolved);
    }
    cache
        .as_ref()
        .expect("the resolved recipe cache was just filled")
        .clone()
}

/// One modifier entry as the pin's ingredient spec reads it: the quoted entry itself,
/// `"#tag"` for a tag and `"item:id"` for an item — the form the crusher and laser lookups
/// hand `recipe_ingredient` (`support::find_recipe`), whose tag ingredients resolve and
/// test in game. An entry the host cannot resolve resolves to nothing (matches nothing).
fn ingredient_for(host: &dyn Host, entry: &str) -> Option<Ingredient> {
    host.recipe_ingredient(&format!("{entry:?}")).ok().flatten()
}

/// Drop the resolved table (a world opened or closed: its tag data is new).
pub(crate) fn reset_recipes() {
    *RESOLVED_RECIPES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// One server tick: match, check every stand can pay, drain, and finish.
fn tick_empowerer(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let before = read_empowerer(saved);
    let mut state = before.clone();
    state.base = items
        .first()
        .and_then(Option::as_ref)
        .map(|stack| stack.item().id(&*host));

    let stands = read_stands(host, level, pos);
    let all_present = stands.iter().all(|stand| stand.present);
    let recipe = state
        .base
        .as_deref()
        .filter(|_| all_present)
        .and_then(|base| matching(&*host, base, &stands));

    // The stands' `(item, energy)` as the rule wants them.
    let pairs: [(Option<String>, i32); 4] =
        std::array::from_fn(|i| (stands[i].item.clone(), stands[i].energy));
    let mut pay = [false; 4];
    let step = state.tick(recipe.as_ref(), &pairs, &mut pay);

    // The output stack first: a finish whose output item cannot be created (not carried)
    // must not drain or consume the stands for nothing.
    let output_stack = if step == EmpowerStep::Finished {
        recipe.as_ref().and_then(|recipe| {
            let count = u32::try_from(recipe.output_count.max(1)).unwrap_or(1);
            mod_api::Identifier::parse(&recipe.output)
                .ok()
                .and_then(|id| host.item_key(&id))
                .and_then(|key| ItemStack::new(key, count))
        })
    } else {
        None
    };
    if step == EmpowerStep::Finished && output_stack.is_none() {
        write_empowerer(saved, &state);
        return state != before;
    }

    if step == EmpowerStep::Working || step == EmpowerStep::Finished {
        let Some(recipe) = recipe.as_ref() else {
            debug_assert!(false, "a working step needs a recipe");
            return false;
        };
        let share = recipe.energy_per_tick();
        let offsets = empowerer_stand_offsets();
        for (index, can_pay) in pay.iter().enumerate() {
            if !*can_pay {
                continue;
            }
            let offset = offsets[index];
            drain_stand(
                host,
                level,
                [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]],
                share,
            );
            if step == EmpowerStep::Finished {
                consume_stand_item(
                    host,
                    level,
                    [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]],
                );
            }
        }
    }

    if step == EmpowerStep::Finished
        && let Some(output) = output_stack
    {
        items[SLOT_BASE] = Some(output);
    }

    write_empowerer(saved, &state);
    state != before
}

/// Shrink the stand's one modifier by one (upstream `stand.inv.getStackInSlot(0).shrink(1)`).
fn consume_stand_item(host: &mut dyn ServerHost, level: LevelRef, at: [i32; 3]) {
    let Some(entity) = host.block_entity(level, at) else {
        return;
    };
    let Ok(existing) = entity.item_slot(&*host, SLOT_BASE as u32) else {
        return;
    };
    let Some(stack) = existing else {
        return;
    };
    let after = stack.shrink(1);
    let _ = host.transaction(|host, tx| -> Result<(), ()> {
        entity
            .set_item_slot(host, tx, SLOT_BASE as u32, after)
            .map_err(|_| ())?;
        Ok(())
    });
    let _ = entity.set_changed(host);
}

// ---------------------------------------------------------------------------
// The click
// ---------------------------------------------------------------------------

/// A right click puts the base item into the one slot, keeping the caller's own stack and taking
/// the whole amount from the hand first. An empty hand reads the status line.
fn empowerer_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != EMPOWERER {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    // Upstream's Display Stand is a plain one-slot container (`IAcceptor` allows any stack), and
    // the Empowerer's own accepter is `!automation || isPossibleInput`. A right click by a player
    // therefore places whatever they hold: the base on the machine, a modifier on a stand. The
    // recipe decides what the four of them make, so no click is refused here.
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    insert_from_hand(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

/// Insert `held` into the base slot, keeping the caller's own stack and taking the whole amount
/// from the hand first so the slot never gains unpaid items. Upstream's `getMaxStackSize` is 1.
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
            .min(1);
        let existing = entity.item_slot(&*host, SLOT_BASE as u32).ok().flatten();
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
            .set_item_slot(&mut *host, tx, SLOT_BASE as u32, Some(after))
            .map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(inserted)
    })
    .unwrap_or(0)
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The Empowerer: it ticks, and a click fills its one slot.
pub(crate) struct EmpowererPart;

#[mod_api::horizon_part]
impl BlockPart for EmpowererPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        empowerer_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        empowerer_click(host, event.click, None)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for EmpowererPart {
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
        if event.entity.items.len() != EMPOWERER_SLOTS {
            event.entity.items.resize(EMPOWERER_SLOTS, None);
        }
        let Some(level) = host.level(host.dimension()) else {
            return;
        };
        let pos = event.pos;
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_empowerer(host, level, pos, &mut saved, &mut event.entity.items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The item's Part: clamp an edited item's restored timer on placement.
pub(crate) struct EmpowererItemPart;

#[mod_api::horizon_part]
impl ItemPart for EmpowererItemPart {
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
        if kind != EMPOWERER {
            return;
        }
        let mut saved = Tag::Compound(data);
        let current = read_empowerer(&saved);
        let restored = restored_empowerer(current.process_time as i32);
        write_empowerer(&mut saved, &restored);
        let Tag::Compound(nbt) = saved else {
            return;
        };
        let _ = entity.replace_data(host, nbt);
        let _ = entity.set_changed(host);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_empowerer_has_one_base_slot_and_no_output() {
        let container = container();
        assert_eq!(container.slots, 1, "upstream's super(..., 1)");
        assert_eq!(container.inputs, vec![SLOT_BASE]);
        assert!(
            container.outputs.is_empty(),
            "the base is consumed, never extracted"
        );
        assert_eq!(
            container.faces[0],
            vec![SLOT_BASE],
            "every face feeds the one slot, as upstream's IAcceptor does"
        );
    }

    #[test]
    fn the_empowerer_declares_the_stands_storage_and_not_its_own() {
        let battery = stand_battery();
        assert_eq!(
            battery.capacity, 80_000,
            "CustomEnergyStorage(80000, 1000, 0)"
        );
        assert_eq!(battery.max_insert, 1_000);
        assert_eq!(battery.max_extract, 0, "a stand gives no FE back");
        assert_eq!(battery.insert_faces, [true; 6], "every face takes FE");
        assert_eq!(battery.extract_faces, [false; 6], "no face gives FE");
    }

    #[test]
    fn the_empowerers_state_reads_back_from_its_compound() {
        let mut saved = Tag::Compound(Compound::new());
        let state = Empowerer {
            base: None,
            process_time: 23,
            current_recipe: Some("actuallyadditions:empowered_restonia_crystal".to_owned()),
        };
        write_empowerer(&mut saved, &state);
        let back = read_empowerer(&saved);
        assert_eq!(back.process_time, 23, "the timer survives a save");
        assert_eq!(
            back.current_recipe.as_deref(),
            Some("actuallyadditions:empowered_restonia_crystal"),
            "the synced recipe id survives"
        );
    }

    #[test]
    fn a_charged_stands_fe_reads_back_under_the_capability_key() {
        // The declared `horizon:energy` buffer stores its amount as the saved compound's
        // int `energy`; the stand reader must look there, not at upstream's Java `Energy`.
        let mut saved = Tag::Compound(Compound::new());
        set_int(&mut saved, "energy", 8_000);
        assert_eq!(
            int(&saved, STAND_ENERGY),
            8_000,
            "FE inserted through the energy capability is the FE the tick can spend"
        );
        assert_eq!(STAND_ENERGY, "energy");
    }

    #[test]
    fn the_empowerers_line_names_every_stand_and_the_share() {
        let state = Empowerer {
            base: Some("actuallyadditions:restonia_crystal".to_owned()),
            process_time: 12,
            current_recipe: None,
        };
        let stands: [Option<Option<String>>; 4] = [
            Some(Some("minecraft:brick".to_owned())),
            Some(None),
            None,
            Some(Some("minecraft:nether_brick".to_owned())),
        ];
        let recipe = carried_empowering_recipes().into_iter().next();
        let text = line(
            [0, 100, 0],
            &state,
            Some(("actuallyadditions:restonia_crystal", 1)),
            stands,
            recipe.as_ref(),
            42,
        );
        assert!(text.contains("Empowerer at 0,100,0"), "{text}");
        assert!(
            text.contains("minecraft:brick"),
            "a filled stand is shown: {text}"
        );
        assert!(text.contains("empty"), "an empty stand is shown: {text}");
        assert!(text.contains("missing"), "a missing stand is shown: {text}");
        assert!(
            text.contains("share 100 FE"),
            "the per-tick share is shown: {text}"
        );
    }
}
