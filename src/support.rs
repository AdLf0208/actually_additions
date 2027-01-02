//! The Coal Generator's and the Crusher's glue: the two block-entity Parts, the blocks'
//! container and energy declarations, the saved state, the energy push, the click and the
//! `/actuallyadditions info` command.
//!
//! Every rule lives in [`crate::runtime`] (the retired bundle's `runtime.rs`, byte-identical);
//! this file reads the game, calls it and writes the result back. Its tests pin what it
//! *declares* (one insert-only fuel slot, three crusher slots, an output-only and an input-only
//! buffer), that the state written to the saved compound reads back, and the exact lines
//! `/actuallyadditions info` prints.
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{LazyLock, Mutex, OnceLock};

use mod_api::{
    self, BiomeModifier, BiomeModifierOperation, BlockClick, BlockDropsEvent, BlockEntityEvent,
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    BlockState, BlockUpdateFlags, ClientHost, Command, CommandArgumentValue, ComponentId, Compound,
    ENERGY, ExplosionInteraction, ExplosionSettings, Flow, Host, HostTransaction, Identifier,
    Ingredient, InteractionResult, ItemKey, ItemPart, ItemPlace, ItemResource, ItemStack,
    LevelHost, LevelRef, LevelSide, ModContainer, ModEnergyBuffer, NeighbourUpdate,
    OnBlockPlacedByEvent, RandomSource, RecipeInput, Registrar, RegistrationContext,
    RunModCommandEvent, ScreenMouseButtonPressedPreEvent, ScreenRenderPostEvent, ServerHost,
    StateForPlacementEvent, Tag, Text, move_energy,
};

use crate::runtime::{
    CONVERTED_MARKER, CRUSHER_CAPACITY, CRUSHER_MAX_INSERT, CRUSHER_TICKS, ComparatorMachine,
    Conversion, CrushResult, Crusher, CrushingRecipe, DETONATION_BLAST_RADIUS,
    DETONATION_LENS_ENERGY, DISENCHANTING_LENS_ENERGY, DOUBLE_CRUSHER_TICKS, DoubleCrusher, Facing,
    GENERATOR_CAPACITY, GENERATOR_MAX_EXTRACT, Generator, KILLER_DAMAGE, KILLER_LENS_ENERGY,
    LaserRecipe, LensEffect, MINING_LENS_ENERGY, MiningLensRecipe, POWERED_FURNACE_CAPACITY,
    POWERED_FURNACE_MAX_INSERT, POWERED_FURNACE_TICKS, PoweredFurnace, RECONSTRUCTOR_CAPACITY,
    RECONSTRUCTOR_MAX_INSERT, RECONSTRUCTOR_TICKS, Reconstructor, Signal, Step, analog_strength,
    auto_split, bonus_for, can_crush, clamp_energy, comparator_strength, conversion_plane, convert,
    detonation_stop, disenchant_split, disenchanting_stop, facing_for_placement, is_fuel, is_lens,
    item_scan_box, items_possible, killer_stop, lens_slot_accepts, may_convert, pick_weighted,
    reconstructor_comparator, restored_crusher, restored_double_crusher, restored_generator,
    restored_powered_furnace, restored_reconstructor,
};

/// The generator block; its block entity type carries the same path.
pub(crate) const GENERATOR: &str = "actuallyadditions:coal_generator";
/// The crusher block; its block entity type carries the same path.
pub(crate) const CRUSHER: &str = "actuallyadditions:crusher";
/// The Double Crusher: `BlockCrusher(true)` / `TileEntityCrusherDouble` (`cd9d9c63`).
pub(crate) const DOUBLE_CRUSHER: &str = "actuallyadditions:crusher_double";
/// The atomic reconstructor block; its block entity type carries the same path.
pub(crate) const RECONSTRUCTOR: &str = "actuallyadditions:atomic_reconstructor";
/// The Powered Furnace (`BlockPoweredFurnace` / `TileEntityPoweredFurnace`, `cd9d9c63`).
pub(crate) const POWERED_FURNACE: &str = "actuallyadditions:powered_furnace";
/// The custom recipe type the crusher reads (upstream `ActuallyAdditionsAPI.RECIPE_CRUSHING`).
const CRUSHING: &str = "actuallyadditions:crushing";
/// The custom recipe type the reconstructor's beam reads (upstream `LaserRecipe.NAME`).
const LASER: &str = "actuallyadditions:laser";
/// The miner lens's recipe type (`MiningLensRecipe.NAME`), read by `LensMining.invoke`.
const MINING_LENS: &str = "actuallyadditions:mining_lens";
/// The Powered Furnace reads the **vanilla** smelting table (`RecipeType.SMELTING` in
/// `TileEntityPoweredFurnace.getRecipeForInput`), which the pin's `LevelRef::recipe_for` matches.
/// No custom recipe type or serializer is declared for it.
const SMELTING: &str = "minecraft:smelting";
/// Rebuild the parsed recipe cache this often (ticks): a `/reload` lands within two seconds and
/// the pure parser cost is paid once, as the retired bundle did.
const RECIPE_CACHE_TICKS: u64 = 40;
/// The generator's one slot: fuel.
const GENERATOR_SLOTS: usize = 1;
/// The crusher's slots: input, guaranteed output, chance output.
const CRUSHER_SLOTS: usize = 3;
/// The Double Crusher's six slots (`TileEntityCrusherDouble` calls `super(..., 6)`):
/// input 1, outputs 1.1/1.2, input 2, outputs 2.1/2.2 (`TileEntityCrusher.java:49-54`).
const DOUBLE_CRUSHER_SLOTS: usize = 6;
const INPUT_TWO: usize = 3;
const OUTPUT_TWO_ONE: usize = 4;
const OUTPUT_TWO_TWO: usize = 5;
/// The reconstructor's one slot: its lens (`TileEntityAtomicReconstructor`, size 1).
const RECONSTRUCTOR_SLOTS: usize = 1;
/// The Powered Furnace's four slots: input 1 / output 1 / input 2 / output 2
/// (`TileEntityPoweredFurnace.java:49-52`).
const POWERED_FURNACE_SLOTS: usize = 4;
const FURNACE_INPUT_TWO: usize = 2;
const FURNACE_OUTPUT_ONE: usize = 1;
const FURNACE_OUTPUT_TWO: usize = 3;
/// The slot a click fills: fuel for the generator, the input for the crusher.
const INPUT_SLOT: usize = 0;
/// The crusher's guaranteed-output slot.
const OUTPUT_ONE: usize = 1;
/// The crusher's chance-output slot.
const OUTPUT_TWO: usize = 2;
/// Vanilla's stack limit, for an item this world does not know.
const DEFAULT_STACK: u32 = 64;
/// Vanilla's default pickup delay for a freshly spawned item (`ItemEntity.setDefaultPickUpDelay`),
/// which is what upstream's `new ItemEntity(level, x, y, z, stack)` gives a converted item.
const CONVERTED_PICKUP_DELAY: u32 = 10;
/// The response of a status read where no machine stands.
pub(crate) const NO_MACHINE: &str = "No Actually Additions machine there.";

// ---------------------------------------------------------------------------
// What the mod declares for its two blocks
// ---------------------------------------------------------------------------

/// Declare the three machines: a block entity type each, its Part (tick and click), the container
/// and the energy buffer (upstream's `RegisterCapabilitiesEvent`).
pub(crate) fn declare(r: &mut dyn Registrar, context: &RegistrationContext) {
    // The carried `data/actuallyadditions/recipe/crushing/*.json` declare this type; without
    // a serializer the game refuses every one of them at load ("unregistered recipe
    // serializer"), which is a hard startup error. The port reads the JSON itself (the
    // crusher's own matcher), so the serializer only has to accept and keep the object.
    r.register_recipe_type(CRUSHING);
    r.register_raw_recipe_serializer(CRUSHING, CRUSHING);
    // The Atomic Reconstructor's `laser/*` recipes are the same shape of custom type, read by
    // the beam's own matcher.
    r.register_recipe_type(LASER);
    r.register_raw_recipe_serializer(LASER, LASER);
    // The miner lens reads `actuallyadditions:mining_lens` through the same custom table.
    r.register_recipe_type(MINING_LENS);
    r.register_raw_recipe_serializer(MINING_LENS, MINING_LENS);
    // The type is declared first, then every per-block capability, then the Part: that is the
    // order the pin's own registrar expects (the block's declaration is what a container or a
    // buffer hangs off).
    // The entity types carry their own ids (`…_block_entity`): a type whose id equals its
    // block's id makes the host skip the block entity it should create, so the block has no
    // block entity in the world's own map and every capability on it answers "no container".
    let generator_kind = r
        .block_entity_type("coal_generator_block_entity")
        .blocks(&["coal_generator"])
        .build();
    let crusher_kind = r
        .block_entity_type("crusher_block_entity")
        .blocks(&["crusher"])
        .build();
    // Upstream's `ActuallyBlocks.CRUSHER_DOUBLE` has its own BE type and its own block.
    let double_kind = r
        .block_entity_type("double_crusher_block_entity")
        .blocks(&["crusher_double"])
        .build();
    let reconstructor_kind = r
        .block_entity_type("atomic_reconstructor_block_entity")
        .blocks(&["atomic_reconstructor"])
        .build();
    // The Powered Furnace has its own block entity type, four slots and a 30,000 FE buffer.
    let furnace_kind = r
        .block_entity_type("furnace_block_entity")
        .blocks(&["powered_furnace"])
        .build();
    let generator = r.block_key(GENERATOR);
    let crusher = r.block_key(CRUSHER);
    let double = r.block_key(DOUBLE_CRUSHER);
    let reconstructor = r.block_key(RECONSTRUCTOR);
    let furnace = r.block_key(POWERED_FURNACE);
    r.block_container(&generator, generator_container());
    r.block_container(&crusher, crusher_container());
    r.block_container(&double, double_crusher_container());
    r.block_container(&reconstructor, reconstructor_container());
    r.block_container(&furnace, powered_furnace_container());
    r.block_energy(&generator, generator_battery());
    r.block_energy(&crusher, crusher_battery());
    // The Double Crusher uses the same `CustomEnergyStorage(60000, 100, 0)` as the single one.
    r.block_energy(&double, crusher_battery());
    r.block_energy(&reconstructor, reconstructor_battery());
    // Upstream's `CustomEnergyStorage(30000, 150, 0)`.
    r.block_energy(&furnace, powered_furnace_battery());
    // A broken machine's item carries its saved state (`block_drops`) and clamps it back when
    // placed again (this Part on the block item).
    let generator_item = r.item_key(GENERATOR);
    let crusher_item = r.item_key(CRUSHER);
    let double_item = r.item_key(DOUBLE_CRUSHER);
    let reconstructor_item = r.item_key(RECONSTRUCTOR);
    let furnace_item = r.item_key(POWERED_FURNACE);
    r.item_part(generator_item, MachineItemPart);
    r.item_part(crusher_item, MachineItemPart);
    r.item_part(double_item, MachineItemPart);
    r.item_part(reconstructor_item, MachineItemPart);
    r.item_part(furnace_item, MachineItemPart);
    // `block_drops` cannot name an item; it matches a drop against these keys.
    let _ = GENERATOR_ITEM.set(generator_item);
    let _ = CRUSHER_ITEM.set(crusher_item);
    let _ = DOUBLE_CRUSHER_ITEM.set(double_item);
    let _ = RECONSTRUCTOR_ITEM.set(reconstructor_item);
    let _ = POWERED_FURNACE_ITEM.set(furnace_item);
    // `block_entity_part` attaches the Part to the type's blocks as well, so registering
    // `GeneratorPart`/`CrusherPart` with `block_part` first would attach it twice and the game
    // refuses a duplicate ("attached twice, by actuallyadditions and actuallyadditions").
    if let Err(error) = r.block_entity_part(&generator_kind, GeneratorPart) {
        context.refuse(&error.to_string());
    }
    if let Err(error) = r.block_entity_part(&crusher_kind, CrusherPart) {
        context.refuse(&error.to_string());
    }
    if let Err(error) = r.block_entity_part(&double_kind, DoubleCrusherPart) {
        context.refuse(&error.to_string());
    }
    if let Err(error) = r.block_entity_part(&reconstructor_kind, ReconstructorPart) {
        context.refuse(&error.to_string());
    }
    if let Err(error) = r.block_entity_part(&furnace_kind, PoweredFurnacePart) {
        context.refuse(&error.to_string());
    }
    // The Black Quartz Ore's generation (0.2.5; folder fixed in 0.2.42). The carried `worldgen/feature` and
    // `placed_feature` are pure vanilla JSON; what attaches them to the Overworld is a biome
    // modifier, and 1.3.26's own file names `actuallyadditions:bool_config_feature_modifier`, a
    // type the pin does not read — shipped as data it would be skipped and the ore would never
    // generate. Declaring the same `add_features` operation here is the platform's route; the
    // `generateQuartz` flag it replaces has no equivalent, so the ore always generates.
    let generation = crate::runtime::black_quartz_ore_generation();
    let modifier = BiomeModifier {
        biomes: generation
            .biomes
            .iter()
            .map(|biome| (*biome).to_owned())
            .collect(),
        operation: BiomeModifierOperation::AddFeatures {
            features: vec![generation.feature.to_owned()],
            step: generation.step.to_owned(),
        },
    };
    if let Err(error) = r.declare_biome_modifier(generation.id, modifier) {
        context.refuse(&format!("biome modifier {}: {error:?}", generation.id));
    }
}

/// The generator's container: one fuel slot every face reaches, insert-only for automation
/// (`native_block_entity_container`'s `ModContainer` at the retired pin); `use` opens its menu.
pub(crate) fn generator_container() -> ModContainer {
    ModContainer {
        slots: GENERATOR_SLOTS,
        faces: std::array::from_fn(|_| vec![INPUT_SLOT]),
        inputs: vec![INPUT_SLOT],
        outputs: vec![],
        menu: None,
    }
}

/// The crusher's container: its input and its two outputs, every face reaching each, so a hopper
/// can feed it and take from it; `use` opens its menu.
pub(crate) fn crusher_container() -> ModContainer {
    let all: Vec<usize> = (0..CRUSHER_SLOTS).collect();
    ModContainer {
        slots: CRUSHER_SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: vec![INPUT_SLOT],
        outputs: vec![OUTPUT_ONE, OUTPUT_TWO],
        menu: None,
    }
}

/// The Double Crusher's six slots: two inputs (0 and 3) that automation may feed and four
/// outputs (1, 2, 4, 5) it may take. Upstream's `getAcceptor`/`getRemover` in
/// `TileEntityCrusher.java:193-201` name exactly these slots.
pub(crate) fn double_crusher_container() -> ModContainer {
    let all: Vec<usize> = (0..DOUBLE_CRUSHER_SLOTS).collect();
    ModContainer {
        slots: DOUBLE_CRUSHER_SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: vec![INPUT_SLOT, INPUT_TWO],
        outputs: vec![OUTPUT_ONE, OUTPUT_TWO, OUTPUT_TWO_ONE, OUTPUT_TWO_TWO],
        menu: None,
    }
}

/// The generator's buffer: upstream's `CustomEnergyStorage(60000, 0, 80)` — it stores, takes
/// nothing in and gives 80 FE a call.
pub(crate) fn generator_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: GENERATOR_CAPACITY,
        max_insert: 0,
        max_extract: GENERATOR_MAX_EXTRACT,
        insert_faces: [false; 6],
        extract_faces: [true; 6],
    }
}

/// The crusher's buffer: upstream's `CustomEnergyStorage(60000, 100, 0)` — it takes 100 FE a call
/// and gives nothing out.
pub(crate) fn crusher_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: CRUSHER_CAPACITY,
        max_insert: CRUSHER_MAX_INSERT,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The Powered Furnace's four slots: inputs 0 and 2 (Upstream's `getAcceptor` tests `validInput`,
/// which queries the vanilla smelting table) and outputs 1 and 3 (`getRemover`), all faces.
pub(crate) fn powered_furnace_container() -> ModContainer {
    let all: Vec<usize> = (0..POWERED_FURNACE_SLOTS).collect();
    ModContainer {
        slots: POWERED_FURNACE_SLOTS,
        faces: std::array::from_fn(|_| all.clone()),
        inputs: vec![INPUT_SLOT, FURNACE_INPUT_TWO],
        outputs: vec![FURNACE_OUTPUT_ONE, FURNACE_OUTPUT_TWO],
        menu: None,
    }
}

/// Upstream's `CustomEnergyStorage(30000, 150, 0)`: takes up to 150 FE a call, gives none out.
pub(crate) fn powered_furnace_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: POWERED_FURNACE_CAPACITY,
        max_insert: POWERED_FURNACE_MAX_INSERT,
        max_extract: 0,
        insert_faces: [true; 6],
        extract_faces: [false; 6],
    }
}

/// The reconstructor's container: one lens slot. Automation may reach it but the slot is not
/// named insertable: upstream's acceptor takes only an `ILensItem`, while the pin's container
/// input list cannot express "only a lens" — naming it would let a hopper put any item there that
/// upstream refuses. A right click (`reconstructor_click`) is the supported way to insert a lens.
pub(crate) fn reconstructor_container() -> ModContainer {
    ModContainer {
        slots: RECONSTRUCTOR_SLOTS,
        faces: std::array::from_fn(|_| vec![INPUT_SLOT]),
        inputs: vec![],
        outputs: vec![],
        menu: None,
    }
}

/// The reconstructor's buffer: upstream's `CustomEnergyStorage(300000, ceil(300000*0.016666), 0)`
/// — it takes 5,000 CF a call and gives nothing out.
pub(crate) fn reconstructor_battery() -> ModEnergyBuffer {
    ModEnergyBuffer {
        capacity: RECONSTRUCTOR_CAPACITY,
        max_insert: RECONSTRUCTOR_MAX_INSERT,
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

/// Write one int into a saved compound, as the energy capability and the tick read it.
fn set_int(saved: &mut Tag, key: &str, value: i32) {
    if let Tag::Compound(nbt) = saved {
        nbt.insert(key.into(), Tag::Int(value));
    }
}

/// The generator a saved compound holds (`energy`, `burn`, `burn_max`).
pub(crate) fn read_generator(saved: &Tag) -> Generator {
    Generator {
        energy: clamp_energy(int(saved, "energy"), GENERATOR_CAPACITY),
        burn: int(saved, "burn").max(0) as u32,
        burn_max: int(saved, "burn_max").max(0) as u32,
    }
}

/// Write the generator back into a saved compound.
pub(crate) fn write_generator(saved: &mut Tag, state: &Generator) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "burn", state.burn as i32);
    set_int(saved, "burn_max", state.burn_max as i32);
}

/// The crusher a saved compound holds (`energy`, `progress`).
pub(crate) fn read_crusher(saved: &Tag) -> Crusher {
    Crusher {
        energy: clamp_energy(int(saved, "energy"), CRUSHER_CAPACITY),
        progress: int(saved, "progress").max(0) as u32,
    }
}

/// Write the crusher back into a saved compound.
pub(crate) fn write_crusher(saved: &mut Tag, state: &Crusher) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "progress", state.progress as i32);
}

/// The Double Crusher a saved compound holds: the shared `energy`, both crush timers and the
/// auto-split flag (upstream's `Energy`, `FirstCrushTime`, `SecondCrushTime`, `IsAutoSplit`).
pub(crate) fn read_double_crusher(saved: &Tag) -> DoubleCrusher {
    DoubleCrusher {
        energy: clamp_energy(int(saved, "energy"), CRUSHER_CAPACITY),
        first: int(saved, "progress").max(0) as u32,
        second: int(saved, "progress2").max(0) as u32,
        auto_split: int(saved, "auto_split") != 0,
    }
}

/// Write the Double Crusher back into a saved compound.
pub(crate) fn write_double_crusher(saved: &mut Tag, state: &DoubleCrusher) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "progress", state.first as i32);
    set_int(saved, "progress2", state.second as i32);
    set_int(saved, "auto_split", i32::from(state.auto_split));
}

/// The Powered Furnace a saved compound holds: the shared `energy`, both smelt timers and the
/// auto-split flag (upstream's `Energy`, `FirstSmeltTime`, `SecondSmeltTime`, `IsAutoSplit`).
pub(crate) fn read_powered_furnace(saved: &Tag) -> PoweredFurnace {
    PoweredFurnace {
        energy: clamp_energy(int(saved, "energy"), POWERED_FURNACE_CAPACITY),
        first: int(saved, "progress").max(0) as u32,
        second: int(saved, "progress2").max(0) as u32,
        auto_split: int(saved, "auto_split") != 0,
    }
}

/// Write the Powered Furnace back into a saved compound.
pub(crate) fn write_powered_furnace(saved: &mut Tag, state: &PoweredFurnace) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "progress", state.first as i32);
    set_int(saved, "progress2", state.second as i32);
    set_int(saved, "auto_split", i32::from(state.auto_split));
}

/// The reconstructor a saved compound holds (`energy`, `cycle`).
pub(crate) fn read_reconstructor(saved: &Tag) -> Reconstructor {
    Reconstructor {
        energy: clamp_energy(int(saved, "energy"), RECONSTRUCTOR_CAPACITY),
        cycle: int(saved, "cycle").max(0) as u32,
        pulse: int(saved, "pulse") != 0,
        signal: Signal::of(int(saved, "redstone") != 0),
    }
}

/// Write the reconstructor back into a saved compound.
pub(crate) fn write_reconstructor(saved: &mut Tag, state: &Reconstructor) {
    set_int(saved, "energy", state.energy);
    set_int(saved, "cycle", state.cycle as i32);
    set_int(saved, "pulse", i32::from(state.pulse));
    set_int(saved, "redstone", i32::from(state.signal == Signal::On));
}

