//! The Oil Generator (`actuallyadditions:oil_generator`, slice 22 / 0.2.24).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityOilGenerator.java`,
//! `BlockOilGenerator.java`, `CommonConfig.java:55`, `recipe/liquid_fuel/*.json` in the jar).
//! A 50,000 FE buffer that takes nothing in and gives 500 FE a call (the
//! `oilGeneratorTransfer` config default), one fill-only 2,000 mB tank whose fluid must match
//! an `actuallyadditions:liquid_fuel` recipe, and no item slots. A matching charge is spent
//! up front (50 mB in every jar file) and then pays its `total_energy / burn_time` FE on each
//! burning tick: canola oil 4,000 FE over 100 ticks, refined canola oil 9,600 over 120,
//! crystallized oil 28,000 over 280, empowered oil 48,000 over 400. A redstone signal stops a
//! new charge starting; a charge already burning runs on, as upstream's `serverTick` has it.
//!
//! The tank seeds through the real `horizon:fluids` capability (the `/actuallyadditions fill`
//! harness command below, exactly as a bucket empty or a neighbour would): at pin `11cd443`
//! the handler takes a mod block's tank for any fluid without components
//! (`native_fluids.rs` `game_holds`), which the ferment slice proved in game. Upstream's tank
//! predicate (only recipe fluids fill) is therefore enforced by the tick's recipe match
//! instead, exactly as for the barrel's `validInput`.
//!
//! Deviations, each recorded in `notes.md`: there is no GUI (the pin cannot show a
//! single-player mod screen), so an empty-hand click reads the status and
//! `/actuallyadditions info` is the readout; no oil bucket items are carried (the fluids are
//! declared tank-only keys, as for the press's oil); a broken generator does not carry its FE
//! or fuel on its item (upstream's components do, but the break allowlist in
//! `support::on_block_drops` covers only the earlier machines, as for press/coffee/barrel);
//! and its FE reaches neighbours only through its real extract capability, not the coal
//! generator's adjacency push (the press precedent).

use std::sync::{Arc, Mutex, OnceLock};

use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, Compound, FLUIDS, FluidResource, FluidStack, HostTransaction,
    InteractionResult, ItemKey, ItemPart, LevelHost, LevelSide, ModEnergyBuffer, ModFluidTanks,
    OnBlockPlacedByEvent, Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    Json, LiquidFuel, OIL_GENERATOR_CAPACITY, OIL_GENERATOR_MAX_EXTRACT,
    OIL_GENERATOR_TANK_CAPACITY_MB, OilGenerator, clamp_energy, restored_oil_generator,
};

/// The oil generator block (`ActuallyBlocks.OIL_GENERATOR`).
pub(crate) const OIL: &str = "actuallyadditions:oil_generator";
/// Its block entity type, qualified by the mod's namespace at registration.
const OIL_ENTITY: &str = "oil_generator_block_entity";
/// The custom recipe type (`LiquidFuelRecipe.NAME`).
const LIQUID_FUEL: &str = "actuallyadditions:liquid_fuel";
/// The generator's one tank.
const TANK: usize = 0;

/// The liquid-fuel table, decoded once per table identity so a `/reload` rebuilds it.
#[derive(Debug)]
struct Table {
    fingerprint: Vec<(String, String)>,
    rules: Vec<LiquidFuel>,
}

static TABLE: Mutex<Option<Arc<Table>>> = Mutex::new(None);

/// Drop the parsed table (a world opened or closed: its data packs are new).
pub(crate) fn reset_recipes() {
    *TABLE.lock().expect("the oil recipe lock is held") = None;
}

/// Declare the generator: its custom recipe type and the two fuel fluids no earlier machine
/// declares, its block entity type and Part, one fill-only 2,000 mB tank and its 50,000 FE
/// buffer (nothing in, 500 FE a call out) on every face.
pub(crate) fn declare(r: &mut dyn Registrar) {
    // The carried `recipe/liquid_fuel/*.json` declare this type; without a serializer the game
    // refuses the files at load, as with the barrel's `fermenting` files.
    r.register_recipe_type(LIQUID_FUEL);
    r.register_raw_recipe_serializer(LIQUID_FUEL, LIQUID_FUEL);
    // Tank-only fluids in this mod's namespace (`canola_oil` is declared by the press and
    // `refined_canola_oil` by the barrel): declared keys are what lets the engine's
    // `horizon:fluids` capability name what the tank holds.
    let _ = r.declare_fluid("crystallized_oil");
    let _ = r.declare_fluid("empowered_oil");

    let kind = r
        .block_entity_type(OIL_ENTITY)
        .blocks(&["oil_generator"])
        .build();
    let block = r.block_key(OIL);
    r.block_energy(&block, battery());
    r.block_fluids(&block, fluids());

    let item = r.item_key(OIL);
    r.item_part(item, OilItemPart);
    let _ = OIL_ITEM.set(item);

    if let Err(error) = r.block_entity_part(&kind, OilPart) {
        let _ = error;
    }
}

