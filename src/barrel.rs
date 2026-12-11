//! The Fermenting Barrel (`actuallyadditions:fermenting_barrel`, slice 20 / 0.2.22).
//!
//! Read from the artefact at `cd9d9c63` (`TileEntityFermentingBarrel.java`,
//! `BlockFermentingBarrel.java`, `FermentingRecipe.java`,
//! `recipe/fermenting/refined_canola.json`). Two 2,000 mB tanks — tank 0 fills only with a
//! fermenting recipe's input fluid, tank 1 drains only — no item slots and no energy buffer.
//! A matching recipe advances one timer; at the recipe's `time` (100 for the carried recipe)
//! the input amount is spent and the output amount is added to tank 1.
//!
//! The gate this slice required (notes.md, "Gate (2026-11-25)") was that the old pin's
//! `native_fluid_insert` accepted only `minecraft:water`/`minecraft:lava`. At pin `11cd443`
//! the game's `horizon:fluids` handler takes a mod block's tank for any fluid without
//! components (`game_holds` in `native_fluids.rs`: "they take vanilla's fluids and a mod's
//! own"), so `actuallyadditions:canola_oil` can be seeded through the real capability — the
//! `/actuallyadditions fill` harness command below, exactly as a bucket empty would.
//!
//! Deviations, each recorded in `notes.md`: there is no GUI (the pin cannot show a
//! single-player mod screen), so an empty-hand click reads the status and
//! `/actuallyadditions info` is the readout; the default fluid handler accepts any fluid
//! into tank 0 (upstream's `validInput` restricts it to recipe inputs), so the restriction
//! is enforced by the tick's recipe match instead; and a broken barrel does not carry its
//! tanks on its item (the break allowlist in `support::on_block_drops` covers only the
//! earlier machines, as for the press and coffee machine).

use std::sync::{Arc, Mutex, OnceLock};

use mod_api::{
    self, BlockEntityEvent, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, Compound, FLUIDS, FluidResource, FluidStack, HostTransaction,
    InteractionResult, ItemKey, ItemPart, LevelSide, ModFluidTanks, OnBlockPlacedByEvent,
    Registrar, ServerHost, Tag, Text,
};

use crate::runtime::{
    FERMENTING_BARREL_TANK_CAPACITY_MB, FermentingBarrel, Json, Step, restored_fermenting_barrel,
};

/// The barrel block (`ActuallyBlocks.FERMENTING_BARREL`).
pub(crate) const BARREL: &str = "actuallyadditions:fermenting_barrel";
/// Its block entity type, qualified by the mod's namespace at registration.
const BARREL_ENTITY: &str = "fermenting_barrel_block_entity";
/// The custom recipe type (`FermentingRecipe.NAME`).
const FERMENTING: &str = "actuallyadditions:fermenting";
/// The barrel's two tanks: input (fill), output (drain).
const INPUT_TANK: usize = 0;
const OUTPUT_TANK: usize = 1;

/// One decoded fermenting recipe: input fluid/amount, output fluid/amount, and time.
#[derive(Clone, Debug)]
struct Rule {
    input_fluid: String,
    input_mb: i32,
    output_fluid: String,
    output_mb: i32,
    time: u32,
}

/// The fermenting table, decoded once per table identity so a `/reload` rebuilds it.
#[derive(Debug)]
struct Table {
    fingerprint: Vec<(String, String)>,
    rules: Vec<Rule>,
}

static TABLE: Mutex<Option<Arc<Table>>> = Mutex::new(None);

/// Drop the parsed table (a world opened or closed: its data packs are new).
pub(crate) fn reset_recipes() {
    *TABLE.lock().expect("the barrel recipe lock is held") = None;
}

/// Declare the barrel: its custom recipe type and output fluid key, its block entity type
/// and Part, and two 2,000 mB tanks on every face — tank 0 fill-only, tank 1 drain-only.
pub(crate) fn declare(r: &mut dyn Registrar) {
    // The carried `recipe/fermenting/refined_canola.json` declares this type; without a
    // serializer the game refuses the file at load, as with the press's `pressing` files.
    r.register_recipe_type(FERMENTING);
    r.register_raw_recipe_serializer(FERMENTING, FERMENTING);
    // Tank-only fluids in this mod's namespace: 26.3 has no world fluid for them, but a
    // declared key is what lets the engine's `horizon:fluids` capability name them
    // (`canola_oil` is declared by the press).
    let _ = r.declare_fluid("refined_canola_oil");

    let kind = r
        .block_entity_type(BARREL_ENTITY)
        .blocks(&["fermenting_barrel"])
        .build();
    let block = r.block_key(BARREL);
    r.block_fluids(&block, fluids());

    let item = r.item_key(BARREL);
    r.item_part(item, BarrelItemPart);
    let _ = BARREL_ITEM.set(item);

    if let Err(error) = r.block_entity_part(&kind, BarrelPart) {
        let _ = error;
    }
}