// ---------------------------------------------------------------------------
// The report line `/actuallyadditions info` prints
// ---------------------------------------------------------------------------

/// The generator's report line as `/actuallyadditions info` prints it, `t` being the world time
/// (the in-game check uses it to prove a reply is fresh).
pub(crate) fn generator_line(
    pos: [i32; 3],
    state: &Generator,
    fuel: Option<(&str, u32)>,
    t: i64,
) -> String {
    let fuel = match fuel {
        Some((item, count)) => format!("{item} x{count}"),
        None => "empty".to_owned(),
    };
    format!(
        "Coal Generator at {},{},{}: {}/{} FE (comparator {}, burning {}/{} ticks, fuel {fuel}, \
         t={t})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        GENERATOR_CAPACITY,
        comparator_strength(state.energy, GENERATOR_CAPACITY),
        state.burn,
        state.burn_max,
    )
}

/// The crusher's report line: its buffer, progress, what its input slot holds, what that crushes
/// into and the chance result, then the world time.
pub(crate) fn crusher_line(
    pos: [i32; 3],
    state: &Crusher,
    slots: [Option<(&str, u32)>; 3],
    recipe: Option<&CrushingRecipe>,
    t: i64,
) -> String {
    let slot = |entry: Option<(&str, u32)>| match entry {
        Some((item, count)) => format!("{item} x{count}"),
        None => "empty".to_owned(),
    };
    let crushing = recipe.map_or("nothing".to_owned(), |recipe| {
        format!(
            "{} x{}",
            recipe.guaranteed().item,
            recipe.guaranteed().count
        )
    });
    let bonus = recipe
        .and_then(CrushingRecipe::bonus)
        .map_or("none".to_owned(), |bonus| {
            format!(
                "{} x{} @ {:.0}%",
                bonus.item,
                bonus.count,
                bonus.chance * 100.0
            )
        });
    format!(
        "Crusher at {},{},{}: {}/{} FE (comparator {}, progress {}/{}, input {}, out0 {}, out1 {}, \
         crushing into {}, bonus {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        CRUSHER_CAPACITY,
        comparator_strength(state.energy, CRUSHER_CAPACITY),
        state.progress,
        CRUSHER_TICKS,
        slot(slots[0]),
        slot(slots[1]),
        slot(slots[2]),
        crushing,
        bonus,
    )
}

/// The Double Crusher's report line: its shared buffer, both timers, all six slots and the
/// auto-split flag. The harness reads the parsed `first`/`second` output counts and the FE spend.
pub(crate) fn double_crusher_line(
    pos: [i32; 3],
    state: &DoubleCrusher,
    slots: [Option<(&str, u32)>; 6],
    t: i64,
) -> String {
    let slot = |entry: Option<(&str, u32)>| match entry {
        Some((item, count)) => format!("{item} x{count}"),
        None => "empty".to_owned(),
    };
    format!(
        "Double Crusher at {},{},{}: {}/{} FE (comparator {}, first {}/{}, second {}/{}, \
         in0 {}, out0 {}, out0b {}, in1 {}, out1 {}, out1b {}, autosplit {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        CRUSHER_CAPACITY,
        comparator_strength(state.energy, CRUSHER_CAPACITY),
        state.first,
        DOUBLE_CRUSHER_TICKS,
        state.second,
        DOUBLE_CRUSHER_TICKS,
        slot(slots[0]),
        slot(slots[1]),
        slot(slots[2]),
        slot(slots[3]),
        slot(slots[4]),
        slot(slots[5]),
        if state.auto_split { "on" } else { "off" },
    )
}

/// The Powered Furnace's report line: its shared buffer, both smelt timers, all four slots and
/// the auto-split flag. The harness parses `out0`/`out1`, `in0`/`in1` and the FE figure.
pub(crate) fn powered_furnace_line(
    pos: [i32; 3],
    state: &PoweredFurnace,
    slots: [Option<(&str, u32)>; POWERED_FURNACE_SLOTS],
    t: i64,
) -> String {
    let slot = |entry: Option<(&str, u32)>| match entry {
        Some((item, count)) => format!("{item} x{count}"),
        None => "empty".to_owned(),
    };
    format!(
        "Powered Furnace at {},{},{}: {}/{} FE (first {}/{}, second {}/{}, \
         in0 {}, out0 {}, in1 {}, out1 {}, autosplit {}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        POWERED_FURNACE_CAPACITY,
        state.first,
        POWERED_FURNACE_TICKS,
        state.second,
        POWERED_FURNACE_TICKS,
        slot(slots[0]),
        slot(slots[1]),
        slot(slots[2]),
        slot(slots[3]),
        if state.auto_split { "on" } else { "off" },
    )
}

/// The reconstructor's report line: its buffer, comparator, facing, position in the cycle and the
/// first block its beam meets with what that block converts into, then the world time.
pub(crate) fn reconstructor_line(
    pos: [i32; 3],
    state: &Reconstructor,
    facing: Option<&str>,
    sight: &str,
    lens: Option<(&str, u32)>,
    t: i64,
) -> String {
    let facing = facing.unwrap_or("unknown");
    let lens = match lens {
        Some((item, count)) => format!("{item} x{count}"),
        None => "default".to_owned(),
    };
    let mode = if state.pulse { "on" } else { "off" };
    format!(
        "Atomic Reconstructor at {},{},{}: {}/{} CF (comparator {}, facing {facing}, pulse {mode}, \
         cycle {}/{}, lens {lens}, sight {sight}, t={t})",
        pos[0],
        pos[1],
        pos[2],
        state.energy,
        RECONSTRUCTOR_CAPACITY,
        reconstructor_comparator(state.energy),
        state.cycle,
        RECONSTRUCTOR_TICKS,
    )
}

// ---------------------------------------------------------------------------
// The parsed recipe table
// ---------------------------------------------------------------------------
/// A crushing recipe with its engine-resolved ingredient.
struct Resolved {
    ingredient: Ingredient,
    recipe: CrushingRecipe,
}

/// The recipe table, rebuilt when a world loads and every [`RECIPE_CACHE_TICKS`] reads.
static RECIPES: Mutex<Option<Vec<Resolved>>> = Mutex::new(None);
/// Calls since the last rebuild; the counter is read outside the lock so a hot tick does not
/// contend on it.
static RECIPE_TICKS: AtomicU64 = AtomicU64::new(0);

/// The crushing recipe whose ingredient the stack matches, if any.
pub(crate) fn find_recipe(host: &dyn Host, input: &ItemStack) -> Option<CrushingRecipe> {
    let due = RECIPE_TICKS
        .fetch_add(1, Ordering::Relaxed)
        .is_multiple_of(RECIPE_CACHE_TICKS);
    let mut cache = RECIPES.lock().expect("the recipe cache lock is held");
    if cache.is_none() || due {
        let mut resolved = Vec::new();
        for recipe in host.recipes_of_type(CRUSHING).iter() {
            // The file is the data pack's own JSON. The pure module reads it with its own
            // dependency-free reader (the registry refuses a package with a crate dependency),
            // so the host's value is only ever printed to text here.
            let text = recipe.json.to_string();
            let Ok(parsed) = CrushingRecipe::parse(&recipe.id, &text) else {
                continue;
            };
            let ingredient = host
                .recipe_ingredient(&parsed.ingredient.to_string())
                .ok()
                .flatten();
            if let Some(ingredient) = ingredient {
                resolved.push(Resolved {
                    ingredient,
                    recipe: parsed,
                });
            }
        }
        *cache = Some(resolved);
    }
    let recipes = cache.as_ref()?;
    recipes
        .iter()
        .find(|resolved| resolved.ingredient.test(host, input))
        .map(|resolved| resolved.recipe.clone())
}

/// Drop the parsed table (a world opened or closed: its data packs are new).
pub(crate) fn reset_recipes() {
    *RECIPES.lock().expect("the recipe cache lock is held") = None;
    RECIPE_TICKS.store(0, Ordering::Relaxed);
    *LASER_RECIPES.lock().expect("the laser cache lock is held") = None;
    *MINING_RECIPES
        .lock()
        .expect("the mining cache lock is held") = None;
}

/// A laser recipe with its engine-resolved ingredient.
struct ResolvedLaser {
    ingredient: Ingredient,
    recipe: LaserRecipe,
}

/// The laser recipe table, rebuilt when a world loads and on the same cadence as the crusher's.
static LASER_RECIPES: Mutex<Option<Vec<ResolvedLaser>>> = Mutex::new(None);

/// The laser recipe whose ingredient the stack matches: upstream's
/// `CONVERSION_LASER_RECIPES.stream().findFirst()`, which takes the engine's own order (the pin
/// lists a type's recipes in file order).
pub(crate) fn find_laser_recipe(host: &dyn Host, input: &ItemStack) -> Option<LaserRecipe> {
    let due = RECIPE_TICKS
        .fetch_add(1, Ordering::Relaxed)
        .is_multiple_of(RECIPE_CACHE_TICKS);
    let mut cache = LASER_RECIPES.lock().expect("the laser cache lock is held");
    if cache.is_none() || due {
        let mut resolved = Vec::new();
        for recipe in host.recipes_of_type(LASER).iter() {
            let text = recipe.json.to_string();
            let Ok(parsed) = LaserRecipe::parse(&recipe.id, &text) else {
                continue;
            };
            let ingredient = host
                .recipe_ingredient(&parsed.ingredient.to_string())
                .ok()
                .flatten();
            if let Some(ingredient) = ingredient {
                resolved.push(ResolvedLaser {
                    ingredient,
                    recipe: parsed,
                });
            }
        }
        *cache = Some(resolved);
    }
    let recipes = cache.as_ref()?;
    recipes
        .iter()
        .find(|resolved| resolved.ingredient.test(host, input))
        .map(|resolved| resolved.recipe.clone())
}

/// The miner lens's recipe table, rebuilt on the same cadence as the laser one. Unlike the laser
/// recipes (first match wins), every matching recipe is kept: upstream collects them all and draws
/// a weighted random one (`WeightedRandom.getRandomItem`).
struct ResolvedMining {
    ingredient: Ingredient,
    recipe: MiningLensRecipe,
}

static MINING_RECIPES: Mutex<Option<Vec<ResolvedMining>>> = Mutex::new(None);

/// Every `actuallyadditions:mining_lens` recipe whose ingredient matches `input`.
fn find_mining_recipes(host: &dyn Host, input: &ItemStack) -> Vec<MiningLensRecipe> {
    let due = RECIPE_TICKS
        .fetch_add(1, Ordering::Relaxed)
        .is_multiple_of(RECIPE_CACHE_TICKS);
    let mut cache = MINING_RECIPES
        .lock()
        .expect("the mining cache lock is held");
    if cache.is_none() || due {
        let mut resolved = Vec::new();
        for recipe in host.recipes_of_type(MINING_LENS).iter() {
            let text = recipe.json.to_string();
            let Ok(parsed) = MiningLensRecipe::parse(&recipe.id, &text) else {
                continue;
            };
            let ingredient = host
                .recipe_ingredient(&parsed.ingredient.to_string())
                .ok()
                .flatten();
            if let Some(ingredient) = ingredient {
                resolved.push(ResolvedMining {
                    ingredient,
                    recipe: parsed,
                });
            }
        }
        *cache = Some(resolved);
    }
    let recipes = cache.as_ref().expect("the mining cache was just filled");
    recipes
        .iter()
        .filter(|resolved| resolved.ingredient.test(host, input))
        .map(|resolved| resolved.recipe.clone())
        .collect()
}

/// The item id a stack holds.
fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// An item id's key, `None` for one this world does not have.
fn item_key(host: &dyn Host, item: &str) -> Option<ItemKey> {
    Identifier::parse(item)
        .ok()
        .and_then(|id| host.item_key(&id))
}

/// `ItemInfo::max_stack` for an item id, 64 when unknown (vanilla's default).
pub(crate) fn max_stack(host: &dyn Host, item: &str) -> u32 {
    item_key(host, item)
        .and_then(|key| host.max_stack_size(key))
        .unwrap_or(DEFAULT_STACK)
}

/// The engine's fuel value (`minecraft:cooking_fuel.burn_time`), 0 if none.
fn fuel_burn_time(host: &dyn Host, stack: &ItemStack) -> u32 {
    host.item_burn_time(stack.item()).unwrap_or(0).max(0) as u32
}

/// `StackUtil.shrinkForContainer`: one item is consumed and a container item (a lava bucket's
/// bucket) takes its place when the stack runs out.
fn consume_one(host: &dyn Host, stack: &ItemStack) -> Option<ItemStack> {
    stack
        .clone()
        .shrink(1)
        .or_else(|| host.item_crafting_remainder(stack))
}

// ---------------------------------------------------------------------------
// The ticks
// ---------------------------------------------------------------------------

/// The level a block-entity tick is in: a tick is not told its level, so the one in place answers.
pub(crate) fn in_place_level(host: &dyn ServerHost) -> Option<LevelRef> {
    host.levels()
        .list_levels()
        .into_iter()
        .find(|level| level.in_place(host))
}

// ---------------------------------------------------------------------------
// Comparator output (0.2.15)
// ---------------------------------------------------------------------------

/// The last analogue strength each machine reported, keyed by level id and position.
///
/// The pin's `analog_output` hook gets a `&dyn LevelHost`, which can read a `BlockEntityRef` but
/// cannot resolve one from a position (only a `Host` can, through `block_entity(level, pos)`).
/// The machine's own tick therefore mirrors the artefact's strength here, and the Part reads the
/// mirror. A block-entity tick runs every game tick, so the value is at most one tick old; the
/// mirror is published with an `OutputSignal` neighbour update when it changes, which is what
/// makes a vanilla comparator beside the machine re-read it.
type AnalogCache = HashMap<(String, [i32; 3]), i32>;

static ANALOG: LazyLock<Mutex<AnalogCache>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Drop the mirror when a world opens or closes: the positions belong to that world.
pub(crate) fn clear_analog_cache() {
    ANALOG
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clear();
}

/// The strength a comparator reads at `pos` in `dimension`, or 0 for a machine that has not
/// ticked here yet.
pub(crate) fn analog_at(dimension: &str, pos: [i32; 3]) -> i32 {
    ANALOG
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .get(&(dimension.to_owned(), pos))
        .copied()
        .unwrap_or(0)
        .clamp(0, 15)
}

/// Recompute a machine's strength from its saved buffer and publish it. A change wakes the
/// comparators beside it; an equal value does nothing, so an idle machine costs no updates.
pub(crate) fn publish_analog(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    machine: ComparatorMachine,
    saved: &Tag,
) {
    let energy = match machine {
        ComparatorMachine::Generator => read_generator(saved).energy,
        ComparatorMachine::Crusher => read_crusher(saved).energy,
        ComparatorMachine::Reconstructor => read_reconstructor(saved).energy,
        ComparatorMachine::OilGenerator => crate::oil::read_oil(saved).energy,
        ComparatorMachine::FluidCollector => crate::fluid::read_fluid(saved, false).mb,
        ComparatorMachine::FluidPlacer => crate::fluid::read_fluid(saved, true).mb,
        ComparatorMachine::BatteryBox => int(saved, "energy"),
        ComparatorMachine::BioReactor => crate::bio::read_bio(saved).energy,
    };
    let strength = analog_strength(machine, energy);
    publish_analog_value(host, level, pos, strength);
}

/// Publish an already-computed strength (a machine whose comparator reads its slots, not a
/// saved buffer: the XP Solidifier). Same mirror, same neighbour wake on change.
pub(crate) fn publish_analog_value(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    strength: i32,
) {
    let dimension = level.dimension().id(&*host).unwrap_or_default();
    let changed = {
        let mut map = ANALOG
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        map.insert((dimension, pos), strength) != Some(strength)
    };
    if changed && let Some(state) = level.block_state(&*host, pos) {
        let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::OutputSignal);
    }
}

/// The generator: load fuel when upstream would, burn one tick and make 20 FE, then queue itself
/// for the energy push. True when the saved state or the fuel slot changed.
pub(crate) fn tick_generator(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let powered = level.is_some_and(|level| level.has_neighbor_signal(&*host, pos));
    let before = read_generator(saved);
    let mut state = before.clone();
    let mut changed = false;
    if state.wants_fuel(powered)
        && let Some(stack) = items.get(INPUT_SLOT).and_then(Option::clone)
        && state.load_fuel(fuel_burn_time(&*host, &stack))
    {
        items[INPUT_SLOT] = consume_one(&*host, &stack);
        changed = true;
    }
    if state.tick() > 0 {
        changed = true;
    }
    changed |= state != before;
    write_generator(saved, &state);
    if state.energy > 0
        && let Some(level) = level
    {
        queue_push(level, pos);
    }
    changed
}

/// The crusher: find the first matching recipe, check the output room and let the pure state
/// machine spend FE and advance. A finished operation applies the guaranteed output, then the
/// chance roll (`Level.random.nextFloat`). True when anything moved.
pub(crate) fn tick_crusher(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let input = items.get(INPUT_SLOT).and_then(Option::clone);
    let recipe = input.as_ref().and_then(|stack| find_recipe(&*host, stack));
    let mut output_one = None;
    if let Some(stack) = items.get(OUTPUT_ONE).and_then(Option::as_ref) {
        output_one = Some((item_id(&*host, stack), stack.count() as i32));
    }
    let mut output_two = None;
    if let Some(stack) = items.get(OUTPUT_TWO).and_then(Option::as_ref) {
        output_two = Some((item_id(&*host, stack), stack.count() as i32));
    }
    let has_work = recipe.as_ref().is_some_and(|recipe| {
        can_crush(
            recipe,
            output_one
                .as_ref()
                .map(|(item, count)| (item.as_str(), *count)),
            output_two
                .as_ref()
                .map(|(item, count)| (item.as_str(), *count)),
            |item| max_stack(&*host, item) as i32,
        )
    });
    let before = read_crusher(saved);
    let mut state = before.clone();
    let step = state.tick(has_work);
    if step == Step::Finished
        && let Some(recipe) = recipe.as_ref()
    {
        let roll = level
            .and_then(|level| level.with_random(host, |random| random.next_float()))
            .unwrap_or(1.0);
        finish_operation(
            &*host, items, INPUT_SLOT, OUTPUT_ONE, OUTPUT_TWO, recipe, roll,
        );
    }
    write_crusher(saved, &state);
    step != Step::Idle || state != before
}

/// One bonus roll, `level.random.nextFloat()` at this tick. A helper rather than a closure so the
/// mutable borrow of the host ends before the next slot write.
fn crush_roll(host: &mut dyn ServerHost, level: Option<LevelRef>) -> f32 {
    level
        .and_then(|level| level.with_random(host, |random| random.next_float()))
        .unwrap_or(1.0)
}

/// One server tick of the Double Crusher: auto-split (upstream's button flag) runs first, then
/// both crush tracks advance against the one shared FE buffer, then each finished track applies
/// its own recipe. Upstream computes both `canCrushOn` answers before running either track.
pub(crate) fn tick_double_crusher(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let before = read_double_crusher(saved);
    let mut state = before.clone();
    let mut changed = false;

    // Upstream `autoSplit(inv, 0, 3)` only when `isDouble && isAutoSplit`.
    if state.auto_split {
        let first = items.get(INPUT_SLOT).and_then(Option::as_ref);
        let second = items.get(INPUT_TWO).and_then(Option::as_ref);
        let same =
            first.is_some_and(|first| second.is_some_and(|second| first.item() == second.item()));
        let counts = |stack: Option<&ItemStack>| -> i32 { stack.map_or(0, |s| s.count() as i32) };
        if let Some((new_first, new_second)) =
            auto_split(counts(first), counts(second), same, DEFAULT_STACK as i32)
        {
            // Keep each slot's own stack (its components included), changing only the count.
            for (slot, wanted) in [(INPUT_SLOT, new_first), (INPUT_TWO, new_second)] {
                if let Some(stack) = items.get(slot).and_then(Option::as_ref)
                    && stack.count() as i32 != wanted
                    && wanted > 0
                {
                    let mut stack = stack.clone();
                    if stack.set_count(wanted as u32).is_ok() {
                        items[slot] = Some(stack);
                        changed = true;
                    }
                } else if wanted > 0 && items.get(slot).and_then(Option::as_ref).is_none() {
                    // The other side held the stack being split; upstream moves its copy here.
                    let donor = if slot == INPUT_SLOT {
                        items.get(INPUT_TWO).and_then(Option::as_ref)
                    } else {
                        items.get(INPUT_SLOT).and_then(Option::as_ref)
                    };
                    if let Some(mut moved) = donor.cloned()
                        && moved.set_count(wanted as u32).is_ok()
                    {
                        items[slot] = Some(moved);
                        changed = true;
                    }
                }
            }
        }
    }

    // Both `canCrushOn` answers are read before either track finishes.
    let track = |items: &[Option<ItemStack>], input: usize, out1: usize, out2: usize| {
        let stack = items.get(input).and_then(Option::clone);
        let recipe = stack.as_ref().and_then(|stack| find_recipe(&*host, stack));
        let slot_count = |index: usize| {
            items
                .get(index)
                .and_then(Option::as_ref)
                .map(|stack| (item_id(&*host, stack), stack.count() as i32))
        };
        let one = slot_count(out1);
        let two = slot_count(out2);
        let has_work = recipe.as_ref().is_some_and(|recipe| {
            can_crush(
                recipe,
                one.as_ref().map(|(item, count)| (item.as_str(), *count)),
                two.as_ref().map(|(item, count)| (item.as_str(), *count)),
                |item| max_stack(&*host, item) as i32,
            )
        });
        (recipe, has_work)
    };
    let (first_recipe, first_work) = track(items, INPUT_SLOT, OUTPUT_ONE, OUTPUT_TWO);
    let (second_recipe, second_work) = track(items, INPUT_TWO, OUTPUT_TWO_ONE, OUTPUT_TWO_TWO);
    let (first_step, second_step) = state.tick(first_work, second_work);
    if first_step == Step::Finished
        && let Some(recipe) = first_recipe.as_ref()
    {
        let roll = crush_roll(host, level);
        finish_operation(
            &*host, items, INPUT_SLOT, OUTPUT_ONE, OUTPUT_TWO, recipe, roll,
        );
    }
    if second_step == Step::Finished
        && let Some(recipe) = second_recipe.as_ref()
    {
        let roll = crush_roll(host, level);
        finish_operation(
            &*host,
            items,
            INPUT_TWO,
            OUTPUT_TWO_ONE,
            OUTPUT_TWO_TWO,
            recipe,
            roll,
        );
    }
    changed |= first_step != Step::Idle
        || second_step != Step::Idle
        || state.first != before.first
        || state.second != before.second;
    write_double_crusher(saved, &state);
    changed || state.energy != before.energy || state.auto_split != before.auto_split
}

