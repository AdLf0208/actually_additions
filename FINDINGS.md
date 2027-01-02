# Actually Additions — upstream findings (slice 1)

Analysis for the clean-room Rust rewrite of **Actually Additions 1.3.26**
(`Ellpeck/ActuallyAdditions`, **MIT** → licence rank 0), Minecraft Java 1.21.1
NeoForge. The pack ships `actuallyadditions-1.3.26+mc1.21.1.jar`
(Crash Assistant `modlist.json`, Modrinth SHA-1
`bd1826f117065dc3d73f0a7197091a4c37829a06`, size 3,217,309 B).

Repo read: `https://github.com/Ellpeck/ActuallyAdditions` at
`cd9d9c63254f471f966ee51b078afdf47af5f852` (2026-06-19, "Increment version";
`gradle.properties`: `mod_version=1.3.26`, `game_version=1.21.1`,
`neo_version=21.1.233`). Files read (behaviour only, no code copied):

- `mod/tile/TileEntityCoalGenerator.java`, `mod/tile/TileEntityCrusher.java`,
  `mod/tile/CustomEnergyStorage.java`, `mod/tile/ISharingEnergyProvider.java`
- `mod/blocks/BlockCoalGenerator.java`, `mod/blocks/BlockCrusher.java`,
  `mod/blocks/ActuallyBlocks.java` (`defaultPickProps`)
- `mod/crafting/CrushingRecipe.java`
- `mod/inventory/ContainerCoalGenerator.java`, `mod/inventory/CrusherContainer.java`
- `src/generated/resources/data/actuallyadditions/recipe/{coal_generator,crusher}.json`
  and `recipe/crushing/*.json` (50 files)
- `src/generated/resources/assets/actuallyadditions/{blockstates,models}/…`,
  `lang/en_us.json`
- the jar: `META-INF/neoforge.mods.toml` (`license="MIT"`),
  `assets/actuallyadditions/**`, `data/actuallyadditions/**`

## Coal Generator (`actuallyadditions:coal_generator`)

| Item | Upstream | Notes |
|---|---|---|
| energy buffer | `CustomEnergyStorage(60000, 0, 80)` | 60,000 FE capacity, **takes nothing** by capability, **gives up to 80 FE per call/side** |
| production | `ENERGY_PER_TICK = 20` | 20 FE/t while a fuel item burns |
| burn time | `stack.getBurnTime(RecipeType.SMELTING)` | the vanilla smelting fuel value (coal/charcoal 1600, coal block 16000, …) |
| refuel | when not redstone-powered, `currentBurnTime <= 0`, and `energy < 60000`: take one item from slot 0 if its burn time is > 0 | one item consumed per burn |
| slots | 1 (slot 0, fuel); GUI slot at (87,43) | output-less |
| redstone | `isRedstonePowered` only blocks *refuelling*; production continues while burning | no redstone signal required |
| comparator | `floor(energy / 60000 * 15)` | 0 at empty |
| block | horizontal `facing`, metal sound, `strength(1.5, 10)`, random tick smoke particles | `getStateForPlacement` = horizontal opposite |
| NBT | `Energy` (storage) + `BurnTime`/`MaxBurnTime` | written on save and on sync |

Edge cases: energy is capped at capacity (a full buffer does not consume fuel);
a burning item keeps burning even when the buffer is full (energy is lost at the
cap); the fuel slot accepts only smelting fuels; automation may insert a fuel and
may remove a non-fuel item (`getRemover`).

## Crusher (`actuallyadditions:crusher`)

| Item | Upstream | Notes |
|---|---|---|
| energy buffer | `CustomEnergyStorage(60000, 100, 0)` | 60,000 FE, **takes up to 100 FE/call**, gives none |
| use | `ENERGY_USE = 40` **per tick while crushing** | not per operation; 100 ticks → 4,000 FE per operation |
| duration | 100 ticks (single), 150 ticks (double) | |
| slots (single) | 0 input, 1 output 1, 2 output 2 | GUI at (80,21), (66,69), (92,69) |
| recipe match | first crushing recipe whose ingredient matches the input | `ActuallyAdditionsAPI.CRUSHER_RECIPES` (registration order) |
| output room | output 1 empty or same item with room for the result; if a second result exists, output 2 empty or same item with room | otherwise progress resets to 0 |
| finish | add output 1, then `level.random.nextFloat() <= secondChance` adds output 2, then shrink the input by 1 | the bonus roll happens **once per finished operation** |
| lit state | `lit` = `energy >= 40` after the tick; light level **12**; random tick particles | redstone only forces `lit` on (no gating) |
| block | horizontal `facing` + `lit`, metal sound, `strength(1.5, 10)` | |
| NBT | `Energy`, `FirstCrushTime`, `SecondCrushTime`, `IsAutoSplit` | |