/// Resolved once in `register`: `block_drops` runs with a read-only host that cannot name an item.
static BARREL_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Upstream's two tanks shared to all six faces: tank 0 is filled (a bucket or a neighbour),
/// tank 1 is drained; the capability numbers them in this order on every side.
#[must_use]
pub fn fluids() -> ModFluidTanks {
    let mut tanks = ModFluidTanks::default();
    tanks.tanks = vec![
        FERMENTING_BARREL_TANK_CAPACITY_MB,
        FERMENTING_BARREL_TANK_CAPACITY_MB,
    ];
    tanks.faces = std::array::from_fn(|_| vec![INPUT_TANK, OUTPUT_TANK]);
    tanks.inputs = vec![INPUT_TANK];
    tanks.outputs = vec![OUTPUT_TANK];
    tanks
}

// ---------------------------------------------------------------------------
// The saved state (timer as an int, the tanks in the engine's `fluids` list)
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

/// Both tanks from the entity's `fluids` (the pin's shape: one `{Fluid, Amount}` per tank).
fn read_tanks(saved: &Tag) -> [(String, i32); 2] {
    let empty = ("minecraft:empty".to_owned(), 0);
    let Some(Tag::List(entries)) = saved.get("fluids") else {
        return [empty.clone(), empty];
    };
    let one = |index: usize| {
        let Some(Tag::Compound(entry)) = entries.get(index) else {
            return empty.clone();
        };
        let fluid = match entry.get(&"Fluid".into()) {
            Some(Tag::String(fluid)) if fluid.to_string_lossy() != "minecraft:empty" => {
                fluid.to_string_lossy()
            }
            _ => return empty.clone(),
        };
        let mb = match entry.get(&"Amount".into()) {
            Some(Tag::Int(amount)) => *amount,
            _ => 0,
        };
        (fluid, mb.clamp(0, FERMENTING_BARREL_TANK_CAPACITY_MB))
    };
    [one(INPUT_TANK), one(OUTPUT_TANK)]
}

/// Both tanks back in the pin's shape.
fn write_tanks(saved: &mut Tag, tanks: &[(String, i32); 2]) {
    let list = tanks
        .iter()
        .map(|(fluid, mb)| {
            let mb = *mb;
            let mut entry = Compound::new();
            entry.insert(
                "Fluid".into(),
                Tag::String(if mb <= 0 {
                    "minecraft:empty".into()
                } else {
                    fluid.as_str().into()
                }),
            );
            entry.insert(
                "Amount".into(),
                Tag::Int(mb.clamp(0, FERMENTING_BARREL_TANK_CAPACITY_MB)),
            );
            Tag::Compound(entry)
        })
        .collect();
    if let Tag::Compound(nbt) = saved {
        nbt.insert("fluids".into(), Tag::List(list));
    }
}

/// The Fermenting Barrel a saved compound holds.
pub(crate) fn read_barrel(saved: &Tag) -> FermentingBarrel {
    let [(input_fluid, input_mb), (output_fluid, output_mb)] = read_tanks(saved);
    FermentingBarrel {
        progress: int(saved, "progress").max(0) as u32,
        input_fluid,
        input_mb,
        output_fluid,
        output_mb,
    }
}

/// Write the barrel back into a saved compound.
pub(crate) fn write_barrel(saved: &mut Tag, state: &FermentingBarrel) {
    set_int(saved, "progress", state.progress as i32);
    write_tanks(
        saved,
        &[
            (state.input_fluid.clone(), state.input_mb),
            (state.output_fluid.clone(), state.output_mb),
        ],
    );
}

/// The report line the harness parses: both tanks are read back from the capability's own list.
pub(crate) fn line(
    host: &dyn mod_api::Host,
    pos: [i32; 3],
    state: &FermentingBarrel,
    t: i64,
) -> String {
    let time = find(host, state).map(|rule| rule.time).unwrap_or(100);
    let tank = |fluid: &str, mb: i32| {
        if mb <= 0 {
            "empty".to_owned()
        } else {
            format!("{fluid} x{mb}mB")
        }
    };
    format!(
        "Fermenting Barrel at {},{},{}: progress {}/{}, input {}, output {}, t={t}",
        pos[0],
        pos[1],
        pos[2],
        state.progress,
        time,
        tank(&state.input_fluid, state.input_mb),
        tank(&state.output_fluid, state.output_mb),
    )
}

// ---------------------------------------------------------------------------
// The recipe table
// ---------------------------------------------------------------------------