/// A finished operation: the guaranteed result, the chance result and one input item. The
/// Double Crusher calls this twice a tick with the other slot triple (3, 4, 5).
fn finish_operation(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    input: usize,
    output_one: usize,
    output_two: usize,
    recipe: &CrushingRecipe,
    roll: f32,
) {
    grow_output(host, items, output_one, recipe.guaranteed());
    if let Some(bonus) = bonus_for(recipe, roll) {
        grow_output(host, items, output_two, bonus);
    }
    let Some(stack) = items.get_mut(input).and_then(Option::take) else {
        return;
    };
    if let Some(left) = stack.shrink(1) {
        items[input] = Some(left);
    }
}

/// Add one result to an output slot: the same item with room, or an empty slot; a different item
/// leaves the slot alone (upstream's `canCrushOn` gate never lets that happen).
pub(crate) fn grow_output(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    slot: usize,
    result: &CrushResult,
) {
    let Some(key) = item_key(host, &result.item) else {
        return;
    };
    let limit = host.max_stack_size(key).unwrap_or(DEFAULT_STACK);
    let count = (result.count.max(0) as u32).min(limit);
    match items.get(slot).and_then(Option::as_ref) {
        Some(stack) if stack.item() == key => {
            let mut stack = stack.clone();
            let merged = stack.count().saturating_add(count).min(limit);
            if stack.set_count(merged).is_ok() {
                items[slot] = Some(stack);
            }
        }
        Some(_) => {}
        None => items[slot] = ItemStack::new(key, count),
    }
}

// ---------------------------------------------------------------------------
// The Powered Furnace's two smelt tracks
// ---------------------------------------------------------------------------

/// The result of the vanilla `RecipeType.SMELTING` recipe for one stack. The pin's matched lookup
/// (`LevelRef::recipe_for`) covers smelting, so unlike the crusher's custom type this machine needs
/// no recipe serializer — `TileEntityPoweredFurnace.getRecipeForInput` reads the vanilla table.
fn smelt_result(host: &dyn Host, level: Option<LevelRef>, stack: &ItemStack) -> Option<ItemStack> {
    let level = level?;
    let recipe_type = Identifier::parse(SMELTING).ok()?;
    level
        .recipe_for(host, &recipe_type, &RecipeInput::Single(stack.clone()))
        .ok()
        .flatten()
        .map(|matched| matched.output)
}

/// Upstream `canSmeltOn(input, output)`: a smelting recipe exists for the input, and the output
/// slot is empty or holds the same item with room for one more result.
fn can_smelt(
    host: &dyn Host,
    level: Option<LevelRef>,
    items: &[Option<ItemStack>],
    input: usize,
    output: usize,
) -> Option<ItemStack> {
    let stack = items.get(input).and_then(Option::as_ref)?;
    let result = smelt_result(host, level, stack)?;
    match items.get(output).and_then(Option::as_ref) {
        None => Some(result),
        Some(held) if held.item() == result.item() => {
            let limit = host.max_stack_size(held.item()).unwrap_or(DEFAULT_STACK);
            (held.count().saturating_add(result.count()) <= limit).then_some(result)
        }
        Some(_) => None,
    }
}

/// One server tick of the Powered Furnace: auto-split first (upstream's button flag), then both
/// `canSmeltOn` answers before either track runs, then track one before track two against the
/// one shared 30,000 FE buffer. Each track spends 25 FE and finishes after 80 ticks.
pub(crate) fn tick_powered_furnace(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    saved: &mut Tag,
    items: &mut [Option<ItemStack>],
) -> bool {
    let before = read_powered_furnace(saved);
    let mut state = before.clone();
    let mut changed = false;

    if state.auto_split {
        changed |= split_input_stack(items, INPUT_SLOT, FURNACE_INPUT_TWO);
    }

    // Both answers are read before either track finishes; track one runs first, so track two
    // sees the FE that track one just spent.
    let first_result = can_smelt(&*host, level, items, INPUT_SLOT, FURNACE_OUTPUT_ONE);
    let second_result = can_smelt(&*host, level, items, FURNACE_INPUT_TWO, FURNACE_OUTPUT_TWO);
    let (first_step, second_step) = state.tick(first_result.is_some(), second_result.is_some());
    if first_step == Step::Finished
        && let Some(result) = first_result
    {
        finish_smelt(&*host, items, INPUT_SLOT, FURNACE_OUTPUT_ONE, result);
    }
    if second_step == Step::Finished
        && let Some(result) = second_result
    {
        finish_smelt(&*host, items, FURNACE_INPUT_TWO, FURNACE_OUTPUT_TWO, result);
    }
    changed |= first_step != Step::Idle
        || second_step != Step::Idle
        || state.first != before.first
        || state.second != before.second;
    write_powered_furnace(saved, &state);
    changed || state.energy != before.energy || state.auto_split != before.auto_split
}

/// `autoSplit(inv, slot1, slot2)` on the furnace's two input slots (0 and 2, where the Double
/// Crusher uses 0 and 3). The pure halving/room rule is the one helper both machines share;
/// each slot keeps its own stack, only the count changes.
fn split_input_stack(
    items: &mut [Option<ItemStack>],
    first_slot: usize,
    second_slot: usize,
) -> bool {
    let first = items.get(first_slot).and_then(Option::as_ref);
    let second = items.get(second_slot).and_then(Option::as_ref);
    let same =
        first.is_some_and(|first| second.is_some_and(|second| first.item() == second.item()));
    let counts = |stack: Option<&ItemStack>| -> i32 { stack.map_or(0, |s| s.count() as i32) };
    let Some((new_first, new_second)) =
        auto_split(counts(first), counts(second), same, DEFAULT_STACK as i32)
    else {
        return false;
    };
    let mut changed = false;
    for (slot, wanted) in [(first_slot, new_first), (second_slot, new_second)] {
        if wanted <= 0 {
            continue;
        }
        if let Some(stack) = items.get(slot).and_then(Option::as_ref) {
            if stack.count() as i32 != wanted {
                let mut stack = stack.clone();
                if stack.set_count(wanted as u32).is_ok() {
                    items[slot] = Some(stack);
                    changed = true;
                }
            }
        } else {
            let donor = if slot == first_slot {
                second_slot
            } else {
                first_slot
            };
            if let Some(mut moved) = items.get(donor).and_then(Option::as_ref).cloned()
                && moved.set_count(wanted as u32).is_ok()
            {
                items[slot] = Some(moved);
                changed = true;
            }
        }
    }
    changed
}

/// One finished smelt: add the result to its output slot (or grow the same stack) and shrink the
/// input by one, as upstream's `finishBurning` does.
fn finish_smelt(
    host: &dyn Host,
    items: &mut [Option<ItemStack>],
    input: usize,
    output: usize,
    result: ItemStack,
) {
    let limit = host.max_stack_size(result.item()).unwrap_or(DEFAULT_STACK);
    match items.get(output).and_then(Option::as_ref) {
        Some(held) if held.item() == result.item() => {
            let mut held = held.clone();
            let merged = held.count().saturating_add(result.count()).min(limit);
            if held.set_count(merged).is_ok() {
                items[output] = Some(held);
            }
        }
        Some(_) => {}
        None => items[output] = Some(result),
    }
    let Some(stack) = items.get_mut(input).and_then(Option::take) else {
        return;
    };
    if let Some(left) = stack.shrink(1) {
        items[input] = Some(left);
    }
}

// ---------------------------------------------------------------------------
// The Atomic Reconstructor's tick and beam
// ---------------------------------------------------------------------------

/// The block ids vanilla reads as empty (`Level.isEmptyBlock`): the beam passes through them.
fn is_air(id: &str) -> bool {
    matches!(
        id,
        "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air"
    )
}

/// The block's own item (`new ItemStack(state.getBlock())`), which is what a laser recipe names.
fn block_item_stack(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<ItemStack> {
    let block = level.block(host, pos)?;
    let item = host.block_item(block)?;
    ItemStack::new(item, 1)
}

/// The direction the machine faces (`getOrientation` → `WorldUtil.getDirectionByPistonRotation`),
/// read from the block's own `facing` state.
fn facing_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<crate::runtime::Facing> {
    let name = level.block_property(host, pos, "facing")?;
    crate::runtime::Facing::from_name(&name)
}

/// One server tick of the reconstructor: the cycle, then the shot and its beam. True when the
/// saved state changed.
pub(crate) fn tick_reconstructor(
    host: &mut dyn ServerHost,
    level: Option<LevelRef>,
    pos: [i32; 3],
    saved: &mut Tag,
    lens: Option<&str>,
) -> bool {
    let before = read_reconstructor(saved);
    let mut state = before.clone();
    let signal = Signal::of(level.is_some_and(|level| level.has_neighbor_signal(&*host, pos)));
    if state.tick(signal)
        && let Some(level) = level
    {
        fire_beam(host, level, pos, &mut state, lens);
    }
    let changed = state != before;
    write_reconstructor(saved, &state);
    changed
}

/// `MethodHandler.invokeReconstructor`: pay the shot's 1000 CF, then walk the beam outward,
/// converting the 3x3 plane around each block it meets. The beam stops at the first block that
/// is not air, or after the installed lens's own reach (ten blocks, thirty for the detonator).
fn fire_beam(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    state: &mut Reconstructor,
    lens: Option<&str>,
) {
    let Some(facing) = facing_at(&*host, level, pos) else {
        return;
    };
    // `invokeReconstructor` asks the installed lens for its own `invoke` and `getDistance`. The
    // default conversion lens runs the plane + item halves; `LensMining` swaps the one block it
    // sights. An empty slot is upstream's `lensDefaultConversion`.
    //
    // The lens id is handed in from the tick's own block-entity snapshot: during its tick a block
    // entity is out of the world's map, so `host.block_entity(level, pos)` would answer none here
    // and every installed lens would silently read as the default one.
    let effect = LensEffect::of(lens.unwrap_or(""));
    if state.fire().is_none() {
        return;
    }
    let step = facing.offset();
    for distance in 1..=effect.distance() {
        let hit = [
            pos[0] + step[0] * distance,
            pos[1] + step[1] * distance,
            pos[2] + step[2] * distance,
        ];
        let solid = match effect {
            LensEffect::Conversion => {
                convert_plane(host, level, hit, facing, state);
                convert_items(host, level, pos, hit, facing, state);
                block_id(&*host, level, hit).is_some_and(|id| !is_air(&id))
            }
            LensEffect::Mining => mining_step(host, level, hit, state),
            LensEffect::Detonation => detonation_step(host, level, hit, state),
            LensEffect::Killer => killer_step(host, level, hit, state),
            LensEffect::Disenchanting => disenchanting_step(host, level, hit, state),
        };
        if solid || distance == effect.distance() {
            break;
        }
    }
}

/// `LensDetonation.invoke` at one beam step: a sourceless radius-10 blast centred on the sighted
/// block, then the lens's own 250,000 CF. Upstream passes `null` as the explosion's source (the
/// pin's `None`), `fire = true` and `ExplosionInteraction.NONE`: at this pin that means the blast
/// hurts and pushes entities and lights some of the air over solid blocks, but **keeps blocks** —
/// the stone it sights stays. The beam stops at any non-air sight, even when the buffer cannot pay
/// or the host refuses the blast; air lets it walk on. This is deliberately not a `set_block`
/// "break": the real `LevelRef::explode` surface is used, with the artefact's own interaction.
fn detonation_step(
    host: &mut dyn ServerHost,
    level: LevelRef,
    hit: [i32; 3],
    state: &mut Reconstructor,
) -> bool {
    let Some(id) = block_id(&*host, level, hit) else {
        return detonation_stop(true);
    };
    let air = is_air(&id);
    if !air && state.can_afford(DETONATION_LENS_ENERGY) {
        let centre = [
            f64::from(hit[0]) + 0.5,
            f64::from(hit[1]) + 0.5,
            f64::from(hit[2]) + 0.5,
        ];
        // Charge only on a blast that actually happened: a refused explode (a parked level or
        // an unloaded chunk) must not silently eat 250,000 CF. Upstream ignores the blast's
        // result; here the cost is charged only where an explosion was actually set off.
        if level
            .explode(
                &mut *host,
                None,
                centre,
                DETONATION_BLAST_RADIUS,
                true,
                ExplosionInteraction::None,
                ExplosionSettings::default(),
            )
            .is_ok()
        {
            state.spend(DETONATION_LENS_ENERGY);
        }
    }
    detonation_stop(air)
}

/// A stable, version-4-shaped key for the fake player a killer shot borrows. Derived from the
/// hit cell so two machines firing in the same tick do not share the game's fake-player map;
/// the fake is removed again at the end of the step (the same pattern `industrialforegoing` uses).
fn killer_fake_uuid(hit: [i32; 3]) -> u128 {
    let mut hash: u128 = 0x9e37_79b9_7f4a_7c15_6a09_e667_f3bc_c908;
    for byte in hit.into_iter().flat_map(i32::to_le_bytes) {
        hash ^= u128::from(byte);
        hash = hash.wrapping_mul(0x0000_0000_0100_0000_0000_0000_0000_01b3_u128);
    }
    (hash & !(0xf_u128 << 76)) | (0x4_u128 << 76) | (0x2_u128 << 62)
}

/// `LensKiller.invoke` (through `LensDeath.invoke`) at one beam step: every living entity in the
/// sighted block's cell is hurt for 20 damage by a fake player's `playerAttack`, at 2,500 CF each.
/// Upstream queries the cell's entities **before** the `!hitState.isAir()` return, so a cow in an
/// air cell is hurt and the beam then walks on; a solid sight stops it after that hit. The pin has
/// no NeoForge `DamageSource`, but it has the fake player and `EntityRef::hurt`: the source is the
/// string `minecraft:player_attack` with the fake as its causing entity (vanilla `playerAttack`
/// names no direct attacker), which keeps the player credit the artefact's source carries.
fn killer_step(
    host: &mut dyn ServerHost,
    level: LevelRef,
    hit: [i32; 3],
    state: &mut Reconstructor,
) -> bool {
    let Some(id) = block_id(&*host, level, hit) else {
        return killer_stop(true);
    };
    let air = is_air(&id);
    let min = [f64::from(hit[0]), f64::from(hit[1]), f64::from(hit[2])];
    let max = [min[0] + 1.0, min[1] + 1.0, min[2] + 1.0];
    let Some(entities) = level.entities_in(&*host, min, max) else {
        return killer_stop(air);
    };
    let victims: Vec<_> = entities
        .into_iter()
        .filter(|entity| host.living(*entity).is_some())
        .collect();
    if !victims.is_empty()
        && state.can_afford(KILLER_LENS_ENERGY)
        && let Some(fake) = host.fake_player(level, killer_fake_uuid(hit), "[AA]")
    {
        let attacker = fake.entity();
        for entity in victims {
            if !state.can_afford(KILLER_LENS_ENERGY) {
                break;
            }
            state.spend(KILLER_LENS_ENERGY);
            let _ = entity.hurt(
                &mut *host,
                "minecraft:player_attack",
                KILLER_DAMAGE,
                None,
                Some(attacker),
            );
        }
        let _ = fake.remove_fake(&mut *host);
    }
    killer_stop(air)
}

/// The two 26.3 data components the disenchanting lens edits. `minecraft:enchantments` is a stack's
/// applied enchantments; `minecraft:stored_enchantments` is what makes a book an enchanted book.
/// Both use the same `ItemEnchantments` compound shape (enchantment id → level).
fn enchantments_component() -> ComponentId {
    ComponentId::new("minecraft:enchantments").expect("a namespaced component id")
}

fn stored_enchantments_component() -> ComponentId {
    ComponentId::new("minecraft:stored_enchantments").expect("a namespaced component id")
}

/// The enchantments compound on a stack, or `None` when it has none (the effective value is an
/// absent or empty component). The compound's keys are the enchantment ids in order.
fn enchantment_map(host: &dyn Host, stack: &ItemStack, id: &ComponentId) -> Option<Compound> {
    match ItemResource::of(stack).value(host, id)? {
        Tag::Compound(map) if !map.is_empty() => Some(map),
        _ => None,
    }
}

/// The level tag as an int, used only to order the compound for the pure first-enchantment rule;
/// the level tag itself is copied into the book so its NBT width is unchanged.
fn tag_level(tag: &Tag) -> i32 {
    match tag {
        Tag::Byte(value) => i32::from(*value),
        Tag::Short(value) => i32::from(*value),
        Tag::Int(value) => *value,
        Tag::Long(value) => *value as i32,
        _ => 0,
    }
}

/// `LensDisenchanting.invoke` at one beam step: the **hit cell's** `AABB(x,y,z,x+1,y+1,z+1)` (no
/// inflation, no `expandTowards`) must hold exactly one book (`minecraft:book` or
/// `minecraft:enchanted_book`, count 1) and one enchanted non-book item (count 1). The first
/// enchantment in `ItemEnchantments` order moves onto the book — a plain book becomes an enchanted
/// book carrying it — and is removed from the item; 250,000 CF is spent only then. Any other cell
/// returns false, so the beam walks on even through a solid sight (upstream's `invoke` returns
/// false unless a disenchant happened).
fn disenchanting_step(
    host: &mut dyn ServerHost,
    level: LevelRef,
    hit: [i32; 3],
    state: &mut Reconstructor,
) -> bool {
    if !state.can_afford(DISENCHANTING_LENS_ENERGY) {
        return disenchanting_stop(false);
    }
    let min = [f64::from(hit[0]), f64::from(hit[1]), f64::from(hit[2])];
    let max = [min[0] + 1.0, min[1] + 1.0, min[2] + 1.0];
    let Some(entities) = level.entities_in(&*host, min, max) else {
        return disenchanting_stop(false);
    };
    let ench_id = enchantments_component();
    let stored_id = stored_enchantments_component();
    let mut book: Option<(mod_api::ItemEntityRef, ItemStack)> = None;
    let mut source: Option<(mod_api::ItemEntityRef, ItemStack, Compound)> = None;
    for entity in entities {
        let Some(item) = host.item_entity(entity) else {
            continue;
        };
        let Some(stack) = item.stack(&*host) else {
            continue;
        };
        if stack.count() != 1 {
            continue;
        }
        let id = stack.item().id(&*host);
        if matches!(id.as_str(), "minecraft:book" | "minecraft:enchanted_book") {
            if book.is_some() {
                return disenchanting_stop(false);
            }
            book = Some((item, stack));
            continue;
        }
        let Some(map) = enchantment_map(&*host, &stack, &ench_id) else {
            continue;
        };
        if source.is_some() {
            return disenchanting_stop(false);
        }
        source = Some((item, stack, map));
    }
    let (Some((book_item, book_stack)), Some((source_item, source_stack, enchants))) =
        (book, source)
    else {
        return disenchanting_stop(false);
    };

    // Order the compound for the pure rule (it is a BTreeMap, so already ascending by id). The
    // rule decides which enchantment moves; the level tag is then read from the original compound
    // so its NBT width is preserved byte for byte on the book.
    let pairs: Vec<(String, i32)> = enchants
        .iter()
        .map(|(id, level)| (id.to_string_lossy(), tag_level(level)))
        .collect();
    let Some(((moved_id, _), _)) = disenchant_split(&pairs) else {
        return disenchanting_stop(false);
    };
    // `Compound`'s key type is not exported, so take the JavaString from a string tag's payload
    // (the same conversion the port's other NBT helpers use).
    let Tag::String(moved_key) = key_tag(moved_id.as_str()) else {
        return disenchanting_stop(false);
    };
    let Some(moved_level) = enchants.get(&moved_key).cloned() else {
        return disenchanting_stop(false);
    };

    let mut remaining = enchants.clone();
    remaining.remove(&moved_key);
    let Some(new_source) = ItemResource::of(&source_stack)
        .with_component(&*host, &ench_id, Tag::Compound(remaining))
        .ok()
        .and_then(|resource| resource.to_stack(1))
    else {
        return disenchanting_stop(false);
    };

    let mut stored = enchantment_map(&*host, &book_stack, &stored_id).unwrap_or_default();
    stored.insert(moved_key, moved_level);
    let Some(new_book) = ItemResource::of(&book_stack)
        .with_component(&*host, &stored_id, Tag::Compound(stored))
        .ok()
        .and_then(|resource| resource.to_stack(1))
    else {
        return disenchanting_stop(false);
    };

    let mut conversion = DisenchantConversion {
        host,
        book_item,
        book_original: book_stack,
        book_new: new_book,
        source_item,
        source_original: source_stack,
        source_new: new_source,
    };
    disenchanting_stop(convert(&mut conversion, DISENCHANTING_LENS_ENERGY, state))
}

/// The two item-entity stack writes of one disenchant, ordered by [`convert`]: the book and the
/// item are rewritten in place (upstream discards both and spawns fresh entities; the pin stages a
/// stack write with the block entity's tick snapshot, so in-place rewrites cannot duplicate an
/// item). A refused second write restores the first before the whole conversion is abandoned.
struct DisenchantConversion<'a> {
    host: &'a mut dyn ServerHost,
    book_item: mod_api::ItemEntityRef,
    book_original: ItemStack,
    book_new: ItemStack,
    source_item: mod_api::ItemEntityRef,
    source_original: ItemStack,
    source_new: ItemStack,
}

