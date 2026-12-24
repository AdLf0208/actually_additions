//! The Farmer (`actuallyadditions:farmer`, slice 31 / 0.2.33) — the minimal wheat subset.
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityFarmer.java`, `BlockFarmer.java`,
//! `DefaultFarmerBehavior.java`, `ContainerFarmer.java`, the jar's blockstate, models, textures,
//! loot table and recipes, and `CommonConfig`'s farmer defaults). Twelve slots and a
//! 100,000 FE buffer (1,000 a call in, nothing out): while unpowered and charged its
//! `waitTime` counts down (reload 5, a cell check every sixth tick) over a hinge area in
//! front of it — centre `radius + 1` cells along its horizontal facing, walked from the
//! centre outward in raster order — harvesting mature crops into its output side
//! (slots 6..12) at 250 FE a crop, routing seed drops to its seed side (slots 0..6) when
//! they fit there, and planting seeds from that side at 350 FE a seed (700 FE stored
//! required, plus another 350 to till dirt or grass first). A held compass cycles the
//! saved area (9 -> 1 -> +2 .., cursor reset). There is no pulse mode on this tile: a
//! neighbour signal only freezes the walk.
//!
//! The gate at pin `11cd443` (gate log in the evidence dir): the harvest rides the pin's
//! one-roll route — `LevelRef::block_drops` with no tool is upstream's
//! `state.getDrops(TOOL=EMPTY)` roll, `LevelRef::remove_block` is its
//! `setBlockAndUpdate(AIR)` after the drops are inserted, so the previewed stacks are the
//! harvested stacks exactly (no second loot roll, no spawned leftovers in a loaded rig);
//! planting rides the placer's `block_state_default` + `set_block` route behind a manual
//! farmland check; tilling is a `set_block` of the farmland default state. The walk, its
//! FE costs and the slot routing are the pure rules in `runtime` (`Farmer`,
//! `farmer_harvest`, `farmer_plant`, `farmer_seed_slot`).
//!
//! Deviations, each recorded in `notes.md`: only the default (wheat) behaviour is ported —
//! cactus, sugar cane, melon/pumpkin and nether wart behaviours and foreign
//! `IFarmerBehavior` registrations are not (minimal subset); the wait and walk cursor are
//! saved in the block entity compound (upstream's wait is sync-only and its cursor saves
//! only in the block save, so a reloaded farmer resumes here and restarts upstream);
//! planting puts the wheat block at its default state (upstream's special-plantable route
//! does the same for a `BlockItem` crop); `dirt_path` under a cell is not tilled (dirt and
//! grass block only). There is no GUI (`blocked(no-single-player-mod-screen)`): a right
//! click inserts, a held compass cycles the area, an empty hand reads the status, and
//! `/actuallyadditions take` is the harness slot route. A broken farmer keeps only its FE
//! on its item (upstream's loot copies its `actuallyadditions:energy` component; the
//! restored clamp is unit-tested). Its own craft keys `enori_crystal_block`, which this
//! package does not ship, so it is not carried.

use std::sync::OnceLock;

use mod_api::{
    self, BlockClick, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent,
    BlockEntityTickReply, BlockEntityTicksEvent, BlockKey, BlockPart, BlockUpdateFlags, Compound,
    Host, HostBlockStates, HostTransaction, InteractionResult, ItemPart, ItemPlace, ItemResource,
    ItemStack, LevelHost, LevelRef, LevelSide, ModContainer, ModEnergyBuffer, OnBlockPlacedByEvent,
    Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    FARMER_CAPACITY, FARMER_MAX_INSERT, Farmer, FarmerBelow, clamp_energy, farmer_harvest,
    farmer_harvestable, farmer_horizontal_facing, farmer_is_seed, farmer_plant, farmer_seed_slot,
    inventory_fill_signal, restored_farmer,
};

/// The farmer block (`ActuallyBlocks.FARMER`, "Farmer").
pub(crate) const FARMER: &str = "actuallyadditions:farmer";
/// Its block entity type, qualified by the mod's namespace at registration.
const FARMER_ENTITY: &str = "farmer_block_entity";
/// `TileEntityFarmer`'s twelve slots: seeds 0..6, output 6..12 (`:62`, acceptor/remover `:177-184`).
const SLOTS: usize = 12;
const SEED_SLOTS: usize = 6;
/// Upstream's `farmerConfigureItem` default (`CommonConfig.Other`, the click that cycles the
/// area — `BlockFarmer.java:62`).
const FARMER_CONFIGURATOR: &str = "minecraft:compass";
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;
/// The crop this subset grows, and the ground it survives on.
const WHEAT: &str = "minecraft:wheat";
const FARMLAND: &str = "minecraft:farmland";

/// Resolved once in `register`: the wheat and farmland blocks planting and tilling set.
static WHEAT_BLOCK: OnceLock<BlockKey> = OnceLock::new();
static FARMLAND_BLOCK: OnceLock<BlockKey> = OnceLock::new();

/// Declare it: a block entity type and Part, the split automation container (seeds in,
/// output out), the 100,000 FE buffer (1,000 a call in, nothing out, every face —
/// upstream's `CustomEnergyStorage(100000, 1000, 0)`), the placed-clamp Part on its item,
/// and the wheat/farmland blocks resolved for planting and tilling.
pub(crate) fn declare(r: &mut dyn Registrar) {
    let kind = r
        .block_entity_type(FARMER_ENTITY)
        .blocks(&["farmer"])
        .build();
    let block = r.block_key(FARMER);
    r.block_container(&block, farmer_container());
    r.block_energy(&block, farmer_battery());
    let item = r.item_key(FARMER);
    r.item_part(item, FarmerItemPart);
    crate::support::note_farmer_item(item);
    let _ = WHEAT_BLOCK.set(r.block_key(WHEAT));
    let _ = FARMLAND_BLOCK.set(r.block_key(FARMLAND));
    if let Err(error) = r.block_entity_part(&kind, FarmerPart) {
        let _ = error;
    }
}

/// The farmer's twelve slots: automation inserts only into the seed side and takes only
/// from the output side (`getAcceptor`/`getRemover` with `automation`), every face.
#[must_use]
pub fn farmer_container() -> ModContainer {
    let all: Vec<usize> = (0..SLOTS).collect();
    ModContainer {
        slots: SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: (0..SEED_SLOTS).collect(),
        outputs: (SEED_SLOTS..SLOTS).collect(),
        menu: None,
        facing: None,
    }
}

/// The buffer declaration: upstream's `CustomEnergyStorage(100000, 1000, 0)`.
#[must_use]
pub fn farmer_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: FARMER_CAPACITY,
        max_insert: FARMER_MAX_INSERT,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
        facing: None,
    }
}

// ---------------------------------------------------------------------------
// The saved state (wait/cursor/area as ints, the buffer as `energy`, slots in items)
// ---------------------------------------------------------------------------

/// A saved int, `None` when absent or of another type.
fn int_opt(saved: &Tag, key: &str) -> Option<i32> {
    match saved.get(key) {
        Some(Tag::Int(value)) => Some(*value),
        _ => None,
    }
}

/// Write one int into a saved compound.
fn set_int(saved: &mut Tag, key: &str, value: i32) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::Int(value));
    }
}

/// The farmer and its buffer a saved compound holds. A fresh compound (no keys) reads
/// as upstream's defaults: area 9 (the config default, `:89`), no wait, centre cursor,
/// no FE.
pub(crate) fn read_fm(saved: &Tag) -> (Farmer, i32) {
    let state = Farmer {
        wait: int_opt(saved, "wait").unwrap_or(0).max(0) as u32,
        check_x: int_opt(saved, "checkx").unwrap_or(0),
        check_y: int_opt(saved, "checky").unwrap_or(0),
        area: int_opt(saved, "area").unwrap_or(crate::runtime::FARMER_AREA_MAX),
    };
    let energy = clamp_energy(int_opt(saved, "energy").unwrap_or(0), FARMER_CAPACITY);
    (state, energy)
}

/// Write the farmer and its buffer back into a saved compound.
pub(crate) fn write_fm(saved: &mut Tag, state: &Farmer, energy: i32) {
    set_int(saved, "wait", state.wait as i32);
    set_int(saved, "checkx", state.check_x);
    set_int(saved, "checky", state.check_y);
    set_int(saved, "area", state.area);
    set_int(saved, "energy", clamp_energy(energy, FARMER_CAPACITY));
}

/// The report line the harness parses: the filled slots as `item xN@slot`, the
/// inventory-fill comparator (`TileEntityInventoryBase.getComparatorStrength`), the
/// effective area, the walk cursor, the powered read and the buffer the walk spends from.
pub(crate) fn line(
    pos: [i32; 3],
    state: &Farmer,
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
    let area = state.effective_area();
    format!(
        "Farmer at {},{},{}: inv {inv} (comparator {}, area {area}x{area}, check {},{}, powered {}, energy {}/{} FE, t={t})",
        pos[0],
        pos[1],
        pos[2],
        inventory_fill_signal(&counts, DEFAULT_STACK),
        state.check_x,
        state.check_y,
        if powered { "on" } else { "off" },
        clamp_energy(energy, FARMER_CAPACITY),
        FARMER_CAPACITY,
    )
}

// ---------------------------------------------------------------------------
// The tick: one cell check every sixth tick (`checkBehaviors` for the default behaviour)
// ---------------------------------------------------------------------------

/// What slots `range` of `items` hold, as the readout and the room checks name them.
fn held_in_range(
    host: &dyn Host,
    items: &[Option<ItemStack>],
    range: std::ops::Range<usize>,
) -> Vec<Option<(String, u32)>> {
    range
        .map(|index| crate::breakerplacer::slot_text(host, items, index))
        .collect()
}

/// Add `stacks` into one slot range (`StackUtil.addAll` over that range, via the shared
/// merge-then-empty route); returns whatever did not fit, as stacks.
fn add_to_range(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    range: std::ops::Range<usize>,
    stacks: Vec<ItemStack>,
) -> Vec<ItemStack> {
    crate::breakerplacer::add_drops(host, &mut items[range], stacks)
}

/// Spawn insertion leftovers at a cell's centre (the breaker's route for a roll whose
/// components refuse the merge the room check promised).
fn spawn_leftovers(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cell: [i32; 3],
    leftovers: Vec<ItemStack>,
) {
    for stack in leftovers {
        let _ = level.spawn_item(
            &mut *host,
            f64::from(cell[0]) + 0.5,
            f64::from(cell[1]) + 0.5,
            f64::from(cell[2]) + 0.5,
            stack,
            10,
        );
    }
}

/// `DefaultFarmerBehavior.tryHarvestPlant` + `doFarmerStuff` for the one cell: a mature
/// wheat crop's drops (rolled once, no tool) route to the seed/output sides when they
/// fit, the cell is removed and 250 FE charged. True when a crop came up.
fn harvest_cell(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cell: [i32; 3],
    items: &mut [Option<ItemStack>],
    energy: &mut i32,
) -> bool {
    let block_id = level
        .block(&*host, cell)
        .map(|key| key.id(&*host))
        .unwrap_or_default();
    let age = level
        .block_property(&*host, cell, "age")
        .and_then(|value| value.parse::<i32>().ok());
    if !farmer_harvestable(&block_id, age) {
        return false;
    }
    let Ok(Some(drops)) = level.block_drops(&mut *host, cell, None, None) else {
        return false;
    };
    if drops.is_empty() {
        return false;
    }
    let mut seed_stacks: Vec<ItemStack> = Vec::new();
    let mut other_stacks: Vec<ItemStack> = Vec::new();
    for stack in &drops {
        if farmer_is_seed(&stack.item().id(&*host)) {
            seed_stacks.push(stack.clone());
        } else {
            other_stacks.push(stack.clone());
        }
    }
    let seed_owned: Vec<(String, u32)> = seed_stacks
        .iter()
        .map(|stack| (stack.item().id(&*host), stack.count()))
        .collect();
    let other_owned: Vec<(String, u32)> = other_stacks
        .iter()
        .map(|stack| (stack.item().id(&*host), stack.count()))
        .collect();
    let seed_refs: Vec<(&str, u32)> = seed_owned
        .iter()
        .map(|(item, count)| (item.as_str(), *count))
        .collect();
    let other_refs: Vec<(&str, u32)> = other_owned
        .iter()
        .map(|(item, count)| (item.as_str(), *count))
        .collect();
    let seed_slots = held_in_range(&*host, items, 0..SEED_SLOTS);
    let output_slots = held_in_range(&*host, items, SEED_SLOTS..SLOTS);
    let seed_slot_refs: Vec<Option<(&str, u32)>> = seed_slots
        .iter()
        .map(|slot| slot.as_ref().map(|(item, count)| (item.as_str(), *count)))
        .collect();
    let output_slot_refs: Vec<Option<(&str, u32)>> = output_slots
        .iter()
        .map(|slot| slot.as_ref().map(|(item, count)| (item.as_str(), *count)))
        .collect();
    let verdict = farmer_harvest(
        *energy,
        &seed_slot_refs,
        &output_slot_refs,
        &seed_refs,
        &other_refs,
        DEFAULT_STACK,
    );
    if !verdict.harvested {
        return false;
    }
    // Upstream adds the drops, then removes the crop and charges (`:145-155`); the port
    // removes first so the previewed stacks are the only roll, then inserts them (the
    // room was just proven, so nothing is left over in a loaded rig).
    if !level.remove_block(&mut *host, cell, false) {
        return false;
    }
    let mut leftovers = add_to_range(&*host, items, SEED_SLOTS..SLOTS, other_stacks);
    let seed_range = if verdict.seeds_to_seed_side {
        0..SEED_SLOTS
    } else {
        SEED_SLOTS..SLOTS
    };
    leftovers.extend(add_to_range(&*host, items, seed_range, seed_stacks));
    spawn_leftovers(host, level, cell, leftovers);
    *energy = clamp_energy(*energy - verdict.spent, FARMER_CAPACITY);
    true
}

/// `DefaultFarmerBehavior.tryPlantSeed` + `defaultPlant` for the one cell (re-read after
/// any harvest, exactly as `checkBehaviors` re-reads the state per seed attempt): the
/// first wheat-seed stack on the seed side plants into a replaceable cell over farmland,
/// tilling dirt/grass first. True when a seed was planted (and spent).
fn plant_cell(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cell: [i32; 3],
    items: &mut [Option<ItemStack>],
    energy: &mut i32,
) -> bool {
    let seed_slots = held_in_range(&*host, items, 0..SEED_SLOTS);
    let seed_refs: Vec<Option<(&str, u32)>> = seed_slots
        .iter()
        .map(|slot| slot.as_ref().map(|(item, count)| (item.as_str(), *count)))
        .collect();
    let Some(index) = farmer_seed_slot(&seed_refs) else {
        return false;
    };
    let replaceable = level
        .block_state(&*host, cell)
        .and_then(|state| host.block_states().replaceable(state))
        .unwrap_or(false);
    if !replaceable {
        return false;
    }
    let below = [cell[0], cell[1] - 1, cell[2]];
    let below_id = level
        .block(&*host, below)
        .map(|key| key.id(&*host))
        .unwrap_or_default();
    let ground = match below_id.as_str() {
        FARMLAND => FarmerBelow::Farmland,
        "minecraft:dirt" | "minecraft:grass_block" => FarmerBelow::Tillable,
        _ => FarmerBelow::Other,
    };
    let verdict = farmer_plant(*energy, ground, true);
    if !verdict.planted {
        return false;
    }
    if verdict.tilled {
        // Upstream tills (and charges) before the plant attempt itself (`:51-61`).
        let Some(farmland) = FARMLAND_BLOCK
            .get()
            .and_then(|key| host.block_state_default(*key))
        else {
            return false;
        };
        if !level
            .set_block(&mut *host, below, farmland, BlockUpdateFlags::CLIENTS)
            .unwrap_or(false)
        {
            return false;
        }
        *energy = clamp_energy(*energy - crate::runtime::FARMER_PLANT_USE, FARMER_CAPACITY);
    }
    let Some(wheat) = WHEAT_BLOCK
        .get()
        .and_then(|key| host.block_state_default(*key))
    else {
        return false;
    };
    if !level
        .set_block(&mut *host, cell, wheat, BlockUpdateFlags::CLIENTS)
        .unwrap_or(false)
    {
        return false;
    }
    *energy = clamp_energy(*energy - crate::runtime::FARMER_PLANT_USE, FARMER_CAPACITY);
    if let Some(stack) = items[index].clone() {
        items[index] = stack.shrink(1);
    }
    true
}

/// One cell check (`checkBehaviors` narrowed to the default behaviour): harvest first,
/// then plant into the same cell if it now takes a seed.
fn check_cell(
    host: &mut dyn ServerHost,
    level: LevelRef,
    cell: [i32; 3],
    items: &mut [Option<ItemStack>],
    energy: &mut i32,
) -> bool {
    let harvested = harvest_cell(host, level, cell, items, energy);
    let planted = plant_cell(host, level, cell, items, energy);
    harvested || planted
}

/// One server tick (`serverTick`, `:104-132`): while powered or uncharged the walk
/// stands still; on a due tick it checks the cursor's cell, then advances. True when
/// the saved state, a slot or the buffer changed.
fn tick_fm(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let (before, energy_before) = read_fm(saved);
    let mut state = before;
    let mut energy = energy_before;
    let slots_before: Vec<Option<(String, u32)>> = (0..items.len())
        .map(|index| crate::breakerplacer::slot_text(&*host, items, index))
        .collect();
    let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
    if state.tick_due(powered, energy)
        && let Some(level) = level
        && let Some(facing) = level
            .block_property(&*host, pos, "facing")
            .and_then(|name| crate::runtime::Facing::from_name(&name))
    {
        let step = facing.offset();
        let reach = state.radius() + 1;
        let centre = [
            pos[0] + step[0] * reach,
            pos[1] + step[1] * reach,
            pos[2] + step[2] * reach,
        ];
        let cell = [
            centre[0] + state.check_x,
            centre[1],
            centre[2] + state.check_y,
        ];
        check_cell(host, level, cell, items, &mut energy);
        state.advance();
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
    write_fm(saved, &state, energy);
    changed
}

/// Insert `held` into the first of the twelve slots that takes it, keeping the caller's
/// own stack (components included) and taking the amount from the hand first so a slot
/// never gains items that were not paid for (the manual GUI route: every slot accepts a
/// player's hand, unlike automation's seed-side-only acceptor).
fn insert_from_hand_farmer(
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

/// The area-cycle click (`BlockFarmer.useItemOn` with the configurator held): cycle the
/// saved area and reset the walk cursor through the block entity's own saved data.
/// Answers the new area.
fn cycle_area_at(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<i32> {
    let entity = host.block_entity(level, pos)?;
    let mut saved = Tag::Compound(entity.data(&*host)?);
    let (mut state, energy) = read_fm(&saved);
    let area = state.cycle_area();
    write_fm(&mut saved, &state, energy);
    let Tag::Compound(nbt) = saved else {
        return None;
    };
    entity.replace_data(host, nbt).ok()?;
    Some(area)
}

/// The click: a held compass cycles the area and the click is claimed (the compass is
/// never placed); any other held stack inserts into the first slot that takes it; an
/// empty hand reads the status. There is no GUI at this pin
/// (`blocked(no-single-player-mod-screen)`).
fn click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = level.block(&*host, pos).map(|key| key.id(&*host))?;
    if kind != FARMER {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = crate::support::status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    if held.item().id(&*host) == FARMER_CONFIGURATOR {
        if let Some(area) = cycle_area_at(host, level, pos)
            && let Some(player) = host.player(click.player)
        {
            let _ = player.action_bar(host, Text::literal(format!("Farmer area: {area}x{area}")));
        }
        return Some(InteractionResult::Success);
    }
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    insert_from_hand_farmer(host, level, pos, held, &hand);
    Some(InteractionResult::Success)
}

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The farmer's Part surface: horizontal placement facing, the click (compass cycle,
/// insert, status), and the inventory-fill comparator.
pub(crate) struct FarmerPart;

#[mod_api::horizon_part]
impl BlockPart for FarmerPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut mod_api::StateForPlacementEvent<'_>,
    ) -> Option<Option<mod_api::BlockState>> {
        let block = level.state_block(event.state)?;
        if block != FARMER {
            return None;
        }
        let facing = farmer_horizontal_facing(crate::support::placement_yaw(event.context));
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
        if level.state_block(event.state) == Some(FARMER) {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level.state_block(event.state) == Some(FARMER) {
            event.output = crate::support::analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FarmerPart {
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
        let changed = tick_fm(host, level, pos, &mut saved, &mut event.entity.items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The farmer item's Part: clamp the walk and buffer an edited item tries to restore
/// (upstream's loot carries only the energy component, so this guards a carried
/// compound only).
pub(crate) struct FarmerItemPart;

#[mod_api::horizon_part]
impl ItemPart for FarmerItemPart {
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
        if kind != FARMER {
            return;
        }
        let mut saved = Tag::Compound(data);
        let (current, energy) = read_fm(&saved);
        let restored = restored_farmer(
            current.area,
            current.wait as i32,
            current.check_x,
            current.check_y,
        );
        let restored_energy = clamp_energy(energy, FARMER_CAPACITY);
        if restored != current || restored_energy != energy {
            write_fm(&mut saved, &restored, restored_energy);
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
    fn the_farmer_declares_split_twelve_slots_and_a_100000_fe_buffer() {
        let battery = farmer_battery();
        assert_eq!(battery.capacity, FARMER_CAPACITY);
        assert_eq!(battery.max_insert, FARMER_MAX_INSERT);
        assert_eq!(battery.max_extract, 0);
        assert!(battery.insert_faces.iter().all(|face| *face));
        assert!(battery.extract_faces.iter().all(|face| !*face));
        let container = farmer_container();
        assert_eq!(container.slots, SLOTS);
        assert_eq!(
            container.inputs,
            (0..SEED_SLOTS).collect::<Vec<_>>(),
            "automation inserts only into the seed side (:178)"
        );
        assert_eq!(
            container.outputs,
            (SEED_SLOTS..SLOTS).collect::<Vec<_>>(),
            "automation takes only from the output side (:182)"
        );
        assert!(container.faces.iter().all(|face| face.len() == SLOTS));
    }

    #[test]
    fn the_farmer_state_and_buffer_read_back_from_its_compound() {
        // A fresh compound (no keys) is upstream's defaults: area 9, centre, no FE.
        assert_eq!(
            read_fm(&Tag::Compound(Compound::new())),
            (Farmer::default(), 0)
        );
        let state = Farmer {
            wait: 3,
            check_x: -2,
            check_y: 4,
            area: 5,
        };
        let mut tag = Tag::Compound(Compound::new());
        write_fm(&mut tag, &state, 950);
        assert_eq!(read_fm(&tag), (state, 950));
        let mut stale = Tag::Compound(Compound::new());
        write_fm(&mut stale, &state, 999_999);
        assert_eq!(read_fm(&stale).1, FARMER_CAPACITY);
        let slots: [Option<(&str, u32)>; SLOTS] = [
            Some(("minecraft:wheat_seeds", 8)),
            None,
            None,
            None,
            None,
            None,
            Some(("minecraft:wheat", 1)),
            None,
            None,
            None,
            None,
            None,
        ];
        let line = line([1, 100, 2], &state, 350, &slots, false, 51);
        assert!(
            line.contains(
                "Farmer at 1,100,2: inv minecraft:wheat_seeds x8@0, minecraft:wheat x1@6"
            )
        );
        assert!(line.contains("comparator 1"));
        assert!(line.contains("area 5x5"));
        assert!(line.contains("check -2,4"));
        assert!(line.contains("energy 350/100000 FE"));
        assert!(line.contains("t=51"));
    }
}