/// Resolved once in `register`: `block_drops` runs with a read-only host that cannot name an item.
static OIL_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Upstream's `CustomEnergyStorage(50000, 0, 500)`: it stores, takes nothing in and gives
/// 500 FE a call on every face.
#[must_use]
pub fn battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: OIL_GENERATOR_CAPACITY,
        max_insert: 0,
        max_extract: OIL_GENERATOR_MAX_EXTRACT,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
        facing: None,
    }
}

/// Upstream's one tank shared to all six faces: filled (a bucket or a neighbour), never
/// drained (`drain` always returns EMPTY upstream).
#[must_use]
pub fn fluids() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![OIL_GENERATOR_TANK_CAPACITY_MB];
    tanks.faces = std::array::from_fn(|_| vec![TANK]);
    tanks.inputs = vec![TANK];
    tanks
}

// ---------------------------------------------------------------------------
// The saved state (FE/burn as ints, the tank in the engine's `fluids` list)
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
    (fluid, mb.clamp(0, OIL_GENERATOR_TANK_CAPACITY_MB))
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
        Tag::Int(mb.clamp(0, OIL_GENERATOR_TANK_CAPACITY_MB)),
    );
    if let Tag::Compound(nbt) = saved {
        nbt.insert("fluids".into(), Tag::List(vec![Tag::Compound(entry)]));
    }
}

/// The Oil Generator a saved compound holds.
pub(crate) fn read_oil(saved: &Tag) -> OilGenerator {
    let (fluid, mb) = read_tank(saved);
    OilGenerator {
        energy: clamp_energy(int(saved, "energy"), OIL_GENERATOR_CAPACITY),
        burn: int(saved, "burn").max(0) as u32,
        burn_max: int(saved, "burn_max").max(0) as u32,
        produce: int(saved, "produce").max(0),
        fluid,
        mb,
    }
}

/// Write the generator back into a saved compound.
pub(crate) fn write_oil(saved: &mut Tag, state: &OilGenerator) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "burn", state.burn as i32);
    set_int(saved, "burn_max", state.burn_max as i32);
    set_int(saved, "produce", state.produce);
    write_tank(saved, &state.fluid, state.mb);
}

/// The report line the harness parses: the tank is read back from the capability's own list.
pub(crate) fn line(pos: [i32; 3], state: &OilGenerator, t: i64) -> String {
    let tank = if state.mb <= 0 {
        "empty".to_owned()
    } else {
        format!("{} x{}mB", state.fluid, state.mb)
    };
    format!(
        "Oil Generator at {},{},{}: {}/{} FE (comparator {}, burning {}/{} ticks, \
         produce {} FE/t, tank {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        OIL_GENERATOR_CAPACITY,
        crate::runtime::comparator_strength(state.energy, OIL_GENERATOR_CAPACITY),
        state.burn,
        state.burn_max,
        state.produce,
        tank,
    )
}

// ---------------------------------------------------------------------------
// The recipe table
// ---------------------------------------------------------------------------