impl Conversion for DisenchantConversion<'_> {
    fn remove_source(&mut self) -> bool {
        if !self
            .book_item
            .set_stack(&mut *self.host, self.book_new.clone())
            .unwrap_or(false)
        {
            return false;
        }
        if !self
            .source_item
            .set_stack(&mut *self.host, self.source_new.clone())
            .unwrap_or(false)
        {
            let _ = self
                .book_item
                .set_stack(&mut *self.host, self.book_original.clone());
            return false;
        }
        true
    }

    fn emit_result(&mut self) -> bool {
        true // both stacks already hold the result
    }

    fn restore_source(&mut self) {
        let _ = self
            .book_item
            .set_stack(&mut *self.host, self.book_original.clone());
        let _ = self
            .source_item
            .set_stack(&mut *self.host, self.source_original.clone());
    }
}

/// `LensMining.invoke` at one beam step: the sighted block (not the 3x3 plane) is swapped for a
/// weighted-random ore from `actuallyadditions:mining_lens`. Air lets the beam continue; any
/// non-air block stops it, exactly upstream's `return true`, even when the buffer cannot pay or no
/// recipe matches. The 60,000 CF is charged only when a result block was actually placed.
fn mining_step(
    host: &mut dyn ServerHost,
    level: LevelRef,
    hit: [i32; 3],
    state: &mut Reconstructor,
) -> bool {
    let Some(id) = block_id(&*host, level, hit) else {
        return false;
    };
    if is_air(&id) {
        return false;
    }
    if !state.can_afford(MINING_LENS_ENERGY) {
        return true;
    }
    let Some(stack) = block_item_stack(&*host, level, hit) else {
        return true;
    };
    let recipes = find_mining_recipes(&*host, &stack);
    let total = recipes
        .iter()
        .fold(0_i64, |sum, recipe| sum + i64::from(recipe.weight));
    if total <= 0 || total > i64::from(i32::MAX) {
        return true;
    }
    // `WeightedRandom.getRandomItem` uses `random.nextInt(totalWeight)` from the level's own
    // stream, so a `/reload`-changed table is read before the draw.
    let Some(roll) = level.with_random(&mut *host, |random| {
        random.next_int_bound(total as i32).ok()
    }) else {
        return true;
    };
    let Some(roll) = roll else {
        return true;
    };
    let Some(recipe) = pick_weighted(&recipes, roll) else {
        return true;
    };
    let Some(key) = recipe.result_id().and_then(|id| item_key(&*host, id)) else {
        return true;
    };
    let Some(block) = host.item_block(key) else {
        return true;
    };
    let Some(placed) = host.block_state_default(block) else {
        return true;
    };
    let original = level.block_state(&*host, hit);
    let mut conversion = MiningConversion {
        host,
        level,
        at: hit,
        original,
        placed,
    };
    let _ = convert(&mut conversion, MINING_LENS_ENERGY, state);
    true
}

/// The miner's single block write: the result's default state goes over the source in one write,
/// as upstream's `BlockItem` branch does (its `levelEvent(2001)` is the beam visual, still absent).
struct MiningConversion<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    original: Option<BlockState>,
    placed: BlockState,
}

impl Conversion for MiningConversion<'_> {
    fn remove_source(&mut self) -> bool {
        self.level
            .set_block(
                &mut *self.host,
                self.at,
                self.placed,
                BlockUpdateFlags::CLIENTS,
            )
            .unwrap_or(false)
    }

    fn emit_result(&mut self) -> bool {
        true // remove_source wrote the result over the source
    }

    fn restore_source(&mut self) {
        let Some(state) = self.original else {
            return;
        };
        let _ = self
            .level
            .set_block(&mut *self.host, self.at, state, BlockUpdateFlags::CLIENTS);
    }
}

/// `MethodHandler.invokeConversionLens`'s item half: the dropped items in the box between the
/// machine and the block the beam hit, of which one entity per beam step is converted (upstream
/// `break`s after the first). A stack larger than the buffer can pay for converts the affordable
/// part and keeps its remainder as an input entity; the output carries [`CONVERTED_MARKER`] so a
/// later step (whose box has grown) cannot convert it again.
fn convert_items(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    hit: [i32; 3],
    facing: crate::runtime::Facing,
    state: &mut Reconstructor,
) {
    let (min, max) = item_scan_box(pos, hit, facing);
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
        let tags = entity.tags(&*host).unwrap_or_default();
        if !may_convert(&tags, stack.count()) {
            continue;
        }
        let Some(recipe) = find_laser_recipe(&*host, &stack) else {
            continue;
        };
        let items = items_possible(state.energy, recipe.energy, stack.count());
        if items == 0 {
            continue;
        }
        let found = ScannedItem {
            entity,
            item,
            stack,
        };
        if convert_item(host, level, found, &recipe, items, state) {
            return;
        }
    }
}

/// One dropped item the beam's box holds: the entity (for its position), the item entity (for its
/// stack write) and the stack it carried when it was scanned.
struct ScannedItem {
    entity: mod_api::EntityRef,
    item: mod_api::ItemEntityRef,
    stack: ItemStack,
}

/// One dropped item's conversion: the recipe's result at `items` copies (upstream overwrites the
/// result's own count with it), the input entity keeping what is left of the stack. The writes go
/// in [`convert`]'s order — the input gives up its converted copies, then the result appears, then
/// the price — so a host that refuses the spawn gets its stack back instead of losing items.
fn convert_item(
    host: &mut dyn ServerHost,
    level: LevelRef,
    found: ScannedItem,
    recipe: &LaserRecipe,
    items: u32,
    state: &mut Reconstructor,
) -> bool {
    let result_json = recipe.result.to_string();
    let Some(result) = host.recipe_result(&result_json).ok().flatten() else {
        return false;
    };
    let mut output = result;
    if output.set_count(items).is_err() {
        return false;
    }
    let Some(position) = found.entity.position(&*host) else {
        return false;
    };
    let original = found.stack.clone();
    let remainder = found.stack.shrink(items);
    let mut conversion = ItemConversion {
        host,
        level,
        entity: found.entity,
        item: found.item,
        position,
        original,
        remainder,
        output,
        replaced: false,
    };
    let price = recipe
        .energy
        .saturating_mul(i32::try_from(items).unwrap_or(i32::MAX));
    convert(&mut conversion, price, state)
}

/// The item half of one conversion, as the three writes [`convert`] orders. A whole-stack
/// conversion rewrites the entity in place (upstream discards it and spawns the result); a partial
/// one leaves the remainder on the entity and drops the output beside it, and puts the whole stack
/// back if that drop is refused.
struct ItemConversion<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
    /// The entity the beam found, which carries [`CONVERTED_MARKER`] once it holds the result.
    entity: mod_api::EntityRef,
    item: mod_api::ItemEntityRef,
    position: [f64; 3],
    /// The stack the entity held, for the retraction.
    original: ItemStack,
    /// What the entity keeps; `None` when the whole stack converts and the entity becomes the result.
    remainder: Option<ItemStack>,
    output: ItemStack,
    /// `remove_source` wrote the result itself, so there is nothing left to emit.
    replaced: bool,
}

impl Conversion for ItemConversion<'_> {
    fn remove_source(&mut self) -> bool {
        match self.remainder.take() {
            None => {
                let wrote = self
                    .item
                    .set_stack(&mut *self.host, self.output.clone())
                    .unwrap_or(false);
                self.replaced = wrote;
                wrote
            }
            Some(remainder) => self
                .item
                .set_stack(&mut *self.host, remainder)
                .unwrap_or(false),
        }
    }

    fn emit_result(&mut self) -> bool {
        if self.replaced {
            // The entity holds the result itself: mark it so a later beam step (whose box has
            // grown) cannot convert it again.
            self.entity.add_tag(&mut *self.host, CONVERTED_MARKER);
            return true;
        }
        let spawned = self
            .level
            .spawn_item(
                &mut *self.host,
                self.position[0],
                self.position[1],
                self.position[2],
                self.output.clone(),
                CONVERTED_PICKUP_DELAY,
            )
            .ok()
            .flatten();
        let Some(spawned) = spawned else {
            return false;
        };
        spawned.add_tag(&mut *self.host, CONVERTED_MARKER);
        true
    }

    fn restore_source(&mut self) {
        if self.replaced {
            return;
        }
        let _ = self.item.set_stack(&mut *self.host, self.original.clone());
    }
}

/// `MethodHandler.invokeConversionLens`'s block half: every block of the plane the hit block sits
/// in whose laser recipe the remaining CF still covers, in upstream's order. A block with no
/// recipe, or one the buffer cannot pay for, is left alone and the scan goes on.
fn convert_plane(
    host: &mut dyn ServerHost,
    level: LevelRef,
    hit: [i32; 3],
    facing: crate::runtime::Facing,
    state: &mut Reconstructor,
) {
    for at in conversion_plane(hit, facing) {
        if block_id(&*host, level, at).is_none_or(|id| is_air(&id)) {
            continue;
        }
        let Some(stack) = block_item_stack(&*host, level, at) else {
            continue;
        };
        let Some(recipe) = find_laser_recipe(&*host, &stack) else {
            continue;
        };
        if !state.can_afford(recipe.energy) {
            continue;
        }
        apply_conversion(host, level, at, &recipe, state);
    }
}

/// One block's conversion. A block result replaces the source in a single write (upstream's
/// `BlockItem` branch); any other result is dropped as an item at the block's centre after the
/// source block is gone, and the block is put back if the drop is refused. Upstream spawns the
/// result first and ignores `removeBlock`'s answer, which can leave both the input block and its
/// output in the world (notes.md, "Upstream defects fixed").
fn apply_conversion(
    host: &mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    recipe: &LaserRecipe,
    state: &mut Reconstructor,
) {
    let result_json = recipe.result.to_string();
    let Some(result) = host.recipe_result(&result_json).ok().flatten() else {
        return;
    };
    if result.count() == 0 {
        return;
    }
    let original = level.block_state(&*host, at);
    let centre = [
        f64::from(at[0]) + 0.5,
        f64::from(at[1]) + 0.5,
        f64::from(at[2]) + 0.5,
    ];
    let mut conversion = BlockConversion {
        host,
        level,
        at,
        original,
        result,
        centre,
        replaced: false,
    };
    let _ = convert(&mut conversion, recipe.energy, state);
}

/// The block half of one conversion, as the three writes [`convert`] orders.
struct BlockConversion<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
    at: [i32; 3],
    /// The state the source was in, so a refused drop can put it back.
    original: Option<BlockState>,
    result: ItemStack,
    centre: [f64; 3],
    /// `remove_source` placed the result over the source, so there is nothing left to emit.
    replaced: bool,
}

impl Conversion for BlockConversion<'_> {
    fn remove_source(&mut self) -> bool {
        if let Some(block) = self.host.item_block(self.result.item()) {
            let Some(state) = self.host.block_state_default(block) else {
                return false;
            };
            let placed = self
                .level
                .set_block(&mut *self.host, self.at, state, BlockUpdateFlags::CLIENTS)
                .unwrap_or(false);
            self.replaced = placed;
            return placed;
        }
        self.level.remove_block(&mut *self.host, self.at, false)
    }

    fn emit_result(&mut self) -> bool {
        if self.replaced {
            return true;
        }
        self.level
            .spawn_item(
                &mut *self.host,
                self.centre[0],
                self.centre[1],
                self.centre[2],
                self.result.clone(),
                10,
            )
            .ok()
            .flatten()
            .is_some()
    }

    fn restore_source(&mut self) {
        if self.replaced {
            return;
        }
        let Some(state) = self.original else {
            return;
        };
        let _ = self
            .level
            .set_block(&mut *self.host, self.at, state, BlockUpdateFlags::CLIENTS);
    }
}

// ---------------------------------------------------------------------------
// The energy push
// ---------------------------------------------------------------------------

/// Generator positions queued for an energy push, by level: a block entity is out of the world
/// during its own tick, so the push happens at `level_tick_post`, where both are back.
static PUSH: Mutex<Vec<(LevelRef, [i32; 3])>> = Mutex::new(Vec::new());

/// Queue one generator (or Enervator) for its level's push, once.
pub(crate) fn queue_push(level: LevelRef, pos: [i32; 3]) {
    let mut queue = PUSH.lock().expect("the push queue lock is held");
    if !queue
        .iter()
        .any(|(queued, at)| *queued == level && *at == pos)
    {
        queue.push((level, pos));
    }
}

/// Drop every queued push (a world closed: its positions belong to it).
pub(crate) fn clear_push_queue() {
    PUSH.lock().expect("the push queue lock is held").clear();
}

/// After a level's tick: every queued generator pushes its FE into the machines beside it, through
/// the energy capabilities (`move_energy`, the counterpart of `native_move_energy`).
pub(crate) fn on_level_tick_post(host: &mut dyn ServerHost, level: LevelRef) {
    let queued = {
        let mut queue = PUSH.lock().expect("the push queue lock is held");
        std::mem::take(&mut *queue)
    };
    if queued.is_empty() {
        return;
    }
    let mut later = Vec::new();
    for (queued_level, generator) in queued {
        if queued_level != level {
            later.push((queued_level, generator));
            continue;
        }
        let kind = block_id(host, level, generator);
        if kind.as_deref() == Some(GENERATOR) {
            push_machine_energy(host, level, generator, GENERATOR_MAX_EXTRACT);
        } else if kind.as_deref() == Some(crate::charger::ENERVATOR) {
            // The Enervator shares its buffer to its neighbours (upstream's
            // `ISharingEnergyProvider`), through the same extract capability.
            push_machine_energy(
                host,
                level,
                generator,
                crate::runtime::ENERVATOR_MAX_EXTRACT,
            );
        } else if kind.as_deref() == Some(crate::batterybox::BATTERY_BOX) {
            // The Battery Box pushes its slot battery into the disabled batteries of
            // the boxes beside it, split evenly (upstream's `energyPushOffLoop`).
            crate::batterybox::push_battery(host, level, generator);
        } else if kind.as_deref().is_some_and(crate::laserrelay::is_relay) {
            // The Energy Laser Relay moves its buffer over its linked network
            // (`TileEntityLaserRelayEnergy.transmitEnergy`).
            crate::laserrelay::transfer(host, level, generator);
            // ... and publishes its exact 23-box shape once per facing (0.2.72).
            crate::laserrelay::publish_shape(host, level, generator);
        } else if kind.as_deref() == Some(crate::shock::SHOCK) {
            // The Shock Suppressor publishes its exact 22-box shape once (0.2.76).
            crate::shock::publish_shape(host, level, generator);
        } else if kind.as_deref() == Some(crate::heat::HEAT) {
            // The Heat Collector publishes its exact 38-box shape once and shares its FE to
            // all six neighbours (upstream's `ISharingEnergyProvider`).
            crate::heat::publish_shape(host, level, generator);
            crate::heat::share_energy(host, level, generator);
        } else if kind.as_deref() == Some(crate::leaf::LEAF) {
            // The Leaf Generator shares its FE to all six neighbours (upstream's
            // `ISharingEnergyProvider`).
            crate::leaf::share_energy(host, level, generator);
        } else if kind.as_deref() == Some(crate::bio::BIO) {
            // The Bio Reactor shares its FE to all six neighbours (upstream's
            // `ISharingEnergyProvider`).
            crate::bio::share_energy(host, level, generator);
        } else if kind.as_deref() == Some(crate::firework::FIREWORK) {
            // The Firework Box publishes its exact 22-box shape once (0.2.80).
            crate::firework::publish_shape(host, level, generator);
        }
    }
    if !later.is_empty() {
        PUSH.lock()
            .expect("the push queue lock is held")
            .extend(later);
    }
}