/// The fermenting table, decoded once per table identity.
fn recipes(host: &dyn mod_api::Host) -> Arc<Table> {
    let listed = host.recipes_of_type(FERMENTING);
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

/// One fluid side of a fermenting file (`{id, amount}`).
fn fluid_side(value: &Json) -> Option<(String, i32)> {
    let id = value.get("id")?.as_str()?.to_owned();
    let mb = i32::try_from(value.get("amount")?.as_i64()?).ok()?;
    (mb > 0).then_some((id, mb))
}

/// One `actuallyadditions:fermenting` file (`{ingredient:{id,amount}, result:{id,amount},
/// time}`). A file whose fluids this world does not know could never run, so it is left out.
fn one(host: &dyn mod_api::Host, text: &str) -> Option<Rule> {
    let parsed = Json::parse(text)?;
    let (input_fluid, input_mb) = fluid_side(parsed.get("ingredient")?)?;
    let (output_fluid, output_mb) = fluid_side(parsed.get("result")?)?;
    let time = u32::try_from(parsed.get("time")?.as_i64()?).ok()?;
    if time == 0 {
        return None;
    }
    host.fluid_key(&input_fluid)?;
    host.fluid_key(&output_fluid)?;
    Some(Rule {
        input_fluid,
        input_mb,
        output_fluid,
        output_mb,
        time,
    })
}

/// The first fermenting recipe that may run against the barrel's tanks (upstream's
/// `.findFirst()` over `matches(input, output)`).
fn find(host: &dyn mod_api::Host, state: &FermentingBarrel) -> Option<Rule> {
    recipes(host)
        .rules
        .iter()
        .find(|rule| {
            state.can_work(
                &rule.input_fluid,
                rule.input_mb,
                &rule.output_fluid,
                rule.output_mb,
            )
        })
        .cloned()
}

// ---------------------------------------------------------------------------
// The tick
// ---------------------------------------------------------------------------

/// One server tick: the matching recipe is decided first (`serverTick:86-107`), then the
/// timer advances. A finished operation spends the input amount and adds the output amount.
fn tick_barrel(host: &mut dyn ServerHost, saved: &mut Tag) -> bool {
    let before = read_barrel(saved);
    let mut state = before.clone();
    let recipe = find(&*host, &state);
    let (can_work, time) = recipe.as_ref().map_or((false, 0), |rule| (true, rule.time));
    let step = state.tick(can_work, time);
    if step == Step::Finished
        && let Some(rule) = recipe
    {
        state.finish(rule.input_mb, &rule.output_fluid, rule.output_mb);
    }
    write_barrel(saved, &state);
    state != before
}

// ---------------------------------------------------------------------------
// The harness fill command (the real `horizon:fluids` insert, not a direct NBT write)
// ---------------------------------------------------------------------------

/// `/actuallyadditions fill <pos> <fluid> <amount>` on a barrel: seed tank 0 through its
/// declared `horizon:fluids` capability, exactly as a bucket empty or a neighbour would.
/// At pin `11cd443` the handler takes a mod fluid (`actuallyadditions:canola_oil`), which
/// is the surface the 0.2.19 gate found shut at the old pin.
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
    if kind != BARREL {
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
                Ok(tanks.insert(host, tx, INPUT_TANK, &resource, want - inserted))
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

/// The barrel: it ticks. An empty-hand click reads the status; a held item is left to the
/// engine (a bucket empties through the fluid capability, as upstream's
/// `FluidUtil.interactWithFluidHandler` does first).
pub(crate) struct BarrelPart;

#[mod_api::horizon_part]
impl BlockPart for BarrelPart {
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
}

#[mod_api::horizon_part]
impl BlockEntityPart for BarrelPart {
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
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_barrel(host, &mut saved);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The barrel item's Part: clamp the timer and both tanks an edited item tries to restore.
pub(crate) struct BarrelItemPart;

#[mod_api::horizon_part]
impl ItemPart for BarrelItemPart {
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
        if kind != BARREL {
            return;
        }
        let mut saved = Tag::Compound(data);
        let current = read_barrel(&saved);
        let time = find(&*host, &current).map_or(100, |rule| rule.time);
        let restored = restored_fermenting_barrel(
            current.progress as i32,
            &current.input_fluid,
            current.input_mb,
            &current.output_fluid,
            current.output_mb,
            time,
        );
        if restored != current {
            write_barrel(&mut saved, &restored);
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
    fn the_barrel_declares_two_fill_and_drain_tanks_of_2000_mb() {
        let tanks = fluids();
        assert_eq!(
            tanks.tanks,
            vec![
                FERMENTING_BARREL_TANK_CAPACITY_MB,
                FERMENTING_BARREL_TANK_CAPACITY_MB
            ]
        );
        assert_eq!(tanks.inputs, vec![INPUT_TANK]);
        assert_eq!(tanks.outputs, vec![OUTPUT_TANK]);
        assert!(tanks.faces.iter().all(|face| face == &vec![0, 1]));
    }

    #[test]
    fn the_barrel_state_and_both_tanks_read_back_from_its_compound() {
        let state = FermentingBarrel {
            progress: 42,
            input_fluid: "actuallyadditions:canola_oil".to_owned(),
            input_mb: 80,
            output_fluid: "minecraft:empty".to_owned(),
            output_mb: 0,
        };
        let mut tag = Tag::Compound(Compound::new());
        write_barrel(&mut tag, &state);
        assert_eq!(read_barrel(&tag), state);
    }
}