Crushing recipe JSON (1.21.1, kept as-is by the pin's custom-recipe table):

```json
{
  "type": "actuallyadditions:crushing",
  "ingredient": { "item": "minecraft:coal_ore" },
  "result": [ { "result": { "count": 3, "id": "minecraft:coal" } } ]
}
```

`result` is a list of **1 or 2** entries of
`{ "result": { "id": …, "count": … }, "chance": <float, default 1.0> }`.
The port reads the first entry as the guaranteed output and the second (if any)
as the bonus. Two-result examples: `gravel → 1 flint + 1 flint @ 0.5`,
`iron_ore → 2 raw_iron + 1 raw_gold @ 0.2`.

Edge cases: a full output stops progress and resets the timer; a missing recipe
resets the timer; energy below 40 pauses (the timer keeps its value upstream, but
`canCrushOn` is still true, so the timer holds); the input is consumed only on a
completed operation; the bonus item is added only if the output slot has room and
the roll passes.

## Energy as FE (the pin has an energy hook)

The brief for this slice assumed "no FE hook exists". That was true at older
pins: at `1d63e0a5` **API 142** (`native_block_entity_energy`,
`native_energy`, `native_energy_insert/extract`, `native_move_energy`) declares
a `Capabilities.Energy.BLOCK` buffer per mod block, kept as the int `energy` in
the block entity's saved compound, and ships the `EnergyHandlerUtil.move` helper
(`crates/horizon-client/src/game/machines/native_energy.rs`). The port uses it
for both machines, so the buffers are real FE and the generator's 80 FE/call
extract / crusher's 100 FE/call insert are enforced by the engine, exactly as
upstream's `CustomEnergyStorage`. The energy is still "in the BE's NBT" as the
brief says (`energy` int in the saved compound).

`native_energy_at` returns nothing for a block entity that is ticking at that
moment, so a generator→crusher transfer cannot run inside either machine's own
tick: the generator queues an adjacent-crusher push and the transfer runs at
`level_tick_post` (the level is in place and no block entity is out of the
world).

## The rest of the mod (next slices, from `mod/tile/`)

Machines seen upstream, for planning — **not** in slice 1 or 2:

- **Generation/energy**: Coal Generator (this slice), Oil Generator, Leaf
  Generator, Heat Collector, Furnace Solar, Bio Reactor, Firework Box,
  Solar/Furnace.
- **Energy storage/transfer**: Battery Box, Energizer, Enervator, Energy Laser
  Relay / Advanced / Extreme, Phantom Energyface, Shock Suppressor.
- **Processing**: Crusher (this slice), Double Crusher, Powered Furnace,
  Canola Press, Fermenting Barrel, Coffee Machine, Atomic Reconstructor,
  Empowerer, Lava Factory Controller, XPSolidifier.
- **Automation/transport**: Placer, Breaker, Dropper, Farmer, Feeder, Fluid
  Placer, Fluid Collector, Item Interface (+ Hopping), Player Interface,
  Phantom Face / Itemface / Liquiface / Redstoneface / Breaker / Placer,
  Ranged Collector, Long-Range Breaker, Vertical Digger.
- **Storage/display**: Giant Chest (3 sizes), Crate, Display Stand.
- **Fluid**: Canola Press, Fermenting Barrel, Oil Generator, Fluid Collector /
  Placer, Phantom Liquiface, Laser Relay Fluids.
- Also: booklet/Patchouli guide, lenses, drills/weapons/armour, crystal ore
  worldgen, `Atomic Reconstructor` conversions, config, JEI integration.

## The crafting chain (`BlockRecipeGenerator.java`, the jar's recipes)

Upstream's machine recipes are shaped and use convention tags. Read from
`src/generated/resources/data/actuallyadditions/recipe/` and from the jar:

| Recipe | Shape | Keys | Slice |
|---|---|---|---|
| `coal_generator` | `CIC / CAC / CIC` | `C` = `#c:cobblestones`, `I` = `actuallyadditions:iron_casing`, `A` = `minecraft:coal` | **crafts (0.2.4)** |
| `crusher` | `RFC / BIB / CFR` | `R` = `actuallyadditions:restonia_crystal`, `F` = `minecraft:flint`, `C` = `#c:cobblestones`, `B` = `actuallyadditions:basic_coil`, `I` = `actuallyadditions:iron_casing` | **crafts (0.2.6)** — the Atomic Reconstructor's beam makes the crystal; it was `blocked(restonia_crystal_source)` until then |
| `iron_casing` | `WSW / SQS / WSW` | `W` = `#c:ingots/iron`, `S` = `#c:rods/wooden`, `Q` = `actuallyadditions:black_quartz` | **crafts (0.2.5)** — both convention tags declared; the gem comes from the ore the same slice ships |
| `basic_coil` | `_R_ / RIR / _R_` | `R` = `actuallyadditions:restonia_crystal`, `I` = `actuallyadditions:black_quartz` | `blocked(restonia_crystal_source)` — carryable now (the crystal ships, 0.2.6) but not yet carried: it is a chain piece for a later slice |
| `atomic_reconstructor` | `IRI / RCR / IRI` | `I` = `#c:ingots/iron`, `R` = `#c:dusts/redstone`, `C` = `actuallyadditions:iron_casing` | **crafts (0.2.6)** |

`iron_casing` is a **block** upstream (`ActuallyBlocks.IRON_CASING`: `Blocks.STONE`
copied, `strength(1.5f, 10f)`, `SoundType.METAL`; in `minecraft:mineable/pickaxe`),
with a `cube_all` model on its own texture and a loot table that drops itself; its
item model parents the block model. `basic_coil` is a plain item
(`assets/actuallyadditions/models/item/basic_coil.json`, `item/generated`). The
`c:` names are NeoForge convention tags; NeoForge 1.21.x's generated
`c:cobblestones` is `minecraft:cobblestone`, `mossy_cobblestone`,
`cobbled_deepslate`, `infested_cobblestone`.

`black_quartz` has no crafting route in the jar: it comes from
`black_quartz_ore` (worldgen) by smelting/blasting and from the crusher's
`black_quartz_ore` recipe, and from the engineer house's chest loot. 0.2.5 ships
the ore block, the gem, its loot table and those three recipes; the ore's
*generation* is `blocked(configured-feature-not-registered)` at the pin (a content
package's configured features do not reach the feature registry), so the gem is
reachable in game but not yet from generated terrain. `restonia_crystal` is not
crafted either: at 1.3.26 it is made by the Atomic Reconstructor's laser
conversion of `#c:dusts/redstone` (40 CF of a 1000 CF shot, one shot per 100
ticks) — there is no seed and no growth mechanic, and the crystal clusters are
not generated (`WorldGenLushCaves` is commented out end to end; the jar's
worldgen carries no cluster feature). Reproducible:
`tools/audit_restonia_source.sh` →
`ports/_shared/evidence/actuallyadditions/restonia-source-audit.log`.

## Canola Press (`actuallyadditions:canola_press`, slice 17 / 0.2.18)

Read from the artefact at `cd9d9c63` (`TileEntityCanolaPress.java`, `BlockCanolaPress.java`,
`ContainerCanolaPress.java`, `PressingRecipe.java`, `recipe/pressing/canola.json`), not inferred from
the name:

| Item | Upstream | Notes / source |
|---|---|---|
| block | `BlockCanolaPress` with `ActuallyBlocks.defaultPickProps()` (metal sound, strength 1.5/10, random ticks); a custom `VoxelShapes.CANOLA_PRESS_SHAPE` | `BlockCanolaPress.java:17-21, 84-87`; the port uses the furnace template with those numbers and the jar's own models/textures |
| block entity | `TileEntityCanolaPress extends TileEntityInventoryBase`, `super(..., 1)` — one slot | `TileEntityCanolaPress.java:47, 59-61` |
| slot | 0 only; `getAcceptor` takes 0 when `validInput`, `getRemover` takes it only for a manual (non-automation) removal | `:137-153` |
| energy | `CustomEnergyStorage(40000, 100, 0)` — takes 100 FE a call, gives none out | `:51` |
| cost / duration | `ENERGY_USE = 35` FE/tick while pressing, `TIME = 30` ticks → 1,050 FE per operation | `:49-50`, `:104-125` |
| output tank | `OutputOnlyFluidTank(2 * FluidType.BUCKET_VOLUME)` = 2,000 mB; `getFluidHandler` returns it on every face, shared to all neighbours (`ISharingFluidHandler`) | `:52`, `:156-173` |
| finish rule | recipe output same fluid as tank or empty tank, amount fits the room; at 30 ticks shrink input by one, `tank.fillInternal(produced, EXECUTE)`, reset timer; no recipe resets it | `:108-127` |
| recipe type | `actuallyadditions:pressing`, `{ingredient, fluid:{id,amount}}`; the one matchable file is `actuallyadditions:canola → 80 mB actuallyadditions:canola_oil` | `PressingRecipe.java:19-26`, `recipe/pressing/canola.json` |
| saved / carried | `ProcessTime` to the sync tag, energy and tank to the block save; the item carries `ENERGY_STORAGE` and `FLUID_A` components | `:78-96`, `:193-206` |
| comparator | none declared | no analogue hook in this class |
| own craft | `CEC/CXC/CAC`, keys `advanced_coil`, `enori_crystal`, `canola`, `#c:cobblestones` | `recipe/canola_press.json`; the two Empowerer-chain items are not carried, so the recipe is dead data and stays out |

Deviation kept: the port's break allowlist does not include this machine, so a broken press loses
FE and oil (the restored clamp is unit-tested and ready). The tank is written to the entity's
saved `fluids` list and declared through `block_fluids`, as proved by `industrialforegoing`'s fluid
laser base at this pin; the game's `native_fluid_insert` accepts only water and lava, which is why
the **Fermenting Barrel's fluid input** is a separate (harder) slice.

## Class + tier and slice boundary

## Atomic Reconstructor (`actuallyadditions:atomic_reconstructor`, 0.2.6)

Read from `mod/tile/TileEntityAtomicReconstructor.java`,
`mod/blocks/BlockAtomicReconstructor.java`, `mod/misc/apiimpl/MethodHandler.java`
(`invokeReconstructor`, `invokeConversionLens`), `api/lens/Lens*.java`,
`mod/crafting/LaserRecipe.java`, `mod/config/CommonConfig.java` and
`data/LaserRecipeGenerator.java`:

| Item | Upstream |
|---|---|
| buffer | `CustomEnergyStorage(power, Mth.ceil(power·0.016666F), 0)`, `RECONSTRUCTOR_POWER` 300,000 → 5,000 a call in, 0 out |
| shot | `ENERGY_USE = 1000` CF, extracted before the beam walks; each conversion then pays the recipe's own `energy` |
| cycle | `currentTime` 0 → 100, decrement each tick, shoot at 0: one attempt per 100 ticks; `isRedstonePowered` freezes it |
| lens | slot 0, `ILensItem`; empty → `lensDefaultConversion` (`LensConversion`, colour `0x1B6FFF`, `getDistance()` 10) |
| beam | `for i in 0..distance`: the block at `pos.relative(facing, i+1)`; `invokeConversionLens` converts the 3×3 plane around it (range 1, zero on the facing axis, order x→z→y) and returns `!hitState.isAir()`, so the beam stops at the first non-air block |
| recipes | `type: actuallyadditions:laser`, `{energy, ingredient, result}`; `getRecipeForStack` takes the first match, on the **block's item** (`new ItemStack(state.getBlock())`) for the block half and on the **dropped stack** for the item half |
| result | a `BlockItem` result is placed; any other is spawned as an item at the block's centre and the block becomes air |
| item half | after the block loop of the same `invoke` call: the `ItemEntity`s in `new AABB(tile, hit + 1).inflate(0.02).expandTowards(dir)`; skip a dead/empty one or one whose persistent data says `aa_cnv`; `min(energy / recipe.energy, count)` items convert at once; the input is discarded, its remainder re-spawned, the result spawned with `setCount(itemsPossible)` and marked `aa_cnv`; one entity per `invoke` (`break`) |
| comparator | `clamp(energy / 20000, 0, 15)` |
| block | `FullyDirectionalBlock.Container`, `FACING` 6 values, default north, placement `getNearestLookingDirection().getOpposite()`, `defaultPickProps(10, 80)` (stone copied), `mineable/pickaxe` |
| item/loot | an `AABlockItem` with a flavour tooltip; the loot table copies the `actuallyadditions:energy` and `pulse_mode` components |
| saved | `Energy` in the block save; `CurrentTime`/`Counter` only in the sync tag |

The 22 `laser/` recipes are generated by `LaserRecipeGenerator`; five can fire with
this package's content: three through the block half (redstone dust → the crystal,
sands → soul sand, red mushroom → nether wart) and two through the item half
(`leather ← rotten flesh` at 20,000 CF, `prismarine_shard ← quartz` at 30,000). The
rest need the other crystals/lenses/relays/ethetic blocks or the canola seed, which
this package does not ship.

## Class + tier and slice boundary

- **Class**: `content` · **tier**: `machines` (`ports/ledger.csv`), approach
  per the pin's `docs/modpacks.md` §"What packs need and what runs today": a
  block entity with ticks, a container, a menu (deferred), a capability
  (energy) and a custom recipe type — not a data-only carry.
- **Slice 1 (this job)**: the Coal Generator and the Crusher, their blocks,
  items, loot tables, names, models/textures, the two crafting recipes as
  shipped, the 50 `crushing` recipes, the `actuallyadditions:crushing` recipe
  type read from the pin's custom-recipe table, FE buffers through API 142,
  containers, the generator→crusher energy link, and an `/actuallyadditions
  info` readout.
- **Slice 2 (0.2.2)**: the saved-state carry — a broken machine's `Energy`/`BurnTime`/
  `MaxBurnTime` (and the crusher's `FirstCrushTime`) travel on its own item as vanilla
  `minecraft:block_entity_data` and are clamped back on placement, upstream's
  `actuallyadditions:energy` behaviour. The GUI was attempted and reverted: the pin cannot show a
  content menu's slots on the single-player host (`blocked(no-single-player-mod-screen)`, see
  `notes.md`).
- **Slice 4 (0.2.5)**: the Black Quartz Ore, the `black_quartz` gem, the ore's loot table and
  smelting/blasting/crushing recipes, the `c:ores`/`c:gems` tags and the Iron Casing's own recipe
  (with the `c:ingots/iron` and `c:rods/wooden` conventions). The worldgen data is carried; its
  generation is a measured pin gap.
- **Not in slice 1/2**: the GUI/screen (upstream `GuiCoalGenerator`,
  `CrusherScreen`), the Double Crusher, redstone control, item/fluid pipes,
  energy relays/cables (the adjacency link stands in), sounds/particles, the
  crafting chain that makes the two machines craftable
  (`restonia_crystal` and `basic_coil` are later slices; `black_quartz`, the ore
  and `iron_casing` shipped in 0.2.5), config, JEI/booklet, the ore's *generation*
  at this pin, the rest of the machine list above.

## Double Crusher (`actuallyadditions:crusher_double`, slice 15 / 0.2.16)

Read from the artefact at `cd9d9c63`, not inferred from the name:

| Item | Upstream | Notes / source |
|---|---|---|
| block | `BlockCrusher(true)` via `ActuallyBlocks.CRUSHER_DOUBLE` | metal sound, random ticks, `FACING` + `LIT`, light 12 when lit, placement faces away; blockstate/model/loot carried |
| block entity | `TileEntityCrusherDouble extends TileEntityCrusher` | `super(type, pos, state, 6)` and `isDouble = true` (`TileEntityCrusherDouble.java:22-25`) |
| slots | 0 input 1, 1 output 1.1, 2 output 1.2, 3 input 2, 4 output 2.1, 5 output 2.2 | constants in `TileEntityCrusher.java:49-54`; `getAcceptor` inserts only 0/3, `getRemover` takes 1/2/4/5 |
| energy | `CustomEnergyStorage(60000, 100, 0)` | the single crusher's buffer, shared by both tracks (`TileEntityCrusher.java:56`) |
| cost / duration | `ENERGY_USE = 40` per tick per track; `getMaxCrushTime()` = **150** when double (100 single) | `TileEntityCrusher.java:55, 223-227`; two finished operations cost 12,000 FE |
| two tracks | both `canCrushOn` answers computed first, then track 1 ticks before track 2 against the same buffer; each applies its own `finishCrushing` (guaranteed output, chance roll, shrink input by 1) and resets its own timer | `TileEntityCrusher.java:117-161` |
| auto-split | button 0 toggles `isAutoSplit`; when on and double, `TileEntityPoweredFurnace.autoSplit(inv, 0, 3)` runs every tick: an empty side and a >1 stack, or two stackable items differing by more than one with room, are combined and split so slot 0 keeps `ceil(total/2)` and slot 3 gets `floor(total/2)` | `TileEntityCrusher.java:113-115, 273-278`; `TileEntityPoweredFurnace.java:69-95`. The flag is sync-only upstream; the port stores it in the saved compound so the harness toggle survives a reload |
| saved state | `Energy`, `FirstCrushTime`, `SecondCrushTime`, `IsAutoSplit` | `TileEntityCrusher.java:77-95` (the timers and flag are written to the sync tag, not `SAVE_BLOCK`) |
| own craft | `SAS / CIC / SAS`, A=`advanced_coil`, C=`crusher`, I=`iron_casing`, S=`#c:cobblestones` | `data/.../recipe/crusher_double.json`. `advanced_coil` is an Empowerer-chain item this package does not ship, so the recipe and its advancement are **not carried** (dead data); the in-game rig gives the block, as for the behaviour lenses |

## Powered Furnace (`actuallyadditions:powered_furnace`, slice 16 / 0.2.17)

Read from the artefact at `cd9d9c63` (`TileEntityPoweredFurnace.java`,
`BlockPoweredFurnace.java`, `ContainerFurnaceDouble.java`,
`data/actuallyadditions/recipe/powered_furnace.json`), not inferred from the name:

| Item | Upstream | Notes / source |
|---|---|---|
| block | `BlockPoweredFurnace extends DirectionalBlock.Container` | `defaultPickProps().sound(METAL).randomTicks().lightLevel(LIT ? 12 : 0)`; `HORIZONTAL_FACING` + `LIT`, placement faces away (`BlockPoweredFurnace.java:44-89`) |
| block entity | `TileEntityPoweredFurnace extends TileEntityInventoryBase`, `super(type, pos, state, 4)` | `TileEntityPoweredFurnace.java:65-67` |
| slots | 0 input 1, 1 output 1, 2 input 2, 3 output 2 | `:49-52`; `getAcceptor` takes 0/2 when `validInput`, `getRemover` takes 1/3 (`:207-214`) |
| energy | `CustomEnergyStorage(30000, 150, 0)` | 30,000 FE, 150 FE per insert call, nothing out (`:55`) |
| cost / duration | `ENERGY_USE = 25` FE per tick per track; `SMELT_TIME = 80` | two full operations cost 4,000 FE (`:53-54`, `:139-165`) |
| recipe type | **`RecipeType.SMELTING`**, via `SingleRecipeInput` | `:198-204`: `getRecipeFor`/`getRecipeForInput` query the **vanilla** smelting table, so no `actuallyadditions:furnace` type or custom serializer exists — the pin's `LevelRef::recipe_for` matches smelting directly |
| two tracks | both `canSmeltOn` answers read before either track runs, track 1 then track 2 against the one buffer; each finish adds its result, shrinks its input by one and resets its own timer | `:134-165`, `finishBurning` `:226-235`; no chance roll (one result per recipe) |
| `canSmeltOn` | input non-empty, recipe exists, output empty or the same item with room for one result | `:216-224` |
| auto-split | button 0 toggles `isAutoSplit`; when on, `TileEntityPoweredFurnace.autoSplit(inv, 0, 2)` runs every tick — the same helper as the Double Crusher's `(inv, 0, 3)` | `:69-95`, `:129-131`; `ceil`/`floor` halving with a ±1 gate, a same-item gate and a room gate |
| saved state | `Energy` to the block save; `FirstSmeltTime`, `SecondSmeltTime`, `IsAutoSplit` to the sync tag only, plus the energy component on the broken item | `:98-117`, `:270-282` |
| LIT | `smelted` (either track can smelt) or redstone power; light 12; smoke particles when lit | `:167-181`, `BlockPoweredFurnace.java:65-72`. The port writes no block state (`lit` remains the carried `false` model): particles and light are recorded gaps, as for the other machines |
| own craft | `EXC / FIF / CXE`, E=`actuallyadditions:enori_crystal`, F=`minecraft:furnace`, I=`iron_casing`, X=`basic_coil` | `data/.../recipe/powered_furnace.json`. `enori_crystal` is an Empowerer-chain item this package does not ship, so the recipe and its advancement are **not carried**; the in-game rig gives the block. `recipe/reset/powered_furnace.json` (the mod's `reset` type) is likewise not carried |

## Heat Collector (`actuallyadditions:heat_collector`, slice 77 / 0.2.77)

Read from the artefact at `cd9d9c63` (`TileEntityHeatCollector.java`,
`BlockHeatCollector.java`, `WorldUtil.getDirectionBySidesInOrder`,
`TileEntityBase.serverTick`, `ISharingEnergyProvider.java`, `ActuallyBlocks.HEAT_COLLECTOR`,
`VoxelShapes.HEAT_COLLECTOR_SHAPE`, the jar's blockstate/model/textures/loot/recipe):

| Item | Upstream | Notes / source |
|---|---|---|
| block | `BlockHeatCollector extends BlockContainerBase` | `defaultPickProps(2.5F, 10.0F)`: stone copy, hardness 2.5, resistance 10, stone sound, pickaxe; blockstate has one `""` variant; model is a 38-box Blockbench frame; textures `heat_collector_side.png` and the two-frame `heat_collector_glow_animated.png` |
| shape | `VoxelShapes.HEAT_COLLECTOR_SHAPE` | 38 boxes, 1,400 unit voxels; a content declaration holds 16 boxes, so the port declares the best 16-of-38 subset (1,188 voxels) and the block entity publishes the exact 38 boxes; the host's `VoxelShape` OR-join reports the canonical union as 34 boxes, 1,400 voxels, box sum 108.500 (measured in game, run 53168457413) |
| block entity | `TileEntityHeatCollector extends TileEntityBase implements ISharingEnergyProvider, IEnergyDisplay` | no slots, no tank, no redstone gate |
| energy | `CustomEnergyStorage(30000, 0, 80)` | 30,000 FE capacity, takes nothing in, gives 80 FE a call out (`getEnergyStorage(facing)` returns it on every face) |
| production | `ENERGY_PRODUCE = 40`, `BLOCKS_NEEDED = 4` | when `40 <= 30000 - stored`, counts the five cells `WorldUtil.getDirectionBySidesInOrder(1..=5)` = DOWN, NORTH, EAST, SOUTH, WEST (side 0, UP, is not counted); a cell counts when `level.getFluidState(coords).is(FluidTags.LAVA)` or the block is `MagmaBlock`; with `>= 4` counted it calls `receiveEnergyInternal(40, false)`, `setChanged()` and `disappearTime++` |
| disappear timer | `disappearTime` saved as `DisappearTime` in `SAVE_TILE` | on a productive tick `disappearTime++`; at `>= 1000` it resets to 0 and if `level.random.nextInt(200) == 0` sets one randomly picked counted cell (`blocksAround.get(nextInt(size))`) to `Blocks.AIR`; a non-productive tick neither advances nor resets it |
| sharing | `ISharingEnergyProvider`: `getEnergyToSplitShare() = storage.getEnergyStored()`, `doesShareEnergy() = true`, `getEnergyShareSides() = Direction.values()` (all 6), `canShareTo = true` | in `TileEntityBase.serverTick` before the subclass tick: `amount = total / 6`, or `total` when that is 0; each neighbour block entity receives `doEnergyInteraction(..., amount)` = extract up to `amount` from the storage (capped by its 80 FE extract a call) and insert into the neighbour's energy handler on the opposite face |
| comparator | none | `TileEntityHeatCollector` does not override `getComparatorStrength`, so the base default 0 applies |
| break | `AABlockItem` plain, loot table drops self only | no FE/state component travels on the broken item |
| own craft | `IRI/AEA/ICI`: `I` = `minecraft:iron_bars` (4), `R` = `minecraft:repeater` (1), `A` = `actuallyadditions:advanced_coil` (2), `E` = `actuallyadditions:enori_crystal` (1), `C` = `actuallyadditions:iron_casing` (1) | `data/.../recipe/heat_collector.json`; all keys ship in this package, so it crafts in a vanilla table |

The brief's "five non-down neighbour cells" is a misreading: `getDirectionBySidesInOrder(1..=5)` returns DOWN, NORTH, EAST, SOUTH, WEST, so the cell above (side 0, UP) is the one excluded. The port follows the artefact.

## Leaf Generator (`actuallyadditions:leaf_generator`, slice 78 / 0.2.78)

Read from the artefact at `cd9d9c63` (`TileEntityLeafGenerator.java`,
`BlockLeafGenerator.java`, `TileEntityBase.serverTick`, `ISharingEnergyProvider.java`,
`ActuallyBlocks.LEAF_GENERATOR`, `CommonConfig.Machines.LEAF_GENERATOR_*`,
`ConfigIntValues.LEAF_GENERATOR_*`, `LootTableGenerator.dropKeepEnergy`, the jar's
blockstate/model/textures/loot/recipe/advancement):

| Item | Upstream | Notes / source |
|---|---|---|
| block | `BlockLeafGenerator extends DirectionalBlock.Container` | `Properties.of().mapColor(METAL).strength(5.0F, 10.0F).sound(METAL)`: hardness 5, resistance 10, metal sound, `HORIZONTAL_FACING` only (no `lit`, no `requiresCorrectToolForDrops`), in `minecraft:mineable/pickaxe`; blockstate binds four horizontal facings to one model; textures `leaf_gen_front.png` and the animated `leaf_gen_animated.png` + `.mcmeta`; full-cube Blockbench frame model |
| block entity | `TileEntityLeafGenerator extends TileEntityBase implements ISharingEnergyProvider, IEnergyDisplay` | no slots, no tank, `getEnergyStorage(facing)` returns the storage on every face |
| energy | `CustomEnergyStorage(35000, 0, 450)` | 35,000 FE capacity, takes nothing in, gives 450 FE a call out |
| cooldown | `nextUseCounter` (int, not saved upstream), `LEAF_GENERATOR_COOLDOWN` default 5 | `serverTick`: while `!isRedstonePowered`, if `nextUseCounter >= cooldown` it resets to 0 and runs a cycle, else `nextUseCounter++` — five idle ticks, so one leaf every sixth tick at the default 5; a redstone signal skips both branches and freezes the counter |
| production | `LEAF_GENERATOR_CF_PER_LEAF` default 300 | the cycle only runs when `energyProduced > 0 && energyProduced <= 35000 - stored` (room for the whole leaf; the cycle tick still resets the counter when the room gate fails) |
| area | `LEAF_GENERATOR_AREA` default 7, documented "The size of the Leaf Generator's harvesting area. Default is 7x7x7, must be an odd number." | **upstream defect**: `TileEntityLeafGenerator` scans `pos.offset(-range, -range, -range)` .. `pos.offset(range, range, range)` with `range = LEAF_GENERATOR_AREA`, i.e. 15x15x15 at the default 7, contradicting the config's own 7x7x7 odd-side comment (oddness only matters for a side length). The port harvests the documented `pos +/- area/2` (7x7x7, +/-3), records the fix in `notes.md`, and proves a leaf at offset 4 is never taken |
| leaf pick | `BlockPos.betweenClosedStream(...)`, filtered by `state.getBlock() instanceof LeavesBlock || state.is(BlockTags.LEAVES)`, `Collections.shuffle`, take the first | the port scans the cube in fixed x/y/z order, tests `host.block_in_tag(key, "minecraft:leaves")`, and draws `nextInt(candidates)` (uniform) |
| break | `level.levelEvent(2001, coord, Block.getId(state))` then `level.setBlockAndUpdate(coord, Blocks.AIR)`, then `receiveEnergyInternal(300, false)` | the port plays `level.block_break_effect` (level event 2001) for the leaf state, `set_block(AIR, CLIENTS)` and adds 300 FE; leaves drop nothing in vanilla |
| sharing | `ISharingEnergyProvider`: `getEnergyToSplitShare() = storage.getEnergyStored()`, `doesShareEnergy() = true`, `getEnergyShareSides() = Direction.values()`, `canShareTo = true` | in `TileEntityBase.serverTick` before the subclass tick: `amount = total / 6`, or `total` when that is 0; each neighbour block entity receives `doEnergyInteraction(..., amount)` (extract capped by the 450 FE a call, insert into the neighbour's handler on the opposite face) |
| comparator | none | `TileEntityLeafGenerator` does not override `getComparatorStrength` (base default 0) |
| break carry | `AABlockItem.BlockEntityEnergyItem` + `dropKeepEnergy(LEAF_GENERATOR)`: loot copies the `actuallyadditions:energy` component | the port strips the unregistered component from the carried loot table and carries the saved compound (`energy` only) as vanilla `minecraft:block_entity_data` through `block_drops`, clamped on placement by the item Part |
| own craft | `CIC/ELE/CAC`: `C` = `actuallyadditions:enori_crystal` (4), `I` = `actuallyadditions:iron_casing` (1), `E` = `actuallyadditions:empowered_restonia_crystal_block` (2), `L` = `#minecraft:leaves` (1), `A` = `actuallyadditions:advanced_coil` (1) | `data/.../recipe/leaf_generator.json`; all keys ship in this package, so it crafts in a vanilla table; the `craft_leaf_generator` advancement (parent `craft_coal_generator`) is carried too |

## Bio Reactor (`actuallyadditions:bio_reactor`, slice 79 / 0.2.79)

Read from the artefact at `cd9d9c63` (`TileEntityBioReactor.java`, `BlockBioReactor.java`,
`TileEntityBase.serverTick`, `ISharingEnergyProvider`, `ActuallyBlocks.BIOREACTOR`,
`DataComponents.FOOD`, `SpecialPlantable`/`BonemealableBlock`, the jar's
blockstate/model/textures/loot/recipe):

| Item | Upstream | Notes / source |
|---|---|---|
| block | `BlockBioReactor extends DirectionalBlock.Container` | `ActuallyBlocks.defaultPickProps(2.0F, 10.0F).sound(SoundType.METAL)`: stone copy, hardness 2.0, resistance 10, metal sound, requiresCorrectToolForDrops, pickaxe; `HORIZONTAL_FACING` only (no `lit` state, no shape override — the commented-out `getShape` is not live); blockstate binds four horizontal facings to one model; textures `bioreactor_front.png`, `bioreactor_side.png`, the animated `bioreactor_top_animation.png` + `.mcmeta` and the shared `base_texture*` frames |
| block entity | `TileEntityBioReactor extends TileEntityInventoryBase implements MenuProvider, ISharingEnergyProvider` | `super(ActuallyBlocks.BIOREACTOR.getTileEntityType(), pos, state, 8)` — eight slots |
| slots | 0..7; `getAcceptor` takes any slot whose stack is `isValidItem`; `getRemover` answers `!automation` (manual only) | `:150-157` |
| fuel rule | `isValidItem(stack)`: non-empty and (`stack.has(DataComponents.FOOD)` or a `BlockItem` whose block is `SpecialPlantable` or `BonemealableBlock`) | `:58-72`. NeoForge's `SpecialPlantable` has no equivalent at this pin (no vanilla block implements it), so the port's block half is `BlockStates::is_bonemealable` (wheat, oak saplings and grass yes; stone no) |
| energy | `CustomEnergyStorage(200000, 0, 800)` | 200,000 FE capacity, takes nothing in, gives 800 FE a call out (`getEnergyStorage(facing)` returns it on every face) |
| refuel | while `burnTime <= 0`: if `!isRedstonePowered && energy < 200000`, walks slots 0..7 and takes one item from each occupied slot whose item is valid and whose `Item` is not already in `types` (types compare by `Item`, in slot order), shrinking that slot by one (`StackUtil.shrink`, no container remainder); then if any types were taken sets `producePerTick = (int) Math.pow(amount * 2, 2)`, `maxBurnTime = 200 - (int) Math.pow(1.8, amount)` and `burnTime = maxBurnTime`, else zeroes all three | `:84-116`; 1 type: 4 FE/t for 199 ticks; 2: 16 FE/t for 197; 3: 36 FE/t for 195; 8: 256 FE/t for 90. The ignition tick sets the burn without producing; the next `maxBurnTime` ticks each decrement and produce |
| burn | while `burnTime > 0`: `burnTime--`, `storage.receiveEnergyInternal(producePerTick, false)` (clamped at 200,000) | `:117-120`; a redstone signal does not stop an active burn, it only gates refuelling |
| sharing | `ISharingEnergyProvider`: `getEnergyToSplitShare() = storage.getEnergyStored()`, `doesShareEnergy() = true`, `getEnergyShareSides() = Direction.values()`, `canShareTo = true` | in `TileEntityBase.serverTick` before the subclass tick: `amount = total / 6`, or `total` when that is 0; each neighbour block entity receives `doEnergyInteraction(..., amount)` (extract capped by the 800 FE a call, insert into the neighbour's handler on the opposite face) |
| comparator | `floor(energy / 200000 * 15)` | `:185-188`; the port publishes it through the pin's `has_analog_output`/`analog_output` mirror |
| saved state | `Energy` (storage) plus `BurnTime`, `MaxBurnTime`, `ProducePerTick` in the syncable tag | `:130-147`; the port saves `energy`, `burn`, `burn_max`, `produce` |
| break carry | `AABlockItem` plain + `LootTableGenerator.dropSelf(BIOREACTOR)` | no energy component, no `dropKeepEnergy`: the broken item drops plain and loses its buffer |
| own craft | `EIE/ESE/EIE`: `E` = `actuallyadditions:empowered_enori_crystal` (6: the four corners and the two side middles), `I` = `actuallyadditions:iron_casing` (2), `S` = `#minecraft:saplings` (1) | `data/.../recipe/bio_reactor.json`; all keys ship in this package, so it crafts in a vanilla table; there is no `craft_bio_reactor` advancement in the jar |

The brief's "4 empowered_enori_crystal" is a misreading: the jar's `EIE/ESE/EIE` pattern has six `E`
cells (corners plus the middle of the left and right columns). The port follows the artefact and
crafts from six.

## Firework Box (`actuallyadditions:firework_box`, slice 80 / 0.2.80)

Read from the artefact at `cd9d9c63` (`TileEntityFireworkBox.java`, `BlockFireworkBox.java`,
`TileEntityBase`, `BlockContainerBase.updateRedstoneState`/`tryToggleRedstone`,
`ActuallyBlocks.FIREWORK_BOX`, `VoxelShapes.FIREWORKS_BOX_SHAPE`, `DyeColor`, `Fireworks`,
the jar's blockstate/model/textures/loot/recipe):

| Item | Upstream | Notes / source |
|---|---|---|
| block | `BlockFireworkBox extends BlockContainerBase` | `ActuallyBlocks.defaultPickProps()`: stone copy, hardness 1.5, resistance 10, **stone** sound, requiresCorrectToolForDrops, pickaxe; blockstate is one `""` variant (no facing, no `lit`); model is the Blockbench frame with textures `firework_box_side.png`, `firework_box_top.png` (plus the shared `base_texture`); shape is `VoxelShapes.FIREWORKS_BOX_SHAPE`, 22 `Block.box` entries covering 3,152 unit voxels (12 frame edges, the inner cube `1..15, 0..15, 1..15`, 9 top dots) |
| block entity | `TileEntityFireworkBox extends TileEntityBase implements IEnergyDisplay, INumberReactor, MenuProvider` | no slots, no tank, no sharing (`ISharingEnergyProvider` not implemented) |
| energy | `CustomEnergyStorage(20000, 200, 0)` | 20,000 FE capacity, takes 200 FE a call in, gives none out (`getEnergyStorage(facing)` returns it on every face) |
| timer | `USE_PER_SHOT = 500`; `timeUntilNextFirework` (int, sync-only upstream) | `serverTick`: while `!isRedstonePowered && !isPulseMode`: if `timeUntilNextFirework > 0` it decrements and on reaching `<= 0` calls `doWork()`; else (timer 0) it sets `timeUntilNextFirework = 100` — so a timer 0 loads 100 without firing and the 100th decrement fires (shots 101 ticks apart); a redstone signal freezes it |
| doWork | `if (storage.getEnergyStored() >= USE_PER_SHOT) { spawnFireworks(level, x, y, z); storage.extractEnergyInternal(500, false); }` | spawns first, then extracts 500 FE; under 500 FE nothing happens |
| spawn | `spawnFireworks`: `newX = x + getRandomAoe()`, `newZ = z + getRandomAoe()`, `if (world.hasChunkAt(BlockPos.containing(newX, y, newZ))) new FireworkRocketEntity(world, newX, y + 1, newZ, firework)` | `getRandomAoe`: `areaOfEffect <= 0` → 0.5, else `Mth.nextDouble(random, 0, area*2) - area`; `areaOfEffect = 2` → x/z offset uniform in `[-2, 2)`, spawned at `y + 1` |
| firework item | `makeFirework`: `getRandomWithPlay(chargeAmount)` explosions, `new Fireworks(1, explosions)` | `getRandomWithPlay(v) = clamp(Mth.nextInt(random, v - intValuePlay, v + intValuePlay), 1, 6)` (inclusive; defaults chargeAmount 2, intValuePlay 2 → 1..4 explosions); **flight duration is hard-coded 1** while the GUI field `flightTime` (default 2) is stored/synced but never read (upstream defect recorded in notes) |
| charge | `makeFireworkCharge`: trail/flicker rolls, dye colours, weighted shape | `nextFloat() <= trailOrFlickerChance (0.65)` then `nextFloat() <= flickerChance (0.25)` → flicker else trail; `getRandomWithPlay(colorAmount=3)` = 1..5 colours, each `DyeColor.values()[nextInt(16)].getFireworkColor()`; shape `FireworkExplosion.Shape.byId((byte) getRandomType())`, weights `(int)(typeChance*100)` over `typeChance0..4` default `[1,0,0,0,0]` → `small_ball` (one `nextInt(100)` draw) |
| rocket NBT | `new FireworkRocketEntity(level, x, y, z, stack)` | entity random: velocity `gaussian*0.001`, `0.05`, `gaussian*0.001`; lifetime `10 * (1 + flightDuration) + nextInt(6) + nextInt(7)` = 20..31 for flight 1; the item carries `minecraft:fireworks` (`flight_duration` byte 1, `explosions` list with `shape`, `colors`, optional `has_trail`/`has_twinkle`) |
| pulse mode | `isRedstoneToggle() = true`; `activateOnPulse() = doWork()`; `BlockFireworkBox.useWithoutItem`: `tryToggleRedstone` then `openGui` | a click with the redstone configurator (`minecraft:redstone_torch` default) flips `isPulseMode`; `BlockContainerBase.updateRedstoneState` calls `activateOnPulse` on a rising neighbour edge when `respondsToPulses()`; in pulse mode the timer never runs; `IsPulseMode` is saved when true |
| comparator | none | `TileEntityFireworkBox` does not override `getComparatorStrength` (base default 0) |
| break carry | `AABlockItem` plain, loot drops self only | no energy component, no state carried on the broken item |
| own craft | `GFG/SAS/CCC`: `G` = `#c:gunpowders` (2), `F` = `minecraft:firework_rocket` (1), `S` = `#c:rods/wooden` (2), `A` = `actuallyadditions:iron_casing` (1), `C` = `actuallyadditions:enori_crystal` (3) | `data/.../recipe/firework_box.json`; all keys ship or are vanilla, so it crafts in a vanilla table; the `c:gunpowders` convention tag is declared (gunpowder) |
| GUI | `ContainerFireworkBox` (no slots) + `GuiFireworkBox` sliders sending `INumberReactor` ids 0..11 for Play/ChargeAmount/FlightTime/chances/ColorAmount/Area | `blocked(no-single-player-mod-screen)`; the port keeps the artefact's defaults as constants |