/// One machine's six neighbours: each machine beside it that takes FE in — either crusher, the
/// Atomic Reconstructor, the Powered Furnace and the Energizer — takes up to the source's
/// extract limit, as upstream's cables would.
fn push_machine_energy(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], limit: i32) {
    let limit = u32::try_from(limit).unwrap_or(0);
    for side in mod_api::Direction::ALL {
        let [dx, dy, dz] = side.normal();
        let neighbour = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
        let kind = block_id(host, level, neighbour);
        if kind.as_deref() != Some(CRUSHER)
            && kind.as_deref() != Some(DOUBLE_CRUSHER)
            && kind.as_deref() != Some(RECONSTRUCTOR)
            && kind.as_deref() != Some(POWERED_FURNACE)
            && kind.as_deref() != Some(crate::charger::ENERGIZER)
            && kind.as_deref() != Some(crate::firework::FIREWORK)
            && !kind
                .as_deref()
                .is_some_and(crate::laserrelay::is_energy_relay)
        {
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

/// The block id at a position, `None` for an unknown block.
pub(crate) fn block_id(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    level.block(host, pos).map(|key| key.id(host))
}

/// The facing a placement context gives: the player's own look, or UP for a directional
/// placer (`DirectionalPlaceContext.getNearestLookingDirection()` is DOWN,
/// `horizon-world/src/level/place.rs`, `nearest_looking_direction`, and every machine here
/// takes its opposite).
pub(crate) fn placement_facing(context: &mod_api::PlacementContext) -> Facing {
    match context.source {
        mod_api::PlacementSource::Player { yaw, pitch, .. } => facing_for_placement(yaw, pitch),
        _ => Facing::Up,
    }
}

/// The horizontal yaw a placement context gives: the player's, or 0 for a directional placer
/// (which carries no look, so the neutral yaw is all it can mean).
pub(crate) fn placement_yaw(context: &mod_api::PlacementContext) -> f32 {
    match context.source {
        mod_api::PlacementSource::Player { yaw, .. } => yaw,
        _ => 0.0,
    }
}

// ---------------------------------------------------------------------------
// The click
// ---------------------------------------------------------------------------

/// A right click on a machine: there is no GUI in slice 1, so the click inserts a matching item
/// (fuel or a recipe input) and an empty hand reads the status. The click is always claimed, so
/// the furnace template never opens its own menu and a refused item is never placed.
pub(crate) fn machine_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    let pos = click.pos;
    let kind = block_id(&*host, level, pos)?;
    if kind != GENERATOR && kind != CRUSHER && kind != DOUBLE_CRUSHER && kind != POWERED_FURNACE {
        return None;
    }
    let Some(held) = held.filter(|stack| stack.count() > 0) else {
        let line = status_line(host, pos);
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    };
    let accepted = if kind == GENERATOR {
        is_fuel(fuel_burn_time(&*host, held))
    } else if kind == POWERED_FURNACE {
        smelt_result(&*host, Some(level), held).is_some()
    } else {
        find_recipe(&*host, held).is_some()
    };
    if !accepted {
        let line = if kind == GENERATOR {
            format!("{} is not a fuel", item_id(&*host, held))
        } else if kind == POWERED_FURNACE {
            format!("{} has no smelting recipe", item_id(&*host, held))
        } else {
            format!("{} has no crushing recipe", item_id(&*host, held))
        };
        if let Some(player) = host.player(click.player) {
            let _ = player.action_bar(host, Text::literal(line));
        }
        return Some(InteractionResult::Success);
    }
    let hand = ItemPlace::PlayerHand {
        player: click.player,
        hand: click.hand,
    };
    // The Double Crusher has two input slots. Fill the empty one first, so two different
    // recipe inputs can be fed by two right clicks; then the stackable one (upstream's
    // shift-click routing tries slot 0 and then slot 3 for the same reason).
    let target = if kind == DOUBLE_CRUSHER {
        two_input_slot(host, level, pos, held, INPUT_TWO)
    } else if kind == POWERED_FURNACE {
        two_input_slot(host, level, pos, held, FURNACE_INPUT_TWO)
    } else {
        INPUT_SLOT
    };
    insert_from_hand(host, level, pos, held, &hand, target);
    Some(InteractionResult::Success)
}

/// Which of a two-input machine's input slots a right click fills: an empty one first, then one
/// already holding a stackable item. The Double Crusher uses slots 0 and 3, the Powered Furnace
/// 0 and 2. The GUI this port cannot show does this routing (upstream's shift-click tries the
/// first input and then the second for the same reason).
fn two_input_slot(
    host: &dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    second_input: usize,
) -> usize {
    let slot = |index: usize| {
        host.block_entity(level, pos)
            .and_then(|entity| entity.item_slot(host, index as u32).ok().flatten())
    };
    let first = slot(INPUT_SLOT);
    let second = slot(second_input);
    if first.is_none() {
        INPUT_SLOT
    } else if second.is_none() {
        second_input
    } else if first.is_some_and(|stack| stack.is_stackable_with(held)) {
        INPUT_SLOT
    } else if second.is_some_and(|stack| stack.is_stackable_with(held)) {
        second_input
    } else {
        INPUT_SLOT
    }
}

/// The item upstream's `redstoneConfigurator` config names by default (`CommonConfig.Other`:
/// `.define("redstoneConfigurator", "minecraft:redstone_torch")`). This port has no config surface,
/// so the default is the one it accepts; the jar's own wrench is `actuallyadditions:laser_wrench`,
/// whose `useOn` links laser relays — a family this package does not ship (notes.md).
const REDSTONE_CONFIGURATOR: &str = "minecraft:redstone_torch";

/// The mode line upstream's HUD draws (`info.actuallyadditions.redstoneMode` and its `.pulse` /
/// `.deactivation` values).
fn redstone_mode_line(pulse: bool) -> String {
    format!(
        "Redstone Mode: {}",
        if pulse { "Pulse" } else { "Deactivation" }
    )
}

/// The id in the reconstructor's lens slot, `None` when it is empty. The slot is the container's
/// index 0 (`TileEntityAtomicReconstructor` has one slot), which `status_line`/`info` also reads.
fn lens_slot_item(host: &dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<String> {
    let entity = host.block_entity(level, pos)?;
    let stack = entity.item_slot(host, INPUT_SLOT as u32).ok().flatten()?;
    Some(stack.item().id(host))
}

/// Put one lens in the slot, through a transaction: take one from the hand first and require it,
/// then write the slot, so a refused write cannot leave the machine with a free lens (the same
/// pay-first rule the generator and crusher clicks use).
fn insert_lens(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
) -> bool {
    host.transaction(|host, tx| -> Result<(), ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        if entity
            .item_slot(&*host, INPUT_SLOT as u32)
            .ok()
            .flatten()
            .is_some()
        {
            return Err(()); // occupied: upstream hands back a lens, it does not stack two
        }
        if hand.extract(&mut *host, tx, &ItemResource::of(held), 1) != 1 {
            return Err(());
        }
        let mut stack = held.clone();
        stack.set_count(1).map_err(|_| ())?;
        entity
            .set_item_slot(&mut *host, tx, INPUT_SLOT as u32, Some(stack))
            .map_err(|_| ())?;
        let _ = entity.set_changed(&mut *host);
        Ok(())
    })
    .is_ok()
}

/// A right click on the reconstructor. A hand holding the redstone configurator flips the pulse
/// mode (`BlockContainerBase.tryToggleRedstone`) and the click is claimed, so the torch is never
/// placed. A hand holding an `ILensItem` fills the empty lens slot (`getLens`); an occupied slot
/// refuses a second lens and a non-lens is refused. An empty hand reads the status line, as on the
/// other two machines: this slice has no GUI (`blocked(no-single-player-mod-screen)`).
pub(crate) fn reconstructor_click(
    host: &mut dyn ServerHost,
    click: &BlockClick<'_>,
    held: Option<&ItemStack>,
) -> Option<InteractionResult> {
    let level = host.level(click.dimension.key().id())?;
    if block_id(&*host, level, click.pos).as_deref() != Some(RECONSTRUCTOR) {
        return None;
    }
    let held = held.filter(|stack| stack.count() > 0);
    if let Some(stack) = held
        && item_id(&*host, stack) == REDSTONE_CONFIGURATOR
    {
        if let Some(pulse) = toggle_pulse(host, level, click.pos)
            && let Some(player) = host.player(click.player)
        {
            let _ = player.action_bar(host, Text::literal(redstone_mode_line(pulse)));
        }
        return Some(InteractionResult::Success);
    }
    let line = match held {
        Some(stack) => {
            let item = item_id(&*host, stack);
            if is_lens(&item) {
                let slot = lens_slot_item(&*host, level, click.pos);
                if lens_slot_accepts(slot.as_deref(), &item) {
                    let hand = ItemPlace::PlayerHand {
                        player: click.player,
                        hand: click.hand,
                    };
                    if insert_lens(host, level, click.pos, stack, &hand) {
                        format!("installed {item}")
                    } else {
                        "the lens slot refused the lens".to_owned()
                    }
                } else {
                    format!("the lens slot already holds {}", slot.unwrap_or_default())
                }
            } else {
                format!("{item} is not a lens")
            }
        }
        None => status_line(host, click.pos),
    };
    if let Some(player) = host.player(click.player) {
        let _ = player.action_bar(host, Text::literal(line));
    }
    Some(InteractionResult::Success)
}

/// `BlockContainerBase.tryToggleRedstone` on the server: flip the mode and write it back through the
/// block entity's own saved data (`setChanged` + `sendUpdate` are `replace_data`'s own path). Answers
/// the mode the machine is in now; `None` when the block entity cannot be read.
fn toggle_pulse(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<bool> {
    let entity = host.block_entity(level, pos)?;
    let mut saved = Tag::Compound(entity.data(&*host)?);
    let mut state = read_reconstructor(&saved);
    state.pulse = !state.pulse;
    write_reconstructor(&mut saved, &state);
    let Tag::Compound(nbt) = saved else {
        return None;
    };
    entity.replace_data(host, nbt).ok()?;
    Some(state.pulse)
}

/// Insert as much of the held stack as the input slot takes, and take exactly that from the hand,
/// in one transaction (a creative player's hand gives without losing any).
pub(crate) fn insert_from_hand(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    held: &ItemStack,
    hand: &ItemPlace,
    slot: usize,
) -> u32 {
    host.transaction(|host, tx| -> Result<u32, ()> {
        let entity = host.block_entity(level, pos).ok_or(())?;
        let key = held.item();
        let limit = host.max_stack_size(key).unwrap_or(DEFAULT_STACK);
        let existing = entity.item_slot(&*host, slot as u32).ok().flatten();
        // The slot keeps the stack it already holds; an inserted stack is the caller's own
        // stack (components and damage included), never rebuilt from an id and a count.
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
            // A different item, or the same item with a different component patch, is not a
            // compatible merge: a plain item must not swallow a component-bearing one.
            Some(_) => (0, held.clone()),
        };
        if inserted == 0 {
            return Ok(0);
        }
        // Take from the hand first and require the full amount: a hand that cannot supply
        // what the slot would take aborts the transaction, so the slot never gains items
        // the player did not pay.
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
// A broken machine keeps its state (upstream's `actuallyadditions:energy` component)
// ---------------------------------------------------------------------------

/// The vanilla component that carries a block entity's saved data on its item
/// (`BlockEntity.applyComponentsFromItemStack`).
const BLOCK_ENTITY_DATA: &str = "minecraft:block_entity_data";
/// The block entity type id `minecraft:block_entity_data` tags its payload with
/// (`TypedEntityData.loadInto` only loads data whose `id` names the entity it is placed as).
const GENERATOR_TYPE_ID: &str = "actuallyadditions:coal_generator_block_entity";
const CRUSHER_TYPE_ID: &str = "actuallyadditions:crusher_block_entity";
const DOUBLE_CRUSHER_TYPE_ID: &str = "actuallyadditions:double_crusher_block_entity";
const RECONSTRUCTOR_TYPE_ID: &str = "actuallyadditions:atomic_reconstructor_block_entity";
const POWERED_FURNACE_TYPE_ID: &str = "actuallyadditions:furnace_block_entity";
const FARMER_TYPE_ID: &str = "actuallyadditions:farmer_block_entity";
const DISPLAY_STAND_TYPE_ID: &str = "actuallyadditions:display_stand_block_entity";
const LEAF_TYPE_ID: &str = "actuallyadditions:leaf_generator_block_entity";

/// A compound's key for `name`. [`Compound`]'s key type is not exported, so the key is taken
/// from a string tag's own payload: the same conversion a mod's NBT string uses.
fn key_tag(name: &str) -> Tag {
    Tag::String(name.into())
}

/// Write one tag into a compound under `name`.
fn put(nbt: &mut Compound, name: &str, value: Tag) {
    if let Tag::String(key) = key_tag(name) {
        nbt.insert(key, value);
    }
}

/// Read one tag from a compound by `name`, the counterpart of [`put`].
fn get<'a>(nbt: &'a Compound, name: &str) -> Option<&'a Tag> {
    if let Tag::String(key) = key_tag(name) {
        nbt.get(&key)
    } else {
        None
    }
}

/// The saved values a generator's item carries: exactly what [`read_generator`] reads back.
const GENERATOR_STATE_KEYS: [&str; 3] = ["energy", "burn", "burn_max"];
/// The saved values a crusher's item carries: exactly what [`read_crusher`] reads back.
const CRUSHER_STATE_KEYS: [&str; 2] = ["energy", "progress"];
/// The saved values a Double Crusher's item carries: both timers and the shared buffer.
const DOUBLE_CRUSHER_STATE_KEYS: [&str; 4] = ["energy", "progress", "progress2", "auto_split"];
/// The Powered Furnace carries the same four values: shared buffer, both smelt timers and the
/// auto-split flag (upstream copies only the energy component, the timers are sync-only there).
const POWERED_FURNACE_STATE_KEYS: [&str; 4] = ["energy", "progress", "progress2", "auto_split"];
/// The saved values a reconstructor's item carries: its buffer (upstream's loot copies the
/// `actuallyadditions:energy` component and not the cycle, which is sync-only there).
const RECONSTRUCTOR_STATE_KEYS: [&str; 2] = ["energy", "pulse"];
/// The farmer's item carries only its buffer: upstream's loot copies its
/// `actuallyadditions:energy` component and nothing else (no area, cursor or slots).
const FARMER_STATE_KEYS: [&str; 1] = ["energy"];
/// The display stand's item carries only its buffer: upstream's loot copies the
/// `actuallyadditions:energy` component (the slot's item spills as usual).
const DISPLAY_STAND_STATE_KEYS: [&str; 1] = ["energy"];
/// The Leaf Generator's item carries only its buffer: upstream's loot copies its
/// `actuallyadditions:energy` component and nothing else (the cooldown is not saved upstream).
const LEAF_STATE_KEYS: [&str; 1] = ["energy"];

/// The machines' own items, resolved once at registration. `block_drops` runs with a read-only
/// [`LevelHost`], which cannot name an item, so the drop is matched against the key registration
/// already resolved — and only a machine's own drop may take its state.
static GENERATOR_ITEM: OnceLock<ItemKey> = OnceLock::new();
static CRUSHER_ITEM: OnceLock<ItemKey> = OnceLock::new();
static DOUBLE_CRUSHER_ITEM: OnceLock<ItemKey> = OnceLock::new();
static RECONSTRUCTOR_ITEM: OnceLock<ItemKey> = OnceLock::new();
static POWERED_FURNACE_ITEM: OnceLock<ItemKey> = OnceLock::new();
static FARMER_ITEM: OnceLock<ItemKey> = OnceLock::new();
static DISPLAY_STAND_ITEM: OnceLock<ItemKey> = OnceLock::new();
static LEAF_ITEM: OnceLock<ItemKey> = OnceLock::new();

/// Record the farmer item's key for `block_drops` (its `declare` resolves it, as the
/// digger's pickaxe key is resolved in its own module).
pub(crate) fn note_farmer_item(item: ItemKey) {
    let _ = FARMER_ITEM.set(item);
}

/// Record the display stand item's key for `block_drops` (`displaystand::declare` resolves it).
pub(crate) fn note_display_stand_item(item: ItemKey) {
    let _ = DISPLAY_STAND_ITEM.set(item);
}

/// Record the Leaf Generator item's key for `block_drops` (`leaf::declare` resolves it).
pub(crate) fn note_leaf_item(item: ItemKey) {
    let _ = LEAF_ITEM.set(item);
}

/// The item key of the machine `block` names, once registration has resolved it.
fn machine_item(block: &str) -> Option<ItemKey> {
    match block {
        GENERATOR => GENERATOR_ITEM.get().copied(),
        CRUSHER => CRUSHER_ITEM.get().copied(),
        DOUBLE_CRUSHER => DOUBLE_CRUSHER_ITEM.get().copied(),
        RECONSTRUCTOR => RECONSTRUCTOR_ITEM.get().copied(),
        POWERED_FURNACE => POWERED_FURNACE_ITEM.get().copied(),
        crate::farmer::FARMER => FARMER_ITEM.get().copied(),
        crate::displaystand::DISPLAY_STAND => DISPLAY_STAND_ITEM.get().copied(),
        crate::leaf::LEAF => LEAF_ITEM.get().copied(),
        _ => None,
    }
}

/// `saved` tagged as `type_id`'s data, under the vanilla component's name: the patch a broken
/// machine's drop carries.
///
/// Only `keys` travel — the values this port reads back ([`GENERATOR_STATE_KEYS`],
/// [`CRUSHER_STATE_KEYS`]) plus the `id` that names the block entity type. Everything else the
/// block entity saved stays behind, above all vanilla's `Items`: the engine spills a container's
/// stacks itself, so a payload that repeated them would drop every stack twice and load them back
/// into the placed machine (HANDOVER §9m).
fn entity_data_patch(saved: &Compound, type_id: &str, keys: &[&str]) -> Compound {
    let mut payload = Compound::new();
    for key in keys {
        if let Some(value) = get(saved, key) {
            put(&mut payload, key, value.clone());
        }
    }
    put(&mut payload, "id", Tag::String(type_id.into()));
    let mut patch = Compound::new();
    put(&mut patch, BLOCK_ENTITY_DATA, Tag::Compound(payload));
    patch
}

/// `Hooks::block_drops`: a broken generator or crusher keeps its saved state on its own item, so a
/// player who breaks a charged machine and places it again does not lose the FE or the burn
/// (upstream copies its `actuallyadditions:energy` component; this is the vanilla carrier).
pub(crate) fn on_block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
    let Some(block) = level.state_block(event.state) else {
        return Flow::Continue;
    };
    let Some((type_id, keys)) = (match block {
        GENERATOR => Some((GENERATOR_TYPE_ID, GENERATOR_STATE_KEYS.as_slice())),
        CRUSHER => Some((CRUSHER_TYPE_ID, CRUSHER_STATE_KEYS.as_slice())),
        DOUBLE_CRUSHER => Some((DOUBLE_CRUSHER_TYPE_ID, DOUBLE_CRUSHER_STATE_KEYS.as_slice())),
        RECONSTRUCTOR => Some((RECONSTRUCTOR_TYPE_ID, RECONSTRUCTOR_STATE_KEYS.as_slice())),
        POWERED_FURNACE => Some((
            POWERED_FURNACE_TYPE_ID,
            POWERED_FURNACE_STATE_KEYS.as_slice(),
        )),
        crate::farmer::FARMER => Some((FARMER_TYPE_ID, FARMER_STATE_KEYS.as_slice())),
        crate::displaystand::DISPLAY_STAND => {
            Some((DISPLAY_STAND_TYPE_ID, DISPLAY_STAND_STATE_KEYS.as_slice()))
        }
        crate::leaf::LEAF => Some((LEAF_TYPE_ID, LEAF_STATE_KEYS.as_slice())),
        _ => None,
    }) else {
        return Flow::Continue;
    };
    let Some(item) = machine_item(block) else {
        return Flow::Continue;
    };
    let Some(entity) = event.block_entity else {
        return Flow::Continue;
    };
    let Some(saved) = level.block_entity_data(entity) else {
        return Flow::Continue;
    };
    let patch = entity_data_patch(&saved, type_id, keys);
    // Only the machine's own drop takes the state. A machine's loot is the machine itself, but a
    // table that ever drops a second entry must not hand it this machine's FE.
    for drop in event.drops.iter_mut() {
        if drop.stack.item() == item {
            let _ = drop.stack.apply_components(&patch);
        }
    }
    Flow::Continue
}

/// The machine item's Part: clamp what a placed item's `block_entity_data` restored. The engine
/// applies the whole saved compound, including values a stale or edited item could carry.
pub(crate) struct MachineItemPart;

#[mod_api::horizon_part]
impl ItemPart for MachineItemPart {
    fn on_block_placed_by(&self, host: &mut dyn ServerHost, event: &mut OnBlockPlacedByEvent<'_>) {
        let Some(level) = event
            .placer
            .and_then(|player| player.level(&*host))
            .or_else(|| in_place_level(host))
        else {
            return;
        };
        let Some(entity) = host.block_entity(level, event.pos) else {
            return;
        };
        let Some(saved) = entity.data(&*host) else {
            return;
        };
        let mut saved = Tag::Compound(saved);
        let kind = block_id(&*host, level, event.pos);
        let changed = match kind.as_deref() {
            Some(GENERATOR) => {
                let current = read_generator(&saved);
                let restored = restored_generator(
                    current.energy,
                    current.burn as i32,
                    current.burn_max as i32,
                );
                if restored != current {
                    write_generator(&mut saved, &restored);
                    true
                } else {
                    false
                }
            }
            Some(CRUSHER) => {
                let current = read_crusher(&saved);
                let restored = restored_crusher(current.energy, current.progress as i32);
                if restored != current {
                    write_crusher(&mut saved, &restored);
                    true
                } else {
                    false
                }
            }
            Some(DOUBLE_CRUSHER) => {
                let current = read_double_crusher(&saved);
                let restored = restored_double_crusher(
                    current.energy,
                    current.first as i32,
                    current.second as i32,
                );
                if restored != current {
                    write_double_crusher(&mut saved, &restored);
                    true
                } else {
                    false
                }
            }
            Some(RECONSTRUCTOR) => {
                let current = read_reconstructor(&saved);
                let restored =
                    restored_reconstructor(current.energy, current.cycle as i32, current.pulse);
                if restored != current {
                    write_reconstructor(&mut saved, &restored);
                    true
                } else {
                    false
                }
            }
            Some(POWERED_FURNACE) => {
                let current = read_powered_furnace(&saved);
                let restored = restored_powered_furnace(
                    current.energy,
                    current.first as i32,
                    current.second as i32,
                    current.auto_split,
                );
                if restored != current {
                    write_powered_furnace(&mut saved, &restored);
                    true
                } else {
                    false
                }
            }
            Some(crate::displaystand::DISPLAY_STAND) => {
                let current = int(&saved, "energy");
                let restored = crate::runtime::restored_stand(current);
                if restored != current {
                    if let Tag::Compound(nbt) = &mut saved {
                        nbt.insert("energy".into(), Tag::Int(restored));
                    }
                    true
                } else {
                    false
                }
            }
            _ => false,
        };
        if changed && let Tag::Compound(data) = saved {
            let _ = entity.replace_data(host, data);
        }
    }
}

// ---------------------------------------------------------------------------
// The command
// ---------------------------------------------------------------------------

/// `/actuallyadditions info <pos>` and `/actuallyadditions charge <pos> <amount>`: the harness's
/// readout and charger (harness additions, as the 0.1.0 command was; there is no GUI in this
/// slice and a single-player world has no charger or cable to fill a buffer with).
pub(crate) fn declare_commands(commands: &mut Vec<Command>) {
    // The readout names a crusher's input, its count and its recipe anywhere in the level,
    // so it is registered at the operator level `/data get block` needs (2, game master) and
    // its body asks again before reading anything.
    commands.push(Command::op(
        "actuallyadditions info <pos:block_pos>",
        OPERATOR_LEVEL,
    ));
    // `charge` writes a machine's buffer, so it is a game master's command too: it is how the
    // harness (or a player without a cable) fills the Atomic Reconstructor's 300,000 CF.
    commands.push(Command::op(
        "actuallyadditions charge <pos:block_pos> <amount:integer>",
        OPERATOR_LEVEL,
    ));
    // The Double Crusher's auto-split button is a GUI control this port cannot show
    // (`blocked(no-single-player-mod-screen)`); this harness command flips the same flag.
    commands.push(Command::op(
        "actuallyadditions autosplit <pos:block_pos>",
        OPERATOR_LEVEL,
    ));
    // `fill` seeds a machine's fluid tank through its real `horizon:fluids` capability (the route
    // a water bucket or a neighbour uses), so the Coffee Machine's water-only tank can be filled
    // in a single-player world with no fluid pipes. It writes no NBT directly.
    commands.push(Command::op(
        "actuallyadditions fill <pos:block_pos> <fluid:id> <amount:integer>",
        OPERATOR_LEVEL,
    ));
    // `take` moves a Coffee Machine output stack into the player's inventory (the GUI slot
    // `blocked(no-single-player-mod-screen)` keeps closed), components intact.
    commands.push(Command::op(
        "actuallyadditions take <pos:block_pos> <slot:integer>",
        OPERATOR_LEVEL,
    ));
    // `filter` sets a Ranged Collector's filter to whitelist one item: the filter screen's
    // twelve slots and mode buttons are a GUI control this port cannot show
    // (`blocked(no-single-player-mod-screen)`), so this harness command stands in, exactly as
    // `autosplit` stands in for the Double Crusher's button.
    commands.push(Command::op(
        "actuallyadditions filter <pos:block_pos> <item:id>",
        OPERATOR_LEVEL,
    ));
    // `ores` flips a Vertical Digger's ore-only mode: the mode button lives in the
    // digger's GUI, which this pin cannot show in single player
    // (`blocked(no-single-player-mod-screen)`), so this harness command stands in,
    // exactly as `filter` stands in for the Ranged Collector's filter screen.
    commands.push(Command::op(
        "actuallyadditions ores <pos:block_pos>",
        OPERATOR_LEVEL,
    ));
    // `unlink` removes one relay link from both relays: the Laser Wrench's second click
    // toggles a link, and this is the harness route to a cleared network without one.
    commands.push(Command::op(
        "actuallyadditions unlink <pos:block_pos> <other:block_pos>",
        OPERATOR_LEVEL,
    ));
    // `relayfilter` whitelists one item on an advanced item relay: the whitelist screen is
    // a GUI control this port cannot show (`blocked(no-single-player-mod-screen)`), so this
    // harness command stands in, exactly as `filter` stands in for the Ranged Collector's.
    commands.push(Command::op(
        "actuallyadditions relayfilter <pos:block_pos> <item:id>",
        OPERATOR_LEVEL,
    ));
    // The Double Crusher's own screen (0.2.72): the mod's screen opens from this command,
    // and its auto-split button runs the same flag flip as `autosplit` below.
    commands.push(Command::op(
        "actuallyadditions screen <pos:block_pos>",
        OPERATOR_LEVEL,
    ));
    // The relay's live collision shape, as its block entity publishes it: the readout that
    // proves the exact union replaced the 16-box declaration.
    commands.push(Command::op(
        "actuallyadditions shape <pos:block_pos>",
        OPERATOR_LEVEL,
    ));
}

/// The level `/actuallyadditions info` is registered at: 2, the game master level
/// `/data get block` needs.
const OPERATOR_LEVEL: u8 = 2;

/// Whether a command source may read a machine's contents: an operator, or the console
/// (which always carries level 4).
fn may_read(permission: mod_api::PermissionLevel) -> bool {
    permission.level() >= OPERATOR_LEVEL
}

/// The line a reconstructor's beam sights: the first block it meets and what that block converts
/// into (`sight actuallyadditions:redstone_wire -> actuallyadditions:restonia_crystal @ 40 CF`).
fn reconstructor_sight(
    host: &dyn Host,
    level: LevelRef,
    pos: [i32; 3],
    facing: Option<crate::runtime::Facing>,
    lens: Option<&str>,
) -> String {
    let Some(facing) = facing else {
        return "unknown".to_owned();
    };
    let step = facing.offset();
    let effect = LensEffect::of(lens.unwrap_or(""));
    for distance in 1..=effect.distance() {
        let at = [
            pos[0] + step[0] * distance,
            pos[1] + step[1] * distance,
            pos[2] + step[2] * distance,
        ];
        let Some(block) = block_id(host, level, at) else {
            return "nothing".to_owned();
        };
        if is_air(&block) {
            continue;
        }
        let stack = block_item_stack(host, level, at);
        return match effect {
            LensEffect::Conversion => match stack.and_then(|stack| find_laser_recipe(host, &stack))
            {
                Some(recipe) => format!(
                    "{block} -> {} @ {} CF",
                    recipe.result_id().unwrap_or("nothing"),
                    recipe.energy
                ),
                None => format!("{block} -> nothing"),
            },
            LensEffect::Mining => match stack
                .and_then(|stack| find_mining_recipes(host, &stack).into_iter().next())
                .and_then(|recipe| recipe.result_id().map(str::to_owned))
            {
                // One of the matching recipes is named for the readout; which one the beam draws
                // is random, so the line says "mining" rather than promising a particular ore.
                Some(id) => format!("{block} -> mining {id} @ {MINING_LENS_ENERGY} CF"),
                None => format!("{block} -> nothing"),
            },
            LensEffect::Detonation => {
                format!("{block} -> detonation @ {DETONATION_LENS_ENERGY} CF")
            }
            LensEffect::Killer => {
                format!("{block} -> killer @ {KILLER_LENS_ENERGY} CF")
            }
            LensEffect::Disenchanting => {
                format!("{block} -> disenchanting @ {DISENCHANTING_LENS_ENERGY} CF")
            }
        };
    }
    "nothing".to_owned()
}

/// The one line the command prints for the block at `pos`.
pub(crate) fn status_line(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return NO_MACHINE.to_owned();
    };
    let Some(kind) = block_id(&*host, level, pos) else {
        return NO_MACHINE.to_owned();
    };
    if kind != GENERATOR
        && kind != CRUSHER
        && kind != DOUBLE_CRUSHER
        && kind != RECONSTRUCTOR
        && kind != POWERED_FURNACE
        && kind != crate::press::PRESS
        && kind != crate::coffee::COFFEE_MACHINE
        && kind != crate::empowerer::EMPOWERER
        && kind != crate::displaystand::DISPLAY_STAND
        && kind != crate::barrel::BARREL
        && kind != crate::oil::OIL
        && kind != crate::fluid::COLLECTOR
        && kind != crate::fluid::PLACER
        && kind != crate::lavafactory::CONTROLLER
        && kind != crate::xp::XP_SOLIDIFIER
        && kind != crate::breakerplacer::BREAKER
        && kind != crate::breakerplacer::PLACER
        && kind != crate::longbreaker::LONG_RANGE_BREAKER
        && kind != crate::collector::RANGED_COLLECTOR
        && kind != crate::digger::VERTICAL_DIGGER
        && kind != crate::dropper::DROPPER
        && kind != crate::farmer::FARMER
        && kind != crate::feeder::FEEDER
        && kind != crate::iteminterface::INTERFACE
        && kind != crate::iteminterface::HOPPING
        && kind != crate::playerinterface::PLAYER_INTERFACE
        && kind != crate::phantomface::PHANTOM_ITEMFACE
        && kind != crate::liquiface::PHANTOM_LIQUIFACE
        && kind != crate::energyface::PHANTOM_ENERGYFACE
        && kind != crate::phantomworker::PHANTOM_PLACER
        && kind != crate::phantomworker::PHANTOM_BREAKER
        && kind != crate::redstoneface::PHANTOM_REDSTONEFACE
        && kind != crate::charger::ENERGIZER
        && kind != crate::charger::ENERVATOR
        && kind != crate::batterybox::BATTERY_BOX
        && kind != crate::shock::SHOCK
        && kind != crate::heat::HEAT
        && kind != crate::leaf::LEAF
        && kind != crate::bio::BIO
        && kind != crate::firework::FIREWORK
        && !crate::laserrelay::is_relay(&kind)
    {
        return NO_MACHINE.to_owned();
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_MACHINE.to_owned();
    };
    let Some(saved) = entity.data(&*host) else {
        return NO_MACHINE.to_owned();
    };
    let saved = Tag::Compound(saved);
    let t = level.game_time(&*host).unwrap_or(0);
    let fuel = entity
        .item_slot(&*host, INPUT_SLOT as u32)
        .ok()
        .flatten()
        .map(|stack| (stack.item().id(&*host), stack.count()));
    if kind == GENERATOR {
        return generator_line(
            pos,
            &read_generator(&saved),
            fuel.as_ref().map(|(item, count)| (item.as_str(), *count)),
            t,
        );
    }
    if kind == RECONSTRUCTOR {
        let facing = facing_at(&*host, level, pos);
        let lens = lens_slot_item(&*host, level, pos);
        let sight = reconstructor_sight(&*host, level, pos, facing, lens.as_deref());
        return reconstructor_line(
            pos,
            &read_reconstructor(&saved),
            facing.map(crate::runtime::Facing::name),
            &sight,
            fuel.as_ref().map(|(item, count)| (item.as_str(), *count)),
            t,
        );
    }
    if let Some(relay) = crate::runtime::RelayKind::from_block_id(&kind) {
        return match relay {
            crate::runtime::RelayKind::Energy(tier) => {
                crate::laserrelay::line(host, level, pos, tier, t)
            }
            crate::runtime::RelayKind::Item { .. } => {
                crate::laserrelay::item_line(host, level, pos, relay, t)
            }
            crate::runtime::RelayKind::Fluid => {
                crate::laserrelay::fluid_line(host, level, pos, relay, t)
            }
        };
    }
    let slot = |index: usize| {
        entity
            .item_slot(&*host, index as u32)
            .ok()
            .flatten()
            .map(|stack| (stack.item().id(&*host), stack.count()))
    };
    if kind == DOUBLE_CRUSHER {
        let slots = std::array::from_fn(&slot);
        let texts = slots
            .each_ref()
            .map(|entry| entry.as_ref().map(|(item, count)| (item.as_str(), *count)));
        return double_crusher_line(pos, &read_double_crusher(&saved), texts, t);
    }
    if kind == POWERED_FURNACE {
        let slots = std::array::from_fn(&slot);
        let texts = slots
            .each_ref()
            .map(|entry| entry.as_ref().map(|(item, count)| (item.as_str(), *count)));
        return powered_furnace_line(pos, &read_powered_furnace(&saved), texts, t);
    }
    if kind == crate::press::PRESS {
        return crate::press::line(
            pos,
            &crate::press::read_press(&saved),
            fuel.as_ref().map(|(item, count)| (item.as_str(), *count)),
            t,
        );
    }
    if kind == crate::empowerer::EMPOWERER {
        let base = slot(0);
        let base_text = base.as_ref().map(|(item, count)| (item.as_str(), *count));
        let stands = crate::empowerer::stand_readout(&mut *host, level, pos);
        let state = crate::empowerer::read_empowerer(&saved);
        let recipe =
            crate::empowerer::matching_public(&*host, base_text.map(|(item, _)| item), &stands);
        return crate::empowerer::line(pos, &state, base_text, stands, recipe.as_ref(), t);
    }
    if kind == crate::displaystand::DISPLAY_STAND {
        let held = slot(0);
        let energy = int(&saved, "energy").clamp(0, crate::runtime::DISPLAY_STAND_CAPACITY);
        let item = match held {
            Some((item, count)) => format!("{item} x{count}"),
            None => "empty".to_owned(),
        };
        return format!(
            "Display Stand at {},{},{}: {item}, {energy}/{} FE, t={t}",
            pos[0],
            pos[1],
            pos[2],
            crate::runtime::DISPLAY_STAND_CAPACITY,
        );
    }
    if kind == crate::barrel::BARREL {
        return crate::barrel::line(&*host, pos, &crate::barrel::read_barrel(&saved), t);
    }
    if kind == crate::oil::OIL {
        return crate::oil::line(pos, &crate::oil::read_oil(&saved), t);
    }
    if kind == crate::fluid::COLLECTOR {
        return crate::fluid::line(pos, &crate::fluid::read_fluid(&saved, false), t);
    }
    if kind == crate::fluid::PLACER {
        return crate::fluid::line(pos, &crate::fluid::read_fluid(&saved, true), t);
    }
    if kind == crate::lavafactory::CONTROLLER {
        let shape = crate::lavafactory::shape_at(&mut *host, level, pos);
        return crate::lavafactory::line(
            pos,
            &crate::lavafactory::read_lava_factory(&saved),
            shape,
            t,
        );
    }
    if kind == crate::xp::XP_SOLIDIFIER {
        let out_text = slot(0);
        let in_text = slot(1);
        return crate::xp::line(
            pos,
            &crate::xp::read_xp(&saved),
            out_text
                .as_ref()
                .map(|(item, count)| (item.as_str(), *count)),
            in_text
                .as_ref()
                .map(|(item, count)| (item.as_str(), *count)),
            level.has_neighbor_signal(&*host, pos),
            t,
        );
    }
    if kind == crate::breakerplacer::BREAKER || kind == crate::breakerplacer::PLACER {
        let placer = kind == crate::breakerplacer::PLACER;
        let owned: Vec<Option<(String, u32)>> = (0..9).map(&slot).collect();
        let texts: Vec<Option<(&str, u32)>> = owned
            .iter()
            .map(|entry| entry.as_ref().map(|(item, count)| (item.as_str(), *count)))
            .collect();
        return crate::breakerplacer::line(
            pos,
            &crate::breakerplacer::read_bp(&saved, placer),
            &texts,
            level.has_neighbor_signal(&*host, pos),
            t,
        );
    }
    if kind == crate::longbreaker::LONG_RANGE_BREAKER {
        let owned: Vec<Option<(String, u32)>> = (0..9).map(&slot).collect();
        let texts: Vec<Option<(&str, u32)>> = owned
            .iter()
            .map(|entry| entry.as_ref().map(|(item, count)| (item.as_str(), *count)))
            .collect();
        let (state, energy) = crate::longbreaker::read_lb(&saved);
        return crate::longbreaker::line(
            pos,
            &state,
            energy,
            &texts,
            level.has_neighbor_signal(&*host, pos),
            t,
        );
    }
    if kind == crate::digger::VERTICAL_DIGGER {
        let owned: Vec<Option<(String, u32)>> = (0..9).map(&slot).collect();
        let texts: Vec<Option<(&str, u32)>> = owned
            .iter()
            .map(|entry| entry.as_ref().map(|(item, count)| (item.as_str(), *count)))
            .collect();
        let (state, energy) = crate::digger::read_vd(&saved);
        return crate::digger::line(
            pos,
            &state,
            energy,
            &texts,
            level.has_neighbor_signal(&*host, pos),
            t,
        );
    }
    if kind == crate::dropper::DROPPER {
        let owned: Vec<Option<(String, u32)>> = (0..9).map(&slot).collect();
        let texts: Vec<Option<(&str, u32)>> = owned
            .iter()
            .map(|entry| entry.as_ref().map(|(item, count)| (item.as_str(), *count)))
            .collect();
        return crate::dropper::line(
            pos,
            &crate::dropper::read_rd(&saved),
            &texts,
            level.has_neighbor_signal(&*host, pos),
            t,
        );
    }
    if kind == crate::farmer::FARMER {
        let owned: Vec<Option<(String, u32)>> = (0..12).map(&slot).collect();
        let texts: Vec<Option<(&str, u32)>> = owned
            .iter()
            .map(|entry| entry.as_ref().map(|(item, count)| (item.as_str(), *count)))
            .collect();
        let (state, energy) = crate::farmer::read_fm(&saved);
        return crate::farmer::line(
            pos,
            &state,
            energy,
            &texts,
            level.has_neighbor_signal(&*host, pos),
            t,
        );
    }
    if kind == crate::feeder::FEEDER {
        let owned = slot(0);
        return crate::feeder::line(
            pos,
            &crate::feeder::read_fd(&saved),
            owned.as_ref().map(|(item, count)| (item.as_str(), *count)),
            t,
        );
    }
    if kind == crate::iteminterface::INTERFACE || kind == crate::iteminterface::HOPPING {
        let owned = slot(0);
        return crate::iteminterface::line(
            pos,
            &crate::iteminterface::read_ii(&saved),
            owned.as_ref().map(|(item, count)| (item.as_str(), *count)),
            t,
            kind == crate::iteminterface::HOPPING,
        );
    }
    if kind == crate::playerinterface::PLAYER_INTERFACE {
        let owned = slot(0);
        let state = crate::playerinterface::read_pi(&saved);
        let reach = crate::playerinterface::resolve(host, level, pos, state.bound);
        return crate::playerinterface::line(
            pos,
            &state,
            &crate::playerinterface::read_pi_name(&saved),
            crate::playerinterface::read_pi_energy(&saved),
            owned.as_ref().map(|(item, count)| (item.as_str(), *count)),
            reach,
            t,
        );
    }
    if kind == crate::phantomface::PHANTOM_ITEMFACE {
        let owned = slot(0);
        let state = crate::phantomface::read_pf(&saved);
        let (state, reach) = crate::phantomface::resolve(host, level, pos, state);
        return crate::phantomface::line(
            pos,
            &state,
            owned.as_ref().map(|(item, count)| (item.as_str(), *count)),
            reach,
            t,
        );
    }
    if kind == crate::liquiface::PHANTOM_LIQUIFACE {
        let state = crate::phantomface::read_pf(&saved);
        let (state, reach) = crate::liquiface::resolve(host, level, pos, state);
        return crate::liquiface::line(pos, &state, reach, t);
    }
    if kind == crate::energyface::PHANTOM_ENERGYFACE {
        let state = crate::phantomface::read_pf(&saved);
        let (state, reach) = crate::energyface::resolve(host, level, pos, state);
        return crate::energyface::line(pos, &state, reach, t);
    }
    if kind == crate::redstoneface::PHANTOM_REDSTONEFACE {
        let state = crate::phantomface::read_pf(&saved);
        let (state, reach) = crate::redstoneface::resolve(host, level, pos, state);
        let (weak, strong) = crate::redstoneface::read_provides(&saved);
        return crate::redstoneface::line(pos, &state, weak, strong, reach, t);
    }
    if kind == crate::charger::ENERGIZER {
        return crate::charger::line(
            host,
            level,
            pos,
            "Energizer",
            crate::runtime::ENERGIZER_CAPACITY,
            t,
        );
    }
    if kind == crate::charger::ENERVATOR {
        return crate::charger::line(
            host,
            level,
            pos,
            "Enervator",
            crate::runtime::ENERVATOR_CAPACITY,
            t,
        );
    }
    if kind == crate::batterybox::BATTERY_BOX {
        return crate::batterybox::line(host, level, pos, t);
    }
    if kind == crate::shock::SHOCK {
        return crate::shock::line(host, level, pos, t);
    }
    if kind == crate::heat::HEAT {
        return crate::heat::line(host, level, pos, t);
    }
    if kind == crate::leaf::LEAF {
        return crate::leaf::line(host, level, pos, t);
    }
    if kind == crate::bio::BIO {
        return crate::bio::line(host, level, pos, t);
    }
    if kind == crate::firework::FIREWORK {
        let state = crate::firework::read_firework(&saved);
        return crate::firework::line(pos, &state, level.has_neighbor_signal(&*host, pos), t);
    }
    if kind == crate::phantomworker::PHANTOM_PLACER || kind == crate::phantomworker::PHANTOM_BREAKER
    {
        let breaker = kind == crate::phantomworker::PHANTOM_BREAKER;
        let owned: Vec<Option<(String, u32)>> = (0..9).map(&slot).collect();
        let texts: Vec<Option<(&str, u32)>> = owned
            .iter()
            .map(|entry| entry.as_ref().map(|(item, count)| (item.as_str(), *count)))
            .collect();
        let state = crate::phantomworker::read_pw(&saved, breaker);
        let (state, reach) = crate::phantomworker::resolve(host, level, pos, state);
        return crate::phantomworker::line(
            pos,
            &state,
            &texts,
            reach,
            level.has_neighbor_signal(&*host, pos),
            t,
        );
    }
    if kind == crate::collector::RANGED_COLLECTOR {
        let owned: Vec<Option<(String, u32)>> = (0..6).map(&slot).collect();
        let texts: Vec<Option<(&str, u32)>> = owned
            .iter()
            .map(|entry| entry.as_ref().map(|(item, count)| (item.as_str(), *count)))
            .collect();
        return crate::collector::line(
            pos,
            &crate::collector::read_rc(&saved),
            &texts,
            level.has_neighbor_signal(&*host, pos),
            t,
        );
    }
    if kind == crate::coffee::COFFEE_MACHINE {
        let slots = [slot(0), slot(1), slot(2)];
        let texts = slots
            .each_ref()
            .map(|entry| entry.as_ref().map(|(item, count)| (item.as_str(), *count)));
        return crate::coffee::line(
            pos,
            &crate::coffee::read_coffee(&saved),
            texts[0],
            texts[1],
            texts[2],
            t,
        );
    }
    let input = slot(INPUT_SLOT);
    let recipe = input.as_ref().and_then(|(item, count)| {
        let key = host.item_key(&Identifier::parse(item).ok()?)?;
        let stack = ItemStack::new(key, *count)?;
        find_recipe(&*host, &stack)
    });
    let slots = [input, slot(OUTPUT_ONE), slot(OUTPUT_TWO)];
    let texts = slots
        .each_ref()
        .map(|entry| entry.as_ref().map(|(item, count)| (item.as_str(), *count)));
    crusher_line(pos, &read_crusher(&saved), texts, recipe.as_ref(), t)
}

/// Run `/actuallyadditions info <pos>` or `… charge <pos> <amount>`; `Flow::Cancel` when it was
/// ours.
pub(crate) fn run_command(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let literals: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
    let [root, sub] = literals.as_slice() else {
        return Flow::Continue;
    };
    if *root != "actuallyadditions" {
        return Flow::Continue;
    }
    if !may_read(event.source.permission()) {
        let _ = host.commands().feedback(Text::literal(format!(
            "actuallyadditions {sub} needs an operator (permission level {OPERATOR_LEVEL})"
        )));
        return Flow::Cancel;
    }
    match *sub {
        "info" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                return Flow::Continue;
            };
            let line = status_line(host, *pos);
            let _ = host.commands().feedback(Text::literal(line));
        }
        "charge" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                return Flow::Continue;
            };
            let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
            else {
                return Flow::Continue;
            };
            let line = charge_block(host, *pos, *amount);
            let _ = host.commands().feedback(Text::literal(line));
        }
        "autosplit" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                return Flow::Continue;
            };
            let line = toggle_autosplit(host, *pos);
            let _ = host.commands().feedback(Text::literal(line));
        }
        "fill" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                return Flow::Continue;
            };
            let Some(CommandArgumentValue::String(fluid)) = event.command.argument("fluid") else {
                return Flow::Continue;
            };
            let Some(CommandArgumentValue::Integer(amount)) = event.command.argument("amount")
            else {
                return Flow::Continue;
            };
            let kind_at = host
                .level(host.dimension())
                .and_then(|level| block_id(&*host, level, *pos));
            let line = match kind_at.as_deref() {
                Some(crate::barrel::BARREL) => {
                    crate::barrel::fill_block(host, *pos, fluid, *amount)
                }
                Some(crate::oil::OIL) => crate::oil::fill_block(host, *pos, fluid, *amount),
                Some(crate::fluid::COLLECTOR) | Some(crate::fluid::PLACER) => {
                    crate::fluid::fill_block(host, *pos, fluid, *amount)
                }
                _ => crate::coffee::fill_block(host, *pos, fluid, *amount),
            };
            let _ = host.commands().feedback(Text::literal(line));
        }
        "take" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                return Flow::Continue;
            };
            let Some(CommandArgumentValue::Integer(slot)) = event.command.argument("slot") else {
                return Flow::Continue;
            };
            let kind_at = host
                .level(host.dimension())
                .and_then(|level| block_id(&*host, level, *pos));
            let line = match kind_at.as_deref() {
                Some(crate::xp::XP_SOLIDIFIER) => {
                    crate::xp::take_block(host, *pos, u32::try_from(*slot).unwrap_or(0))
                }
                Some(crate::breakerplacer::BREAKER)
                | Some(crate::breakerplacer::PLACER)
                | Some(crate::phantomworker::PHANTOM_PLACER)
                | Some(crate::phantomworker::PHANTOM_BREAKER)
                | Some(crate::longbreaker::LONG_RANGE_BREAKER)
                | Some(crate::collector::RANGED_COLLECTOR)
                | Some(crate::digger::VERTICAL_DIGGER)
                | Some(crate::charger::ENERGIZER)
                | Some(crate::charger::ENERVATOR)
                | Some(crate::batterybox::BATTERY_BOX) => {
                    crate::breakerplacer::take_block(host, *pos, u32::try_from(*slot).unwrap_or(0))
                }
                _ => crate::coffee::take_block(host, *pos, u32::try_from(*slot).unwrap_or(0)),
            };
            let _ = host.commands().feedback(Text::literal(line));
        }
        "filter" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                return Flow::Continue;
            };
            let Some(CommandArgumentValue::String(item)) = event.command.argument("item") else {
                return Flow::Continue;
            };
            let line = crate::collector::filter_block(host, *pos, item);
            let _ = host.commands().feedback(Text::literal(line));
        }
        "relayfilter" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                return Flow::Continue;
            };
            let Some(CommandArgumentValue::String(item)) = event.command.argument("item") else {
                return Flow::Continue;
            };
            let line = crate::laserrelay::filter_block(host, *pos, item);
            let _ = host.commands().feedback(Text::literal(line));
        }
        "ores" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                return Flow::Continue;
            };
            let line = crate::digger::ores_block(host, *pos);
            let _ = host.commands().feedback(Text::literal(line));
        }
        "unlink" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                return Flow::Continue;
            };
            let Some(CommandArgumentValue::BlockPos(other)) = event.command.argument("other")
            else {
                return Flow::Continue;
            };
            let line = crate::laserrelay::unlink(host, *pos, *other);
            let _ = host.commands().feedback(Text::literal(line));
        }
        "screen" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                return Flow::Continue;
            };
            let line = request_screen(host, *pos);
            let _ = host.commands().feedback(Text::literal(line));
        }
        "shape" => {
            let Some(CommandArgumentValue::BlockPos(pos)) = event.command.argument("pos") else {
                return Flow::Continue;
            };
            let kind = host
                .level(host.dimension())
                .and_then(|level| block_id(&*host, level, *pos));
            let line = if kind.as_deref() == Some(crate::shock::SHOCK) {
                crate::shock::shape_line(host, *pos)
            } else if kind.as_deref() == Some(crate::heat::HEAT) {
                crate::heat::shape_line(host, *pos)
            } else if kind.as_deref() == Some(crate::firework::FIREWORK) {
                crate::firework::shape_line(host, *pos)
            } else {
                crate::laserrelay::shape_line(host, *pos)
            };
            let _ = host.commands().feedback(Text::literal(line));
        }
        _ => return Flow::Continue,
    }
    Flow::Cancel
}