/// The liquid-fuel table, decoded once per table identity.
fn recipes(host: &dyn mod_api::Host) -> Arc<Table> {
    let listed = host.recipes_of_type(LIQUID_FUEL);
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

/// One `actuallyadditions:liquid_fuel` file (`{fuel:{id,amount}, burn_time, total_energy}`).
/// A file whose fluid this world does not know could never run, so it is left out.
fn one(host: &dyn mod_api::Host, text: &str) -> Option<LiquidFuel> {
    let parsed = Json::parse(text)?;
    let fuel = parsed.get("fuel")?;
    let fluid = fuel.get("id")?.as_str()?.to_owned();
    let amount_mb = i32::try_from(fuel.get("amount")?.as_i64()?).ok()?;
    let burn_time = u32::try_from(parsed.get("burn_time")?.as_i64()?).ok()?;
    let total_energy = i32::try_from(parsed.get("total_energy")?.as_i64()?).ok()?;
    if amount_mb <= 0 || burn_time == 0 || total_energy < 0 {
        return None;
    }
    host.fluid_key(&fluid)?;
    Some(LiquidFuel {
        fluid,
        amount_mb,
        burn_time,
        total_energy,
    })
}

/// The first liquid-fuel recipe for a fluid (upstream's `getRecipeForFluid` first match).
fn find(host: &dyn mod_api::Host, fluid: &str) -> Option<LiquidFuel> {
    recipes(host)
        .rules
        .iter()
        .find(|rule| rule.fluid == fluid)
        .cloned()
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// One server tick: the recipe for the tank's current fluid is decided first, then the pure
/// state advances (burn a tick, load a charge spending its fuel, or zero the burn). True when
/// the saved state changed.
fn tick_oil(host: &mut dyn ServerHost, saved: &mut Tag, powered: bool) -> bool {
    let before = read_oil(saved);
    let mut state = before.clone();
    let recipe = find(&*host, &state.fluid);
    state.tick(powered, recipe.as_ref());
    write_oil(saved, &state);
    state != before
}

// ---------------------------------------------------------------------------
// The harness fill command (the real `horizon:fluids` insert, not a direct NBT write)
// ---------------------------------------------------------------------------

/// `/actuallyadditions fill <pos> <fluid> <amount>` on a generator: seed its tank through its
/// declared `horizon:fluids` capability, exactly as a bucket empty or a neighbour would.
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
    if kind != OIL {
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
                Ok(tanks.insert(host, tx, TANK, &resource, want - inserted))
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

// ---------------------------------------------------------------------------
// The Parts
// ---------------------------------------------------------------------------

/// The generator: it ticks and publishes its comparator strength. An empty-hand click reads
/// the status; a held item is left to the engine (a bucket empties through the fluid
/// capability, as upstream's `tryUseItemOnTank` does first).
pub(crate) struct OilPart;

#[mod_api::horizon_part]
impl BlockPart for OilPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let line = crate::support::status_line(host, event.click.pos);
        if let Some(player) = host.player(event.click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        Some(InteractionResult::Success)
    }

    /// `TileEntityOilGenerator.getComparatorStrength`: a comparator reads this buffer.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level
            .state_block(event.state)
            .and_then(crate::runtime::ComparatorMachine::from_block)
            .is_some()
        {
            event.output = true;
        }
    }

    /// `floor(energy / 50000 * 15)`, from the tick's mirror (the pin's analog hook cannot
    /// resolve a block entity from a position, as for the other three machines).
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
impl BlockEntityPart for OilPart {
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
        let level = crate::support::in_place_level(host);
        // Upstream `isRedstonePowered`: a neighbour signal at the machine.
        let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_oil(host, &mut saved, powered);
        if let Some(level) = level {
            crate::support::publish_analog(
                host,
                level,
                pos,
                crate::runtime::ComparatorMachine::OilGenerator,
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

/// The generator item's Part: clamp the buffer, burn and tank an edited item tries to restore.
pub(crate) struct OilItemPart;

#[mod_api::horizon_part]
impl ItemPart for OilItemPart {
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
        if kind != OIL {
            return;
        }
        let mut saved = Tag::Compound(data);
        let current = read_oil(&saved);
        let restored = restored_oil_generator(
            current.energy,
            current.burn as i32,
            current.burn_max as i32,
            current.produce,
            &current.fluid,
            current.mb,
        );
        if restored != current {
            write_oil(&mut saved, &restored);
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
    fn the_oil_generator_declares_a_fill_only_tank_and_an_output_only_buffer() {
        let tanks = fluids();
        assert_eq!(tanks.tanks, vec![OIL_GENERATOR_TANK_CAPACITY_MB]);
        assert_eq!(tanks.inputs, vec![TANK]);
        assert!(tanks.outputs.is_empty());
        assert!(tanks.faces.iter().all(|face| face == &vec![0]));
        let battery = battery();
        assert_eq!(battery.capacity, OIL_GENERATOR_CAPACITY);
        assert_eq!(battery.max_insert, 0);
        assert_eq!(battery.max_extract, OIL_GENERATOR_MAX_EXTRACT);
        assert!(battery.extract_faces.iter().all(|face| *face));
        assert!(battery.insert_faces.iter().all(|face| !*face));
    }

    #[test]
    fn the_oil_generator_state_and_tank_read_back_from_its_compound() {
        let state = OilGenerator {
            energy: 4_000,
            burn: 37,
            burn_max: 100,
            produce: 40,
            fluid: "actuallyadditions:canola_oil".to_owned(),
            mb: 150,
        };
        let mut tag = Tag::Compound(Compound::new());
        write_oil(&mut tag, &state);
        assert_eq!(read_oil(&tag), state);
        let line = line([1, 100, 2], &state, 51);
        assert!(line.contains("Oil Generator at 1,100,2: 4000/50000 FE"));
        assert!(line.contains("comparator 1"));
        assert!(line.contains("burning 37/100 ticks"));
        assert!(line.contains("produce 40 FE/t"));
        assert!(line.contains("tank actuallyadditions:canola_oil x150mB"));
        assert!(line.contains("t=51"));
    }
}