/// The body of `/actuallyadditions charge <pos> <amount>`: bring one of this mod's buffers **to**
/// `amount` CF the way a charger's cable would — as many inserts through the block's energy
/// capability as the buffer takes per call (`max_insert`, 5,000 CF on the reconstructor). A buffer
/// already at or above the target is left alone (the declaration gives no FE out), so the command
/// never invents a drain. Prints what the buffer was, what went in and what it holds afterwards,
/// read back from the block entity's own saved compound.
fn charge_block(host: &mut dyn ServerHost, pos: [i32; 3], amount: i32) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return NO_MACHINE.to_owned();
    };
    let Some(kind) = block_id(&*host, level, pos) else {
        return NO_MACHINE.to_owned();
    };
    if kind != CRUSHER
        && kind != DOUBLE_CRUSHER
        && kind != RECONSTRUCTOR
        && kind != POWERED_FURNACE
        && kind != crate::press::PRESS
        && kind != crate::coffee::COFFEE_MACHINE
        && kind != crate::empowerer::EMPOWERER
        && kind != crate::displaystand::DISPLAY_STAND
        && kind != crate::lavafactory::CONTROLLER
        && kind != crate::longbreaker::LONG_RANGE_BREAKER
        && kind != crate::digger::VERTICAL_DIGGER
        && kind != crate::farmer::FARMER
        && kind != crate::charger::ENERGIZER
        && kind != crate::batterybox::BATTERY_BOX
        && kind != crate::shock::SHOCK
        && kind != crate::firework::FIREWORK
        && !crate::laserrelay::is_energy_relay(&kind)
    {
        return format!("{kind} at {},{},{} takes no charge", pos[0], pos[1], pos[2]);
    }
    let stored = |host: &dyn ServerHost| {
        host.block_entity(level, pos)
            .and_then(|entity| entity.data(host))
            .map_or(0, |saved| int(&Tag::Compound(saved), "energy"))
    };
    let before = stored(&*host);
    let wanted = u32::try_from(amount.max(0).saturating_sub(before)).unwrap_or(0);
    let mut inserted = 0u32;
    // The buffer takes `max_insert` a call, so one insert is not enough; a buffer that takes
    // nothing (full, or no capability) ends the loop. The bound covers the largest buffer
    // this command fills: the Shock Suppressor's 300,000 FE at 400 a call is 750 inserts.
    for _ in 0..1024 {
        if inserted >= wanted {
            break;
        }
        let missing = wanted - inserted;
        let took = host
            .transaction(|host, tx| -> Result<u32, ()> {
                let Some(buffer) = level.capability(&mut *host, &ENERGY, pos, None) else {
                    return Ok(0);
                };
                Ok(buffer.insert(&mut *host, tx, missing))
            })
            .unwrap_or(0);
        if took == 0 {
            break;
        }
        inserted += took;
    }
    let after = stored(&*host);
    format!(
        "charged {kind} at {},{},{}: {before} -> {after} CF (inserted {inserted})",
        pos[0], pos[1], pos[2]
    )
}

/// The body of `/actuallyadditions autosplit <pos>`: flip the Double Crusher's button flag in its
/// saved compound. Upstream's button 0 toggles `isAutoSplit`, which the HUD and the sync tag show;
/// this is the harness route to the same flag without the GUI.
fn toggle_autosplit(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return NO_MACHINE.to_owned();
    };
    let Some(kind) = block_id(&*host, level, pos) else {
        return NO_MACHINE.to_owned();
    };
    let name = if kind == DOUBLE_CRUSHER {
        "Double Crusher"
    } else if kind == POWERED_FURNACE {
        "Powered Furnace"
    } else {
        return format!(
            "{kind} at {},{},{} has no auto-split",
            pos[0], pos[1], pos[2]
        );
    };
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_MACHINE.to_owned();
    };
    let Some(data) = entity.data(&*host) else {
        return NO_MACHINE.to_owned();
    };
    // Keep the whole compound: the container's stacks live in it too, so replacing it with a
    // compound holding only the four machine keys would empty both input slots.
    let mut tag = Tag::Compound(data);
    let on = if kind == DOUBLE_CRUSHER {
        !read_double_crusher(&tag).auto_split
    } else {
        !read_powered_furnace(&tag).auto_split
    };
    set_int(&mut tag, "auto_split", i32::from(on));
    if let Tag::Compound(data) = tag {
        let _ = entity.replace_data(host, data);
    }
    format!(
        "auto-split on the {name} at {},{},{}: {}",
        pos[0],
        pos[1],
        pos[2],
        if on { "on" } else { "off" }
    )
}

// ---------------------------------------------------------------------------
// The Double Crusher's screen (0.2.72)
// ---------------------------------------------------------------------------

/// The mod's own id: `ClientHost::mod_screen_open` takes the calling mod's id, and every mod
/// screen's `ScreenView.id` is `mod`.
pub(crate) const MOD_ID: &str = "actuallyadditions";

/// A screen the `/actuallyadditions screen` command asked for, waiting for the client tick:
/// the machine and the flag it opens with. A single-player window and its integrated server
/// share one process, so the server command's request reaches the client thread here; a
/// multiplayer client would need a payload (recorded as this slice's deviation).
static PENDING_SCREEN: Mutex<Option<crate::runtime::CrusherScreen>> = Mutex::new(None);
/// The open screen's state: drawn by [`screen_render`] and pressed by [`screen_press`], on the
/// client thread only.
static OPEN_SCREEN: Mutex<Option<crate::runtime::CrusherScreen>> = Mutex::new(None);
/// The machine whose button the last press flipped, applied by the server's level tick with
/// the same [`toggle_autosplit`] body the command runs.
static PENDING_AUTOSPLIT: Mutex<Option<[i32; 3]>> = Mutex::new(None);

/// The body of `/actuallyadditions screen <pos>`: read the Double Crusher there and ask the
/// client tick to open the mod's screen for it (the carried stand-in for `CrusherScreen`).
pub(crate) fn request_screen(host: &mut dyn ServerHost, pos: [i32; 3]) -> String {
    let Some(level) = host.level(host.dimension()) else {
        return NO_MACHINE.to_owned();
    };
    let Some(kind) = block_id(&*host, level, pos) else {
        return NO_MACHINE.to_owned();
    };
    if kind != DOUBLE_CRUSHER {
        return format!(
            "{kind} at {},{},{} has no carried screen",
            pos[0], pos[1], pos[2]
        );
    }
    let Some(entity) = host.block_entity(level, pos) else {
        return NO_MACHINE.to_owned();
    };
    let Some(data) = entity.data(&*host) else {
        return NO_MACHINE.to_owned();
    };
    let auto_split = read_double_crusher(&Tag::Compound(data)).auto_split;
    if let Ok(mut pending) = PENDING_SCREEN.lock() {
        *pending = Some(crate::runtime::CrusherScreen::new(pos, auto_split));
    }
    format!(
        "screen requested for the Double Crusher at {},{},{}: auto-split {}",
        pos[0],
        pos[1],
        pos[2],
        if auto_split { "on" } else { "off" }
    )
}

/// A client level tick: open the screen the command asked for. `mod_screen_open` is a client
/// call, so the server command can only leave the request.
pub(crate) fn client_tick_post(client: &mut dyn ClientHost) {
    let request = PENDING_SCREEN
        .lock()
        .ok()
        .and_then(|mut pending| pending.take());
    let Some(request) = request else {
        return;
    };
    if client.mod_screen_open(MOD_ID)
        && let Ok(mut open) = OPEN_SCREEN.lock()
    {
        *open = Some(request);
    }
}

/// A server level tick: apply a button press the screen recorded, through the command's own
/// [`toggle_autosplit`], and answer in chat as the command does.
pub(crate) fn apply_screen_action(host: &mut dyn ServerHost) {
    let pending = PENDING_AUTOSPLIT
        .lock()
        .ok()
        .and_then(|mut pending| pending.take());
    let Some(pos) = pending else {
        return;
    };
    let line = toggle_autosplit(host, pos);
    let _ = host.commands().feedback(Text::literal(line));
}

/// Draws the Double Crusher's screen while it is the open mod screen: the panel and the
/// auto-split button (upstream `CrusherScreen`'s "S" button, coloured by the flag).
pub(crate) fn screen_render(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    if host.mod_screen() != Some(MOD_ID) {
        return;
    }
    let Ok(open) = OPEN_SCREEN.lock() else {
        return;
    };
    let Some(screen) = *open else {
        return;
    };
    let mouse = event.screen.mouse;
    let draw = &mut *event.draw;
    // The panel is the mod screen's whole layout (upstream's 176-wide crusher screen, its
    // slot rows and the button beside them); the port shows the button and the machine it is
    // for, and the slots stay reachable by click as before.
    draw.fill([0.0, 0.0, 176.0, 93.0], 0xE010_1010);
    draw.fill([8.0, 60.0, 160.0, 24.0], 0xFF30_3030);
    let hovered = crate::runtime::screen_button_hit(crate::runtime::CRUSHER_SCREEN_BUTTON, mouse);
    let label = Text::literal(crate::runtime::screen_button_label(screen.auto_split));
    let _ = draw.widget_button(crate::runtime::CRUSHER_SCREEN_BUTTON, &label, true, hovered);
    draw.text(
        "Actually Additions: Double Crusher",
        [28.0, 12.0],
        0xFFFF_FFFF,
        false,
    );
    draw.text(
        crate::runtime::screen_button_label(screen.auto_split),
        [8.0, 30.0],
        0xFFC0_C0C0,
        false,
    );
    draw.text(
        &format!(
            "Double Crusher at {},{},{}",
            screen.pos[0], screen.pos[1], screen.pos[2]
        ),
        [8.0, 44.0],
        0xFFC0_C0C0,
        false,
    );
}

/// A press over the mod screen: on the auto-split button it flips the shown flag, records the
/// machine for the server tick and consumes the press.
pub(crate) fn screen_press(
    host: &dyn ClientHost,
    event: &mut ScreenMouseButtonPressedPreEvent<'_>,
) -> Flow {
    if host.mod_screen() != Some(MOD_ID) || event.button != 0 {
        return Flow::Continue;
    }
    let pos = {
        let Ok(mut open) = OPEN_SCREEN.lock() else {
            return Flow::Continue;
        };
        let Some(screen) = open.as_mut() else {
            return Flow::Continue;
        };
        let Some(pos) = screen.click(event.screen.mouse) else {
            return Flow::Continue;
        };
        pos
    };
    if let Ok(mut pending) = PENDING_AUTOSPLIT.lock() {
        *pending = Some(pos);
    }
    Flow::Cancel
}

/// The mod screen closed: forget its state, so the next open reads the machine afresh.
pub(crate) fn screen_closed(host: &dyn ClientHost) {
    if host.mod_screen() == Some(MOD_ID)
        && let Ok(mut open) = OPEN_SCREEN.lock()
    {
        *open = None;
    }
}

// ---------------------------------------------------------------------------
// The two Parts
// ---------------------------------------------------------------------------

/// The Coal Generator: it ticks, and a click puts fuel in its slot.
pub(crate) struct GeneratorPart;

#[mod_api::horizon_part]
impl BlockPart for GeneratorPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        machine_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        machine_click(host, event.click, None)
    }

    /// `BlockCoalGenerator.hasAnalogOutputSignal`: a comparator reads this machine's buffer.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level
            .state_block(event.state)
            .and_then(ComparatorMachine::from_block)
            .is_some()
        {
            event.output = true;
        }
    }

    /// `BlockCoalGenerator.getAnalogOutputSignal`: `floor(energy / 60000 * 15)`.
    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level
            .state_block(event.state)
            .and_then(ComparatorMachine::from_block)
            .is_some()
        {
            event.output = analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for GeneratorPart {
    /// `EntityBlock.newBlockEntity`: an empty saved compound; the tick fills it.
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        Some(Compound::new())
    }

    /// `EntityBlock.getTicker`: it ticks. Never clear a value an earlier mod set.
    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// One server tick: fuel, burn, FE, then the queue for the push.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = in_place_level(host);
        if event.entity.items.len() != GENERATOR_SLOTS {
            event.entity.items.resize(GENERATOR_SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let items = &mut event.entity.items;
        let changed = tick_generator(host, level, pos, &mut saved, items);
        if let Some(level) = level {
            publish_analog(host, level, pos, ComparatorMachine::Generator, &saved);
        }
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The Crusher: it ticks, and a click puts an input in its slot.
pub(crate) struct CrusherPart;

#[mod_api::horizon_part]
impl BlockPart for CrusherPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        machine_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        machine_click(host, event.click, None)
    }

    /// `BlockCrusher.hasAnalogOutputSignal`: a comparator reads this machine's buffer.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level
            .state_block(event.state)
            .and_then(ComparatorMachine::from_block)
            .is_some()
        {
            event.output = true;
        }
    }

    /// `BlockCrusher.getAnalogOutputSignal`: `floor(energy / 60000 * 15)`.
    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level
            .state_block(event.state)
            .and_then(ComparatorMachine::from_block)
            .is_some()
        {
            event.output = analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CrusherPart {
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

    /// One server tick: the recipe, the FE, the progress and the outputs.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let level = in_place_level(host);
        if event.entity.items.len() != CRUSHER_SLOTS {
            event.entity.items.resize(CRUSHER_SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let items = &mut event.entity.items;
        let changed = tick_crusher(host, level, &mut saved, items);
        if let Some(level) = level {
            publish_analog(host, level, event.pos, ComparatorMachine::Crusher, &saved);
        }
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The Double Crusher: a second crusher block entity with six slots and two crush tracks sharing
/// one FE buffer. Its Part mirrors the single crusher's click and comparator surface.
pub(crate) struct DoubleCrusherPart;

#[mod_api::horizon_part]
impl BlockPart for DoubleCrusherPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        machine_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        machine_click(host, event.click, None)
    }

    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level
            .state_block(event.state)
            .and_then(ComparatorMachine::from_block)
            .is_some()
        {
            event.output = true;
        }
    }

    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level
            .state_block(event.state)
            .and_then(ComparatorMachine::from_block)
            .is_some()
        {
            event.output = analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for DoubleCrusherPart {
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
        let level = in_place_level(host);
        if event.entity.items.len() != DOUBLE_CRUSHER_SLOTS {
            event.entity.items.resize(DOUBLE_CRUSHER_SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let items = &mut event.entity.items;
        let changed = tick_double_crusher(host, level, &mut saved, items);
        if let Some(level) = level {
            publish_analog(host, level, event.pos, ComparatorMachine::Crusher, &saved);
        }
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The Powered Furnace: a click fills one of its two smelt inputs, and each tick runs both tracks
/// against the one 30,000 FE buffer. No GUI (still `blocked(no-single-player-mod-screen)`) and no
/// comparator claim (upstream's `BlockPoweredFurnace` declares no analogue formula).
pub(crate) struct PoweredFurnacePart;

#[mod_api::horizon_part]
impl BlockPart for PoweredFurnacePart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        machine_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        machine_click(host, event.click, None)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for PoweredFurnacePart {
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
        let level = in_place_level(host);
        if event.entity.items.len() != POWERED_FURNACE_SLOTS {
            event.entity.items.resize(POWERED_FURNACE_SLOTS, None);
        }
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let items = &mut event.entity.items;
        let changed = tick_powered_furnace(host, level, &mut saved, items);
        if let Tag::Compound(nbt) = saved {
            event.entity.nbt = nbt;
        }
        if !changed {
            *event.reply = BlockEntityTickReply::Unchanged;
        }
    }
}

/// The Atomic Reconstructor: it ticks, its click hands back a lens (none exists here) and its
/// placement faces away from the player.
pub(crate) struct ReconstructorPart;

#[mod_api::horizon_part]
impl BlockPart for ReconstructorPart {
    /// `FullyDirectionalBlock.getStateForPlacement`: `getNearestLookingDirection().getOpposite()`
    /// — the beam points away from the player who placed the machine.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let block = level.state_block(event.state)?;
        if block != RECONSTRUCTOR {
            return None;
        }
        let facing = placement_facing(event.context);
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
        reconstructor_click(host, event.click, event.click.stack)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        reconstructor_click(host, event.click, None)
    }

    /// `BlockAtomicReconstructor.hasAnalogOutputSignal`: a comparator reads this machine's buffer.
    fn has_analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::HasAnalogOutputEvent) {
        if level
            .state_block(event.state)
            .and_then(ComparatorMachine::from_block)
            .is_some()
        {
            event.output = true;
        }
    }

    /// `BlockAtomicReconstructor.getAnalogOutputSignal`: `clamp(energy / 20000, 0, 15)`.
    fn analog_output(&self, level: &dyn LevelHost, event: &mut mod_api::AnalogOutputEvent) {
        if level
            .state_block(event.state)
            .and_then(ComparatorMachine::from_block)
            .is_some()
        {
            event.output = analog_at(
                event.dimension.key().id(),
                [event.pos.x, event.pos.y, event.pos.z],
            );
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for ReconstructorPart {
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

    /// One server tick: the cycle and, when it reaches zero, the shot and its beam.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let level = in_place_level(host);
        if event.entity.items.len() != RECONSTRUCTOR_SLOTS {
            event.entity.items.resize(RECONSTRUCTOR_SLOTS, None);
        }
        let lens = event
            .entity
            .items
            .first()
            .and_then(Option::as_ref)
            .map(|stack| stack.item().id(&*host));
        let mut saved = Tag::Compound(std::mem::take(&mut event.entity.nbt));
        let changed = tick_reconstructor(host, level, pos, &mut saved, lens.as_deref());
        if let Some(level) = level {
            publish_analog(host, level, pos, ComparatorMachine::Reconstructor, &saved);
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

    fn compound() -> Tag {
        Tag::Compound(Compound::new())
    }

    #[test]
    fn the_readout_needs_an_operator() {
        use mod_api::PermissionLevel;
        assert!(!may_read(PermissionLevel::All));
        assert!(!may_read(PermissionLevel::Moderators));
        assert!(may_read(PermissionLevel::Gamemasters));
        assert!(may_read(PermissionLevel::Owners));
        assert_eq!(OPERATOR_LEVEL, 2);
    }

    #[test]
    fn the_generator_has_one_insert_only_fuel_slot() {
        let container = generator_container();
        assert_eq!(container.slots, GENERATOR_SLOTS, "one fuel slot");
        assert_eq!(container.inputs, vec![INPUT_SLOT], "fuel may be inserted");
        assert_eq!(
            container.outputs,
            Vec::<usize>::new(),
            "automation takes nothing back out"
        );
        assert_eq!(
            container.faces,
            std::array::from_fn(|_| vec![INPUT_SLOT]),
            "automation reaches the slot from every face: there is no side configuration"
        );
        assert_eq!(container.menu, None, "no GUI in this slice");
    }

    #[test]
    fn the_crusher_has_an_input_and_two_outputs_on_every_face() {
        let container = crusher_container();
        assert_eq!(container.slots, CRUSHER_SLOTS);
        assert_eq!(container.inputs, vec![INPUT_SLOT]);
        assert_eq!(container.outputs, vec![OUTPUT_ONE, OUTPUT_TWO]);
        assert_eq!(
            container.faces,
            std::array::from_fn(|_| vec![0, 1, 2]),
            "a hopper reaches the input and both outputs from any side"
        );
        assert_eq!(container.menu, None);
    }

    #[test]
    fn the_double_crusher_has_two_inputs_and_four_outputs_on_every_face() {
        let container = double_crusher_container();
        assert_eq!(container.slots, DOUBLE_CRUSHER_SLOTS);
        assert_eq!(container.inputs, vec![INPUT_SLOT, INPUT_TWO]);
        assert_eq!(
            container.outputs,
            vec![OUTPUT_ONE, OUTPUT_TWO, OUTPUT_TWO_ONE, OUTPUT_TWO_TWO]
        );
        assert_eq!(
            container.faces,
            std::array::from_fn(|_| vec![0, 1, 2, 3, 4, 5]),
            "automation feeds either input and takes from either pair of outputs"
        );
        assert_eq!(crusher_battery().capacity, CRUSHER_CAPACITY);
        assert_eq!(crusher_battery().max_insert, CRUSHER_MAX_INSERT);
    }

    #[test]
    fn the_double_crushers_state_reads_back_from_its_compound() {
        let state = DoubleCrusher {
            energy: 12_000,
            first: 149,
            second: 75,
            auto_split: true,
        };
        let mut saved = compound();
        write_double_crusher(&mut saved, &state);
        assert_eq!(read_double_crusher(&saved), state);
        let line = double_crusher_line([1, 100, 2], &state, std::array::from_fn(|_| None), 51);
        assert!(line.contains("12000/60000 FE"), "{line}");
        assert!(line.contains("first 149/150, second 75/150"), "{line}");
        assert!(line.contains("autosplit on, t=51"), "{line}");
        assert!(line.starts_with("Double Crusher at 1,100,2:"), "{line}");
    }

    #[test]
    fn the_powered_furnace_has_two_inputs_and_two_outputs_on_every_face() {
        let container = powered_furnace_container();
        assert_eq!(container.slots, POWERED_FURNACE_SLOTS);
        assert_eq!(container.inputs, vec![INPUT_SLOT, FURNACE_INPUT_TWO]);
        assert_eq!(
            container.outputs,
            vec![FURNACE_OUTPUT_ONE, FURNACE_OUTPUT_TWO]
        );
        assert_eq!(
            container.faces,
            std::array::from_fn(|_| vec![0, 1, 2, 3]),
            "automation feeds either input and takes from either output"
        );
        let battery = powered_furnace_battery();
        assert_eq!(battery.capacity, POWERED_FURNACE_CAPACITY);
        assert_eq!(battery.max_insert, POWERED_FURNACE_MAX_INSERT);
        assert_eq!(battery.max_extract, 0);
    }

    #[test]
    fn the_powered_furnaces_state_reads_back_from_its_compound() {
        let state = PoweredFurnace {
            energy: 4_000,
            first: 79,
            second: 40,
            auto_split: true,
        };
        let mut saved = compound();
        write_powered_furnace(&mut saved, &state);
        assert_eq!(read_powered_furnace(&saved), state);
        let line = powered_furnace_line([1, 100, 2], &state, std::array::from_fn(|_| None), 51);
        assert!(line.contains("4000/30000 FE"), "{line}");
        assert!(line.contains("first 79/80, second 40/80"), "{line}");
        assert!(line.contains("autosplit on, t=51"), "{line}");
        assert!(line.starts_with("Powered Furnace at 1,100,2:"), "{line}");
    }

    #[test]
    fn the_two_buffers_are_upstreams_storage() {
        let generator = generator_battery();
        assert_eq!(generator.capacity, GENERATOR_CAPACITY);
        assert_eq!(generator.max_insert, 0, "the generator takes no FE in");
        assert_eq!(generator.max_extract, GENERATOR_MAX_EXTRACT);
        assert_eq!(generator.insert_faces, [false; 6]);
        assert_eq!(generator.extract_faces, [true; 6]);

        let crusher = crusher_battery();
        assert_eq!(crusher.capacity, CRUSHER_CAPACITY);
        assert_eq!(crusher.max_insert, CRUSHER_MAX_INSERT);
        assert_eq!(crusher.max_extract, 0, "the crusher gives no FE out");
        assert_eq!(crusher.insert_faces, [true; 6]);
        assert_eq!(crusher.extract_faces, [false; 6]);
    }

    #[test]
    fn a_fresh_compound_is_an_empty_generator_and_crusher() {
        let empty = compound();
        assert_eq!(read_generator(&empty), Generator::new());
        assert_eq!(read_crusher(&empty), Crusher::new());
    }

    #[test]
    fn the_tick_state_reads_back_from_the_compound_it_wrote() {
        let mut saved = compound();
        let generator = Generator {
            energy: 1_940,
            burn: 1_503,
            burn_max: 1_600,
        };
        write_generator(&mut saved, &generator);
        assert_eq!(read_generator(&saved), generator);
        assert_eq!(
            saved.get("energy"),
            Some(&Tag::Int(1_940)),
            "the buffer is the int `energy` the energy capability reads"
        );

        let crusher = Crusher {
            energy: 3_600,
            progress: 9,
        };
        write_crusher(&mut saved, &crusher);
        assert_eq!(read_crusher(&saved), crusher);
        assert_eq!(saved.get("progress"), Some(&Tag::Int(9)));
    }

    #[test]
    fn a_stale_over_capacity_buffer_reads_clamped() {
        let mut saved = compound();
        set_int(&mut saved, "energy", GENERATOR_CAPACITY + 20_000);
        assert_eq!(read_generator(&saved).energy, GENERATOR_CAPACITY);
        set_int(&mut saved, "energy", -5);
        assert_eq!(read_generator(&saved).energy, 0);
        set_int(&mut saved, "burn", -3);
        assert_eq!(
            read_generator(&saved).burn,
            0,
            "a negative burn is empty, not huge"
        );
    }

    #[test]
    fn the_generator_line_is_the_one_the_e2e_asserts() {
        let state = Generator {
            energy: 1_940,
            burn: 1_503,
            burn_max: 1_600,
        };
        assert_eq!(
            generator_line([0, 100, 0], &state, Some(("minecraft:coal", 4)), 324),
            "Coal Generator at 0,100,0: 1940/60000 FE (comparator 0, burning 1503/1600 ticks, \
             fuel minecraft:coal x4, t=324)"
        );
    }

    #[test]
    fn the_crusher_line_is_the_one_the_e2e_asserts() {
        let state = Crusher {
            energy: 3_600,
            progress: 0,
        };
        let recipe = CrushingRecipe::parse(
            "actuallyadditions:crushing/coal_ore",
            r#"{"ingredient": {"item": "minecraft:coal_ore"},
                "result": [{"result": {"id": "minecraft:coal", "count": 3}}]}"#,
        )
        .expect("the coal-ore recipe parses");
        assert_eq!(
            crusher_line(
                [1, 100, 0],
                &state,
                [
                    Some(("minecraft:coal_ore", 1)),
                    Some(("minecraft:coal", 3)),
                    None
                ],
                Some(&recipe),
                488
            ),
            "Crusher at 1,100,0: 3600/60000 FE (comparator 0, progress 0/100, input \
             minecraft:coal_ore x1, out0 minecraft:coal x3, out1 empty, crushing into \
             minecraft:coal x3, bonus none, t=488)"
        );
        assert_eq!(
            crusher_line([4, 100, 0], &Crusher::new(), [None, None, None], None, 607),
            "Crusher at 4,100,0: 0/60000 FE (comparator 0, progress 0/100, input empty, \
             out0 empty, out1 empty, crushing into nothing, bonus none, t=607)"
        );
    }

    #[test]
    fn the_crusher_line_names_the_chance_result() {
        let recipe = CrushingRecipe::parse(
            "actuallyadditions:crushing/gravel",
            r#"{"ingredient": {"item": "minecraft:gravel"},
                "result": [{"result": {"id": "minecraft:flint", "count": 1}},
                           {"chance": 0.5, "result": {"id": "minecraft:flint", "count": 1}}]}"#,
        )
        .expect("the gravel recipe parses");
        let line = crusher_line(
            [1, 100, 0],
            &Crusher::new(),
            [None, None, None],
            Some(&recipe),
            7,
        );
        assert!(
            line.contains("crushing into minecraft:flint x1, bonus minecraft:flint x1 @ 50%"),
            "{line}"
        );
    }

    #[test]
    fn the_command_is_the_readout_at_the_operator_level() {
        let mut commands = Vec::new();
        declare_commands(&mut commands);
        assert_eq!(
            commands.len(),
            11,
            "info, charge, the auto-split toggle, the Coffee Machine's fluid fill, its output take, the Ranged Collector's filter, the Vertical Digger's ore-only toggle, the Energy Laser Relay unlink, the advanced Item Laser Relay's filter, the Double Crusher's screen and the relay shape readout"
        );
        assert_eq!(
            commands[5].usage, "actuallyadditions filter <pos:block_pos> <item:id>",
            "the harness route to the Ranged Collector's filter screen (0.2.30)"
        );
        assert_eq!(commands[5].level, OPERATOR_LEVEL);
        assert_eq!(
            commands[6].usage, "actuallyadditions ores <pos:block_pos>",
            "the Vertical Digger's ore-only toggle, the GUI button's stand-in (0.2.31)"
        );
        assert_eq!(commands[6].level, OPERATOR_LEVEL);
        assert_eq!(
            commands[4].usage, "actuallyadditions take <pos:block_pos> <slot:integer>",
            "the harness take of a machine slot into the player's inventory"
        );
        assert_eq!(
            commands[0].usage, "actuallyadditions info <pos:block_pos>",
            "the 0.1.0 spelling, with the three words parsed as one block position"
        );
        assert_eq!(
            commands[0].level, OPERATOR_LEVEL,
            "the readout names another player's machine contents, so it needs an operator"
        );
        assert_eq!(
            commands[1].usage, "actuallyadditions charge <pos:block_pos> <amount:integer>",
            "the harness charger (0.2.6) writes a buffer, so it is a game master's command too"
        );
        assert_eq!(commands[1].level, OPERATOR_LEVEL);
        assert_eq!(
            commands[2].usage, "actuallyadditions autosplit <pos:block_pos>",
            "the harness route to the Double Crusher's GUI button"
        );
        assert_eq!(commands[2].level, OPERATOR_LEVEL);
        assert_eq!(
            commands[3].usage, "actuallyadditions fill <pos:block_pos> <fluid:id> <amount:integer>",
            "the Coffee Machine's real fluid-capability fill (0.2.19)"
        );
        assert_eq!(commands[3].level, OPERATOR_LEVEL);
        assert_eq!(
            commands[9].usage, "actuallyadditions screen <pos:block_pos>",
            "the Double Crusher's own screen (0.2.72): the row blocked at 7ec3f5b"
        );
        assert_eq!(commands[9].level, OPERATOR_LEVEL);
        assert_eq!(
            commands[10].usage, "actuallyadditions shape <pos:block_pos>",
            "the relay's live collision boxes, published by its block entity (0.2.72)"
        );
        assert_eq!(commands[10].level, OPERATOR_LEVEL);
    }

    #[test]
    fn the_reconstructor_has_one_lens_slot_and_automation_cannot_fill_it() {
        let container = reconstructor_container();
        assert_eq!(container.slots, RECONSTRUCTOR_SLOTS, "one lens slot");
        assert!(
            container.inputs.is_empty(),
            "a hopper accepts any item, upstream accepts only a lens: the click is the route"
        );
        assert!(container.outputs.is_empty());
        assert_eq!(container.menu, None, "no GUI in this slice");
        let battery = reconstructor_battery();
        assert_eq!(battery.capacity, RECONSTRUCTOR_CAPACITY);
        assert_eq!(
            battery.max_insert, RECONSTRUCTOR_MAX_INSERT,
            "upstream's ceil(300000 * 0.016666)"
        );
        assert_eq!(battery.max_extract, 0, "the reconstructor gives no FE out");
        assert_eq!(battery.insert_faces, [true; 6]);
        assert_eq!(battery.extract_faces, [false; 6]);
    }

    #[test]
    fn the_reconstructor_state_reads_back_from_its_compound() {
        let empty = compound();
        assert_eq!(read_reconstructor(&empty), Reconstructor::new());
        let mut saved = compound();
        let state = Reconstructor {
            energy: 1_040,
            cycle: 37,
            pulse: true,
            signal: Signal::On,
        };
        write_reconstructor(&mut saved, &state);
        assert_eq!(read_reconstructor(&saved), state);
        assert_eq!(saved.get("energy"), Some(&Tag::Int(1_040)));
        assert_eq!(saved.get("cycle"), Some(&Tag::Int(37)));
        assert_eq!(
            saved.get("pulse"),
            Some(&Tag::Int(1)),
            "upstream's isPulseMode, as the port's ints"
        );
        assert_eq!(
            saved.get("redstone"),
            Some(&Tag::Int(1)),
            "upstream's isRedstonePowered, so an edge is not seen twice"
        );
        set_int(&mut saved, "energy", RECONSTRUCTOR_CAPACITY + 1);
        assert_eq!(
            read_reconstructor(&saved).energy,
            RECONSTRUCTOR_CAPACITY,
            "a stale buffer reads clamped"
        );
    }

    #[test]
    fn the_reconstructor_line_is_the_one_the_e2e_asserts() {
        let mut state = Reconstructor {
            energy: 1_040,
            cycle: 63,
            ..Reconstructor::new()
        };
        assert_eq!(
            reconstructor_line(
                [10, 100, 0],
                &state,
                Some("east"),
                "minecraft:redstone_wire -> actuallyadditions:restonia_crystal @ 40 CF",
                None,
                123
            ),
            "Atomic Reconstructor at 10,100,0: 1040/300000 CF (comparator 0, facing east, pulse \
             off, cycle 63/100, lens default, sight minecraft:redstone_wire -> \
             actuallyadditions:restonia_crystal @ 40 CF, t=123)"
        );
        state.pulse = true;
        assert!(
            reconstructor_line([10, 100, 0], &state, Some("east"), "nothing", None, 123)
                .contains("pulse on"),
            "the readout names the mode: {}",
            reconstructor_line([10, 100, 0], &state, Some("east"), "nothing", None, 123)
        );
        assert!(
            reconstructor_line(
                [10, 100, 0],
                &state,
                Some("east"),
                "nothing",
                Some(("actuallyadditions:lens", 1)),
                123
            )
            .contains("lens actuallyadditions:lens x1"),
            "the readout names the installed lens"
        );
    }

    #[test]
    fn the_reconstructors_drop_carries_its_buffer_and_its_mode_and_not_its_cycle() {
        let mut saved = compound();
        write_reconstructor(
            &mut saved,
            &Reconstructor {
                energy: 5_000,
                cycle: 12,
                pulse: true,
                signal: Signal::On,
            },
        );
        let Tag::Compound(nbt) = &saved else {
            panic!("the saved data is a compound");
        };
        let patch = Tag::Compound(entity_data_patch(
            nbt,
            RECONSTRUCTOR_TYPE_ID,
            &RECONSTRUCTOR_STATE_KEYS,
        ));
        let Some(payload) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        assert_eq!(payload.get("energy"), Some(&Tag::Int(5_000)));
        assert_eq!(
            payload.get("pulse"),
            Some(&Tag::Int(1)),
            "upstream's loot copies its PULSE_MODE component, so the toggle survives a break"
        );
        assert_eq!(
            payload.get("cycle"),
            None,
            "upstream's loot copies the energy and the mode only; the cycle is sync-only there"
        );
        assert_eq!(
            payload.get("redstone"),
            None,
            "a signal level belongs to the world, not to a picked-up machine"
        );
        assert_eq!(
            payload.get("id"),
            Some(&Tag::String(RECONSTRUCTOR_TYPE_ID.into()))
        );
        assert_eq!(read_reconstructor(payload).energy, 5_000);
    }

    #[test]
    fn the_air_the_beam_passes_through_is_vanillas_own_list() {
        assert!(is_air("minecraft:air"));
        assert!(is_air("minecraft:cave_air"));
        assert!(is_air("minecraft:void_air"));
        assert!(!is_air("minecraft:stone"));
        assert!(!is_air("minecraft:water"));
        assert!(!is_air("actuallyadditions:atomic_reconstructor"));
    }

    #[test]
    fn a_broken_machines_drop_carries_its_saved_compound_tagged_with_the_type() {
        let mut saved = compound();
        let state = Generator {
            energy: 1_940,
            burn: 1_503,
            burn_max: 1_600,
        };
        write_generator(&mut saved, &state);
        let Tag::Compound(saved) = saved else {
            panic!("write_generator keeps the compound");
        };
        let patch = Tag::Compound(entity_data_patch(
            &saved,
            GENERATOR_TYPE_ID,
            &GENERATOR_STATE_KEYS,
        ));
        let Some(payload) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        assert_eq!(
            payload.get("id"),
            Some(&Tag::String(GENERATOR_TYPE_ID.into())),
            "the payload names the block entity type it is placed as"
        );
        let Some(Tag::Compound(payload)) = payload.into() else {
            panic!("the payload is a compound");
        };
        assert_eq!(
            read_generator(&Tag::Compound(payload.clone())),
            state,
            "the item carries exactly the FE and burn the machine held"
        );

        let mut crusher = compound();
        write_crusher(
            &mut crusher,
            &Crusher {
                energy: 3_600,
                progress: 9,
            },
        );
        let Tag::Compound(crusher) = crusher else {
            panic!()
        };
        let patch = Tag::Compound(entity_data_patch(
            &crusher,
            CRUSHER_TYPE_ID,
            &CRUSHER_STATE_KEYS,
        ));
        assert_eq!(
            patch.get(BLOCK_ENTITY_DATA).and_then(|p| p.get("id")),
            Some(&Tag::String(CRUSHER_TYPE_ID.into()))
        );
    }

    #[test]
    fn a_broken_machines_payload_carries_its_state_and_never_its_stacks() {
        // The engine spills a container's stacks by itself, so a payload that repeated them
        // would put every stack in the world twice and load them back into the placed machine
        // (HANDOVER §9m). The carrier is an allowlist of the values this port reads back, not
        // the block entity's saved compound.
        let mut saved = compound();
        write_crusher(
            &mut saved,
            &Crusher {
                energy: 3_600,
                progress: 9,
            },
        );
        let Tag::Compound(nbt) = &mut saved else {
            panic!("the saved data is a compound");
        };
        put(
            nbt,
            "Items",
            Tag::List(vec![Tag::compound([
                ("id", Tag::String("minecraft:coal_ore".into())),
                ("count", Tag::Byte(1)),
            ])]),
        );
        put(nbt, "later_key", Tag::Int(7));

        let patch = Tag::Compound(entity_data_patch(nbt, CRUSHER_TYPE_ID, &CRUSHER_STATE_KEYS));
        let Some(payload) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        assert_eq!(
            payload.get("energy"),
            Some(&Tag::Int(3_600)),
            "the crusher's FE travels"
        );
        assert_eq!(
            payload.get("progress"),
            Some(&Tag::Int(9)),
            "the crusher's progress travels"
        );
        assert_eq!(
            payload.get("Items"),
            None,
            "the container's stacks are the engine's to spill, never the payload's"
        );
        assert_eq!(
            payload.get("later_key"),
            None,
            "a key this port does not read back does not travel either"
        );
        assert_eq!(
            read_crusher(payload),
            Crusher {
                energy: 3_600,
                progress: 9
            },
            "the allowlist still reads back as the machine it came from"
        );

        // The generator's own allowlist: its burn keys, and never a crusher's `progress`.
        let mut generator = compound();
        write_generator(
            &mut generator,
            &Generator {
                energy: 1_940,
                burn: 1_503,
                burn_max: 1_600,
            },
        );
        let Tag::Compound(nbt) = &mut generator else {
            panic!("the saved data is a compound");
        };
        put(nbt, "progress", Tag::Int(42));
        let patch = Tag::Compound(entity_data_patch(
            nbt,
            GENERATOR_TYPE_ID,
            &GENERATOR_STATE_KEYS,
        ));
        let Some(payload) = patch.get(BLOCK_ENTITY_DATA) else {
            panic!("the patch names the vanilla component");
        };
        assert_eq!(
            read_generator(payload),
            Generator {
                energy: 1_940,
                burn: 1_503,
                burn_max: 1_600
            }
        );
        assert_eq!(
            payload.get("progress"),
            None,
            "a key of the other machine's state does not travel"
        );
    }

    #[test]
    fn a_machine_line_and_a_status_read_name_the_same_two_blocks() {
        assert_ne!(GENERATOR, CRUSHER);
        assert!(
            generator_line([0, 100, 0], &Generator::new(), None, 0)
                .starts_with("Coal Generator at "),
            "the generator's line names the block the jar calls coal_generator"
        );
        assert!(
            crusher_line([0, 100, 0], &Crusher::new(), [None, None, None], None, 0)
                .starts_with("Crusher at "),
            "the crusher's line names the block the jar calls crusher"
        );
        assert_eq!(
            NO_MACHINE, "No Actually Additions machine there.",
            "the reply a status read gives on anything else"
        );
    }
}
