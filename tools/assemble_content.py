#!/usr/bin/env python3
"""Assemble the slice-1 content of the SDK package from the raw carry of the ATM10 jar.

Source of every file: the raw `horizon-port-pack check` output in
`ports/_shared/carry-work/actuallyadditions/carry/` (jar
`actuallyadditions-1.3.26+mc1.21.1.jar`, Modrinth SHA-1
`bd1826f117065dc3d73f0a7197091a4c37829a06`). Nothing is invented: this script
copies the two machines' files and applies only the patches listed in
`README.md`'s content table:

1. `data/actuallyadditions/horizon/block/coal_generator.json`: the raw carry
   guessed `minecraft:carved_pumpkin` (the blockstate's only property is
   `facing`); the block is a container machine and needs a block entity, so it
   is declared on `minecraft:furnace` (facing + lit + BE), with upstream's
   `strength(1.5, 10)`, metal sound and tool requirement.
2. `assets/actuallyadditions/blockstates/coal_generator.json`: the furnace
   template carries `lit`, so both `lit` values are bound to upstream's model
   (the raw carry only had `facing`).
3. The two loot tables lose the `minecraft:copy_components` modifier naming
   `actuallyadditions:energy`: the component type is not registered in slice 1,
   and an unknown component would drop the table (a machine would drop nothing).
   Consequence: breaking a machine does not keep its FE (recorded gap).
4. `data/minecraft/tags/block/mineable/pickaxe.json` keeps only the two ids that
   exist in this slice (the raw carry's tag names all 125 AA blocks).
5. A creative tab (`data/actuallyadditions/horizon/creative_tab/machines.json`)
   because upstream's tab is code, and a subset `lang/en_us.json`.
6. `data/c/tags/item/cobblestones.json` (slice 3): NeoForge's `c:cobblestones`
   convention tag, which 26.3 does not ship and both machine recipes key on.
7. (slice 9, 0.2.10) the four lens items of the jar's `laser/` ring, their models, textures and
   `horizon/item` declarations (with `max_stack_size: 1`, as upstream's `ItemLens` does), the
   `lens` crafting recipe and the four lens conversions, plus the `c:glass_blocks` tag the
   crafting recipe keys on. The four behaviour lenses' own crafting recipes are not carried: they
   name crystals and enchanted books this package does not ship.
8. (slice 10, 0.2.11) the miner lens's own item and the jar's **top-level** `recipe/mininglens/`
   files (the 20 vanilla-ore recipes; the carry's subfolders name other mods' ores and are not
   carried), the two `actuallyadditions:*_ore_replaceables` tags and the NeoForge
   `c:ore_bearing_ground/netherrack` convention tag. This is the data `LensMining.invoke` reads
   through `ActuallyAdditionsAPI.MINING_LENS_RECIPES`; the miner item's own craft is not carried
   (it needs crystals this package does not ship), so the in-game rig gives it.
9. (0.2.75 texture compliance) two jar textures were Minecraft-derived and are not carried:
   `textures/block/black_quartz_ore.png` (stone + ore spots) becomes our own transparent ore
   spots layered over `minecraft:block/stone` in the block model (`layer0` stone, `layer1`
   ore), and `textures/block/oil_generator_top_animation.png` (lava_still frame 0 recoloured)
   becomes four own-painted oil frames. Both are written by `tools/gen_textures.py`, which
   this script runs at the end.

Run from the campaign root; it writes `assets/` and `data/` at the package root (the SDK
layout — there is no `content/` folder any more, and the root `horizon-mod.toml` is the only
manifest):

    python3 ports/actuallyadditions/tools/assemble_content.py
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CARRY = ROOT / "ports/_shared/carry-work/actuallyadditions/carry"
OUT = ROOT / "ports/actuallyadditions"

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_textures  # noqa: E402

# The Black Quartz Ore's own ore-spots texture is layered over vanilla stone
# (layer0 stone, layer1 our own transparent ore spots) instead of carrying the
# jar's stone-with-ore composite.
ORE_MODEL = {
    "parent": "minecraft:block/block",
    "render_type": "minecraft:cutout",
    "textures": {
        "particle": "#layer0",
        "layer0": "minecraft:block/stone",
        "layer1": "actuallyadditions:block/black_quartz_ore",
    },
    "elements": [
        {
            "from": [0, 0, 0],
            "to": [16, 16, 16],
            "faces": {
                face: {"texture": "#layer0", "cullface": face}
                for face in ("down", "up", "north", "south", "west", "east")
            },
        },
        {
            "from": [0, 0, 0],
            "to": [16, 16, 16],
            "faces": {
                face: {"texture": "#layer1", "cullface": face}
                for face in ("down", "up", "north", "south", "west", "east")
            },
        },
    ],
}

BLOCKS = ("coal_generator", "crusher")
# Slice 15 (0.2.16): the Double Crusher (`BlockCrusher(true)` / `TileEntityCrusherDouble`).
# Its six-slot block entity and 150-tick timers are the code half; here only its carried
# block/item assets, loot table and declaration come over. The jar's crafting recipe keys
# on `actuallyadditions:advanced_coil` (an Empowerer-chain item this package does not ship),
# so the recipe and its advancement are deliberately NOT carried: a recipe that can never
# craft is dead data, and `check_recipe_keys.py` would refuse the unresolved key. The in-game
# rig gives the block, exactly as it gives the miner/killer/disenchanting lenses.
DOUBLE_CRUSHER = "crusher_double"
# Slice 16 (0.2.17): the Powered Furnace (`BlockPoweredFurnace` / `TileEntityPoweredFurnace`).
# Its four slots, 30,000 FE buffer and two 80-tick smelt tracks read the **vanilla** smelting
# table, so unlike the crusher it needs no custom recipe type. Its own crafting recipe keys on
# `actuallyadditions:enori_crystal` (an Empowerer-chain item this package does not ship), so it
# is deliberately NOT carried, exactly as for the Double Crusher's `advanced_coil` recipe.
POWERED_FURNACE = "powered_furnace"
# Slice 17 (0.2.18): the Canola Press (`BlockCanolaPress` / `TileEntityCanolaPress`). Its one
# pressing recipe (`recipe/pressing/canola.json`) turns the `actuallyadditions:canola` item into
# 80 mB of canola oil; both the block and the recipe input item are carried so the ingredient
# resolves and the in-game rig can feed it. The canola crop block and its worldgen are not carried
# (the recipe only needs the item). The press's own crafting recipe keys on `advanced_coil` and
# `enori_crystal` (Empowerer-chain items this package does not ship), so it is deliberately not
# carried, exactly as for the Powered Furnace's and Double Crusher's own recipes.
CANOLA_PRESS = "canola_press"
CANOLA = "canola"
# Slice 18 (0.2.19): the Coffee Machine (`BlockCoffeeMachine` / `TileEntityCoffeeMachine`).
# Its fill-only 4,000 mB tank accepts `minecraft:water` (the artefact's `isFluidValid` is
# `fluid.getFluid() == Fluids.WATER`), so the pin's water-only insert can seed it — unlike the
# Fermenting Barrel's mod-fluid input, which is `blocked(fluid-insert-water-lava-only)`.
# Its own crafting recipe keys on `actuallyadditions:void_crystal` (not carried), so that and
# the `coffee_ingredient` effect family (item → potion effect on the cup) are not shipped:
# the in-game rig gives the block and the beans/cup, as for the other behaviour machines.
COFFEE_MACHINE = "coffee_machine"
COFFEE_BEANS = "coffee_beans"
COFFEE_CUP = "coffee_cup"
EMPTY_CUP = "empty_cup"
# Slice 20 (0.2.22): the Fermenting Barrel (`BlockFermentingBarrel` /
# `TileEntityFermentingBarrel`). Wood (strength 0.5/5.0, BASS), no item slots, two 2,000 mB
# tanks and the `actuallyadditions:fermenting` recipe type; the one carried recipe is
# `recipe/fermenting/refined_canola.json` (80 mB canola oil -> 80 mB refined canola oil in
# 100 ticks). At pin 11cd443 the `horizon:fluids` handler takes mod fluids into a mod
# block's tanks, so the input tank can be seeded through the real capability. Its own
# crafting recipe keys on `enori_crystal` and `wood_casing` (not carried), so it is not
# shipped; the in-game rig gives the block, as for the other behaviour machines.
FERMENTING_BARREL = "fermenting_barrel"
# Slice 22 (0.2.24): the Oil Generator (`BlockOilGenerator` / `TileEntityOilGenerator`).
# Metal (strength 1.5/10, `defaultPickProps().sound(METAL)`, facing only), no item slots,
# a fill-only 2,000 mB tank and a 50,000 FE buffer (0 in / 500 out, the config default).
# Its fuels are the jar's four `recipe/liquid_fuel/*.json` (50 mB a charge), and its own
# craft (`CIC/CAC/CIC`, a canola in the centre) resolves from ids this package already
# ships, so it is carried and crafted in game.
OIL_GENERATOR = "oil_generator"
# Slice 23 (0.2.25): the Fluid Collector / Fluid Placer (`BlockFluidCollector`, one shared
# tile class with `isPlacer` selecting the variant). Stone-copied pick props (strength
# 1.5/10, stone sound), six facings, one 8,000 mB tank each (drain-only collector, fill-only
# placer) and no FE buffer. Their own crafting recipes key on `actuallyadditions:breaker` /
# `actuallyadditions:placer` (the Auto-Breaker / Auto-Placer blocks, slice 26): they were
# NOT carried in slice 23 because those blocks did not ship then; slice 26 carries them.
FLUID_COLLECTOR = "fluid_collector"
FLUID_PLACER = "fluid_placer"
# Slice 24 (0.2.26): the Lava Factory Controller and its casing (`BlockLavaFactoryController`
# / `ActuallyBlock`, strength 4.5/20 and 1.5/10, both METAL). The controller's craft keys on
# `advanced_coil` and `empowered_enori_crystal_block`, the casing's on `enori_crystal_block` —
# ids this package does not ship — so neither craft is carried: a recipe that can never craft
# is dead data, and the in-game rig gives the blocks.
LAVA_FACTORY_CONTROLLER = "lava_factory_controller"
LAVA_FACTORY_CASING = "lava_factory_casing"
# Slice 25 (0.2.27): the XP Solidifier and the Solidified Experience item
# (`BlockXPSolidifier`, `defaultPickProps(2.5, 10)` — a stone copy with stone sound).
# The solidifier's own craft keys on `advanced_coil` and
# `empowered_diamatine_crystal_block` — ids this package does not ship — so the recipe
# is deliberately NOT carried: a recipe that can never craft is dead data, and the
# in-game rig gives the blocks, exactly as for the Lava Factory in slice 24.
XP_SOLIDIFIER = "xp_solidifier"
SOLIDIFIED_EXPERIENCE = "solidified_experience"
# Slice 26 (0.2.28): the Auto-Breaker and the Auto-Placer (`BlockBreaker`, one shared tile
# class with `isPlacer` selecting the variant, stone-copied pick props 1.5/10, six facings,
# nine slots, no FE buffer). Their own crafting recipes key on `void_crystal` (breaker) and
# `palis_crystal` (placer) — Empowerer-chain ids this package does not ship — so those crafts
# are deliberately NOT carried, exactly as for the earlier machines' unshipped keys. The
# Fluid Collector's and Fluid Placer's own crafts (slice 23) key on these two blocks and two
# buckets, so they now resolve and ARE carried (and crafted in game), closing slice 23's
# recorded remainder.
BREAKER = "breaker"
PLACER = "placer"
# Slice 27 (0.2.29): the Long-Range Breaker (`BlockLongRangeBreaker`, nine slots, a
# 10,000 FE buffer at 20 FE a call in, `RANGE = 8`, `ENERGY_USE = 5` a block). Its own
# craft keys on the Auto-Breaker and `void_crystal` — an Empowerer-chain id this package
# does not ship — so that craft is deliberately NOT carried, as for the breaker/placer.
LONG_RANGE_BREAKER = "long_range_breaker"
# Slice 28 (0.2.30): the Ranged Collector (`BlockRangedCollector`, six slots, `RANGE = 6`,
# no FE buffer). Its own craft keys on `iron_casing`, `c:ender_pearls`, a hopper and
# `void_crystal` — an Empowerer-chain id this package does not ship — so that craft is
# deliberately NOT carried, as for the earlier machines' unshipped keys.
RANGED_COLLECTOR = "ranged_collector"
# Slice 29 (0.2.31): the Vertical Digger (`BlockVerticalDigger`, nine slots, a
# 200,000 FE buffer at 2,000 a call in, 650 FE a block, `DEFAULT_RANGE = 2` doubled
# per Phantom Booster above, horizontal facing only). Its own craft keys on
# `empowered_void_crystal`, the `actuallyadditions:drills` tag, `iron_casing` and
# `c:storage_blocks/redstone` — ids this package does not ship — so that craft is
# deliberately NOT carried, as for the earlier machines' unshipped keys.
VERTICAL_DIGGER = "vertical_digger"
# Slice 30 (0.2.32): the Automatic Precision Dropper (`BlockDropper`, nine slots, no FE
# buffer, six facings, a 5-tick reload firing every sixth tick). Its own craft keys on
# `advanced_coil`, `#c:cobblestones`, a vanilla dropper and `palis_crystal` — `advanced_coil`
# and `palis_crystal` are Empowerer-chain ids this package does not ship — so that craft is
# deliberately NOT carried, as for the earlier machines' unshipped keys.
DROPPER = "dropper"
# Slice 31 (0.2.33): the Farmer (`BlockFarmer`, horizontal facing only, twelve slots, a
# 100,000 FE buffer, a 9x9-default area walk). Its own craft keys `iron_casing` (shipped),
# `enori_crystal_block` (not shipped) and the `#c:seeds` tag, so it is deliberately NOT
# carried, as for the earlier machines' unshipped keys; the reset shapeless is likewise
# not carried, as for the breaker.
FARMER = "farmer"
# Slice 32 (0.2.34): the Feeder (`BlockFeeder`, `defaultPickProps(0.5, 6)`, one slot, no FE
# storage, no facing). Its own craft keys `basic_coil` (shipped), `wood_casing` (a lang-only
# id this package does not ship), `minecraft:golden_carrot` and `#minecraft:planks`, so it is
# deliberately NOT carried, as for the earlier machines' unshipped keys.
FEEDER = "feeder"
# Slice 33 (0.2.35): the Item Interface pair (`BlockItemInterface{,Hopping}`,
# `defaultPickProps()` — stone copy, strength 1.5/10, stone sound, pickaxe required; one
# pass-through slot each, no FE storage, the hopping blockstate carries no facing variant
# in the jar). Their own crafts resolve: the interface keys `basic_coil` and
# `restonia_crystal` (both shipped) and the `#c:dusts/redstone` / `#c:chests/wooden` tags
# (declared below), and the hopping craft is the shapeless upgrade from the interface.
ITEM_INTERFACE = "item_interface"
HOPPING_ITEM_INTERFACE = "hopping_item_interface"
PLAYER_INTERFACE = "player_interface"
# Slice 35 (0.2.37): the Phantom Itemface (`BlockPhantom` type ITEMFACE,
# `defaultPickProps(4.5, 10)`), the Phantom Booster (`BlockPhantomBooster`,
# `defaultPickProps()` stone copy 1.5/10, content-only upstream) and the Phantom
# Connector item (`defaultNonStacking`). The itemface craft keys `ender_casing` and
# `advanced_coil`, the booster's keys `ender_casing` and `diamatine_crystal` — ids this
# package does not ship — so neither craft is carried; the connector's keys
# `#c:ender_pearls`, ender eye and `#c:rods/wooden`, so it is carried (the pearl tag is
# declared below, as the chest tag is).
PHANTOM_ITEMFACE = "phantom_itemface"
PHANTOM_BOOSTER = "phantom_booster"
PHANTOM_CONNECTOR = "phantom_connector"
# Slice 36 (0.2.38): the Phantom Liquiface — the same `BlockPhantom` shape as the
# itemface (furnace template for its block entity, `defaultPickProps(4.5, 10)`, the
# liquid texture). Its craft (bucket / phantom_itemface / bucket) resolves now that
# slice 35 ships the itemface, so it is carried with the block.
PHANTOM_LIQUIFACE = "phantom_liquiface"
# Slice 37 (0.2.39): the Phantom Energyface — the same `BlockPhantom` shape as
# the itemface (furnace template for its block entity, `defaultPickProps(4.5,
# 10)`, the energy texture). Its craft (an empowered Restonia crystal cross
# around the itemface) resolves now that both key items ship, so it is carried
# with the block.
PHANTOM_ENERGYFACE = "phantom_energyface"
# Slice 67 (0.2.67): the Energizer and the Enervator (`BlockEnergizer`, one class
# with `isEnergizer`), and the single battery (`ItemBattery(200000, 1000)`). Both
# blocks are stateless (the jar blockstate is one `""` variant) with a block
# entity, a two-slot container and a 50,000 FE buffer; the battery is the
# chargeable item and the only one with an item energy capability. All three own
# recipes (energizer/enervator from advanced_coil + iron_casing + restonia_crystal,
# the battery from advanced_coil + enori_crystal + restonia_crystal) resolve from
# ids this package ships, so they are carried and crafted in game.
ENERGIZER = "energizer"
ENERVATOR = "enervator"
SINGLE_BATTERY = "single_battery"
# Slice 68 (0.2.68): the Battery Box (`BlockBatteryBox`, `TileEntityBatteryBox`) - one
# slot holding a battery, whose own item capability is the block's energy capability,
# with the battery-to-battery push. `defaultPickProps()` (1.5/10, metal, pickaxe) and
# the `VoxelShapes.BATBOX_SHAPE` union; its craft (energizer + enervator + basic_coil,
# shapeless) resolves from ids this package ships.
BATTERY_BOX = "battery_box"
# Slice 76 (0.2.76): the Shock Suppressor (`BlockShockSuppressor`,
# `TileEntityShockSuppressor`): a block entity with a 300,000 FE buffer (400 a call
# in, none out), no slots, `USE_PER = 300` FE per protected position/entity within
# `RANGE = 5` blocks while not redstone-powered, and the jar's 22-box
# `VoxelShapes.SUPPRESSOR_SHAPE` (declared as a 16-box subset; the block entity
# publishes the exact union). `defaultPickProps(20F, 2000F)` is the stone copy at
# hardness 20 / resistance 2000; its craft (`OAO/ACA/OAO`: 4 `#c:obsidians`, 4
# empowered_void_crystal, 1 advanced_coil) resolves from ids this package ships.
SHOCK_SUPPRESSOR = "shock_suppressor"
SHOCK_SHAPE_PX = (
    (0, 0, 0, 1, 1, 16),
    (1, 0, 15, 15, 1, 16),
    (15, 0, 0, 16, 1, 16),
    (1, 0, 0, 15, 1, 1),
    (0, 15, 0, 1, 16, 16),
    (15, 15, 0, 16, 16, 16),
    (1, 15, 0, 15, 16, 1),
    (1, 15, 15, 15, 16, 16),
    (0, 1, 15, 1, 15, 16),
    (15, 1, 15, 16, 15, 16),
    (15, 1, 0, 16, 15, 1),
    (0, 1, 0, 1, 15, 1),
    (1, 14, 1, 15, 15, 15),
    (1, 0, 1, 15, 2, 15),
    (9, 2, 3, 13, 14, 7),
    (9, 15, 3, 13, 16, 7),
    (3, 15, 3, 7, 16, 7),
    (9, 2, 9, 13, 14, 13),
    (9, 15, 9, 13, 16, 13),
    (3, 2, 9, 7, 14, 13),
    (3, 15, 9, 7, 16, 13),
    (3, 2, 3, 7, 14, 7),
)
# The best 16-of-22 subset (brute force over all 74,613 combinations): 1,512 of the
# union's 1,596 unit voxels. A content declaration holds at most 16 boxes; the block
# entity publishes the full 22-box union (shapes_from_block_entity).
SHOCK_DECL_SHAPE_PX = (
    (0, 0, 0, 1, 1, 16),
    (1, 0, 15, 15, 1, 16),
    (15, 0, 0, 16, 1, 16),
    (1, 0, 0, 15, 1, 1),
    (0, 15, 0, 1, 16, 16),
    (15, 15, 0, 16, 16, 16),
    (1, 14, 1, 15, 15, 15),
    (1, 0, 1, 15, 2, 15),
    (9, 2, 3, 13, 14, 7),
    (9, 15, 3, 13, 16, 7),
    (3, 15, 3, 7, 16, 7),
    (9, 2, 9, 13, 14, 13),
    (9, 15, 9, 13, 16, 13),
    (3, 2, 9, 7, 14, 13),
    (3, 15, 9, 7, 16, 13),
    (3, 2, 3, 7, 14, 7),
)
# Slice 77 (0.2.77): the Heat Collector (`BlockHeatCollector`, `TileEntityHeatCollector`):
# a block entity with a 30,000 FE buffer (nothing in, 80 a call out), no slots,
# `ENERGY_PRODUCE = 40` FE a tick while at least `BLOCKS_NEEDED = 4` of its five counted
# neighbour cells (DOWN, NORTH, EAST, SOUTH, WEST; the cell above is not counted) hold lava
# or `minecraft:magma_block`, and the jar's 38-box `VoxelShapes.HEAT_COLLECTOR_SHAPE`
# (declared as a 16-box subset; the block entity publishes the exact union).
# `defaultPickProps(2.5F, 10.0F)` is the stone copy at hardness 2.5 / resistance 10; its craft
# (`IRI/AEA/ICI`: 4 iron bars, 1 repeater, 2 advanced_coil, 1 enori_crystal, 1 iron_casing)
# resolves from ids this package ships.
HEAT_COLLECTOR = "heat_collector"
HEAT_SHAPE_PX = (
    (15, 4, 4, 16, 5, 12),
    (0, 0, 0, 1, 1, 16),
    (1, 0, 15, 15, 1, 16),
    (15, 0, 0, 16, 1, 16),
    (1, 0, 0, 15, 1, 1),
    (0, 15, 0, 1, 16, 16),
    (15, 15, 0, 16, 16, 16),
    (1, 15, 0, 15, 16, 1),
    (1, 15, 15, 15, 16, 16),
    (0, 1, 15, 1, 15, 16),
    (15, 1, 15, 16, 15, 16),
    (15, 1, 0, 16, 15, 1),
    (0, 1, 0, 1, 15, 1),
    (4, 13, 4, 12, 14, 12),
    (15, 10, 4, 16, 11, 12),
    (15, 6, 4, 16, 7, 12),
    (15, 8, 4, 16, 9, 12),
    (4, 10, 15, 12, 11, 16),
    (4, 8, 15, 12, 9, 16),
    (4, 6, 15, 12, 7, 16),
    (4, 4, 15, 12, 5, 16),
    (0, 10, 4, 1, 11, 12),
    (0, 4, 4, 1, 5, 12),
    (0, 6, 4, 1, 7, 12),
    (0, 8, 4, 1, 9, 12),
    (4, 10, 0, 12, 11, 1),
    (4, 8, 0, 12, 9, 1),
    (4, 6, 0, 12, 7, 1),
    (4, 4, 0, 12, 5, 1),
    (2, 14, 2, 5, 15, 14),
    (5, 14, 2, 11, 15, 5),
    (5, 14, 11, 11, 15, 14),
    (11, 14, 2, 14, 15, 14),
    (2, 0, 2, 14, 1, 14),
    (1, 0, 2, 2, 15, 14),
    (14, 0, 2, 15, 15, 14),
    (1, 0, 1, 15, 15, 2),
    (1, 0, 14, 15, 15, 15),
)
# The best 16-of-38 subset found by greedy-plus-swap search: 1,188 of the union's 1,400
# unit voxels. A content declaration holds at most 16 boxes; the block entity publishes the
# full 38-box union (shapes_from_block_entity).
HEAT_DECL_SHAPE_PX = (
    (0, 0, 0, 1, 1, 16),
    (15, 0, 0, 16, 1, 16),
    (0, 15, 0, 1, 16, 16),
    (15, 15, 0, 16, 16, 16),
    (0, 1, 15, 1, 15, 16),
    (15, 1, 0, 16, 15, 1),
    (4, 13, 4, 12, 14, 12),
    (2, 14, 2, 5, 15, 14),
    (5, 14, 2, 11, 15, 5),
    (5, 14, 11, 11, 15, 14),
    (11, 14, 2, 14, 15, 14),
    (2, 0, 2, 14, 1, 14),
    (1, 0, 2, 2, 15, 14),
    (14, 0, 2, 15, 15, 14),
    (1, 0, 1, 15, 15, 2),
    (1, 0, 14, 15, 15, 15),
)
# Slice 78 (0.2.78): the Leaf Generator (`BlockLeafGenerator`, `TileEntityLeafGenerator`):
# a horizontal-facing block entity with a 35,000 FE buffer (nothing in, 450 a call out), no
# slots, a 5-tick cooldown, 300 FE a leaf and a 7x7x7 harvesting cube. Its craft
# (`CIC/ELE/CAC`: 4 enori_crystal, 1 iron_casing, 2 empowered_restonia_crystal_block,
# 1 `#minecraft:leaves`, 1 advanced_coil) resolves from ids this package ships.
LEAF_GENERATOR = "leaf_generator"
# Slice 79 (0.2.79): the Bio Reactor (`BlockBioReactor`, `TileEntityBioReactor`): a
# horizontal-facing block entity with eight slots and a 200,000 FE buffer (nothing in, 800 a
# call out), burning distinct organic fuel types for (amount * 2)^2 FE/t over
# 200 - (int) 1.8^amount ticks. Its craft (`EIE/ESE/EIE`: 6 empowered_enori_crystal,
# 2 iron_casing, 1 `#minecraft:saplings`) resolves from ids this package ships.
BIO_REACTOR = "bio_reactor"
# Slice 80 (0.2.80): the Firework Box (`BlockFireworkBox`, `TileEntityFireworkBox`): a block
# entity with a 20,000 FE buffer (200 in / nothing out) and the jar's 22-box
# `VoxelShapes.FIREWORKS_BOX_SHAPE` (declared as a 16-box subset; the block entity publishes
# the exact union). Its craft (`GFG/SAS/CCC`: 2 `#c:gunpowders`, 1 `minecraft:firework_rocket`,
# 2 `#c:rods/wooden`, 1 iron_casing, 3 enori_crystal) resolves from ids this package ships or
# vanilla has.
FIREWORK_BOX = "firework_box"
# The best 16-of-22 subset: the inner cube, the twelve frame boxes and the first three top dots
# (3,128 of the union's 3,152 unit voxels; the six omitted dots are 24 voxels). A content
# declaration holds at most 16 boxes; the block entity publishes the full 22-box union
# (shapes_from_block_entity).
FIREWORK_DECL_SHAPE_PX = (
    (0, 0, 0, 1, 1, 16),
    (1, 0, 15, 15, 1, 16),
    (15, 0, 0, 16, 1, 16),
    (1, 0, 0, 15, 1, 1),
    (0, 15, 0, 1, 16, 16),
    (15, 15, 0, 16, 16, 16),
    (1, 15, 0, 15, 16, 1),
    (1, 15, 15, 15, 16, 16),
    (0, 1, 15, 1, 15, 16),
    (15, 1, 15, 16, 15, 16),
    (15, 1, 0, 16, 15, 1),
    (0, 1, 0, 1, 15, 1),
    (1, 0, 1, 15, 15, 15),
    (4, 15, 4, 6, 16, 6),
    (7, 15, 4, 9, 16, 6),
    (10, 15, 4, 12, 16, 6),
)
# Slice 81 (0.2.81): the Lamp Controller (`BlockLampController`) and the sixteen colored lamps
# (`BlockColoredLamp`). The controller is a six-facing `FullyDirectionalBlock` on
# `ActuallyBlocks.defaultPickProps()` (stone copy 1.5/10, stone sound, pickaxe) whose faced cell
# starts the lamp flood; each lamp is `Properties.of().mapColor(NONE).instrument(HAT).strength(0.5,
# 3.0)` with a `lit` boolean state (light 15 when lit, 0 dark). Their crafts (lamp `GCG/DBD/GCG`,
# controller `RRR/RLR/RRR` over `#actuallyadditions:lamps`) resolve from ids this package ships or
# vanilla has.
LAMP_CONTROLLER = "lamp_controller"
LAMP_COLORS = (
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
)
# Slice 69 (0.2.69): the Energy Laser Relay network. `BlockLaserRelay` is one class for the
# three energy tiers (`defaultPickProps()`: stone copy 1.5/10, stone sound, pickaxe) with the
# `VoxelShapes.LaserRelayShapes` union and a block entity; the tiers differ only in their
# tile's CAP and loss. The wrench is the linking tool (`ItemLaserWrench`), a plain
# non-stacking item. The item/fluid relays share the family's assets but are not this slice.
LASER_RELAY = "laser_relay"
LASER_RELAY_ADVANCED = "laser_relay_advanced"
LASER_RELAY_EXTREME = "laser_relay_extreme"
LASER_RELAY_FLUIDS = "laser_relay_fluids"
LASER_WRENCH = "laser_wrench"
# The item relays (`TileEntityLaserRelayItem{,Advanced}`): the same block class and model as
# the energy relays with an item-handler network instead of an FE buffer. The basic relay's
# own recipe is a laser conversion of the fluid relay (out of scope), so only the advanced
# relay's shapeless craft is carried.
LASER_RELAY_ITEM = "laser_relay_item"
LASER_RELAY_ITEM_ADVANCED = "laser_relay_item_advanced"
# Slice 70 (0.2.70): the range upgrade the relay's one slot reads (`ItemLaserRelayUpgrade`,
# `LASER_UPGRADE_RANGE`): a plain stacking item whose recipe keys on the Restonia crystal,
# the Advanced Coil and a compass - all ids this package ships or vanilla has.
LASER_UPGRADE_RANGE = "laser_upgrade_range"
# Upstream's SHAPE_U is the union of 23 overlapping boxes; the game has 22
# inclusion-maximal boxes for that union, and a content declaration takes at most
# 16. This is the proven best 16-box subset (brute force over all 74,613 16-of-22
# combinations): it covers 464 of the union's 472 unit voxels. The eight it misses
# are the four 1x1x1 spire feet at y=4 and the four east corner-column cells
# (x=12, y=2..4, z=3/12) - recorded as `blocked(shape-union-16-box-limit)` in the
# port's notes.
RELAY_UP_BOXES = (
    (1, 0, 1, 15, 1, 15),
    (3, 0, 3, 4, 2, 13),
    (3, 0, 3, 4, 5, 4),
    (3, 0, 3, 13, 2, 4),
    (3, 0, 12, 4, 5, 13),
    (3, 0, 12, 13, 2, 13),
    (3, 4, 3, 4, 5, 13),
    (3, 4, 3, 13, 5, 4),
    (3, 4, 12, 13, 5, 13),
    (4, 2, 4, 12, 4, 12),
    (6, 5, 6, 10, 6, 10),
    (6, 7, 6, 10, 8, 10),
    (6, 9, 6, 10, 10, 10),
    (7, 2, 7, 9, 11, 9),
    (12, 0, 3, 13, 2, 13),
    (12, 4, 3, 13, 5, 13),
)
# `VoxelShapes.BATBOX_SHAPE`, in pixels (Block.box min/max), unioned upstream; each is
# divided by 16 into the declaration's block units.
BATTERY_BOX_SHAPE_PX = (
    (0, 0, 0, 16, 1, 16),
    (2, 2, 2, 14, 5, 14),
    (1, 1, 14, 2, 6, 15),
    (14, 1, 14, 15, 6, 15),
    (1, 1, 1, 2, 6, 2),
    (14, 1, 1, 15, 6, 2),
    (1, 5, 2, 2, 6, 14),
    (14, 1, 2, 15, 2, 14),
    (14, 5, 2, 15, 6, 14),
    (1, 1, 2, 2, 2, 14),
    (2, 5, 14, 14, 6, 15),
    (2, 1, 1, 14, 2, 2),
    (2, 5, 1, 14, 6, 2),
    (2, 1, 14, 14, 2, 15),
    (5, 5, 5, 11, 7, 11),
)
# Slice 38 (0.2.40): the Phantom Placer and Phantom Breaker — the same
# `BlockPhantom` shape (furnace template for its block entity,
# `defaultPickProps(4.5, 10)`, the placer/breaker textures). Their crafts (the
# auto placer/breaker plus the phantom itemface, shapeless) resolve now that
# slices 26 and 35 ship both keys, so both are carried with the blocks.
PHANTOM_PLACER = "phantom_placer"
PHANTOM_BREAKER = "phantom_breaker"
# Slice 41 (0.2.41): the Phantom Redstoneface — the same `BlockPhantom`
# shape (furnace template, `defaultPickProps(4.5, 10)`, the redstone
# texture). Its craft (redstone dust / empowered Restonia crystal around
# the phantom itemface) resolves now that slice 35 ships the itemface,
# so it is carried with the block.
PHANTOM_REDSTONEFACE = "phantom_redstoneface"
LIQUID_FUEL_RECIPES = (
    "canola_oil",
    "crystallized_canola_oil",
    "empowered_canola_oil",
    "refined_canola_oil",
)
# The crafting chain's first two pieces (slice 3, 0.2.4): the Iron Casing is a
# block upstream (`Blocks.IRON_CASING`, `ActuallyBlocks.java:42`), so it carries
# a blockstate, a block model, an item model and a loot table like any block;
# the Basic Coil is a plain item. Both are ingredients of the Coal Generator's
# recipe, which could not resolve before they existed.
CASING = "iron_casing"
ITEMS = ("basic_coil",)
# Slice 48 (0.2.49): the Display Stand (the block the Empowerer's four stands
# really are), the white crystal the Atomic Reconstructor makes from iron and the
# advanced coil crafted from the basic one - the three Empowerer-chain ids that
# three machine recipes named as their missing keys.
DISPLAY_STAND = "display_stand"
ENORI = "enori_crystal"
ADVANCED_COIL = "advanced_coil"
# Slice 49 (0.2.50): the Empowered Enori Crystal, the output of the jar's second
# carried Empowerer row (`empowering/enori`). Its animated item texture rides a
# `.mcmeta`, and the row keys on two convention tags: `c:dyes/gray` (declared
# below; `c:cobblestones` already ships).
EMPOWERED_ENORI = "empowered_enori_crystal"
# Slice 50 (0.2.51): the Diamatine chain - the light-blue crystal the beam makes
# from a diamond (`laser/crystalize_diamatine_crystal`) and the empowered crystal
# the jar's third carried row makes (the first with a repeated modifier: two clay
# balls). The two tags they key on are `c:gems/diamond` and `c:dyes/light_blue`.
DIAMATINE = "diamatine_crystal"
EMPOWERED_DIAMATINE = "empowered_diamatine_crystal"
# Slice 51 (0.2.52): the Palis chain - the cyan crystal the beam makes from lapis
# (`laser/crystalize_palis_crystal`) and the empowered crystal the jar's fourth
# carried row makes (the first whose modifier repeats three times: three
# prismarine shards). The two tags they key on are `c:gems/lapis` and `c:dyes/cyan`.
PALIS = "palis_crystal"
EMPOWERED_PALIS = "empowered_palis_crystal"
# Slice 52 (0.2.53): the Emeradic chain - the green crystal the beam makes from
# an emerald (`laser/crystalize_emeradic_crystal`) and the empowered crystal the
# jar's fifth carried row makes (the first whose modifiers mix plain items and
# tags: `#c:dyes/lime`, short grass, `#minecraft:saplings`, `#c:slimeballs`).
# The `c:` tags it keys on are `c:gems/emerald`, `c:dyes/lime` and
# `c:slimeballs`; `minecraft:saplings` is vanilla.
EMERADIC = "emeradic_crystal"
EMPOWERED_EMERADIC = "empowered_emeradic_crystal"
# Slice 53 (0.2.54): the Void chain - the black crystal the beam makes from any
# `#minecraft:coals` member (`laser/crystalize_void_crystal` at 60 CF) and the
# empowered crystal the jar's sixth (last) carried row makes, the first whose
# laser ingredient is a vanilla tag and whose row names `minecraft:coals` too.
# The `c:` tags it keys on are `c:dyes/black` and `c:stones`.
VOID = "void_crystal"
EMPOWERED_VOID = "empowered_void_crystal"
# Slice 4 (0.2.5): the Black Quartz Ore and the gem it drops. The ore is a block
# (`ActuallyBlocks.BLACK_QUARTZ_ORE`: `Blocks.STONE` copied, `strength(1.5f, 10f)`, so the
# same numbers as the machines); the gem is a plain item. The ore is worldgen: its
# configured/placed features and the biome modifier that attaches them are carried below.
ORE = "black_quartz_ore"
GEM = "black_quartz"
# Slice 5 (0.2.6): the Atomic Reconstructor and the crystal its beam makes. The machine is a
# full-directional block (`FullyDirectionalBlock.FACING`, six values) whose only state property is
# `facing`; the result of the redstone conversion is a plain item. The `laser/` recipes are the ones
# whose terms this package resolves: `#c:dusts/redstone` (a redstone wire's block item is
# `minecraft:redstone`), `#c:sands` and `minecraft:red_mushroom` fire through the block half; the
# rotten-flesh and quartz ones (slice 6, 0.2.7) only match a dropped item, which the beam's item
# half converts. The jar's other laser recipes name items this package does not ship (the other
# crystals and their blocks, lenses, relays, ethetic blocks, the canola seed).
RECONSTRUCTOR = "atomic_reconstructor"
CRYSTAL = "restonia_crystal"
# Slice 54 (0.2.55): the Restonia crystal block family - the 9-to-1 ladder
# shard -> crystal -> block (and the empowered block's own pair). Upstream
# `BlockCrystal` is a plain full block (`defaultPickProps().sound(AMETHYST)`:
# stone copied, strength 1.5/10, amethyst sounds, pickaxe required) whose loot
# drops itself; `restonia_crystal_shard` is the plain item the decompress
# recipe makes. The two blocks' items are the blocks' own; the empowered one
# is foil upstream (`isFoil`), carried as the glint component.
RESTONIA_BLOCK = "restonia_crystal_block"
EMPOWERED_RESTONIA_BLOCK = "empowered_restonia_crystal_block"
RESTONIA_SHARD = "restonia_crystal_shard"
# Slice 55 (0.2.56): the Palis family - the same jar shape one crystal over.
PALIS_BLOCK = "palis_crystal_block"
EMPOWERED_PALIS_BLOCK = "empowered_palis_crystal_block"
PALIS_SHARD = "palis_crystal_shard"
# Slice 56 (0.2.57): the Diamatine family - the same jar shape one crystal over.
DIAMATINE_BLOCK = "diamatine_crystal_block"
EMPOWERED_DIAMATINE_BLOCK = "empowered_diamatine_crystal_block"
DIAMATINE_SHARD = "diamatine_crystal_shard"
# Slice 57 (0.2.58): the Void family - the same jar shape one crystal over.
VOID_BLOCK = "void_crystal_block"
EMPOWERED_VOID_BLOCK = "empowered_void_crystal_block"
VOID_SHARD = "void_crystal_shard"
# Slice 58 (0.2.59): the Emeradic family - the same jar shape one crystal over.
EMERADIC_BLOCK = "emeradic_crystal_block"
EMPOWERED_EMERADIC_BLOCK = "empowered_emeradic_crystal_block"
EMERADIC_SHARD = "emeradic_crystal_shard"
# Slice 59 (0.2.60): the Enori family - the same jar shape one crystal over,
# and the last of the six crystal families the jar ships.
ENORI_BLOCK = "enori_crystal_block"
EMPOWERED_ENORI_BLOCK = "empowered_enori_crystal_block"
ENORI_SHARD = "enori_crystal_shard"
# Slice 60 (0.2.61): the Enori crystal cluster. `CrystalClusterBlock extends
# FullyDirectionalBlock`: six `facing` values, its own multi-box shape per facing
# (`VoxelShapes.CrystalClusterShapes`), light 7, `strength(0.25f, 1.0f)`,
# `SoundType.AMETHYST_CLUSTER`, no tool requirement, and the loot table's two
# alternatives (the block itself under silk touch, else 2-8 shards). The raw
# carry's declaration guessed `minecraft:carved_pumpkin`, whose facing is
# horizontal only; this script declares the template the state space really
# needs (all six facings, the sturdy-face survival, no occlusion).
ENORI_CLUSTER = "enori_crystal_cluster"
# Slice 61 (0.2.62): the Restonia crystal cluster - the same `CrystalClusterBlock`
# shape one colour over, with its own shard in the loot's second alternative.
RESTONIA_CLUSTER = "restonia_crystal_cluster"
# Slice 62 (0.2.63): the Palis crystal cluster - the same rule again, one colour
# over, its own shard in the loot's second alternative.
PALIS_CLUSTER = "palis_crystal_cluster"
# Slice 63 (0.2.64): the Diamatine crystal cluster - one more colour in the
# same loop, its own shard in the loot's second alternative.
DIAMATINE_CLUSTER = "diamatine_crystal_cluster"
# Slice 64 (0.2.65): the Void crystal cluster - one more colour in the same
# loop, its own shard in the loot's second alternative.
VOID_CLUSTER = "void_crystal_cluster"
# Slice 65 (0.2.66): the Emeradic crystal cluster - the sixth and last colour of
# the same loop, its own shard in the loot's second alternative.
EMERADIC_CLUSTER = "emeradic_crystal_cluster"
# Upstream's SHAPE_U: the union of these pixel boxes (VoxelShapes.CrystalClusterShapes).
CLUSTER_UP_BOXES = (
    (4, 6, 4, 8, 10, 8),
    (6, 2, 6, 10, 14, 10),
    (4, 0, 4, 14, 2, 14),
    (2, 0, 2, 8, 6, 8),
    (8, 2, 8, 12, 8, 12),
    (8, 0, 2, 12, 4, 6),
)


def cluster_rotate(box: tuple, side: str) -> tuple:
    """One block-unit box through upstream's VoxelShapeUtils.rotate (Mekanism's code).

    The box is centred, mirrored/rotated exactly as the Java switch does, moved
    back, and its corners are ordered per axis (Minecraft's AABB constructor
    orders them, the pin's Aabb::new does the same). Result in block units.
    """
    x1, y1, z1, x2, y2, z2 = (v - 0.5 for v in box)
    match side:
        case "down":
            a = (x1, y1, z1, x2, y2, z2)
        case "up":
            a = (x1, -y1, -z1, x2, -y2, -z2)
        case "north":
            a = (x1, -z1, y1, x2, -z2, y2)
        case "south":
            a = (-x1, -z1, -y1, -x2, -z2, -y2)
        case "west":
            a = (y1, -z1, -x1, y2, -z2, -x2)
        case "east":
            a = (-y1, -z1, x1, -y2, -z2, x2)
        case _:
            raise ValueError(side)
    a = [v + 0.5 for v in a]
    return tuple(
        [min(a[i], a[i + 3]) for i in range(3)] + [max(a[i], a[i + 3]) for i in range(3)]
    )


def cluster_shapes() -> dict[str, list[list[float]]]:
    """The six facing shapes: SHAPE_U from the source, then its rotations."""
    up = [tuple(v / 16 for v in box) for box in CLUSTER_UP_BOXES]
    down = [cluster_rotate(box, "up") for box in up]
    return {
        "up": [list(b) for b in up],
        "down": [list(b) for b in down],
        **{
            side: [list(cluster_rotate(box, side)) for box in down]
            for side in ("north", "east", "south", "west")
        },
    }
def relay_shapes() -> dict[str, list[list[float]]]:
    """The six facing shapes: SHAPE_U from the source, then its rotations."""
    up = [tuple(v / 16 for v in box) for box in RELAY_UP_BOXES]
    down = [cluster_rotate(box, "up") for box in up]
    return {
        "up": [list(b) for b in up],
        "down": [list(b) for b in down],
        **{
            side: [list(cluster_rotate(box, side)) for box in down]
            for side in ("north", "east", "south", "west")
        },
    }



# (0.2.7) adds the two whose terms only ever match a dropped item (`leather ← rotten flesh`,
# `prismarine_shard ← quartz`), now that the beam's item half converts item entities. The other
# seventeen name items or blocks this package does not ship (the other crystals and their blocks,
# the lenses, the relays, the ethetic blocks, the canola seed).
# Slice 5 carried the three recipes whose terms this package resolves *for a block*; slice 6
LASER_RECIPES = (
    "crystalize_restonia_crystal",
    "laser_relay_fluids",
    "laser_relay_item",
    "leather",
    "nether_wart",
    "prismarine_shard",
    "soul_sand",
)
# Slice 9 (0.2.10): the jar's `lens` crafting recipe (`GGG/GBG/GGG`, eight glass and one Black
# Quartz) and the four `laser/lens*` conversions, a 5,000 CF ring:
# `lens → lens_of_color → lens_of_detonation → lens_of_certain_death → lens`. The brief said
# "five"; the jar has four (the artefact wins). The four behaviour lenses' own crafting recipes
# name items this package does not carry, so they stay out of scope.
LENS_RECIPES = ("lens",)
LENS_LASER_RECIPES = ("lens", "lens_of_color", "lens_of_detonation", "lens_of_certain_death")
LENS_ITEMS = LENS_LASER_RECIPES
# Slice 10 (0.2.11): the miner lens item and the 20 top-level `mining_lens` recipes. The jar's
# 1.3.26 data also has subfolders for other mods' ores (elementalcraft, mekanism, …); those are
# not this package's data and would name ids it cannot resolve, so only the top level is carried.
MINER_LENS = "lens_of_the_miner"
MINING_LENS_RECIPE_DIR = "mininglens"
# Slice 12 (0.2.13): the killer lens item (`ActuallyItems.LENS_OF_THE_KILLER`, whose getLens() is
# LensKiller). Its jar craft keys on an enchanted book with a `neoforge:components` ingredient and
# a diamond sword, neither of which this package's recipe table can express, so — as for the miner —
# only the item is carried and the in-game rig gives it. There is no `laser/` conversion for it in
# the jar, so it stays out of the 5,000 CF lens ring.
KILLER_LENS = "lens_of_the_killer"
# Slice 13 (0.2.14): the disenchanting lens item (`ActuallyItems.LENS_OF_DISENCHANTING`, whose
# getLens() is LensDisenchanting). Its jar craft needs eight empowered Diamatine Crystals, which
# this package does not carry, so only the item is carried and the in-game rig gives it, as for the
# miner and killer lenses. There is no `laser/` conversion for it in the jar.
DISENCHANT_LENS = "lens_of_disenchanting"
# The two jar tags every top-level mining-lens recipe keys on, plus the NeoForge convention tag
# the three nether recipes key on (26.3 ships no `c:` namespace, so it is declared here).
ORE_REPLACEABLE_TAGS = ("stone_ore_replaceables", "deepslate_ore_replaceables")
NETHERRACK_GROUND_TAG = ("minecraft:netherrack",)
# NeoForge 1.21.x's `c:glass_blocks`: glass, tinted glass and the 16 stained glass blocks; panes
# belong to `c:glass_panes`. 26.3 ships no `c:` namespace, so the tag the lens recipe keys on is
# declared here. Every member exists in the 26.3 item registry (check_recipe_keys.py verifies it).
GLASS_BLOCK_TAG = ("minecraft:glass", "minecraft:tinted_glass") + tuple(
    f"minecraft:{colour}_stained_glass"
    for colour in (
        "white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
        "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black",
    )
)
# NeoForge 1.21.x's `Tags.Items.DUSTS_REDSTONE` and `Tags.Items.SANDS` (26.3 ships no `c:`
# namespace, so the two tags the machine's recipe and its soul-sand conversion key on are
# declared here).
REDSTONE_DUST_TAG = ("minecraft:redstone",)
# NeoForge 1.21.x's `Tags.Items.CHESTS_WOODEN` (the item interface's craft keys on it):
# 26.3 collapsed the per-wood chest items into the one `minecraft:chest`, so the wooden
# list is that single member here.
WOODEN_CHEST_TAG = ("minecraft:chest",)
SANDS_TAG = ("minecraft:red_sand", "minecraft:sand", "minecraft:suspicious_sand")
# NeoForge's convention item tags the Iron Casing's recipe keys on (`#c:ingots/iron`,
# `#c:rods/wooden`). 26.3 ships no `c:` namespace, so the port declares the two tags; the
# members are NeoForge 1.21.x's generated lists (iron has one member, wooden rods the stick).
IRON_INGOT_TAG = ("minecraft:iron_ingot",)
WOODEN_ROD_TAG = ("minecraft:stick",)
# `c:cobblestones` is a NeoForge convention tag, not a jar file: 26.3 ships no
# `c:` namespace, so the port declares the tag the mod's own recipes use. The
# four members are NeoForge 1.21.x's generated list (the same values the
# theurgy port records in `tools/tag_members.json`), all present in 26.3.
COBBLESTONE_TAG = (
    "minecraft:cobbled_deepslate",
    "minecraft:cobblestone",
    "minecraft:infested_cobblestone",
    "minecraft:mossy_cobblestone",
)
# Slice 53 (0.2.54): the void row's two `c:` tags. `c:dyes/black` has the one
# black dye; `c:stones` lists the six stone-family members the theurgy port
# records too, all present in 26.3. The row's other two tags are the game's own
# (`minecraft:coals`, `minecraft:saplings`), so they are not declared here.
BLACK_DYE_TAG = ("minecraft:black_dye",)
STONES_TAG = (
    "minecraft:andesite",
    "minecraft:deepslate",
    "minecraft:diorite",
    "minecraft:granite",
    "minecraft:stone",
    "minecraft:tuff",
)
TEXTURES = (
    "base_texture.png",
    "base_texture_back.png",
    "base_texture_large.png",
    "base_texture_small.png",
    "coal_generator_fire_animated.png",
    "coal_generator_fire_animated.png.mcmeta",
    "coal_generator_front.png",
    "generator_top.png",
    "crusher_front.png",
    "crusher_rotation_animation.png",
    "crusher_rotation_animation.png.mcmeta",
    "atomic_reconstructor_front.png",
    "atomic_reconstructor_side.png",
    "base_texture_arrow.png",
)


def copy(src: Path, dst: Path) -> None:
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, dst)


def write(path: Path, data: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(data)


def main() -> None:
    assets = OUT / "assets/actuallyadditions"
    data = OUT / "data/actuallyadditions"

    for block in BLOCKS:
        copy(
            CARRY / f"assets/actuallyadditions/blockstates/{block}.json",
            assets / f"blockstates/{block}.json",
        )
        copy(
            CARRY / f"assets/actuallyadditions/items/{block}.json",
            assets / f"items/{block}.json",
        )
        copy(
            CARRY / f"assets/actuallyadditions/models/block/{block}.json",
            assets / f"models/block/{block}.json",
        )
        copy(
            CARRY / f"assets/actuallyadditions/models/item/{block}.json",
            assets / f"models/item/{block}.json",
        )
        copy(
            CARRY / f"data/actuallyadditions/loot_table/blocks/{block}.json",
            data / f"loot_table/blocks/{block}.json",
        )
        copy(
            CARRY / f"data/actuallyadditions/recipe/{block}.json",
            data / f"recipe/{block}.json",
        )
        copy(
            CARRY / f"data/actuallyadditions/advancement/craft_{block}.json",
            data / f"advancement/craft_{block}.json",
        )
        declaration = json.loads(
            (CARRY / f"data/actuallyadditions/horizon/block/{block}.json").read_text()
        )
        if block == "coal_generator":
            declaration = {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
                "item": True,
            }
        write(data / f"horizon/block/{block}.json", json.dumps(declaration, indent=2) + "\n")

    # The Double Crusher's carried content: the same `BlockCrusher` shape as the single one
    # (metal, strength 1.5/10, LIT + horizontal facing), so the same furnace template and
    # numbers. Its loot copies the unregistered `actuallyadditions:energy` component upstream;
    # the port carries the state on the dropped item in code instead, so the modifier is removed.
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{DOUBLE_CRUSHER}.json",
            assets / f"{source}/{DOUBLE_CRUSHER}.json",
        )
    copy(
        CARRY / f"assets/actuallyadditions/textures/block/crusher_front_double.png",
        assets / "textures/block/crusher_front_double.png",
    )
    table = json.loads(
        (CARRY / f"data/actuallyadditions/loot_table/blocks/{DOUBLE_CRUSHER}.json").read_text()
    )
    for pool in table.get("pools", []):
        pool.pop("modifier", None)
    write(
        data / f"loot_table/blocks/{DOUBLE_CRUSHER}.json",
        json.dumps(table, indent=2) + "\n",
    )
    write(
        data / f"horizon/block/{DOUBLE_CRUSHER}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # The Powered Furnace's carried content: the same metal/strength shape as the other
    # machines (`BlockPoweredFurnace` uses `defaultPickProps`, SoundType.METAL and LIT), so the
    # same furnace template and numbers. Its animated front and its top are its own textures;
    # `base_texture_panel` is a jar texture the earlier machines did not need.
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{POWERED_FURNACE}.json",
            assets / f"{source}/{POWERED_FURNACE}.json",
        )
    for texture in (
        "powered_furnace_front.png",
        "powered_furnace_front_animation.png",
        "powered_furnace_front_animation.png.mcmeta",
        "powered_furnace_top.png",
        "base_texture_panel.png",
    ):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )
    table = json.loads(
        (CARRY / f"data/actuallyadditions/loot_table/blocks/{POWERED_FURNACE}.json").read_text()
    )
    for pool in table.get("pools", []):
        pool.pop("modifier", None)
    write(
        data / f"loot_table/blocks/{POWERED_FURNACE}.json",
        json.dumps(table, indent=2) + "\n",
    )
    write(
        data / f"horizon/block/{POWERED_FURNACE}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # The Canola Press's carried content (0.2.18). `BlockCanolaPress` uses `defaultPickProps`
    # (SoundType.METAL, strength 1.5/10), so the same furnace template and numbers as the other
    # machines. Its animated front is the jar's own `canola_press.png` and top `canola_top.png`.
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{CANOLA_PRESS}.json",
            assets / f"{source}/{CANOLA_PRESS}.json",
        )
    for texture in ("canola_press.png", "canola_top.png"):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )
    table = json.loads(
        (CARRY / f"data/actuallyadditions/loot_table/blocks/{CANOLA_PRESS}.json").read_text()
    )
    for pool in table.get("pools", []):
        pool.pop("modifier", None)
    write(
        data / f"loot_table/blocks/{CANOLA_PRESS}.json",
        json.dumps(table, indent=2) + "\n",
    )
    write(
        data / f"horizon/block/{CANOLA_PRESS}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    # The recipe's ingredient is the plain `actuallyadditions:canola` item; the canola crop block
    # and its worldgen are out of this slice, so only the item, its model/texture and its Horizon
    # declaration come over. The jar's `recipe/pressing/canola.json` is carried byte for byte.
    for source in ("items", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{CANOLA}.json",
            assets / f"{source}/{CANOLA}.json",
        )
    copy(
        CARRY / f"assets/actuallyadditions/textures/item/{CANOLA}.png",
        assets / f"textures/item/{CANOLA}.png",
    )
    write(
        data / f"horizon/item/{CANOLA}.json",
        json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
    )
    copy(
        CARRY / "data/actuallyadditions/recipe/pressing/canola.json",
        data / "recipe/pressing/canola.json",
    )

    # The Coffee Machine's carried content (0.2.19). `BlockCoffeeMachine` uses
    # `defaultPickProps().sound(METAL)` (strength 1.5/10), so the same furnace template and
    # numbers as the other machines; the model's one texture is the jar's
    # `textures/block/models/coffee_machine.png`. The loot's `copy_components` modifiers name
    # unregistered `actuallyadditions:` component types and are removed, as for the press.
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{COFFEE_MACHINE}.json",
            assets / f"{source}/{COFFEE_MACHINE}.json",
        )
    copy(
        CARRY / "assets/actuallyadditions/textures/block/models/coffee_machine.png",
        assets / "textures/block/models/coffee_machine.png",
    )
    table = json.loads(
        (CARRY / f"data/actuallyadditions/loot_table/blocks/{COFFEE_MACHINE}.json").read_text()
    )
    for pool in table.get("pools", []):
        pool.pop("modifier", None)
    write(
        data / f"loot_table/blocks/{COFFEE_MACHINE}.json",
        json.dumps(table, indent=2) + "\n",
    )
    write(
        data / f"horizon/block/{COFFEE_MACHINE}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    # The three items the core cup needs: coffee beans feed the cache, an empty cup is the
    # input, a coffee cup is the output. The jar's item models, textures and item definitions
    # come over; the Horizon declarations use the plain-item template, as for the canola item.
    for item in (COFFEE_BEANS, COFFEE_CUP, EMPTY_CUP):
        for source in ("items", "models/item"):
            copy(
                CARRY / f"assets/actuallyadditions/{source}/{item}.json",
                assets / f"{source}/{item}.json",
            )
        copy(
            CARRY / f"assets/actuallyadditions/textures/item/{item}.png",
            assets / f"textures/item/{item}.png",
        )
        write(
            data / f"horizon/item/{item}.json",
            json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
        )

    # The Fermenting Barrel's carried content (0.2.22). `BlockFermentingBarrel` is wood,
    # strength 0.5/5.0 with no tool requirement, so a stateless oak-planks template with
    # those numbers (the jar's blockstate has the one "" variant). Its model's one texture
    # is the jar's `textures/block/models/fermentation_barrel.png`. The loot's
    # `copy_components` modifiers name unregistered `actuallyadditions:` component types
    # and are removed, as for the press and coffee machine. The barrel's own craft keys on
    # `enori_crystal`/`wood_casing` (not carried), so it is dead data; the rig gives it.
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{FERMENTING_BARREL}.json",
            assets / f"{source}/{FERMENTING_BARREL}.json",
        )
    copy(
        CARRY / "assets/actuallyadditions/textures/block/models/fermentation_barrel.png",
        assets / "textures/block/models/fermentation_barrel.png",
    )
    table = json.loads(
        (CARRY / f"data/actuallyadditions/loot_table/blocks/{FERMENTING_BARREL}.json").read_text()
    )
    for pool in table.get("pools", []):
        pool.pop("modifier", None)
    write(
        data / f"loot_table/blocks/{FERMENTING_BARREL}.json",
        json.dumps(table, indent=2) + "\n",
    )
    write(
        data / f"horizon/block/{FERMENTING_BARREL}.json",
        json.dumps(
            {
                "template": "minecraft:oak_planks",
                "properties": {
                    "hardness": 0.5,
                    "explosion_resistance": 5.0,
                    "sounds": "minecraft:oak_planks",
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    # The one fermenting recipe, carried byte for byte: 80 mB of canola oil -> 80 mB of
    # refined canola oil in 100 ticks. Both fluids are declared tank-only keys in code
    # (press.rs / barrel.rs), which is what lets the capability name them.
    copy(
        CARRY / "data/actuallyadditions/recipe/fermenting/refined_canola.json",
        data / "recipe/fermenting/refined_canola.json",
    )

    # The Oil Generator (slice 22, 0.2.24): the jar's blockstate, models and animated
    # textures, its loot table with the copy_components modifiers removed, and a furnace
    # declaration with upstream's metal numbers. The four liquid_fuel recipes and its own
    # craft are carried byte for byte; the fluids are declared tank-only keys in code
    # (oil.rs declares crystallized/empowered oil; canola/refined are the press's/barrel's).
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{OIL_GENERATOR}.json",
            assets / f"{source}/{OIL_GENERATOR}.json",
        )
    for texture in (
        "oil_generator_front_animation.png",
        "oil_generator_front_animation.png.mcmeta",
        # `oil_generator_top_animation.png` is written by tools/gen_textures.py (own oil
        # animation; the jar's was lava_still frame 0 recoloured).
        "oil_generator_top_animation.png.mcmeta",
    ):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )
    table = json.loads(
        (CARRY / f"data/actuallyadditions/loot_table/blocks/{OIL_GENERATOR}.json").read_text()
    )
    for pool in table.get("pools", []):
        pool.pop("modifier", None)
    write(
        data / f"loot_table/blocks/{OIL_GENERATOR}.json",
        json.dumps(table, indent=2) + "\n",
    )
    write(
        data / f"horizon/block/{OIL_GENERATOR}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    # The furnace template adds `lit`; bind both values to the jar's facing models, as for
    # the coal generator below.
    blockstate = json.loads((assets / f"blockstates/{OIL_GENERATOR}.json").read_text())
    variants = blockstate["variants"]
    for facing, model in list(variants.items()):
        if "lit" not in facing:
            variants[f"{facing},lit=false"] = model
            variants[f"{facing},lit=true"] = model
            del variants[facing]
    write(assets / f"blockstates/{OIL_GENERATOR}.json", json.dumps(blockstate, indent=2) + "\n")
    for recipe in LIQUID_FUEL_RECIPES:
        copy(
            CARRY / f"data/actuallyadditions/recipe/liquid_fuel/{recipe}.json",
            data / f"recipe/liquid_fuel/{recipe}.json",
        )
    copy(
        CARRY / f"data/actuallyadditions/recipe/{OIL_GENERATOR}.json",
        data / f"recipe/{OIL_GENERATOR}.json",
    )

    # The Fluid Collector and Fluid Placer (slice 23, 0.2.25): the jar's blockstates,
    # models and front/side textures, their loot tables with the copy_components functions
    # (naming the unregistered `actuallyadditions:fluid`/`pulse_mode` components) stripped,
    # and end_rod declarations (`defaultPickProps()`, full-cube shapes on every facing, as
    # for the reconstructor). Their own crafts are not carried (see the constants above).
    for fluid_block in (FLUID_COLLECTOR, FLUID_PLACER):
        for source in ("blockstates", "items", "models/block", "models/item"):
            copy(
                CARRY / f"assets/actuallyadditions/{source}/{fluid_block}.json",
                assets / f"{source}/{fluid_block}.json",
            )
        for texture in (f"{fluid_block}_front.png", f"{fluid_block}_side.png"):
            copy(
                CARRY / f"assets/actuallyadditions/textures/block/{texture}",
                assets / f"textures/block/{texture}",
            )
        table = json.loads(
            (CARRY / f"data/actuallyadditions/loot_table/blocks/{fluid_block}.json").read_text()
        )
        for pool in table.get("pools", []):
            for entry in pool.get("entries", []):
                functions = [
                    fn
                    for fn in entry.get("functions", [])
                    if fn.get("function") != "minecraft:copy_components"
                ]
                if functions:
                    entry["functions"] = functions
                else:
                    entry.pop("functions", None)
        write(
            data / f"loot_table/blocks/{fluid_block}.json",
            json.dumps(table, indent=2) + "\n",
        )
        write(
            data / f"horizon/block/{fluid_block}.json",
            json.dumps(
                {
                    "template": "minecraft:end_rod",
                    "properties": {
                        "hardness": 1.5,
                        "explosion_resistance": 10.0,
                        "light": 0,
                        "requires_tool": True,
                        "sounds": "minecraft:stone",
                    },
                    "shapes": {
                        "property": "facing",
                        "values": {
                            facing: [[0, 0, 0, 1, 1, 1]]
                            for facing in ("down", "up", "north", "south", "west", "east")
                        },
                    },
                    "item": True,
                },
                indent=2,
            )
            + "\n",
        )

    # The Lava Factory Controller and its casing (slice 24, 0.2.26): the jar's blockstates,
    # item definitions, models and the controller's animated top texture, their loot tables
    # with any copy_components stripped, an end_rod declaration for the controller
    # (`defaultPickProps(4.5, 20).sound(METAL)`, full-cube shapes on every facing, as for the
    # fluid pair) and a stone declaration for the casing (`miscBlockProperties().sound(METAL)`,
    # as for the iron casing). Their own crafts are not carried (see the constants above).
    for factory_block in (LAVA_FACTORY_CONTROLLER, LAVA_FACTORY_CASING, XP_SOLIDIFIER):
        for source in ("blockstates", "items", "models/block", "models/item"):
            copy(
                CARRY / f"assets/actuallyadditions/{source}/{factory_block}.json",
                assets / f"{source}/{factory_block}.json",
            )
        table = json.loads(
            (CARRY / f"data/actuallyadditions/loot_table/blocks/{factory_block}.json").read_text()
        )
        for pool in table.get("pools", []):
            for entry in pool.get("entries", []):
                functions = [
                    fn
                    for fn in entry.get("functions", [])
                    if fn.get("function") != "minecraft:copy_components"
                ]
                if functions:
                    entry["functions"] = functions
                else:
                    entry.pop("functions", None)
        write(
            data / f"loot_table/blocks/{factory_block}.json",
            json.dumps(table, indent=2) + "\n",
        )
    for texture in (
        "lava_factory_top_animation.png",
        "lava_factory_top_animation.png.mcmeta",
    ):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )
    write(
        data / f"horizon/block/{LAVA_FACTORY_CONTROLLER}.json",
        json.dumps(
            {
                "template": "minecraft:end_rod",
                "properties": {
                    "hardness": 4.5,
                    "explosion_resistance": 20.0,
                    "light": 0,
                    "requires_tool": True,
                    "sounds": "minecraft:iron_block",
                },
                "shapes": {
                    "property": "facing",
                    "values": {
                        facing: [[0, 0, 0, 1, 1, 1]]
                        for facing in ("down", "up", "north", "south", "west", "east")
                    },
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    write(
        data / f"horizon/block/{LAVA_FACTORY_CASING}.json",
        json.dumps(
            {
                "template": "minecraft:stone",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # The XP Solidifier's declaration (slice 25, 0.2.27): `defaultPickProps(2.5, 10)` is a
    # stone copy with the stone sound, on the furnace template exactly as for the Canola
    # Press (whose jar blockstate is likewise the single "" variant); its textures ride the
    # jar's own block model. The solidified item is a plain item on the stick template.
    for texture in ("exp_solidifier_side.png", "exp_solidifier_top.png"):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )
    copy(
        CARRY / f"assets/actuallyadditions/items/{SOLIDIFIED_EXPERIENCE}.json",
        assets / f"items/{SOLIDIFIED_EXPERIENCE}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/models/item/{SOLIDIFIED_EXPERIENCE}.json",
        assets / f"models/item/{SOLIDIFIED_EXPERIENCE}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/textures/item/{SOLIDIFIED_EXPERIENCE}.png",
        assets / f"textures/item/{SOLIDIFIED_EXPERIENCE}.png",
    )
    write(
        data / f"horizon/block/{XP_SOLIDIFIER}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 2.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    write(
        data / f"horizon/item/{SOLIDIFIED_EXPERIENCE}.json",
        json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
    )

    # The Auto-Breaker and the Auto-Placer (slice 26, 0.2.28): the jar's blockstates, models
    # and front/side textures, their loot tables with the copy_components functions (naming
    # the unregistered `actuallyadditions:pulse_mode` component) stripped, and end_rod
    # declarations (`defaultPickProps()`, full-cube shapes on every facing, as for the fluid
    # pair). Their own crafts are not carried (see the constants above); the fluid pair's
    # crafts, keyed on these blocks, now are.
    for bp_block in (BREAKER, PLACER):
        for source in ("blockstates", "items", "models/block", "models/item"):
            copy(
                CARRY / f"assets/actuallyadditions/{source}/{bp_block}.json",
                assets / f"{source}/{bp_block}.json",
            )
        for texture in (f"block_{bp_block}_front.png", f"block_{bp_block}_side.png"):
            copy(
                CARRY / f"assets/actuallyadditions/textures/block/{texture}",
                assets / f"textures/block/{texture}",
            )
        table = json.loads(
            (CARRY / f"data/actuallyadditions/loot_table/blocks/{bp_block}.json").read_text()
        )
        # Both shapes: the 1.21 carry names entry functions, the upgraded carry names
        # pool modifiers; either way the pulse_mode copy goes (the component type is not
        # registered in this package, and an unknown component would drop nothing).
        for pool in table.get("pools", []):
            modifiers = [
                fn
                for fn in pool.get("modifier", [])
                if fn.get("type") != "minecraft:copy_components"
            ]
            if modifiers:
                pool["modifier"] = modifiers
            else:
                pool.pop("modifier", None)
            for entry in pool.get("entries", []):
                functions = [
                    fn
                    for fn in entry.get("functions", [])
                    if fn.get("function") != "minecraft:copy_components"
                ]
                if functions:
                    entry["functions"] = functions
                else:
                    entry.pop("functions", None)
        write(
            data / f"loot_table/blocks/{bp_block}.json",
            json.dumps(table, indent=2) + "\n",
        )
        write(
            data / f"horizon/block/{bp_block}.json",
            json.dumps(
                {
                    "template": "minecraft:end_rod",
                    "properties": {
                        "hardness": 1.5,
                        "explosion_resistance": 10.0,
                        "light": 0,
                        "requires_tool": True,
                        "sounds": "minecraft:stone",
                    },
                    "shapes": {
                        "property": "facing",
                        "values": {
                            facing: [[0, 0, 0, 1, 1, 1]]
                            for facing in ("down", "up", "north", "south", "west", "east")
                        },
                    },
                    "item": True,
                },
                indent=2,
            )
            + "\n",
        )
    # The Long-Range Breaker (slice 27, 0.2.29): the jar's blockstate, models, its extended
    # front/side textures and its plain self-drop loot table (no component copy upstream),
    # with an end_rod declaration like the breaker pair's (`defaultPickProps()`, six facings).
    # Its own craft is not carried (see the constant above).
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{LONG_RANGE_BREAKER}.json",
            assets / f"{source}/{LONG_RANGE_BREAKER}.json",
        )
    for texture in (
        "block_breaker_front_extended.png",
        "block_breaker_side_extended.png",
    ):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{LONG_RANGE_BREAKER}.json",
        data / f"loot_table/blocks/{LONG_RANGE_BREAKER}.json",
    )
    write(
        data / f"horizon/block/{LONG_RANGE_BREAKER}.json",
        json.dumps(
            {
                "template": "minecraft:end_rod",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "light": 0,
                    "requires_tool": True,
                    "sounds": "minecraft:stone",
                },
                "shapes": {
                    "property": "facing",
                    "values": {
                        facing: [[0, 0, 0, 1, 1, 1]]
                        for facing in ("down", "up", "north", "south", "west", "east")
                    },
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # The Ranged Collector (slice 28, 0.2.30): the jar's blockstate, models, its animated
    # glow texture and its plain self-drop loot table (no component copy upstream), with a
    # furnace declaration like the XP Solidifier's (`defaultPickProps()`, stone copy with the
    # stone sound, the jar blockstate is likewise the single "" variant). Its own craft is
    # not carried (see the constant above).
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{RANGED_COLLECTOR}.json",
            assets / f"{source}/{RANGED_COLLECTOR}.json",
        )
    for texture in (
        "ranged_collector_glow.png",
        "ranged_collector_glow.png.mcmeta",
    ):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{RANGED_COLLECTOR}.json",
        data / f"loot_table/blocks/{RANGED_COLLECTOR}.json",
    )
    write(
        data / f"horizon/block/{RANGED_COLLECTOR}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # The Vertical Digger (slice 29, 0.2.31): the jar's blockstate (four horizontal
    # facings), models, its front/side/top-animation textures (plus the shared vent
    # texture its model names) and its plain self-drop loot table (no component copy
    # upstream), with a furnace declaration like the coal generator's — horizontal
    # `facing` is the jar's only property (`DirectionalBlock.HORIZONTAL_FACING`),
    # and `defaultPickProps(8F, 30F)` sets hardness 8 / resistance 30, stone sound.
    # The furnace template carries `lit`, so the blockstate binds both lit values
    # per facing, exactly as the coal generator's patch above. Its own craft is
    # not carried (see the constant above).
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{VERTICAL_DIGGER}.json",
            assets / f"{source}/{VERTICAL_DIGGER}.json",
        )
    for texture in (
        "vertical_digger_front.png",
        "vertical_digger_side_a.png",
        "vertical_digger_top_animation.png",
        "vertical_digger_top_animation.png.mcmeta",
        "base_texture_vent.png",
    ):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{VERTICAL_DIGGER}.json",
        data / f"loot_table/blocks/{VERTICAL_DIGGER}.json",
    )
    write(
        data / f"horizon/block/{VERTICAL_DIGGER}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 8.0,
                    "explosion_resistance": 30.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    digger_blockstate = json.loads((assets / f"blockstates/{VERTICAL_DIGGER}.json").read_text())
    digger_variants = digger_blockstate["variants"]
    for facing, model in list(digger_variants.items()):
        digger_variants[f"{facing},lit=false"] = model
        digger_variants[f"{facing},lit=true"] = model
        del digger_variants[facing]
    write(
        assets / f"blockstates/{VERTICAL_DIGGER}.json",
        json.dumps(digger_blockstate, indent=2) + "\n",
    )

    # The Automatic Precision Dropper (slice 30, 0.2.32): the jar's blockstate (six
    # facings), models, its front/side textures, its self-drop loot table with the
    # copy_components modifier (naming the unregistered `actuallyadditions:pulse_mode`
    # component) stripped as for the breaker pair, and an end_rod declaration like the
    # breaker pair's (`defaultPickProps()`, full-cube shapes on every facing). Its own
    # craft is not carried (see the constant above).
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{DROPPER}.json",
            assets / f"{source}/{DROPPER}.json",
        )
    for texture in ("block_dropper_front.png", "block_dropper_side.png"):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )
    table = json.loads(
        (CARRY / f"data/actuallyadditions/loot_table/blocks/{DROPPER}.json").read_text()
    )
    for pool in table.get("pools", []):
        modifiers = [
            fn
            for fn in pool.get("modifier", [])
            if fn.get("type") != "minecraft:copy_components"
        ]
        if modifiers:
            pool["modifier"] = modifiers
        else:
            pool.pop("modifier", None)
        for entry in pool.get("entries", []):
            functions = [
                fn
                for fn in entry.get("functions", [])
                if fn.get("function") != "minecraft:copy_components"
            ]
            if functions:
                entry["functions"] = functions
            else:
                entry.pop("functions", None)
    write(
        data / f"loot_table/blocks/{DROPPER}.json",
        json.dumps(table, indent=2) + "\n",
    )
    write(
        data / f"horizon/block/{DROPPER}.json",
        json.dumps(
            {
                "template": "minecraft:end_rod",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "light": 0,
                    "requires_tool": True,
                    "sounds": "minecraft:stone",
                },
                "shapes": {
                    "property": "facing",
                    "values": {
                        facing: [[0, 0, 0, 1, 1, 1]]
                        for facing in ("down", "up", "north", "south", "west", "east")
                    },
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # The Farmer (slice 31, 0.2.33): the jar's blockstate (four horizontal facings),
    # models, its front/top animation textures, its self-drop loot table with the
    # copy_components modifier (naming the unregistered `actuallyadditions:energy`
    # component) stripped as for the dropper, and an end_rod declaration like the
    # dropper's — `defaultPickProps()` is stone copy 1.5/10 and `BlockFarmer` overrides
    # the sound to METAL, carried here as the iron_block sound type. Its own craft is
    # not carried (see the constant above).
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{FARMER}.json",
            assets / f"{source}/{FARMER}.json",
        )
    for texture in (
        "farmer_front_animation.png",
        "farmer_front_animation.png.mcmeta",
        "farmer_front.png",
        "farmer_top_animation.png",
        "farmer_top_animation.png.mcmeta",
    ):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )
    table = json.loads(
        (CARRY / f"data/actuallyadditions/loot_table/blocks/{FARMER}.json").read_text()
    )
    for pool in table.get("pools", []):
        for entry in pool.get("entries", []):
            functions = [
                fn
                for fn in entry.get("functions", [])
                if fn.get("function") != "minecraft:copy_components"
            ]
            if functions:
                entry["functions"] = functions
            else:
                entry.pop("functions", None)
    write(
        data / f"loot_table/blocks/{FARMER}.json",
        json.dumps(table, indent=2) + "\n",
    )
    write(
        data / f"horizon/block/{FARMER}.json",
        json.dumps(
            {
                "template": "minecraft:end_rod",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "light": 0,
                    "requires_tool": True,
                    "sounds": "minecraft:iron_block",
                },
                "shapes": {
                    "property": "facing",
                    "values": {
                        facing: [[0, 0, 0, 1, 1, 1]]
                        for facing in ("down", "up", "north", "south", "west", "east")
                    },
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # The Feeder (slice 32, 0.2.34): the jar's blockstate (one variant, no facing), models,
    # its top/side textures (the shared base texture is already carried), its plain self-drop
    # loot table (no copy_components function — the tile has no energy component to copy),
    # and a furnace-template declaration like the press's with `defaultPickProps(0.5, 6)` —
    # stone copy, strength 0.5/6, stone sound, pickaxe required. Its own craft keys
    # `wood_casing`, which this package does not ship, so it is not carried (see the constant).
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{FEEDER}.json",
            assets / f"{source}/{FEEDER}.json",
        )
    for texture in (
        "feeder_top.png",
        "animal_feeder_side_chicken.png",
        "animal_feeder_side_cow.png",
        "animal_feeder_side_pig.png",
        "animal_feeder_side_sheep.png",
    ):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{FEEDER}.json",
        data / f"loot_table/blocks/{FEEDER}.json",
    )
    write(
        data / f"horizon/block/{FEEDER}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 0.5,
                    "explosion_resistance": 6.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # The Item Interface pair (slice 33, 0.2.35): the jar's blockstates (one variant each,
    # no facing — the hopping block's FACING_HOPPER state is not in its blockstate), block
    # and item models, the three interface textures (the shared base texture is already
    # carried), the plain self-drop loot tables (no functions on either), and the two
    # furnace-template declarations with `defaultPickProps()` — stone copy, strength
    # 1.5/10, stone sound, pickaxe required. Both crafts resolve (see the constants), so
    # both are carried.
    for block in (ITEM_INTERFACE, HOPPING_ITEM_INTERFACE):
        for source in ("blockstates", "items", "models/block", "models/item"):
            copy(
                CARRY / f"assets/actuallyadditions/{source}/{block}.json",
                assets / f"{source}/{block}.json",
            )
        copy(
            CARRY / f"data/actuallyadditions/loot_table/blocks/{block}.json",
            data / f"loot_table/blocks/{block}.json",
        )
        copy(
            CARRY / f"data/actuallyadditions/recipe/{block}.json",
            data / f"recipe/{block}.json",
        )
        write(
            data / f"horizon/block/{block}.json",
            json.dumps(
                {
                    "template": "minecraft:furnace",
                    "properties": {
                        "hardness": 1.5,
                        "explosion_resistance": 10.0,
                        "sounds": "minecraft:stone",
                        "requires_tool": True,
                    },
                    "item": True,
                },
                indent=2,
            )
            + "\n",
        )
    for texture in (
        "item_interface_side.png",
        "item_interface_top.png",
        "item_interface_hopper.png",
    ):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )

    # The Player Interface's carried content (slice 34): `defaultPickProps(4.5, 10)` — stone
    # copy, strength 4.5/10, stone sound, pickaxe required. Its craft keys `ender_casing`,
    # `advanced_coil` and `empowered_diamatine_crystal`, none shipped here, so no recipe
    # is carried (the constants above name the gap).
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{PLAYER_INTERFACE}.json",
            assets / f"{source}/{PLAYER_INTERFACE}.json",
        )
    copy(
        CARRY / f"assets/actuallyadditions/textures/block/{PLAYER_INTERFACE}.png",
        assets / f"textures/block/{PLAYER_INTERFACE}.png",
    )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{PLAYER_INTERFACE}.json",
        data / f"loot_table/blocks/{PLAYER_INTERFACE}.json",
    )
    write(
        data / f"horizon/block/{PLAYER_INTERFACE}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 4.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # The Phantom Itemface and Booster carried content (slice 35): the itemface is
    # `defaultPickProps(4.5, 10)` (furnace template, as the other BE machines, for its
    # block entity), the booster is `defaultPickProps()` (stone copy 1.5/10, stone
    # template; its upstream block entity is commented out, so it is plain content the
    # range count reads by id). Their crafts key unshipped ids (see the constants), so
    # no recipes for either; the connector's craft resolves and is carried with its
    # `#c:ender_pearls` tag.
    for block in (PHANTOM_ITEMFACE, PHANTOM_BOOSTER):
        for source in ("blockstates", "items", "models/block", "models/item"):
            copy(
                CARRY / f"assets/actuallyadditions/{source}/{block}.json",
                assets / f"{source}/{block}.json",
            )
        copy(
            CARRY / f"data/actuallyadditions/loot_table/blocks/{block}.json",
            data / f"loot_table/blocks/{block}.json",
        )
    write(
        data / f"horizon/block/{PHANTOM_ITEMFACE}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 4.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    write(
        data / f"horizon/block/{PHANTOM_BOOSTER}.json",
        json.dumps(
            {
                "template": "minecraft:stone",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / f"assets/actuallyadditions/textures/block/phantomface_standard.png",
        assets / "textures/block/phantomface_standard.png",
    )
    copy(
        CARRY / f"assets/actuallyadditions/textures/block/models/model_phantom_booster.png",
        assets / "textures/block/models/model_phantom_booster.png",
    )
    for source, target in (
        (f"assets/actuallyadditions/items/{PHANTOM_CONNECTOR}.json", f"items/{PHANTOM_CONNECTOR}.json"),
        (f"assets/actuallyadditions/models/item/{PHANTOM_CONNECTOR}.json", f"models/item/{PHANTOM_CONNECTOR}.json"),
        (f"assets/actuallyadditions/textures/item/{PHANTOM_CONNECTOR}.png", f"textures/item/{PHANTOM_CONNECTOR}.png"),
    ):
        copy(CARRY / source, assets / target)
    # Upstream's connector is `defaultNonStacking`.
    write(
        data / f"horizon/item/{PHANTOM_CONNECTOR}.json",
        json.dumps({"template": "minecraft:stick", "max_stack_size": 1}, indent=2) + "\n",
    )
    copy(
        CARRY / f"data/actuallyadditions/recipe/{PHANTOM_CONNECTOR}.json",
        data / f"recipe/{PHANTOM_CONNECTOR}.json",
    )
    # The Phantom Liquiface (slice 36): same carried shapes as the itemface plus its
    # liquid texture, the furnace-template declaration and its resolving craft.
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{PHANTOM_LIQUIFACE}.json",
            assets / f"{source}/{PHANTOM_LIQUIFACE}.json",
        )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{PHANTOM_LIQUIFACE}.json",
        data / f"loot_table/blocks/{PHANTOM_LIQUIFACE}.json",
    )
    copy(
        CARRY
        / "assets/actuallyadditions/textures/block/phantomface_liquid.png",
        assets / "textures/block/phantomface_liquid.png",
    )
    write(
        data / f"horizon/block/{PHANTOM_LIQUIFACE}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 4.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / f"data/actuallyadditions/recipe/{PHANTOM_LIQUIFACE}.json",
        data / f"recipe/{PHANTOM_LIQUIFACE}.json",
    )
    # The Phantom Energyface (slice 37): same carried shapes as the itemface plus
    # its energy texture, the furnace-template declaration and its resolving craft.
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{PHANTOM_ENERGYFACE}.json",
            assets / f"{source}/{PHANTOM_ENERGYFACE}.json",
        )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{PHANTOM_ENERGYFACE}.json",
        data / f"loot_table/blocks/{PHANTOM_ENERGYFACE}.json",
    )
    copy(
        CARRY
        / "assets/actuallyadditions/textures/block/phantomface_energy.png",
        assets / "textures/block/phantomface_energy.png",
    )
    write(
        data / f"horizon/block/{PHANTOM_ENERGYFACE}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 4.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / f"data/actuallyadditions/recipe/{PHANTOM_ENERGYFACE}.json",
        data / f"recipe/{PHANTOM_ENERGYFACE}.json",
    )
    # The Phantom Placer and Phantom Breaker (slice 38): same carried shapes as
    # the itemface plus their textures, the furnace-template declarations and
    # their resolving crafts.
    for phantom_worker, phantom_texture in (
        (PHANTOM_PLACER, "phantomface_placer"),
        (PHANTOM_BREAKER, "phantomface_breaker"),
    ):
        for source in ("blockstates", "items", "models/block", "models/item"):
            copy(
                CARRY / f"assets/actuallyadditions/{source}/{phantom_worker}.json",
                assets / f"{source}/{phantom_worker}.json",
            )
        copy(
            CARRY / f"data/actuallyadditions/loot_table/blocks/{phantom_worker}.json",
            data / f"loot_table/blocks/{phantom_worker}.json",
        )
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{phantom_texture}.png",
            assets / f"textures/block/{phantom_texture}.png",
        )
        write(
            data / f"horizon/block/{phantom_worker}.json",
            json.dumps(
                {
                    "template": "minecraft:furnace",
                    "properties": {
                        "hardness": 4.5,
                        "explosion_resistance": 10.0,
                        "sounds": "minecraft:stone",
                        "requires_tool": True,
                    },
                    "item": True,
                },
                indent=2,
            )
            + "\n",
        )
        copy(
            CARRY / f"data/actuallyadditions/recipe/{phantom_worker}.json",
            data / f"recipe/{phantom_worker}.json",
        )
    # The Phantom Redstoneface (slice 41): same carried shapes as the
    # placer/breaker above, with the redstone texture.
    for source in ("blockstates", "items", "models/block", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{PHANTOM_REDSTONEFACE}.json",
            assets / f"{source}/{PHANTOM_REDSTONEFACE}.json",
        )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{PHANTOM_REDSTONEFACE}.json",
        data / f"loot_table/blocks/{PHANTOM_REDSTONEFACE}.json",
    )
    copy(
        CARRY
        / "assets/actuallyadditions/textures/block/phantomface_redstone.png",
        assets / "textures/block/phantomface_redstone.png",
    )
    write(
        data / f"horizon/block/{PHANTOM_REDSTONEFACE}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 4.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:stone",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / f"data/actuallyadditions/recipe/{PHANTOM_REDSTONEFACE}.json",
        data / f"recipe/{PHANTOM_REDSTONEFACE}.json",
    )
    write(
        OUT / "data/c/tags/item/ender_pearls.json",
        json.dumps({"values": ["minecraft:ender_pearl"]}, indent=2) + "\n",
    )

    # The fluid pair's own crafts (slice 23's remainder, closed by this slice): `BFB` /
    # `BPB` with a bucket each side and the breaker/placer in the middle.
    for fluid_recipe in (FLUID_COLLECTOR, FLUID_PLACER):
        copy(
            CARRY / f"data/actuallyadditions/recipe/{fluid_recipe}.json",
            data / f"recipe/{fluid_recipe}.json",
        )

    # The crafting chain's first two pieces.
    copy(
        CARRY / f"assets/actuallyadditions/blockstates/{CASING}.json",
        assets / f"blockstates/{CASING}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/items/{CASING}.json",
        assets / f"items/{CASING}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/models/block/{CASING}.json",
        assets / f"models/block/{CASING}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/models/item/{CASING}.json",
        assets / f"models/item/{CASING}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/textures/block/{CASING}.png",
        assets / f"textures/block/{CASING}.png",
    )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{CASING}.json",
        data / f"loot_table/blocks/{CASING}.json",
    )
    for item in ITEMS:
        copy(
            CARRY / f"assets/actuallyadditions/items/{item}.json",
            assets / f"items/{item}.json",
        )
        copy(
            CARRY / f"assets/actuallyadditions/models/item/{item}.json",
            assets / f"models/item/{item}.json",
        )
        copy(
            CARRY / f"assets/actuallyadditions/textures/item/{item}.png",
            assets / f"textures/item/{item}.png",
        )
        write(
            data / f"horizon/item/{item}.json",
            json.dumps(
                json.loads((CARRY / f"data/actuallyadditions/horizon/item/{item}.json").read_text()),
                indent=2,
            )
            + "\n",
        )
    # Upstream: `Blocks.STONE` copied, `strength(1.5f, 10f)` and a metal sound
    # (`ActuallyBlocks.miscBlockProperties`), so the same numbers as the machines.
    write(
        data / f"horizon/block/{CASING}.json",
        json.dumps(
            {
                "template": "minecraft:stone",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    for texture in TEXTURES:
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{texture}",
            assets / f"textures/block/{texture}",
        )

    # The coal generator's blockstate also binds the furnace template's `lit`.
    blockstate = json.loads((assets / "blockstates/coal_generator.json").read_text())
    variants = blockstate["variants"]
    for facing, model in list(variants.items()):
        name = facing.split("=", 1)[1]
        variants[f"{facing},lit=false"] = model
        variants[f"{facing},lit=true"] = model
        del variants[facing]
    write(assets / "blockstates/coal_generator.json", json.dumps(blockstate, indent=2) + "\n")

    # The crushing recipes are the port's custom recipe type (the pin keeps a
    # recipe of a type outside `minecraft:` as its JSON in the custom table).
    crushing = CARRY / "data/actuallyadditions/recipe/crushing"
    for recipe in sorted(crushing.glob("*.json")):
        copy(recipe, data / f"recipe/crushing/{recipe.name}")

    # The energy component is not registered in slice 1: drop the modifier so
    # the loot tables parse and the machines drop themselves.
    for block in BLOCKS:
        path = data / f"loot_table/blocks/{block}.json"
        table = json.loads(path.read_text())
        for pool in table.get("pools", []):
            pool.pop("modifier", None)
        write(path, json.dumps(table, indent=2) + "\n")

    # Every block the tag names must exist; a subset keeps the tag honest.
    write(
        OUT / "data/minecraft/tags/block/mineable/pickaxe.json",
        json.dumps(
            {
                "values": [
                    f"actuallyadditions:{b}"
                    for b in (
                        *BLOCKS,
                        DOUBLE_CRUSHER,
                        POWERED_FURNACE,
                        CANOLA_PRESS,
                        CASING,
                        ORE,
                        RECONSTRUCTOR,
                        OIL_GENERATOR,
                        FLUID_COLLECTOR,
                        FLUID_PLACER,
                        LAVA_FACTORY_CONTROLLER,
                        LAVA_FACTORY_CASING,
                        XP_SOLIDIFIER,
                        BREAKER,
                        PLACER,
                        LONG_RANGE_BREAKER,
                        RANGED_COLLECTOR,
                        VERTICAL_DIGGER,
                        DROPPER,
                        FARMER,
                        FEEDER,
                        DISPLAY_STAND,
                        ITEM_INTERFACE,
                        HOPPING_ITEM_INTERFACE,
                        PLAYER_INTERFACE,
                        PHANTOM_ITEMFACE,
                        PHANTOM_BOOSTER,
                        RESTONIA_BLOCK,
                        EMPOWERED_RESTONIA_BLOCK,
                        PALIS_BLOCK,
                        EMPOWERED_PALIS_BLOCK,
                        DIAMATINE_BLOCK,
                        EMPOWERED_DIAMATINE_BLOCK,
                        VOID_BLOCK,
                        EMPOWERED_VOID_BLOCK,
                        EMERADIC_BLOCK,
                        EMPOWERED_EMERADIC_BLOCK,
                        ENORI_BLOCK,
                        EMPOWERED_ENORI_BLOCK,
                        ENERGIZER,
                        ENERVATOR,
                        BATTERY_BOX,
                        LASER_RELAY,
                        LASER_RELAY_ADVANCED,
                        LASER_RELAY_EXTREME,
                        LASER_RELAY_FLUIDS,
                        SHOCK_SUPPRESSOR,
                        HEAT_COLLECTOR,
                        LEAF_GENERATOR,
                        BIO_REACTOR,
                        FIREWORK_BOX,
                        LAMP_CONTROLLER,
                        *(f"lamp_{color}" for color in LAMP_COLORS),
                    )
                ]
            },
            indent=2,
        )
        + "\n",
    )
    # Upstream puts the ore in `minecraft:needs_stone_tool` (BlockTagsGenerator): a wooden
    # pickaxe does not drop it.
    write(
        OUT / "data/minecraft/tags/block/needs_stone_tool.json",
        json.dumps({"values": [f"actuallyadditions:{ORE}"]}, indent=2) + "\n",
    )

    # The item tag the mod's own recipes key on (`#c:cobblestones` in
    # `recipe/coal_generator.json` and `recipe/crusher.json`). Without it the
    # loader drops both recipes as an unresolved ingredient.
    write(
        OUT / "data/c/tags/item/cobblestones.json",
        json.dumps({"values": list(COBBLESTONE_TAG)}, indent=2) + "\n",
    )
    # Slice 49 (0.2.50): the carried `empowering/enori` row's first modifier is
    # `#c:dyes/gray`. 26.3 ships no `c:` namespace, so the port declares it; the
    # member is the gray dye (NeoForge's generated list).
    write(
        OUT / "data/c/tags/item/dyes/gray.json",
        json.dumps({"values": ["minecraft:gray_dye"]}, indent=2) + "\n",
    )
    # Slice 50 (0.2.51): the diamatine conversion's ingredient is `#c:gems/diamond`
    # and its empowering row's first modifier `#c:dyes/light_blue`. 26.3 ships no
    # `c:` namespace, so the port declares both (NeoForge's generated lists).
    write(
        OUT / "data/c/tags/item/gems/diamond.json",
        json.dumps({"values": ["minecraft:diamond"]}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/dyes/light_blue.json",
        json.dumps({"values": ["minecraft:light_blue_dye"]}, indent=2) + "\n",
    )
    # Slice 51 (0.2.52): the palis conversion's ingredient is `#c:gems/lapis`
    # and its empowering row's first modifier `#c:dyes/cyan`. 26.3 ships no
    # `c:` namespace, so the port declares both (NeoForge's generated lists).
    write(
        OUT / "data/c/tags/item/gems/lapis.json",
        json.dumps({"values": ["minecraft:lapis_lazuli"]}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/dyes/cyan.json",
        json.dumps({"values": ["minecraft:cyan_dye"]}, indent=2) + "\n",
    )
    # Slice 52 (0.2.53): the emeradic conversion's ingredient is `#c:gems/emerald`
    # and its empowering row keys on `#c:dyes/lime` and `#c:slimeballs`. 26.3
    # ships no `c:` namespace, so the port declares all three; the slimeball tag
    # keeps the jar's older spelling beside the 1.21.x `c:slime_balls` above.
    write(
        OUT / "data/c/tags/item/gems/emerald.json",
        json.dumps({"values": ["minecraft:emerald"]}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/dyes/lime.json",
        json.dumps({"values": ["minecraft:lime_dye"]}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/slimeballs.json",
        json.dumps(
            {"values": ["minecraft:slime_ball", "actuallyadditions:rice_slimeball"]}, indent=2
        )
        + "\n",
    )
    # Slice 53 (0.2.54): the void row keys on `#c:dyes/black` and `#c:stones`.
    # 26.3 ships no `c:` namespace, so the port declares both; the row's other
    # two tags (`minecraft:coals`, `minecraft:saplings`) are the game's own.
    write(
        OUT / "data/c/tags/item/dyes/black.json",
        json.dumps({"values": list(BLACK_DYE_TAG)}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/stones.json",
        json.dumps({"values": list(STONES_TAG)}, indent=2) + "\n",
    )
    # The Iron Casing's recipe keys on these two; a missing tag drops the recipe at load.
    write(
        OUT / "data/c/tags/item/ingots/iron.json",
        json.dumps({"values": list(IRON_INGOT_TAG)}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/rods/wooden.json",
        json.dumps({"values": list(WOODEN_ROD_TAG)}, indent=2) + "\n",
    )

    # The Black Quartz Ore, the Black Quartz gem and their worldgen (slice 4, 0.2.5).
    for source in ("blockstates", "items"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{ORE}.json",
            assets / f"{source}/{ORE}.json",
        )
    write(
        assets / f"models/block/{ORE}.json",
        json.dumps(ORE_MODEL, indent=2) + "\n",
    )
    for model in (f"models/item/{ORE}.json", f"models/item/{GEM}.json"):
        copy(CARRY / f"assets/actuallyadditions/{model}", assets / model)
    copy(
        CARRY / f"assets/actuallyadditions/items/{GEM}.json",
        assets / f"items/{GEM}.json",
    )
    # `textures/block/{ORE}.png` is written by tools/gen_textures.py (transparent ore spots
    # layered over vanilla stone; the jar's was stone with the ore spots drawn on it).
    copy(
        CARRY / f"assets/actuallyadditions/textures/item/{GEM}.png",
        assets / f"textures/item/{GEM}.png",
    )
    # `ActuallyBlocks.miscBlockProperties()`: `Blocks.STONE` copied, `strength(1.5f, 10f)`,
    # so stone's sound and a tool requirement, and the item is the block's own.
    write(
        data / f"horizon/block/{ORE}.json",
        json.dumps(
            {
                "template": "minecraft:stone",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    write(data / f"horizon/item/{GEM}.json", json.dumps({"template": "minecraft:stick"}, indent=2) + "\n")
    # The jar's loot table, already upgraded by the port pack to 26.3's shape: silk touch
    # drops the ore itself, otherwise one Black Quartz with fortune's `ore_drops` bonus and
    # explosion decay. This is the one carried table that is *not* the machine's shape.
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{ORE}.json",
        data / f"loot_table/blocks/{ORE}.json",
    )
    # The ore's own recipes: a furnace, a blast furnace, and the crusher's (already carried
    # with the other 48 `crushing/*` files) all produce the gem.
    for recipe in ("black_quartz_ore_smelting", "black_quartz_ore_blasting", "iron_casing"):
        copy(
            CARRY / f"data/actuallyadditions/recipe/{recipe}.json",
            data / f"recipe/{recipe}.json",
        )
    # The convention tags a `c:ores` consumer reads, and the gem tag the quartz family
    # shares. Only ids this package declares are named: the storage block is another slice,
    # so `c:storage_blocks/black_quartz` is not carried (its lone member does not exist here).
    write(
        OUT / "data/c/tags/block/ores/black_quartz.json",
        json.dumps({"values": [f"actuallyadditions:{ORE}"]}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/block/ores.json",
        json.dumps({"values": ["#c:ores/black_quartz"]}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/block/ores_in_ground/stone.json",
        json.dumps({"values": [f"actuallyadditions:{ORE}"]}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/ores/black_quartz.json",
        json.dumps({"values": [f"actuallyadditions:{ORE}"]}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/ores.json",
        json.dumps({"values": ["#c:ores/black_quartz"]}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/ores_in_ground/stone.json",
        json.dumps({"values": [f"actuallyadditions:{ORE}"]}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/gems/black_quartz.json",
        json.dumps({"values": [f"actuallyadditions:{GEM}"]}, indent=2) + "\n",
    )
    # The worldgen: pure vanilla JSON (`minecraft:ore` + count/in_square/height_range/biome).
    # What attaches it to the Overworld is a biome modifier. Upstream's own
    # `neoforge/biome_modifier/add_black_quartz.json` names
    # `actuallyadditions:bool_config_feature_modifier`, a type the pin does not read (it would be
    # skipped), so the file is written with the platform's `neoforge:add_features` type instead —
    # the same addition, the `generateQuartz` flag dropped. `Mod::register` also declares it
    # through the SDK's `declare_biome_modifier`; at this pin the data file is the one the content
    # root reads (measured: the code declaration never reaches `biome-modifiers.json`).
    # 26.3 renamed the configured-feature folder: the loader admits only
    # `worldgen/feature/` into `worldgen/features.json` (gate 0.2.42), so the jar's
    # `configured_feature/` file lands under `feature/`; the placed folder is unchanged.
    # The configured file also upgrades from the 1.21.1 shape (a nested `config` object,
    # `state` as an {id} object) to 26.3's flat form (fields top-level, `state` a plain
    # id string) — measured in game: the old shape merges into the bundle but the live
    # feature codec cannot decode it, so `/place feature` fails generically.
    configured_src = json.loads(
        (CARRY / "data/actuallyadditions/worldgen/configured_feature/ore_black_quartz.json").read_text()
    )
    configured = {"type": configured_src["type"], **configured_src["config"]}
    for target in configured["targets"]:
        if isinstance(target.get("state"), dict):
            target["state"] = target["state"]["id"]
    write(
        data / "worldgen/feature/ore_black_quartz.json",
        json.dumps(configured, indent=2) + "\n",
    )
    copy(
        CARRY / "data/actuallyadditions/worldgen/placed_feature/ore_black_quartz.json",
        data / "worldgen/placed_feature/ore_black_quartz.json",
    )
    write(
        OUT / "data/actuallyadditions/neoforge/biome_modifier/add_black_quartz.json",
        json.dumps(
            {
                "type": "neoforge:add_features",
                "biomes": "#minecraft:is_overworld",
                "features": f"actuallyadditions:ore_black_quartz",
                "step": "underground_ores",
            },
            indent=2,
        )
        + "\n",
    )

    # The canola crop and its worldgen (slice 41, 0.2.43). `AACrops` on
    # `defaultCropProps()` (no collision, random ticks, instabreak, crop sound);
    # the jar's own declaration is the wheat template (age 0-7 + persistent),
    # which carries the growth behaviour. The canola item above already ships;
    # this adds the crop block, the seeds item (wheat_seeds template bound to
    # the crop block, as occultism's datura seeds bind theirs), the loot table,
    # and the worldgen: the jar's 1.21.1 `random_patch` configured feature is
    # rewritten to 26.3's `simple_random_selector` shape (count 10 + trapezoid
    # offset xz 7 / y 3 + the jar's air predicate, placing mature canola) — the
    # shape vanilla's `forest_flowers` and the port-pack upgrade use, since the
    # pin's feature decoder has no `random_patch` arm. The placed feature is
    # copied byte for byte. The biome modifier is re-typed to
    # `neoforge:add_features` at the vegetal_decoration step over the whole
    # overworld: upstream's `#c:is_hot/overworld` + `#c:is_sparse_vegetation/
    # overworld` tags and its `generateCanola` flag have no 26.3 equivalent
    # here (the ore precedent), recorded as a deviation in notes.md.
    CROP = "canola"
    CROP_SEEDS = "canola_seeds"
    write(
        data / f"horizon/block/{CROP}.json",
        json.dumps({"template": "minecraft:wheat", "item": False}, indent=2) + "\n",
    )
    write(
        data / f"horizon/item/{CROP_SEEDS}.json",
        json.dumps(
            {"template": "minecraft:wheat_seeds", "block": f"actuallyadditions:{CROP}"},
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / f"assets/actuallyadditions/blockstates/{CROP}.json",
        assets / f"blockstates/{CROP}.json",
    )
    for stage in (1, 2, 3, 4):
        copy(
            CARRY / f"assets/actuallyadditions/models/block/canola_{stage}.json",
            assets / f"models/block/canola_{stage}.json",
        )
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/canola_stage_{stage}.png",
            assets / f"textures/block/canola_stage_{stage}.png",
        )
    for source in ("items", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{CROP_SEEDS}.json",
            assets / f"{source}/{CROP_SEEDS}.json",
        )
    copy(
        CARRY / f"assets/actuallyadditions/textures/item/{CROP_SEEDS}.png",
        assets / f"textures/item/{CROP_SEEDS}.png",
    )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{CROP}.json",
        data / f"loot_table/blocks/{CROP}.json",
    )
    for tag, member in (("crops/canola", CROP), ("seeds/canola", CROP_SEEDS)):
        write(
            OUT / f"data/c/tags/item/{tag}.json",
            json.dumps({"values": [f"actuallyadditions:{member}"]}, indent=2) + "\n",
        )

    def _trapezoid(n):
        return {"type": "minecraft:trapezoid", "min": -n, "max": n, "plateau": 0}

    jar_patch = json.loads(
        (CARRY / "data/actuallyadditions/worldgen/configured_feature/canola_patch.json").read_text()
    )
    jar_cfg = jar_patch["config"]
    jar_inner = jar_cfg["feature"]["feature"]["config"]["to_place"]["state"]
    jar_predicate = jar_cfg["feature"]["placement"][0]["predicate"]
    write(
        data / "worldgen/feature/canola_patch.json",
        json.dumps(
            {
                "type": "minecraft:simple_random_selector",
                "features": [
                    {
                        "feature": {
                            "type": "minecraft:simple_block",
                            "to_place": {
                                "id": jar_inner["id"],
                                "properties": jar_inner["properties"],
                            },
                        },
                        "placement": [
                            {"type": "minecraft:count", "count": jar_cfg["tries"]},
                            {
                                "type": "minecraft:offset",
                                "x": _trapezoid(jar_cfg["xz_spread"]),
                                "y": _trapezoid(jar_cfg["y_spread"]),
                                "z": _trapezoid(jar_cfg["xz_spread"]),
                            },
                            {"type": "minecraft:block_predicate_filter", "predicate": jar_predicate},
                        ],
                    }
                ],
            },
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / "data/actuallyadditions/worldgen/placed_feature/canola_patch.json",
        data / "worldgen/placed_feature/canola_patch.json",
    )
    write(
        OUT / "data/actuallyadditions/neoforge/biome_modifier/add_canola.json",
        json.dumps(
            {
                "type": "neoforge:add_features",
                "biomes": "#minecraft:is_overworld",
                "features": "actuallyadditions:canola_patch",
                "step": "vegetal_decoration",
            },
            indent=2,
        )
        + "\n",
    )

    # The coffee crop and its worldgen (slice 42, 0.2.44). Same shape as the
    # canola crop above: `AACrops(defaultCropProps(), COFFEE_BEANS)`, wheat
    # template with `"item": false` (no block item upstream), the jar loot
    # table (age 7 drops coffee_beans), and the worldgen trio with the
    # `random_patch` -> `simple_random_selector` transform (tries 6). The
    # difference from canola: the seed is the already-shipped `coffee_beans`
    # item itself, so its declaration is rebound here from the plain-item
    # template to `wheat_seeds` bound to the crop block (beans plant coffee
    # upstream; the Coffee Machine's cache use is unaffected). The biome
    # modifier's `#c:is_hot/overworld` tag and `generateCoffee` flag have no
    # 26.3 equivalent here either — `#minecraft:is_overworld` deviation, as
    # for canola and the ore.
    COFFEE_CROP = "coffee"
    write(
        data / f"horizon/block/{COFFEE_CROP}.json",
        json.dumps({"template": "minecraft:wheat", "item": False}, indent=2) + "\n",
    )
    write(
        data / f"horizon/item/{COFFEE_BEANS}.json",
        json.dumps(
            {"template": "minecraft:wheat_seeds", "block": f"actuallyadditions:{COFFEE_CROP}"},
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / f"assets/actuallyadditions/blockstates/{COFFEE_CROP}.json",
        assets / f"blockstates/{COFFEE_CROP}.json",
    )
    for stage in (1, 2, 3, 4):
        copy(
            CARRY / f"assets/actuallyadditions/models/block/coffee_{stage}.json",
            assets / f"models/block/coffee_{stage}.json",
        )
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/coffee_stage_{stage}.png",
            assets / f"textures/block/coffee_stage_{stage}.png",
        )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{COFFEE_CROP}.json",
        data / f"loot_table/blocks/{COFFEE_CROP}.json",
    )
    for tag in ("crops/coffee", "seeds/coffee"):
        write(
            OUT / f"data/c/tags/item/{tag}.json",
            json.dumps({"values": [f"actuallyadditions:{COFFEE_BEANS}"]}, indent=2) + "\n",
        )
    jar_patch = json.loads(
        (CARRY / "data/actuallyadditions/worldgen/configured_feature/coffee_patch.json").read_text()
    )
    jar_cfg = jar_patch["config"]
    jar_inner = jar_cfg["feature"]["feature"]["config"]["to_place"]["state"]
    jar_predicate = jar_cfg["feature"]["placement"][0]["predicate"]
    write(
        data / "worldgen/feature/coffee_patch.json",
        json.dumps(
            {
                "type": "minecraft:simple_random_selector",
                "features": [
                    {
                        "feature": {
                            "type": "minecraft:simple_block",
                            "to_place": {
                                "id": jar_inner["id"],
                                "properties": jar_inner["properties"],
                            },
                        },
                        "placement": [
                            {"type": "minecraft:count", "count": jar_cfg["tries"]},
                            {
                                "type": "minecraft:offset",
                                "x": _trapezoid(jar_cfg["xz_spread"]),
                                "y": _trapezoid(jar_cfg["y_spread"]),
                                "z": _trapezoid(jar_cfg["xz_spread"]),
                            },
                            {"type": "minecraft:block_predicate_filter", "predicate": jar_predicate},
                        ],
                    }
                ],
            },
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / "data/actuallyadditions/worldgen/placed_feature/coffee_patch.json",
        data / "worldgen/placed_feature/coffee_patch.json",
    )
    write(
        OUT / "data/actuallyadditions/neoforge/biome_modifier/add_coffee.json",
        json.dumps(
            {
                "type": "neoforge:add_features",
                "biomes": "#minecraft:is_overworld",
                "features": "actuallyadditions:coffee_patch",
                "step": "vegetal_decoration",
            },
            indent=2,
        )
        + "\n",
    )

    # The flax crop and its worldgen (slice 43, 0.2.45). Same route as canola
    # (slice 41) and coffee (slice 42): `AACrops(defaultCropProps(),
    # FLAX_SEEDS)`, wheat template with `"item": false`, the jar's
    # `random_patch` rewritten to 26.3's `simple_random_selector` (tries 8),
    # byte-for-byte placed feature, and the biome modifier re-typed over the
    # whole overworld (upstream's `neoforge:or` of `#c:is_dense_vegetation/
    # overworld` + `#c:is_cold/overworld` and its `generateFlax` flag have no
    # 26.3 equivalent here). Two differences from the crops above: the mature
    # loot's produce is vanilla `minecraft:string` (there is no flax item
    # upstream), and the seed item is named in both convention tags.
    FLAX = "flax"
    FLAX_SEEDS = "flax_seeds"
    write(
        data / f"horizon/block/{FLAX}.json",
        json.dumps({"template": "minecraft:wheat", "item": False}, indent=2) + "\n",
    )
    write(
        data / f"horizon/item/{FLAX_SEEDS}.json",
        json.dumps(
            {"template": "minecraft:wheat_seeds", "block": f"actuallyadditions:{FLAX}"},
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / f"assets/actuallyadditions/blockstates/{FLAX}.json",
        assets / f"blockstates/{FLAX}.json",
    )
    for stage in (1, 2, 3, 4):
        copy(
            CARRY / f"assets/actuallyadditions/models/block/flax_{stage}.json",
            assets / f"models/block/flax_{stage}.json",
        )
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/flax_stage_{stage}.png",
            assets / f"textures/block/flax_stage_{stage}.png",
        )
    for source in ("items", "models/item"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{FLAX_SEEDS}.json",
            assets / f"{source}/{FLAX_SEEDS}.json",
        )
    copy(
        CARRY / f"assets/actuallyadditions/textures/item/{FLAX_SEEDS}.png",
        assets / f"textures/item/{FLAX_SEEDS}.png",
    )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{FLAX}.json",
        data / f"loot_table/blocks/{FLAX}.json",
    )
    for tag in ("crops/flax", "seeds/flax"):
        write(
            OUT / f"data/c/tags/item/{tag}.json",
            json.dumps({"values": [f"actuallyadditions:{FLAX_SEEDS}"]}, indent=2) + "\n",
        )
    jar_patch = json.loads(
        (CARRY / "data/actuallyadditions/worldgen/configured_feature/flax_patch.json").read_text()
    )
    jar_cfg = jar_patch["config"]
    jar_inner = jar_cfg["feature"]["feature"]["config"]["to_place"]["state"]
    jar_predicate = jar_cfg["feature"]["placement"][0]["predicate"]
    write(
        data / "worldgen/feature/flax_patch.json",
        json.dumps(
            {
                "type": "minecraft:simple_random_selector",
                "features": [
                    {
                        "feature": {
                            "type": "minecraft:simple_block",
                            "to_place": {
                                "id": jar_inner["id"],
                                "properties": jar_inner["properties"],
                            },
                        },
                        "placement": [
                            {"type": "minecraft:count", "count": jar_cfg["tries"]},
                            {
                                "type": "minecraft:offset",
                                "x": _trapezoid(jar_cfg["xz_spread"]),
                                "y": _trapezoid(jar_cfg["y_spread"]),
                                "z": _trapezoid(jar_cfg["xz_spread"]),
                            },
                            {"type": "minecraft:block_predicate_filter", "predicate": jar_predicate},
                        ],
                    }
                ],
            },
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / "data/actuallyadditions/worldgen/placed_feature/flax_patch.json",
        data / "worldgen/placed_feature/flax_patch.json",
    )
    write(
        OUT / "data/actuallyadditions/neoforge/biome_modifier/add_flax.json",
        json.dumps(
            {
                "type": "neoforge:add_features",
                "biomes": "#minecraft:is_overworld",
                "features": "actuallyadditions:flax_patch",
                "step": "vegetal_decoration",
            },
            indent=2,
        )
        + "\n",
    )

    # The rice crop and its worldgen (slice 44, 0.2.46) — the last crop patch.
    # Same route as canola/coffee/flax, with the water-adjacency predicate:
    # the jar's `all_of` (air + `any_of` matching_fluids at the four
    # horizontal neighbours one below) is kept verbatim through the
    # simple_random_selector transform EXCEPT the fluids lists lose
    # `minecraft:flowing_water`: at this pin it is not a fluid id and the
    # fluid-set resolver rejects an unknown fluid whole (gate cites in
    # notes), while 26.3's water fluid covers flowing states. tries 20,
    # xz_spread 8, y_spread 0. The produce item `rice` and `rice_seeds` ship
    # here (upstream AACrops seed is RICE_SEEDS); only the crop-family items,
    # not rice_dough and its recipes. All four crops are now carried.
    RICE = "rice"
    RICE_SEEDS = "rice_seeds"
    write(
        data / f"horizon/block/{RICE}.json",
        json.dumps({"template": "minecraft:wheat", "item": False}, indent=2) + "\n",
    )
    write(
        data / f"horizon/item/{RICE}.json",
        json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
    )
    write(
        data / f"horizon/item/{RICE_SEEDS}.json",
        json.dumps(
            {"template": "minecraft:wheat_seeds", "block": f"actuallyadditions:{RICE}"},
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / f"assets/actuallyadditions/blockstates/{RICE}.json",
        assets / f"blockstates/{RICE}.json",
    )
    for stage in (1, 2, 3, 4):
        copy(
            CARRY / f"assets/actuallyadditions/models/block/rice_{stage}.json",
            assets / f"models/block/rice_{stage}.json",
        )
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/rice_stage_{stage}.png",
            assets / f"textures/block/rice_stage_{stage}.png",
        )
    for item in (RICE, RICE_SEEDS):
        for source in ("items", "models/item"):
            copy(
                CARRY / f"assets/actuallyadditions/{source}/{item}.json",
                assets / f"{source}/{item}.json",
            )
        copy(
            CARRY / f"assets/actuallyadditions/textures/item/{item}.png",
            assets / f"textures/item/{item}.png",
        )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{RICE}.json",
        data / f"loot_table/blocks/{RICE}.json",
    )
    write(
        OUT / "data/c/tags/item/crops/rice.json",
        json.dumps({"values": [f"actuallyadditions:{RICE}"]}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/seeds/rice.json",
        json.dumps({"values": [f"actuallyadditions:{RICE_SEEDS}"]}, indent=2) + "\n",
    )

    def _water_only(node):
        if isinstance(node, dict):
            if node.get("type") == "minecraft:matching_fluids":
                fluids = node.get("fluids")
                if isinstance(fluids, list):
                    node = {**node, "fluids": [f for f in fluids if f == "minecraft:water"]}
            return {k: _water_only(v) for k, v in node.items()}
        if isinstance(node, list):
            return [_water_only(v) for v in node]
        return node

    jar_patch = json.loads(
        (CARRY / "data/actuallyadditions/worldgen/configured_feature/rice_patch.json").read_text()
    )
    jar_cfg = jar_patch["config"]
    jar_inner = jar_cfg["feature"]["feature"]["config"]["to_place"]["state"]
    jar_predicate = _water_only(jar_cfg["feature"]["placement"][0]["predicate"])
    write(
        data / "worldgen/feature/rice_patch.json",
        json.dumps(
            {
                "type": "minecraft:simple_random_selector",
                "features": [
                    {
                        "feature": {
                            "type": "minecraft:simple_block",
                            "to_place": {
                                "id": jar_inner["id"],
                                "properties": jar_inner["properties"],
                            },
                        },
                        "placement": [
                            {"type": "minecraft:count", "count": jar_cfg["tries"]},
                            {
                                "type": "minecraft:offset",
                                "x": _trapezoid(jar_cfg["xz_spread"]),
                                "y": _trapezoid(jar_cfg["y_spread"]),
                                "z": _trapezoid(jar_cfg["xz_spread"]),
                            },
                            {"type": "minecraft:block_predicate_filter", "predicate": jar_predicate},
                        ],
                    }
                ],
            },
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / "data/actuallyadditions/worldgen/placed_feature/rice_patch.json",
        data / "worldgen/placed_feature/rice_patch.json",
    )
    write(
        OUT / "data/actuallyadditions/neoforge/biome_modifier/add_rice.json",
        json.dumps(
            {
                "type": "neoforge:add_features",
                "biomes": "#minecraft:is_overworld",
                "features": "actuallyadditions:rice_patch",
                "step": "vegetal_decoration",
            },
            indent=2,
        )
        + "\n",
    )

    # The rice products (slice 45, 0.2.47): rice_dough and rice_slimeball, their jar
    # assets and the four vanilla recipes the jar generates for them, plus the
    # slime-balls tag (the jar's c:slime_balls lists only its own ball; vanilla's
    # slime_ball is a member of the convention tag in a NeoForge pack, so the port's
    # one file declares both). `rice_paper` (3 rice -> 3 paper) and `rice_seeds`
    # (1 rice -> 1 seeds) are the same family but not this slice's named subset.
    for product in ("rice_dough", "rice_slimeball"):
        write(
            data / f"horizon/item/{product}.json",
            json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
        )
        for source in ("items", "models/item"):
            copy(
                CARRY / f"assets/actuallyadditions/{source}/{product}.json",
                assets / f"{source}/{product}.json",
            )
        copy(
            CARRY / f"assets/actuallyadditions/textures/item/{product}.png",
            assets / f"textures/item/{product}.png",
        )
    for name in ("rice_dough", "rice_dough_smelting", "rice_slime", "rice_slime_potion"):
        copy(
            CARRY / f"data/actuallyadditions/recipe/{name}.json",
            data / f"recipe/{name}.json",
        )
    write(
        OUT / "data/c/tags/item/slime_balls.json",
        json.dumps(
            {"values": ["minecraft:slime_ball", "actuallyadditions:rice_slimeball"]}, indent=2
        )
        + "\n",
    )

    # The two remaining rice recipes (slice 46, 0.2.48): the jar's rice_paper
    # (3 rice on the diagonal -> 3 paper) and rice_seeds (1 rice -> 1 seeds).
    # Both key on items this package already ships, so they resolve as carried.
    for name in ("rice_paper", "rice_seeds"):
        copy(
            CARRY / f"data/actuallyadditions/recipe/{name}.json",
            data / f"recipe/{name}.json",
        )

    # The Atomic Reconstructor and its crystal (slice 5, 0.2.6).
    for source in ("blockstates", "items"):
        copy(
            CARRY / f"assets/actuallyadditions/{source}/{RECONSTRUCTOR}.json",
            assets / f"{source}/{RECONSTRUCTOR}.json",
        )
    copy(
        CARRY / f"assets/actuallyadditions/models/block/{RECONSTRUCTOR}.json",
        assets / f"models/block/{RECONSTRUCTOR}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/models/item/{RECONSTRUCTOR}.json",
        assets / f"models/item/{RECONSTRUCTOR}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/items/{CRYSTAL}.json",
        assets / f"items/{CRYSTAL}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/models/item/{CRYSTAL}.json",
        assets / f"models/item/{CRYSTAL}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/textures/item/{CRYSTAL}.png",
        assets / f"textures/item/{CRYSTAL}.png",
    )
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{RECONSTRUCTOR}.json",
        data / f"loot_table/blocks/{RECONSTRUCTOR}.json",
    )
    # Its table names the unregistered `actuallyadditions:energy` and `pulse_mode` components, so
    # the same strip applies as for the two machines: the state rides
    # `minecraft:block_entity_data` instead (`support::on_block_drops`).
    reconstructor_table = data / f"loot_table/blocks/{RECONSTRUCTOR}.json"
    table = json.loads(reconstructor_table.read_text())
    for pool in table.get("pools", []):
        pool.pop("modifier", None)
    write(reconstructor_table, json.dumps(table, indent=2) + "\n")
    copy(
        CARRY / f"data/actuallyadditions/recipe/{RECONSTRUCTOR}.json",
        data / f"recipe/{RECONSTRUCTOR}.json",
    )
    copy(
        CARRY / f"data/actuallyadditions/advancement/craft_reconstructor.json",
        data / "advancement/craft_reconstructor.json",
    )
    # `ActuallyBlocks.defaultPickProps(10.0F, 80F)`: `Blocks.STONE` copied with that strength, so
    # stone's sound and a tool requirement. The jar's model is a whole block with a face on one
    # side, and the blockstate names only `facing` (six values), so the template is the one vanilla
    # block with exactly that state property; the shapes are a full cube on every facing.
    write(
        data / f"horizon/block/{RECONSTRUCTOR}.json",
        json.dumps(
            {
                "template": "minecraft:end_rod",
                "properties": {
                    "hardness": 10.0,
                    "explosion_resistance": 80.0,
                    "light": 0,
                    "requires_tool": True,
                    "sounds": "minecraft:stone",
                },
                "shapes": {
                    "property": "facing",
                    "values": {
                        facing: [[0, 0, 0, 1, 1, 1]]
                        for facing in ("down", "up", "north", "south", "west", "east")
                    },
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    write(
        data / f"horizon/item/{CRYSTAL}.json",
        json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
    )
    for recipe in LASER_RECIPES:
        copy(
            CARRY / f"data/actuallyadditions/recipe/laser/{recipe}.json",
            data / f"recipe/laser/{recipe}.json",
        )
    write(
        OUT / "data/c/tags/item/dusts/redstone.json",
        json.dumps({"values": list(REDSTONE_DUST_TAG)}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/chests/wooden.json",
        json.dumps({"values": list(WOODEN_CHEST_TAG)}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/sands.json",
        json.dumps({"values": list(SANDS_TAG)}, indent=2) + "\n",
    )

    # (0.2.10) the lens ring: its crafting recipe, the four 5,000 CF conversions the beam's item
    # half already supports, and the four items/models/textures they produce. The `lens` recipe
    # keys on `c:glass_blocks`, which 26.3 does not ship, so it is declared below.
    for recipe in LENS_RECIPES:
        copy(
            CARRY / f"data/actuallyadditions/recipe/{recipe}.json",
            data / f"recipe/{recipe}.json",
        )
    for recipe in LENS_LASER_RECIPES:
        copy(
            CARRY / f"data/actuallyadditions/recipe/laser/{recipe}.json",
            data / f"recipe/laser/{recipe}.json",
        )
    for item in LENS_ITEMS:
        copy(
            CARRY / f"assets/actuallyadditions/items/{item}.json",
            assets / f"items/{item}.json",
        )
        copy(
            CARRY / f"assets/actuallyadditions/models/item/{item}.json",
            assets / f"models/item/{item}.json",
        )
        copy(
            CARRY / f"assets/actuallyadditions/textures/item/{item}.png",
            assets / f"textures/item/{item}.png",
        )
        animated = CARRY / f"assets/actuallyadditions/textures/item/{item}.png.mcmeta"
        if animated.is_file():
            copy(animated, assets / f"textures/item/{item}.png.mcmeta")
        # Upstream's lens items are `stacksTo(1)`; the raw carry's stick template is stack 64.
        write(
            data / f"horizon/item/{item}.json",
            json.dumps({"template": "minecraft:stick", "max_stack_size": 1}, indent=2) + "\n",
        )
    write(
        OUT / "data/c/tags/item/glass_blocks.json",
        json.dumps({"values": list(GLASS_BLOCK_TAG)}, indent=2) + "\n",
    )

    # (0.2.11) the miner lens: its item, the jar's top-level `mining_lens` recipe table and the
    # tags those recipes key on. `LensMining.invoke` takes the sighted block's item, finds the
    # recipes whose ingredient matches (`ActuallyAdditionsAPI.MINING_LENS_RECIPES`), draws a
    # weighted random one and places its result block over the source for 60,000 CF. The miner's
    # own crafting recipe names empowered crystals this package does not carry, so the item is
    # given by the in-game rig and that is stated plainly in the evidence.
    copy(
        CARRY / f"assets/actuallyadditions/items/{MINER_LENS}.json",
        assets / f"items/{MINER_LENS}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/models/item/{MINER_LENS}.json",
        assets / f"models/item/{MINER_LENS}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/textures/item/{MINER_LENS}.png",
        assets / f"textures/item/{MINER_LENS}.png",
    )
    write(
        data / f"horizon/item/{MINER_LENS}.json",
        json.dumps({"template": "minecraft:stick", "max_stack_size": 1}, indent=2) + "\n",
    )
    source_dir = CARRY / "data/actuallyadditions/recipe" / MINING_LENS_RECIPE_DIR
    for recipe in sorted(source_dir.glob("*.json")):
        copy(recipe, data / f"recipe/{MINING_LENS_RECIPE_DIR}/{recipe.name}")
    for tag in ORE_REPLACEABLE_TAGS:
        copy(
            CARRY / f"data/actuallyadditions/tags/item/{tag}.json",
            OUT / f"data/actuallyadditions/tags/item/{tag}.json",
        )
    write(
        OUT / "data/c/tags/item/ore_bearing_ground/netherrack.json",
        json.dumps({"values": list(NETHERRACK_GROUND_TAG)}, indent=2) + "\n",
    )

    # (0.2.13) the killer lens item, exactly as the miner's: its `items/` entry, model and texture
    # from the jar, its Horizon declaration with `stacksTo(1)`, and the creative tab below. Its
    # crafting recipe is deliberately not carried (it needs an enchanted book with components) and
    # the jar has no laser conversion into or out of it.
    for source, target in (
        (f"assets/actuallyadditions/items/{KILLER_LENS}.json", f"items/{KILLER_LENS}.json"),
        (f"assets/actuallyadditions/models/item/{KILLER_LENS}.json", f"models/item/{KILLER_LENS}.json"),
        (f"assets/actuallyadditions/textures/item/{KILLER_LENS}.png", f"textures/item/{KILLER_LENS}.png"),
    ):
        copy(CARRY / source, assets / target)
    write(
        data / f"horizon/item/{KILLER_LENS}.json",
        json.dumps({"template": "minecraft:stick", "max_stack_size": 1}, indent=2) + "\n",
    )

    # (0.2.14) the disenchanting lens item, exactly as the killer's: its `items/` entry, model,
    # texture (and the texture's `.mcmeta` animation) from the jar, its Horizon declaration with
    # `stacksTo(1)`, and the creative tab below. Its craft is deliberately not carried (eight
    # empowered crystals this package does not ship) and no `laser/` conversion names it.
    for source, target in (
        (f"assets/actuallyadditions/items/{DISENCHANT_LENS}.json", f"items/{DISENCHANT_LENS}.json"),
        (f"assets/actuallyadditions/models/item/{DISENCHANT_LENS}.json", f"models/item/{DISENCHANT_LENS}.json"),
        (f"assets/actuallyadditions/textures/item/{DISENCHANT_LENS}.png", f"textures/item/{DISENCHANT_LENS}.png"),
    ):
        copy(CARRY / source, assets / target)
    animated = CARRY / f"assets/actuallyadditions/textures/item/{DISENCHANT_LENS}.png.mcmeta"
    if animated.is_file():
        copy(animated, assets / f"textures/item/{DISENCHANT_LENS}.png.mcmeta")
    write(
        data / f"horizon/item/{DISENCHANT_LENS}.json",
        json.dumps({"template": "minecraft:stick", "max_stack_size": 1}, indent=2) + "\n",
    )

    # ------------------------------------------------------------------
    # Slice 48 (0.2.49): the Empowerer's Display Stand and the crystal chain items.
    # ------------------------------------------------------------------
    # The Display Stand is the block the Empowerer's four stands really are
    # (upstream `TileEntityEmpowerer.getNearbyStands` tests `instanceof
    # TileEntityDisplayStand`); before this slice the Empowerer's own block stood in
    # for it. `enori_crystal` is the Atomic Reconstructor's iron-ingot conversion
    # (`laser/crystalize_enori_crystal`) and `advanced_coil` a shaped craft; with
    # both shipped, the Canola Press's, Double Crusher's and Powered Furnace's own
    # recipes resolve and are carried.
    for item in (ENORI, ADVANCED_COIL):
        for source, target in (
            (f"assets/actuallyadditions/items/{item}.json", f"items/{item}.json"),
            (f"assets/actuallyadditions/models/item/{item}.json", f"models/item/{item}.json"),
            (f"assets/actuallyadditions/textures/item/{item}.png", f"textures/item/{item}.png"),
        ):
            copy(CARRY / source, assets / target)
        write(
            data / f"horizon/item/{item}.json",
            json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
        )

    for source, target in (
        ("blockstates", f"blockstates/{DISPLAY_STAND}.json"),
        ("models/block", f"models/block/{DISPLAY_STAND}.json"),
        ("models/item", f"models/item/{DISPLAY_STAND}.json"),
        ("items", f"items/{DISPLAY_STAND}.json"),
        ("textures/block", f"textures/block/{DISPLAY_STAND}_side.png"),
        ("textures/block", f"textures/block/{DISPLAY_STAND}_top.png"),
    ):
        name = target.rsplit("/", 1)[-1]
        copy(CARRY / f"assets/actuallyadditions/{source}/{name}", assets / target)
    copy(
        CARRY / f"data/actuallyadditions/loot_table/blocks/{DISPLAY_STAND}.json",
        data / f"loot_table/blocks/{DISPLAY_STAND}.json",
    )
    stand_table = data / f"loot_table/blocks/{DISPLAY_STAND}.json"
    table = json.loads(stand_table.read_text())
    for pool in table.get("pools", []):
        pool.pop("modifier", None)
    write(stand_table, json.dumps(table, indent=2) + "\n")
    # `BlockDisplayStand` is `defaultPickProps()` (a stone copy, 1.5/10, metal sound,
    # pickaxe required) and a block entity holder; its one state is the engine's
    # default, so `minecraft:beacon` (a block entity with no state properties) is the
    # template. `SIMPLE_STAND_SHAPE` is upstream's VoxelShapes union: the full 8-high
    # base plus the small centre post.
    write(
        data / f"horizon/block/{DISPLAY_STAND}.json",
        json.dumps(
            {
                "template": "minecraft:beacon",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "light": 0,
                    "requires_tool": True,
                    "sounds": "minecraft:iron_block",
                    "occludes": False,
                },
                "shapes": {
                    "default": [
                        [0.0, 0.0, 0.0, 1.0, 0.5, 1.0],
                        [0.3125, 0.5, 0.3125, 0.6875, 0.5625, 0.6875],
                    ]
                },
                "collision_shapes": {
                    "default": [
                        [0.0, 0.0, 0.0, 1.0, 0.5, 1.0],
                        [0.3125, 0.5, 0.3125, 0.6875, 0.5625, 0.6875],
                    ]
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    for name in (
        "laser/crystalize_enori_crystal",
        "advanced_coil",
        "canola_press",
        "crusher_double",
        "powered_furnace",
    ):
        copy(CARRY / f"data/actuallyadditions/recipe/{name}.json", data / f"recipe/{name}.json")
    copy(
        CARRY / "data/actuallyadditions/advancement/craft_double_crusher.json",
        data / "advancement/craft_double_crusher.json",
    )

    # ------------------------------------------------------------------
    # Slice 49 (0.2.50): the Empowerer's Enori recipe and its output item.
    # ------------------------------------------------------------------
    # `empowered_enori_crystal` is the output of the jar's second carried
    # `empowering` row (an enori crystal plus gray dye, a snowball, a stone
    # button and a `#c:cobblestones` member); the recipe itself is decoded in
    # `src/runtime.rs::carried_empowering_recipes` like the Restonia row, so no
    # recipe file is carried (the jar's files are read for shape, not shipped).
    # The item's texture is animated, so its `.mcmeta` is part of the item.
    for source, target in (
        (f"assets/actuallyadditions/items/{EMPOWERED_ENORI}.json", f"items/{EMPOWERED_ENORI}.json"),
        (
            f"assets/actuallyadditions/models/item/{EMPOWERED_ENORI}.json",
            f"models/item/{EMPOWERED_ENORI}.json",
        ),
        (
            f"assets/actuallyadditions/textures/item/{EMPOWERED_ENORI}.png",
            f"textures/item/{EMPOWERED_ENORI}.png",
        ),
        (
            f"assets/actuallyadditions/textures/item/{EMPOWERED_ENORI}.png.mcmeta",
            f"textures/item/{EMPOWERED_ENORI}.png.mcmeta",
        ),
    ):
        copy(CARRY / source, assets / target)
    write(
        data / f"horizon/item/{EMPOWERED_ENORI}.json",
        json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
    )

    # ------------------------------------------------------------------
    # Slice 50 (0.2.51): the Diamatine chain.
    # ------------------------------------------------------------------
    # `diamatine_crystal` is the beam's `#c:gems/diamond` conversion
    # (`laser/crystalize_diamatine_crystal`, carried below) and
    # `empowered_diamatine_crystal` the output of the jar's third carried
    # empowering row (decoded in `src/runtime.rs::carried_empowering_recipes`,
    # so no recipe file is carried for it). The row is the first whose modifiers
    # repeat - two clay balls in two slots - which the stand matcher claims one
    # slot at a time. The empowered texture is animated, like the enori one.
    for item in (DIAMATINE,):
        for source, target in (
            (f"assets/actuallyadditions/items/{item}.json", f"items/{item}.json"),
            (f"assets/actuallyadditions/models/item/{item}.json", f"models/item/{item}.json"),
            (f"assets/actuallyadditions/textures/item/{item}.png", f"textures/item/{item}.png"),
        ):
            copy(CARRY / source, assets / target)
        write(
            data / f"horizon/item/{item}.json",
            json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
        )
    for source, target in (
        (f"assets/actuallyadditions/items/{EMPOWERED_DIAMATINE}.json", f"items/{EMPOWERED_DIAMATINE}.json"),
        (
            f"assets/actuallyadditions/models/item/{EMPOWERED_DIAMATINE}.json",
            f"models/item/{EMPOWERED_DIAMATINE}.json",
        ),
        (
            f"assets/actuallyadditions/textures/item/{EMPOWERED_DIAMATINE}.png",
            f"textures/item/{EMPOWERED_DIAMATINE}.png",
        ),
        (
            f"assets/actuallyadditions/textures/item/{EMPOWERED_DIAMATINE}.png.mcmeta",
            f"textures/item/{EMPOWERED_DIAMATINE}.png.mcmeta",
        ),
    ):
        copy(CARRY / source, assets / target)
    write(
        data / f"horizon/item/{EMPOWERED_DIAMATINE}.json",
        json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
    )
    copy(
        CARRY / "data/actuallyadditions/recipe/laser/crystalize_diamatine_crystal.json",
        data / "recipe/laser/crystalize_diamatine_crystal.json",
    )

    # ------------------------------------------------------------------
    # Slice 51 (0.2.52): the Palis chain.
    # ------------------------------------------------------------------
    # `palis_crystal` is the beam's `#c:gems/lapis` conversion
    # (`laser/crystalize_palis_crystal`, carried below) and
    # `empowered_palis_crystal` the output of the jar's fourth carried
    # empowering row (decoded in `src/runtime.rs::carried_empowering_recipes`,
    # so no recipe file is carried for it). The row is the first whose modifier
    # repeats three times - three prismarine shards in three slots - which the
    # stand matcher claims one slot at a time. The empowered texture is
    # animated, like the enori and diamatine ones.
    for item in (PALIS,):
        for source, target in (
            (f"assets/actuallyadditions/items/{item}.json", f"items/{item}.json"),
            (f"assets/actuallyadditions/models/item/{item}.json", f"models/item/{item}.json"),
            (f"assets/actuallyadditions/textures/item/{item}.png", f"textures/item/{item}.png"),
        ):
            copy(CARRY / source, assets / target)
        write(
            data / f"horizon/item/{item}.json",
            json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
        )
    for source, target in (
        (f"assets/actuallyadditions/items/{EMPOWERED_PALIS}.json", f"items/{EMPOWERED_PALIS}.json"),
        (
            f"assets/actuallyadditions/models/item/{EMPOWERED_PALIS}.json",
            f"models/item/{EMPOWERED_PALIS}.json",
        ),
        (
            f"assets/actuallyadditions/textures/item/{EMPOWERED_PALIS}.png",
            f"textures/item/{EMPOWERED_PALIS}.png",
        ),
        (
            f"assets/actuallyadditions/textures/item/{EMPOWERED_PALIS}.png.mcmeta",
            f"textures/item/{EMPOWERED_PALIS}.png.mcmeta",
        ),
    ):
        copy(CARRY / source, assets / target)
    write(
        data / f"horizon/item/{EMPOWERED_PALIS}.json",
        json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
    )
    copy(
        CARRY / "data/actuallyadditions/recipe/laser/crystalize_palis_crystal.json",
        data / "recipe/laser/crystalize_palis_crystal.json",
    )

    # ------------------------------------------------------------------
    # Slice 52 (0.2.53): the Emeradic chain.
    # ------------------------------------------------------------------
    # `emeradic_crystal` is the beam's `#c:gems/emerald` conversion
    # (`laser/crystalize_emeradic_crystal`, carried below) and
    # `empowered_emeradic_crystal` the output of the jar's fifth carried
    # empowering row (decoded in `src/runtime.rs::carried_empowering_recipes`,
    # so no recipe file is carried for it). The row mixes plain items and
    # tags - lime dye tag, short grass, saplings tag, slimeballs tag - the
    # first carried row to do so. The empowered texture is animated, like the
    # enori, diamatine and palis ones.
    for item in (EMERADIC,):
        for source, target in (
            (f"assets/actuallyadditions/items/{item}.json", f"items/{item}.json"),
            (f"assets/actuallyadditions/models/item/{item}.json", f"models/item/{item}.json"),
            (f"assets/actuallyadditions/textures/item/{item}.png", f"textures/item/{item}.png"),
        ):
            copy(CARRY / source, assets / target)
        write(
            data / f"horizon/item/{item}.json",
            json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
        )
    for source, target in (
        (f"assets/actuallyadditions/items/{EMPOWERED_EMERADIC}.json", f"items/{EMPOWERED_EMERADIC}.json"),
        (
            f"assets/actuallyadditions/models/item/{EMPOWERED_EMERADIC}.json",
            f"models/item/{EMPOWERED_EMERADIC}.json",
        ),
        (
            f"assets/actuallyadditions/textures/item/{EMPOWERED_EMERADIC}.png",
            f"textures/item/{EMPOWERED_EMERADIC}.png",
        ),
        (
            f"assets/actuallyadditions/textures/item/{EMPOWERED_EMERADIC}.png.mcmeta",
            f"textures/item/{EMPOWERED_EMERADIC}.png.mcmeta",
        ),
    ):
        copy(CARRY / source, assets / target)
    write(
        data / f"horizon/item/{EMPOWERED_EMERADIC}.json",
        json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
    )
    copy(
        CARRY / "data/actuallyadditions/recipe/laser/crystalize_emeradic_crystal.json",
        data / "recipe/laser/crystalize_emeradic_crystal.json",
    )

    # ------------------------------------------------------------------
    # Slice 53 (0.2.54): the Void chain.
    # ------------------------------------------------------------------
    # `void_crystal` is the beam's `#minecraft:coals` conversion
    # (`laser/crystalize_void_crystal`, carried below) and
    # `empowered_void_crystal` the output of the jar's sixth (last) carried
    # empowering row (decoded in `src/runtime.rs::carried_empowering_recipes`,
    # so no recipe file is carried for it). The row names `#c:dyes/black`,
    # `#minecraft:coals`, flint and `#c:stones` - the first carried row with
    # two vanilla tags. The empowered texture is animated, like the enori,
    # diamatine, palis and emeradic ones.
    for item in (VOID,):
        for source, target in (
            (f"assets/actuallyadditions/items/{item}.json", f"items/{item}.json"),
            (f"assets/actuallyadditions/models/item/{item}.json", f"models/item/{item}.json"),
            (f"assets/actuallyadditions/textures/item/{item}.png", f"textures/item/{item}.png"),
        ):
            copy(CARRY / source, assets / target)
        write(
            data / f"horizon/item/{item}.json",
            json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
        )
    for source, target in (
        (f"assets/actuallyadditions/items/{EMPOWERED_VOID}.json", f"items/{EMPOWERED_VOID}.json"),
        (
            f"assets/actuallyadditions/models/item/{EMPOWERED_VOID}.json",
            f"models/item/{EMPOWERED_VOID}.json",
        ),
        (
            f"assets/actuallyadditions/textures/item/{EMPOWERED_VOID}.png",
            f"textures/item/{EMPOWERED_VOID}.png",
        ),
        (
            f"assets/actuallyadditions/textures/item/{EMPOWERED_VOID}.png.mcmeta",
            f"textures/item/{EMPOWERED_VOID}.png.mcmeta",
        ),
    ):
        copy(CARRY / source, assets / target)
    write(
        data / f"horizon/item/{EMPOWERED_VOID}.json",
        json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
    )
    copy(
        CARRY / "data/actuallyadditions/recipe/laser/crystalize_void_crystal.json",
        data / "recipe/laser/crystalize_void_crystal.json",
    )

    # ------------------------------------------------------------------
    # Slice 54 (0.2.55): the Restonia crystal block family.
    # ------------------------------------------------------------------
    # The 9-to-1 ladder the jar defines for every crystal: nine shards compress
    # into one crystal, nine crystals into one block, and the block decompresses
    # back into nine crystals (the shard too). The empowered block is the same
    # pair over `empowered_restonia_crystal`. `BlockCrystal` is a plain full
    # block (stone copy, strength 1.5/10, AMETHYST sounds, pickaxe required), so
    # the stone template with those numbers; the empowered block's item is foil
    # upstream (`isFoil`), carried as the glint component.
    for block in (
        RESTONIA_BLOCK,
        EMPOWERED_RESTONIA_BLOCK,
        PALIS_BLOCK,
        EMPOWERED_PALIS_BLOCK,
        DIAMATINE_BLOCK,
        EMPOWERED_DIAMATINE_BLOCK,
        VOID_BLOCK,
        EMPOWERED_VOID_BLOCK,
        EMERADIC_BLOCK,
        EMPOWERED_EMERADIC_BLOCK,
        ENORI_BLOCK,
        EMPOWERED_ENORI_BLOCK,
    ):
        for source, target in (
            (f"assets/actuallyadditions/blockstates/{block}.json", f"blockstates/{block}.json"),
            (f"assets/actuallyadditions/items/{block}.json", f"items/{block}.json"),
            (f"assets/actuallyadditions/models/block/{block}.json", f"models/block/{block}.json"),
            (f"assets/actuallyadditions/models/item/{block}.json", f"models/item/{block}.json"),
            (
                f"assets/actuallyadditions/textures/block/{block}.png",
                f"textures/block/{block}.png",
            ),
        ):
            copy(CARRY / source, assets / target)
        copy(
            CARRY / f"data/actuallyadditions/loot_table/blocks/{block}.json",
            data / f"loot_table/blocks/{block}.json",
        )
        declaration = {
            "template": "minecraft:stone",
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 10.0,
                "sounds": "minecraft:amethyst_block",
                "requires_tool": True,
            },
            "item": True,
        }
        if block in (
            EMPOWERED_RESTONIA_BLOCK,
            EMPOWERED_PALIS_BLOCK,
            EMPOWERED_DIAMATINE_BLOCK,
            EMPOWERED_VOID_BLOCK,
            EMPOWERED_EMERADIC_BLOCK,
            EMPOWERED_ENORI_BLOCK,
        ):
            declaration["components"] = {"minecraft:enchantment_glint_override": True}
        write(data / f"horizon/block/{block}.json", json.dumps(declaration, indent=2) + "\n")
        declaration = {
            "template": "minecraft:stone",
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 10.0,
                "sounds": "minecraft:amethyst_block",
                "requires_tool": True,
            },
            "item": True,
        }
        if block in (
            EMPOWERED_RESTONIA_BLOCK,
            EMPOWERED_PALIS_BLOCK,
            EMPOWERED_DIAMATINE_BLOCK,
            EMPOWERED_VOID_BLOCK,
            EMPOWERED_EMERADIC_BLOCK,
            EMPOWERED_ENORI_BLOCK,
        ):
            declaration["components"] = {"minecraft:enchantment_glint_override": True}
        write(data / f"horizon/block/{block}.json", json.dumps(declaration, indent=2) + "\n")
    # The empowered block's texture is animated, so its `.mcmeta` is part of it.
    for empowered in (
        EMPOWERED_RESTONIA_BLOCK,
        EMPOWERED_PALIS_BLOCK,
        EMPOWERED_DIAMATINE_BLOCK,
        EMPOWERED_VOID_BLOCK,
        EMPOWERED_EMERADIC_BLOCK,
        EMPOWERED_ENORI_BLOCK,
    ):
        copy(
            CARRY / f"assets/actuallyadditions/textures/block/{empowered}.png.mcmeta",
            assets / f"textures/block/{empowered}.png.mcmeta",
        )
    for source, target in (
        (f"assets/actuallyadditions/items/{RESTONIA_SHARD}.json", f"items/{RESTONIA_SHARD}.json"),
        (
            f"assets/actuallyadditions/models/item/{RESTONIA_SHARD}.json",
            f"models/item/{RESTONIA_SHARD}.json",
        ),
        (
            f"assets/actuallyadditions/textures/item/{RESTONIA_SHARD}.png",
            f"textures/item/{RESTONIA_SHARD}.png",
        ),
        (f"assets/actuallyadditions/items/{PALIS_SHARD}.json", f"items/{PALIS_SHARD}.json"),
        (
            f"assets/actuallyadditions/models/item/{PALIS_SHARD}.json",
            f"models/item/{PALIS_SHARD}.json",
        ),
        (
            f"assets/actuallyadditions/textures/item/{PALIS_SHARD}.png",
            f"textures/item/{PALIS_SHARD}.png",
        ),
        (f"assets/actuallyadditions/items/{DIAMATINE_SHARD}.json", f"items/{DIAMATINE_SHARD}.json"),
        (
            f"assets/actuallyadditions/models/item/{DIAMATINE_SHARD}.json",
            f"models/item/{DIAMATINE_SHARD}.json",
        ),
        (
            f"assets/actuallyadditions/textures/item/{DIAMATINE_SHARD}.png",
            f"textures/item/{DIAMATINE_SHARD}.png",
        ),
        (f"assets/actuallyadditions/items/{VOID_SHARD}.json", f"items/{VOID_SHARD}.json"),
        (
            f"assets/actuallyadditions/models/item/{VOID_SHARD}.json",
            f"models/item/{VOID_SHARD}.json",
        ),
        (
            f"assets/actuallyadditions/textures/item/{VOID_SHARD}.png",
            f"textures/item/{VOID_SHARD}.png",
        ),
        (f"assets/actuallyadditions/items/{EMERADIC_SHARD}.json", f"items/{EMERADIC_SHARD}.json"),
        (
            f"assets/actuallyadditions/models/item/{EMERADIC_SHARD}.json",
            f"models/item/{EMERADIC_SHARD}.json",
        ),
        (
            f"assets/actuallyadditions/textures/item/{EMERADIC_SHARD}.png",
            f"textures/item/{EMERADIC_SHARD}.png",
        ),
        (f"assets/actuallyadditions/items/{ENORI_SHARD}.json", f"items/{ENORI_SHARD}.json"),
        (
            f"assets/actuallyadditions/models/item/{ENORI_SHARD}.json",
            f"models/item/{ENORI_SHARD}.json",
        ),
        (
            f"assets/actuallyadditions/textures/item/{ENORI_SHARD}.png",
            f"textures/item/{ENORI_SHARD}.png",
        ),
    ):
        copy(CARRY / source, assets / target)
    for shard in (RESTONIA_SHARD, PALIS_SHARD, DIAMATINE_SHARD, VOID_SHARD, EMERADIC_SHARD, ENORI_SHARD):
        write(
            data / f"horizon/item/{shard}.json",
            json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
        )
    for recipe in (
        "compress/restonia_crystal",
        "compress/restonia_crystal_block",
        "compress/empowered_restonia_crystal_block",
        "decompress/restonia_crystal",
        "decompress/restonia_crystal_shard",
        "decompress/empowered_restonia_crystal",
        "compress/palis_crystal",
        "compress/palis_crystal_block",
        "compress/empowered_palis_crystal_block",
        "decompress/palis_crystal",
        "decompress/palis_crystal_shard",
        "decompress/empowered_palis_crystal",
        "compress/diamatine_crystal",
        "compress/diamatine_crystal_block",
        "compress/empowered_diamatine_crystal_block",
        "decompress/diamatine_crystal",
        "decompress/diamatine_crystal_shard",
        "decompress/empowered_diamatine_crystal",
        "compress/void_crystal",
        "compress/void_crystal_block",
        "compress/empowered_void_crystal_block",
        "decompress/void_crystal",
        "decompress/void_crystal_shard",
        "decompress/empowered_void_crystal",
        "compress/emeradic_crystal",
        "compress/emeradic_crystal_block",
        "compress/empowered_emeradic_crystal_block",
        "decompress/emeradic_crystal",
        "decompress/emeradic_crystal_shard",
        "decompress/empowered_emeradic_crystal",
        "compress/enori_crystal",
        "compress/enori_crystal_block",
        "compress/empowered_enori_crystal_block",
        "decompress/enori_crystal",
        "decompress/enori_crystal_shard",
        "decompress/empowered_enori_crystal",
    ):
        copy(
            CARRY / f"data/actuallyadditions/recipe/{recipe}.json",
            data / f"recipe/{recipe}.json",
        )
    # The storage-block tags the jar ships for both blocks, and the mod's own
    # `crystal_blocks` tag: the jar names six crystal blocks and, from this
    # slice (the Enori family, the sixth), this package ships all six.
    for namespace, kind, block in (
        ("c", "block", RESTONIA_BLOCK),
        ("c", "item", RESTONIA_BLOCK),
        ("c", "block", EMPOWERED_RESTONIA_BLOCK),
        ("c", "item", EMPOWERED_RESTONIA_BLOCK),
        ("c", "block", PALIS_BLOCK),
        ("c", "item", PALIS_BLOCK),
        ("c", "block", EMPOWERED_PALIS_BLOCK),
        ("c", "item", EMPOWERED_PALIS_BLOCK),
        ("c", "block", DIAMATINE_BLOCK),
        ("c", "item", DIAMATINE_BLOCK),
        ("c", "block", EMPOWERED_DIAMATINE_BLOCK),
        ("c", "item", EMPOWERED_DIAMATINE_BLOCK),
        ("c", "block", VOID_BLOCK),
        ("c", "item", VOID_BLOCK),
        ("c", "block", EMPOWERED_VOID_BLOCK),
        ("c", "item", EMPOWERED_VOID_BLOCK),
        ("c", "block", EMERADIC_BLOCK),
        ("c", "item", EMERADIC_BLOCK),
        ("c", "block", EMPOWERED_EMERADIC_BLOCK),
        ("c", "item", EMPOWERED_EMERADIC_BLOCK),
        ("c", "block", ENORI_BLOCK),
        ("c", "item", ENORI_BLOCK),
        ("c", "block", EMPOWERED_ENORI_BLOCK),
        ("c", "item", EMPOWERED_ENORI_BLOCK),
    ):
        name = block.removesuffix("_crystal_block")
        write(
            OUT / f"data/{namespace}/tags/{kind}/storage_blocks/{name}_crystal.json",
            json.dumps({"values": [f"actuallyadditions:{block}"]}, indent=2) + "\n",
        )
    write(
        data / "tags/item/crystal_blocks.json",
        json.dumps(
            {"values": [f"actuallyadditions:{RESTONIA_BLOCK}", f"actuallyadditions:{PALIS_BLOCK}", f"actuallyadditions:{DIAMATINE_BLOCK}", f"actuallyadditions:{VOID_BLOCK}", f"actuallyadditions:{EMERADIC_BLOCK}", f"actuallyadditions:{ENORI_BLOCK}"]},
            indent=2,
        )
        + "\n",
    )

    # Slices 60-61 (0.2.61-0.2.62): the crystal clusters. `CrystalClusterBlock
    # extends FullyDirectionalBlock`: six `facing` values, its own multi-box
    # shape per facing (`VoxelShapes.CrystalClusterShapes`), light 7,
    # `strength(0.25f, 1.0f)`, `SoundType.AMETHYST_CLUSTER`, no tool
    # requirement, and the loot table's two alternatives (the block itself
    # under silk touch, else 2-8 shards of its colour). The raw carry's
    # declaration guessed `minecraft:carved_pumpkin`, whose facing is
    # horizontal only; this script declares the template the state space
    # really needs (all six facings, the sturdy-face survival, no occlusion).
    # The jar ships no cluster recipe (the caves feature that placed them is
    # retired upstream), so the block is the whole family: one loop, one
    # colour at a time.
    shapes = cluster_shapes()
    for cluster, crystal in (
        (ENORI_CLUSTER, "enori_crystal"),
        (RESTONIA_CLUSTER, "restonia_crystal"),
        (PALIS_CLUSTER, "palis_crystal"),
        (DIAMATINE_CLUSTER, "diamatine_crystal"),
        (VOID_CLUSTER, "void_crystal"),
        (EMERADIC_CLUSTER, "emeradic_crystal"),
    ):
        for source, target in (
            (f"assets/actuallyadditions/blockstates/{cluster}.json", assets / f"blockstates/{cluster}.json"),
            (f"assets/actuallyadditions/items/{cluster}.json", assets / f"items/{cluster}.json"),
            (f"assets/actuallyadditions/models/block/{cluster}.json", assets / f"models/block/{cluster}.json"),
            (f"assets/actuallyadditions/models/item/{cluster}.json", assets / f"models/item/{cluster}.json"),
            # the cluster model's parent and its palette texture
            ("assets/actuallyadditions/models/block/raw_ore_template.json", assets / "models/block/raw_ore_template.json"),
            (f"assets/actuallyadditions/textures/block/models/{crystal}.png", assets / f"textures/block/models/{crystal}.png"),
            (f"data/actuallyadditions/loot_table/blocks/{cluster}.json", data / f"loot_table/blocks/{cluster}.json"),
        ):
            copy(CARRY / source, target)
        write(
            data / f"horizon/block/{cluster}.json",
            json.dumps(
                {
                    "template": "minecraft:amethyst_cluster",
                    "properties": {
                        "hardness": 0.25,
                        "explosion_resistance": 1.0,
                        "light": 7,
                        "sounds": "minecraft:amethyst_cluster",
                        "requires_tool": False,
                        "occludes": False,
                    },
                    "shapes": {"property": "facing", "values": shapes},
                    "item": True,
                },
                indent=2,
            )
            + "\n",
        )


    # Slice 67 (0.2.67): the Energizer and the Enervator, and the single battery.
    # `BlockEnergizer` is one class for both (`defaultPickProps(2.0, 10.0)`,
    # metal sound, no facing), so each jar blockstate is one `""` variant on the
    # furnace template (a block entity); the battery is a plain item with a
    # 200,000 FE / 1,000 transfer item energy capability in the code half. All
    # three own recipes resolve from ids this package ships.
    for charger in (ENERGIZER, ENERVATOR):
        for source, target in (
            (f"assets/actuallyadditions/blockstates/{charger}.json", assets / f"blockstates/{charger}.json"),
            (f"assets/actuallyadditions/items/{charger}.json", assets / f"items/{charger}.json"),
            (f"assets/actuallyadditions/models/block/{charger}.json", assets / f"models/block/{charger}.json"),
            (f"assets/actuallyadditions/models/item/{charger}.json", assets / f"models/item/{charger}.json"),
            (f"assets/actuallyadditions/textures/block/{charger}_side.png", assets / f"textures/block/{charger}_side.png"),
            (f"assets/actuallyadditions/textures/block/{charger}_top.png", assets / f"textures/block/{charger}_top.png"),
            (f"data/actuallyadditions/loot_table/blocks/{charger}.json", data / f"loot_table/blocks/{charger}.json"),
            (f"data/actuallyadditions/recipe/{charger}.json", data / f"recipe/{charger}.json"),
        ):
            copy(CARRY / source, target)
        write(
            data / f"horizon/block/{charger}.json",
            json.dumps(
                {
                    "template": "minecraft:furnace",
                    "properties": {
                        "hardness": 2.0,
                        "explosion_resistance": 10.0,
                        "sounds": "minecraft:iron_block",
                        "requires_tool": True,
                    },
                    "item": True,
                },
                indent=2,
            )
            + "\n",
        )
    for source, target in (
        (f"assets/actuallyadditions/items/{SINGLE_BATTERY}.json", assets / f"items/{SINGLE_BATTERY}.json"),
        (f"assets/actuallyadditions/models/item/{SINGLE_BATTERY}.json", assets / f"models/item/{SINGLE_BATTERY}.json"),
        (f"assets/actuallyadditions/textures/item/{SINGLE_BATTERY}.png", assets / f"textures/item/{SINGLE_BATTERY}.png"),
        (f"data/actuallyadditions/recipe/{SINGLE_BATTERY}.json", data / f"recipe/{SINGLE_BATTERY}.json"),
    ):
        copy(CARRY / source, target)
    write(
        data / f"horizon/item/{SINGLE_BATTERY}.json",
        json.dumps({"template": "minecraft:stick", "max_stack_size": 1}, indent=2) + "\n",
    )

    # Slice 68 (0.2.68): the Battery Box. `BlockBatteryBox` is `defaultPickProps()` with the
    # `VoxelShapes.BATBOX_SHAPE` union and a block entity, so it is the beacon template with
    # the measured boxes as both outline and collision; its craft keyed on the Energizer, the
    # Enervator and the Basic Coil all ship, so the recipe is carried.
    for source, target in (
        (f"assets/actuallyadditions/blockstates/{BATTERY_BOX}.json", assets / f"blockstates/{BATTERY_BOX}.json"),
        (f"assets/actuallyadditions/items/{BATTERY_BOX}.json", assets / f"items/{BATTERY_BOX}.json"),
        (f"assets/actuallyadditions/models/block/{BATTERY_BOX}.json", assets / f"models/block/{BATTERY_BOX}.json"),
        (f"assets/actuallyadditions/models/item/{BATTERY_BOX}.json", assets / f"models/item/{BATTERY_BOX}.json"),
        (f"assets/actuallyadditions/textures/block/{BATTERY_BOX}_side.png", assets / f"textures/block/{BATTERY_BOX}_side.png"),
        (f"assets/actuallyadditions/textures/block/{BATTERY_BOX}_top.png", assets / f"textures/block/{BATTERY_BOX}_top.png"),
        (f"data/actuallyadditions/loot_table/blocks/{BATTERY_BOX}.json", data / f"loot_table/blocks/{BATTERY_BOX}.json"),
        (f"data/actuallyadditions/recipe/{BATTERY_BOX}.json", data / f"recipe/{BATTERY_BOX}.json"),
    ):
        copy(CARRY / source, target)
    shape = [[edge / 16 for edge in box] for box in BATTERY_BOX_SHAPE_PX]
    write(
        data / f"horizon/block/{BATTERY_BOX}.json",
        json.dumps(
            {
                "template": "minecraft:beacon",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "light": 0,
                    "requires_tool": True,
                    "sounds": "minecraft:iron_block",
                    "occludes": False,
                },
                "shapes": {"default": shape},
                "collision_shapes": {"default": shape},
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # Slice 76 (0.2.76): the Shock Suppressor. `BlockShockSuppressor` is
    # `defaultPickProps(20F, 2000F)` (stone copy, hardness 20 / resistance 2000, stone
    # sound, pickaxe) with the `VoxelShapes.SUPPRESSOR_SHAPE` union and a block entity,
    # so it is the beacon template with the best 16-box subset declared and
    # `shapes_from_block_entity` (the block entity publishes the exact 22-box union).
    # Its craft keys on `#c:obsidians`, `empowered_void_crystal` and `advanced_coil`,
    # all shipped, so the recipe is carried.
    for source, target in (
        (f"assets/actuallyadditions/blockstates/{SHOCK_SUPPRESSOR}.json", assets / f"blockstates/{SHOCK_SUPPRESSOR}.json"),
        (f"assets/actuallyadditions/items/{SHOCK_SUPPRESSOR}.json", assets / f"items/{SHOCK_SUPPRESSOR}.json"),
        (f"assets/actuallyadditions/models/block/{SHOCK_SUPPRESSOR}.json", assets / f"models/block/{SHOCK_SUPPRESSOR}.json"),
        (f"assets/actuallyadditions/models/item/{SHOCK_SUPPRESSOR}.json", assets / f"models/item/{SHOCK_SUPPRESSOR}.json"),
        (f"assets/actuallyadditions/textures/block/shock_absorber_springs.png", assets / "textures/block/shock_absorber_springs.png"),
        (f"data/actuallyadditions/loot_table/blocks/{SHOCK_SUPPRESSOR}.json", data / f"loot_table/blocks/{SHOCK_SUPPRESSOR}.json"),
        (f"data/actuallyadditions/recipe/{SHOCK_SUPPRESSOR}.json", data / f"recipe/{SHOCK_SUPPRESSOR}.json"),
    ):
        copy(CARRY / source, target)
    shape = [[edge / 16 for edge in box] for box in SHOCK_DECL_SHAPE_PX]
    write(
        data / f"horizon/block/{SHOCK_SUPPRESSOR}.json",
        json.dumps(
            {
                "template": "minecraft:beacon",
                "properties": {
                    "hardness": 20.0,
                    "explosion_resistance": 2000.0,
                    "light": 0,
                    "requires_tool": True,
                    "sounds": "minecraft:stone",
                    "occludes": False,
                },
                "shapes": {"default": shape},
                "collision_shapes": {"default": shape},
                "shapes_from_block_entity": True,
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # Slice 77 (0.2.77): the Heat Collector. `BlockHeatCollector` is
    # `defaultPickProps(2.5F, 10.0F)` (stone copy, hardness 2.5 / resistance 10, stone
    # sound, pickaxe) with the `VoxelShapes.HEAT_COLLECTOR_SHAPE` union and a block entity,
    # so it is the beacon template with the best 16-box subset declared and
    # `shapes_from_block_entity` (the block entity publishes the exact 38-box union).
    # Its craft keys on `minecraft:iron_bars`, `minecraft:repeater`,
    # `actuallyadditions:advanced_coil`, `actuallyadditions:enori_crystal` and
    # `actuallyadditions:iron_casing`, all shipped, so the recipe is carried.
    for source, target in (
        (f"assets/actuallyadditions/blockstates/{HEAT_COLLECTOR}.json", assets / f"blockstates/{HEAT_COLLECTOR}.json"),
        (f"assets/actuallyadditions/items/{HEAT_COLLECTOR}.json", assets / f"items/{HEAT_COLLECTOR}.json"),
        (f"assets/actuallyadditions/models/block/{HEAT_COLLECTOR}.json", assets / f"models/block/{HEAT_COLLECTOR}.json"),
        (f"assets/actuallyadditions/models/item/{HEAT_COLLECTOR}.json", assets / f"models/item/{HEAT_COLLECTOR}.json"),
        (f"assets/actuallyadditions/textures/block/{HEAT_COLLECTOR}_side.png", assets / f"textures/block/{HEAT_COLLECTOR}_side.png"),
        (f"assets/actuallyadditions/textures/block/{HEAT_COLLECTOR}_glow_animated.png", assets / f"textures/block/{HEAT_COLLECTOR}_glow_animated.png"),
        (f"assets/actuallyadditions/textures/block/{HEAT_COLLECTOR}_glow_animated.png.mcmeta", assets / f"textures/block/{HEAT_COLLECTOR}_glow_animated.png.mcmeta"),
        (f"data/actuallyadditions/loot_table/blocks/{HEAT_COLLECTOR}.json", data / f"loot_table/blocks/{HEAT_COLLECTOR}.json"),
        (f"data/actuallyadditions/recipe/{HEAT_COLLECTOR}.json", data / f"recipe/{HEAT_COLLECTOR}.json"),
    ):
        copy(CARRY / source, target)
    shape = [[edge / 16 for edge in box] for box in HEAT_DECL_SHAPE_PX]
    write(
        data / f"horizon/block/{HEAT_COLLECTOR}.json",
        json.dumps(
            {
                "template": "minecraft:beacon",
                "properties": {
                    "hardness": 2.5,
                    "explosion_resistance": 10.0,
                    "light": 0,
                    "requires_tool": True,
                    "sounds": "minecraft:stone",
                    "occludes": False,
                },
                "shapes": {"default": shape},
                "collision_shapes": {"default": shape},
                "shapes_from_block_entity": True,
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # Slice 78 (0.2.78): the Leaf Generator. `BlockLeafGenerator` is
    # `Properties.of().mapColor(METAL).strength(5.0F, 10.0F).sound(METAL)` with
    # HORIZONTAL_FACING only (no `lit`, no requiresCorrectToolForDrops; it is in
    # `mineable/pickaxe`), so it is declared on the furnace template with the jar's
    # blockstate patched to bind both `lit` values per facing, as for the Vertical Digger.
    # Its loot copies the unregistered `actuallyadditions:energy` component upstream; the port
    # carries the buffer on the dropped item in code (`support::on_block_drops`), so the
    # modifier is stripped. Its craft (`CIC/ELE/CAC`) resolves from ids this package ships.
    for source, target in (
        (f"assets/actuallyadditions/blockstates/{LEAF_GENERATOR}.json", assets / f"blockstates/{LEAF_GENERATOR}.json"),
        (f"assets/actuallyadditions/items/{LEAF_GENERATOR}.json", assets / f"items/{LEAF_GENERATOR}.json"),
        (f"assets/actuallyadditions/models/block/{LEAF_GENERATOR}.json", assets / f"models/block/{LEAF_GENERATOR}.json"),
        (f"assets/actuallyadditions/models/item/{LEAF_GENERATOR}.json", assets / f"models/item/{LEAF_GENERATOR}.json"),
        ("assets/actuallyadditions/textures/block/leaf_gen_front.png", assets / "textures/block/leaf_gen_front.png"),
        ("assets/actuallyadditions/textures/block/leaf_gen_animated.png", assets / "textures/block/leaf_gen_animated.png"),
        ("assets/actuallyadditions/textures/block/leaf_gen_animated.png.mcmeta", assets / "textures/block/leaf_gen_animated.png.mcmeta"),
        (f"data/actuallyadditions/recipe/{LEAF_GENERATOR}.json", data / f"recipe/{LEAF_GENERATOR}.json"),
        (f"data/actuallyadditions/advancement/craft_{LEAF_GENERATOR}.json", data / f"advancement/craft_{LEAF_GENERATOR}.json"),
    ):
        copy(CARRY / source, target)
    table = json.loads(
        (CARRY / f"data/actuallyadditions/loot_table/blocks/{LEAF_GENERATOR}.json").read_text()
    )
    for pool in table.get("pools", []):
        pool.pop("modifier", None)
        for entry in pool.get("entries", []):
            functions = [
                fn
                for fn in entry.get("functions", [])
                if fn.get("function") != "minecraft:copy_components"
            ]
            if functions:
                entry["functions"] = functions
            else:
                entry.pop("functions", None)
    write(
        data / f"loot_table/blocks/{LEAF_GENERATOR}.json",
        json.dumps(table, indent=2) + "\n",
    )
    write(
        data / f"horizon/block/{LEAF_GENERATOR}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 5.0,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": False,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    leaf_blockstate = json.loads((assets / f"blockstates/{LEAF_GENERATOR}.json").read_text())
    leaf_variants = leaf_blockstate["variants"]
    for facing, model in list(leaf_variants.items()):
        leaf_variants[f"{facing},lit=false"] = model
        leaf_variants[f"{facing},lit=true"] = model
        del leaf_variants[facing]
    write(
        assets / f"blockstates/{LEAF_GENERATOR}.json",
        json.dumps(leaf_blockstate, indent=2) + "\n",
    )

    # Slice 79 (0.2.79): the Bio Reactor. `BlockBioReactor` is
    # `defaultPickProps(2.0F, 10.0F).sound(SoundType.METAL)` (stone copy: hardness 2.0,
    # resistance 10, metal sound, requiresCorrectToolForDrops, pickaxe), so it is declared on
    # the furnace template with the jar's blockstate patched to bind both `lit` values per
    # facing. Its loot table drops only the block (upstream's `dropSelf`, no energy component
    # and no `dropKeepEnergy`), so nothing is stripped. Its craft (`EIE/ESE/EIE`) resolves from
    # ids this package ships (`#minecraft:saplings` is vanilla).
    for source, target in (
        (f"assets/actuallyadditions/blockstates/{BIO_REACTOR}.json", assets / f"blockstates/{BIO_REACTOR}.json"),
        (f"assets/actuallyadditions/items/{BIO_REACTOR}.json", assets / f"items/{BIO_REACTOR}.json"),
        (f"assets/actuallyadditions/models/block/{BIO_REACTOR}.json", assets / f"models/block/{BIO_REACTOR}.json"),
        (f"assets/actuallyadditions/models/item/{BIO_REACTOR}.json", assets / f"models/item/{BIO_REACTOR}.json"),
        ("assets/actuallyadditions/textures/block/bioreactor_front.png", assets / "textures/block/bioreactor_front.png"),
        ("assets/actuallyadditions/textures/block/bioreactor_side.png", assets / "textures/block/bioreactor_side.png"),
        ("assets/actuallyadditions/textures/block/bioreactor_top_animation.png", assets / "textures/block/bioreactor_top_animation.png"),
        ("assets/actuallyadditions/textures/block/bioreactor_top_animation.png.mcmeta", assets / "textures/block/bioreactor_top_animation.png.mcmeta"),
        (f"data/actuallyadditions/recipe/{BIO_REACTOR}.json", data / f"recipe/{BIO_REACTOR}.json"),
        (f"data/actuallyadditions/loot_table/blocks/{BIO_REACTOR}.json", data / f"loot_table/blocks/{BIO_REACTOR}.json"),
    ):
        copy(CARRY / source, target)
    write(
        data / f"horizon/block/{BIO_REACTOR}.json",
        json.dumps(
            {
                "template": "minecraft:furnace",
                "properties": {
                    "hardness": 2.0,
                    "explosion_resistance": 10.0,
                    "sounds": "minecraft:iron_block",
                    "requires_tool": True,
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    bio_blockstate = json.loads((assets / f"blockstates/{BIO_REACTOR}.json").read_text())
    bio_variants = bio_blockstate["variants"]
    for facing, model in list(bio_variants.items()):
        bio_variants[f"{facing},lit=false"] = model
        bio_variants[f"{facing},lit=true"] = model
        del bio_variants[facing]
    write(
        assets / f"blockstates/{BIO_REACTOR}.json",
        json.dumps(bio_blockstate, indent=2) + "\n",
    )

    # Slice 80 (0.2.80): the Firework Box. `BlockFireworkBox` is `ActuallyBlocks.defaultPickProps()`
    # (stone copy: hardness 1.5, resistance 10, stone sound, requiresCorrectToolForDrops, pickaxe)
    # with `VoxelShapes.FIREWORKS_BOX_SHAPE` and a block entity, so it is the beacon template with
    # the 16-box subset declared and `shapes_from_block_entity` (the block entity publishes the
    # exact 22-box union). Its loot table drops only the block (plain `AABlockItem`, no energy
    # component), and its craft (`GFG/SAS/CCC`) resolves from ids this package ships or vanilla
    # has, with the `c:gunpowders` convention tag declared below like `c:obsidians`.
    for source, target in (
        (f"assets/actuallyadditions/blockstates/{FIREWORK_BOX}.json", assets / f"blockstates/{FIREWORK_BOX}.json"),
        (f"assets/actuallyadditions/items/{FIREWORK_BOX}.json", assets / f"items/{FIREWORK_BOX}.json"),
        (f"assets/actuallyadditions/models/block/{FIREWORK_BOX}.json", assets / f"models/block/{FIREWORK_BOX}.json"),
        (f"assets/actuallyadditions/models/item/{FIREWORK_BOX}.json", assets / f"models/item/{FIREWORK_BOX}.json"),
        ("assets/actuallyadditions/textures/block/firework_box_side.png", assets / "textures/block/firework_box_side.png"),
        ("assets/actuallyadditions/textures/block/firework_box_top.png", assets / "textures/block/firework_box_top.png"),
        (f"data/actuallyadditions/loot_table/blocks/{FIREWORK_BOX}.json", data / f"loot_table/blocks/{FIREWORK_BOX}.json"),
        (f"data/actuallyadditions/recipe/{FIREWORK_BOX}.json", data / f"recipe/{FIREWORK_BOX}.json"),
    ):
        copy(CARRY / source, target)
    shape = [[edge / 16 for edge in box] for box in FIREWORK_DECL_SHAPE_PX]
    write(
        data / f"horizon/block/{FIREWORK_BOX}.json",
        json.dumps(
            {
                "template": "minecraft:beacon",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "light": 0,
                    "requires_tool": True,
                    "sounds": "minecraft:stone",
                    "occludes": False,
                },
                "shapes": {"default": shape},
                "collision_shapes": {"default": shape},
                "shapes_from_block_entity": True,
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )

    # Slice 81 (0.2.81): the Lamp Controller and the sixteen colored lamps.
    # `BlockColoredLamp` is `Properties.of().mapColor(MapColor.NONE).instrument(NoteBlockInstrument
    # .HAT).strength(0.5F, 3.0F)` with one `lit` boolean (light 15 when lit, 0 dark), so each lamp
    # is the stone template with those numbers and `state_light`/`state_properties` declared; the
    # jar's blockstates bind `lit=false`/`lit=true` to the carried lamp / lamp_on models.
    # `BlockLampController` is a six-facing `FullyDirectionalBlock` on `defaultPickProps()` (stone
    # copy 1.5/10, stone sound, pickaxe), so it is the end rod template with the default facing
    # north, a full-cube shape on every facing (upstream's `getShape` override is commented out, so
    # the default cube stands) and `default_state`. Their loot tables drop the blocks themselves.
    # The jar's `actuallyadditions:color_change` recipes are not carried: the package registers no
    # such recipe type, and the right-click dye recolour is the in-world colour change.
    for color in LAMP_COLORS:
        lamp = f"lamp_{color}"
        for source, target in (
            (f"assets/actuallyadditions/blockstates/{lamp}.json", assets / f"blockstates/{lamp}.json"),
            (f"assets/actuallyadditions/items/{lamp}.json", assets / f"items/{lamp}.json"),
            (f"assets/actuallyadditions/models/block/{lamp}.json", assets / f"models/block/{lamp}.json"),
            (f"assets/actuallyadditions/models/block/{lamp}_on.json", assets / f"models/block/{lamp}_on.json"),
            (f"assets/actuallyadditions/models/item/{lamp}.json", assets / f"models/item/{lamp}.json"),
            (f"assets/actuallyadditions/textures/block/{lamp}.png", assets / f"textures/block/{lamp}.png"),
            (f"assets/actuallyadditions/textures/block/{lamp}_on.png", assets / f"textures/block/{lamp}_on.png"),
            (f"data/actuallyadditions/loot_table/blocks/{lamp}.json", data / f"loot_table/blocks/{lamp}.json"),
            (f"data/actuallyadditions/recipe/{lamp}.json", data / f"recipe/{lamp}.json"),
        ):
            copy(CARRY / source, target)
        write(
            data / f"horizon/block/{lamp}.json",
            json.dumps(
                {
                    "template": "minecraft:stone",
                    "properties": {
                        "hardness": 0.5,
                        "explosion_resistance": 3.0,
                        "light": 0,
                        "requires_tool": False,
                        "map_color": 0,
                        "instrument": "HAT",
                    },
                    "state_light": {
                        "properties": ["lit"],
                        "values": {"true": 15},
                        "default": 0,
                    },
                    "state_properties": {"lit": {"type": "boolean"}},
                    "default_state": {"lit": "false"},
                    "item": True,
                },
                indent=2,
            )
            + "\n",
        )
    for source, target in (
        (f"assets/actuallyadditions/blockstates/{LAMP_CONTROLLER}.json", assets / f"blockstates/{LAMP_CONTROLLER}.json"),
        (f"assets/actuallyadditions/items/{LAMP_CONTROLLER}.json", assets / f"items/{LAMP_CONTROLLER}.json"),
        (f"assets/actuallyadditions/models/block/{LAMP_CONTROLLER}.json", assets / f"models/block/{LAMP_CONTROLLER}.json"),
        (f"assets/actuallyadditions/models/item/{LAMP_CONTROLLER}.json", assets / f"models/item/{LAMP_CONTROLLER}.json"),
        ("assets/actuallyadditions/textures/block/lamp_controller_front.png", assets / "textures/block/lamp_controller_front.png"),
        ("assets/actuallyadditions/textures/block/lamp_controller_side.png", assets / "textures/block/lamp_controller_side.png"),
        (f"data/actuallyadditions/loot_table/blocks/{LAMP_CONTROLLER}.json", data / f"loot_table/blocks/{LAMP_CONTROLLER}.json"),
        (f"data/actuallyadditions/recipe/{LAMP_CONTROLLER}.json", data / f"recipe/{LAMP_CONTROLLER}.json"),
    ):
        copy(CARRY / source, target)
    write(
        data / f"horizon/block/{LAMP_CONTROLLER}.json",
        json.dumps(
            {
                "template": "minecraft:end_rod",
                "properties": {
                    "hardness": 1.5,
                    "explosion_resistance": 10.0,
                    "light": 0,
                    "requires_tool": True,
                    "sounds": "minecraft:stone",
                },
                "default_state": {"facing": "north"},
                "shapes": {
                    "property": "facing",
                    "values": {
                        facing: [[0, 0, 0, 1, 1, 1]]
                        for facing in ("down", "up", "north", "south", "west", "east")
                    },
                },
                "item": True,
            },
            indent=2,
        )
        + "\n",
    )
    copy(
        CARRY / "data/actuallyadditions/tags/item/lamps.json",
        data / "tags/item/lamps.json",
    )

    # Slice 69 (0.2.69): the Energy Laser Relay network. The three energy tiers share one
    # block class and one model/texture; the raw carry guessed `minecraft:carved_pumpkin`
    # (horizontal facing only), so each declaration is the end rod template (six facings,
    # as the Atomic Reconstructor's) with the measured union rotated per facing. The wrench
    # is the link tool; its craft and the three relay crafts key on ids this package ships
    # (advanced_coil, the crystals, obsidian and redstone-block convention tags).
    shapes = relay_shapes()
    for relay in (LASER_RELAY, LASER_RELAY_ADVANCED, LASER_RELAY_EXTREME):
        for source, target in (
            (f"assets/actuallyadditions/blockstates/{relay}.json", assets / f"blockstates/{relay}.json"),
            (f"assets/actuallyadditions/items/{relay}.json", assets / f"items/{relay}.json"),
            (f"assets/actuallyadditions/models/block/{relay}.json", assets / f"models/block/{relay}.json"),
            (f"assets/actuallyadditions/models/item/{relay}.json", assets / f"models/item/{relay}.json"),
            (f"data/actuallyadditions/loot_table/blocks/{relay}.json", data / f"loot_table/blocks/{relay}.json"),
            (f"data/actuallyadditions/recipe/{relay}.json", data / f"recipe/{relay}.json"),
        ):
            copy(CARRY / source, target)
        write(
            data / f"horizon/block/{relay}.json",
            json.dumps(
                {
                    "template": "minecraft:end_rod",
                    "properties": {
                        "hardness": 1.5,
                        "explosion_resistance": 10.0,
                        "light": 0,
                        "requires_tool": True,
                        "sounds": "minecraft:stone",
                    },
                    "shapes": {"property": "facing", "values": shapes},
                    "shapes_from_block_entity": True,
                    "item": True,
                },
                indent=2,
            )
            + "\n",
        )
    copy(
        CARRY / "assets/actuallyadditions/textures/block/models/laser_relay.png",
        assets / "textures/block/models/laser_relay.png",
    )
    # The item relays share the energy relays' shape and texture; their block entities hold
    # an item-handler network instead of an FE buffer. The basic relay's own recipe is a laser
    # conversion of the fluid relay, so only the advanced relay's shapeless
    # craft (item relay + advanced coil + black quartz) is carried. The fluid relay (0.2.73)
    # is the third LaserType and the same block class: its assets and declaration ride this
    # loop, and its only source, the laser conversion from an energy relay, is carried with
    # the laser recipes.
    for relay in (LASER_RELAY_ITEM, LASER_RELAY_ITEM_ADVANCED, LASER_RELAY_FLUIDS):
        for source, target in (
            (f"assets/actuallyadditions/blockstates/{relay}.json", assets / f"blockstates/{relay}.json"),
            (f"assets/actuallyadditions/items/{relay}.json", assets / f"items/{relay}.json"),
            (f"assets/actuallyadditions/models/block/{relay}.json", assets / f"models/block/{relay}.json"),
            (f"assets/actuallyadditions/models/item/{relay}.json", assets / f"models/item/{relay}.json"),
            (f"data/actuallyadditions/loot_table/blocks/{relay}.json", data / f"loot_table/blocks/{relay}.json"),
        ):
            copy(CARRY / source, target)
        write(
            data / f"horizon/block/{relay}.json",
            json.dumps(
                {
                    "template": "minecraft:end_rod",
                    "properties": {
                        "hardness": 1.5,
                        "explosion_resistance": 10.0,
                        "light": 0,
                        "requires_tool": True,
                        "sounds": "minecraft:stone",
                    },
                    "shapes": {"property": "facing", "values": shapes},
                    "shapes_from_block_entity": True,
                    "item": True,
                },
                indent=2,
            )
            + "\n",
        )
    copy(
        CARRY / f"data/actuallyadditions/recipe/{LASER_RELAY_ITEM_ADVANCED}.json",
        data / f"recipe/{LASER_RELAY_ITEM_ADVANCED}.json",
    )
    for source, target in (
        (f"assets/actuallyadditions/items/{LASER_WRENCH}.json", assets / f"items/{LASER_WRENCH}.json"),
        (f"assets/actuallyadditions/models/item/{LASER_WRENCH}.json", assets / f"models/item/{LASER_WRENCH}.json"),
        (f"assets/actuallyadditions/textures/item/{LASER_WRENCH}.png", assets / f"textures/item/{LASER_WRENCH}.png"),
        (f"data/actuallyadditions/recipe/{LASER_WRENCH}.json", data / f"recipe/{LASER_WRENCH}.json"),
    ):
        copy(CARRY / source, target)
    write(
        data / f"horizon/item/{LASER_WRENCH}.json",
        json.dumps({"template": "minecraft:stick", "max_stack_size": 1}, indent=2) + "\n",
    )
    # Slice 70 (0.2.70): the range upgrade, the one item the relay's slot reads. A plain
    # stacking item (`ItemLaserRelayUpgrade`, no behaviour of its own) whose recipe keys on
    # the Restonia crystal, the Advanced Coil and a compass.
    for source, target in (
        (f"assets/actuallyadditions/items/{LASER_UPGRADE_RANGE}.json", assets / f"items/{LASER_UPGRADE_RANGE}.json"),
        (f"assets/actuallyadditions/models/item/{LASER_UPGRADE_RANGE}.json", assets / f"models/item/{LASER_UPGRADE_RANGE}.json"),
        (f"assets/actuallyadditions/textures/item/{LASER_UPGRADE_RANGE}.png", assets / f"textures/item/{LASER_UPGRADE_RANGE}.png"),
        (f"data/actuallyadditions/recipe/{LASER_UPGRADE_RANGE}.json", data / f"recipe/{LASER_UPGRADE_RANGE}.json"),
    ):
        copy(CARRY / source, target)
    write(
        data / f"horizon/item/{LASER_UPGRADE_RANGE}.json",
        json.dumps({"template": "minecraft:stick"}, indent=2) + "\n",
    )
    # Two NeoForge convention tags the Relay's recipe keys on; 26.3 ships no `c:` namespace.
    write(
        OUT / "data/c/tags/item/obsidians.json",
        json.dumps({"values": ["minecraft:obsidian", "minecraft:crying_obsidian"]}, indent=2) + "\n",
    )
    # Slice 80 (0.2.80): the Firework Box's recipe keys on `#c:gunpowders`; NeoForge's generated
    # list is gunpowder, and 26.3 ships no `c:` namespace files, so the package declares it.
    write(
        OUT / "data/c/tags/item/gunpowders.json",
        json.dumps({"values": ["minecraft:gunpowder"]}, indent=2) + "\n",
    )
    write(
        OUT / "data/c/tags/item/storage_blocks/redstone.json",
        json.dumps({"values": ["minecraft:redstone_block"]}, indent=2) + "\n",
    )

    # Upstream's creative tab is code; one tab for the slice, with the two
    # crafting-chain pieces the machine recipes are made of.
    write(
        data / "horizon/creative_tab/machines.json",
        json.dumps(
            {
                "title": "itemGroup.actuallyadditions.machines",
                "icon": "actuallyadditions:coal_generator",
                "items": [f"actuallyadditions:{b}" for b in BLOCKS + (DOUBLE_CRUSHER, POWERED_FURNACE, CANOLA_PRESS, CASING, ORE)] + [f"actuallyadditions:{GEM}"] + [f"actuallyadditions:{i}" for i in ITEMS] + [f"actuallyadditions:{CANOLA}", "actuallyadditions:canola_seeds", "actuallyadditions:flax_seeds", "actuallyadditions:rice", "actuallyadditions:rice_seeds", "actuallyadditions:rice_dough", "actuallyadditions:rice_slimeball"] + [f"actuallyadditions:{COFFEE_MACHINE}", f"actuallyadditions:{COFFEE_BEANS}", f"actuallyadditions:{COFFEE_CUP}", f"actuallyadditions:{EMPTY_CUP}", f"actuallyadditions:{FERMENTING_BARREL}"] + [f"actuallyadditions:{RECONSTRUCTOR}", f"actuallyadditions:{CRYSTAL}"] + [f"actuallyadditions:{i}" for i in LENS_ITEMS] + [f"actuallyadditions:{MINER_LENS}", f"actuallyadditions:{KILLER_LENS}", f"actuallyadditions:{DISENCHANT_LENS}"] + [f"actuallyadditions:{OIL_GENERATOR}"] + [f"actuallyadditions:{FLUID_COLLECTOR}", f"actuallyadditions:{FLUID_PLACER}"] + [f"actuallyadditions:{LAVA_FACTORY_CONTROLLER}", f"actuallyadditions:{LAVA_FACTORY_CASING}"] + [f"actuallyadditions:{XP_SOLIDIFIER}", f"actuallyadditions:{SOLIDIFIED_EXPERIENCE}"] + [f"actuallyadditions:{BREAKER}", f"actuallyadditions:{PLACER}", f"actuallyadditions:{LONG_RANGE_BREAKER}", f"actuallyadditions:{RANGED_COLLECTOR}", f"actuallyadditions:{VERTICAL_DIGGER}", f"actuallyadditions:{DROPPER}"] + [f"actuallyadditions:{FEEDER}"] + [f"actuallyadditions:{ITEM_INTERFACE}", f"actuallyadditions:{HOPPING_ITEM_INTERFACE}"] + [f"actuallyadditions:{PLAYER_INTERFACE}"] + [f"actuallyadditions:{PHANTOM_ITEMFACE}", f"actuallyadditions:{PHANTOM_BOOSTER}", f"actuallyadditions:{PHANTOM_CONNECTOR}"] + [f"actuallyadditions:{DISPLAY_STAND}", f"actuallyadditions:{ENORI}", f"actuallyadditions:{ADVANCED_COIL}", f"actuallyadditions:{EMPOWERED_ENORI}", f"actuallyadditions:{DIAMATINE}", f"actuallyadditions:{EMPOWERED_DIAMATINE}", f"actuallyadditions:{PALIS}", f"actuallyadditions:{EMPOWERED_PALIS}", f"actuallyadditions:{EMERADIC}", f"actuallyadditions:{EMPOWERED_EMERADIC}", f"actuallyadditions:{VOID}", f"actuallyadditions:{EMPOWERED_VOID}"] + [f"actuallyadditions:{RESTONIA_BLOCK}", f"actuallyadditions:{EMPOWERED_RESTONIA_BLOCK}", f"actuallyadditions:{RESTONIA_SHARD}", f"actuallyadditions:{PALIS_BLOCK}", f"actuallyadditions:{EMPOWERED_PALIS_BLOCK}", f"actuallyadditions:{PALIS_SHARD}", f"actuallyadditions:{DIAMATINE_BLOCK}", f"actuallyadditions:{EMPOWERED_DIAMATINE_BLOCK}", f"actuallyadditions:{DIAMATINE_SHARD}", f"actuallyadditions:{VOID_BLOCK}", f"actuallyadditions:{EMPOWERED_VOID_BLOCK}", f"actuallyadditions:{VOID_SHARD}", f"actuallyadditions:{EMERADIC_BLOCK}", f"actuallyadditions:{EMPOWERED_EMERADIC_BLOCK}", f"actuallyadditions:{EMERADIC_SHARD}", f"actuallyadditions:{ENORI_BLOCK}", f"actuallyadditions:{EMPOWERED_ENORI_BLOCK}", f"actuallyadditions:{ENORI_SHARD}", f"actuallyadditions:{ENORI_CLUSTER}", f"actuallyadditions:{RESTONIA_CLUSTER}", f"actuallyadditions:{PALIS_CLUSTER}", f"actuallyadditions:{DIAMATINE_CLUSTER}", f"actuallyadditions:{VOID_CLUSTER}", f"actuallyadditions:{EMERADIC_CLUSTER}"],
            },
            indent=2,
        )
        + "\n",
    )

    # The Energizer, the Enervator and the battery join the tab (slice 67); the Battery Box
    # joins it too (slice 68), and the three relays and the wrench (slice 69).
    tab_path = data / "horizon/creative_tab/machines.json"
    tab = json.loads(tab_path.read_text())
    tab["items"].extend(
        [
            f"actuallyadditions:{ENERGIZER}",
            f"actuallyadditions:{ENERVATOR}",
            f"actuallyadditions:{SINGLE_BATTERY}",
            f"actuallyadditions:{BATTERY_BOX}",
            f"actuallyadditions:{LASER_RELAY}",
            f"actuallyadditions:{LASER_RELAY_ADVANCED}",
            f"actuallyadditions:{LASER_RELAY_EXTREME}",
            f"actuallyadditions:{LASER_RELAY_ITEM}",
            f"actuallyadditions:{LASER_RELAY_ITEM_ADVANCED}",
            f"actuallyadditions:{LASER_RELAY_FLUIDS}",
            f"actuallyadditions:{LASER_WRENCH}",
            f"actuallyadditions:{LASER_UPGRADE_RANGE}",
            f"actuallyadditions:{SHOCK_SUPPRESSOR}",
            f"actuallyadditions:{HEAT_COLLECTOR}",
            f"actuallyadditions:{LEAF_GENERATOR}",
            f"actuallyadditions:{BIO_REACTOR}",
            f"actuallyadditions:{FIREWORK_BOX}",
            f"actuallyadditions:{LAMP_CONTROLLER}",
            *(f"actuallyadditions:lamp_{color}" for color in LAMP_COLORS),
        ]
    )
    write(tab_path, json.dumps(tab, indent=2) + "\n")

    # The full upstream language file, plus the tab title and the tooltip key.
    lang = json.loads((CARRY / "assets/actuallyadditions/lang/en_us.json").read_text())
    lang["itemGroup.actuallyadditions.machines"] = "Actually Additions: Machines"
    write(assets / "lang/en_us.json", json.dumps(lang, indent=2, sort_keys=True) + "\n")

    # 26.3 renamed the loot condition `minecraft:block_state_property` to
    # `minecraft:match_block` (the pin's runtime still matches both, but its
    # data-pack registry knows only the new id and refuses a table naming the
    # old one). The carry kept the 1.21.1 name in the four crop tables, so the
    # integrated server refused the whole data pack at load; upgrade every
    # carried loot table here, idempotently.
    for loot in sorted((data / "loot_table").rglob("*.json")):
        text = loot.read_text()
        upgraded = text.replace(
            '"minecraft:block_state_property"', '"minecraft:match_block"'
        )
        if upgraded != text:
            loot.write_text(upgraded)

    # The two own-painted textures (0.2.75 texture compliance) are deterministic
    # replacements for the jar's Mojang-derived black_quartz_ore and oil_generator
    # top animation; gen_textures.py --check verifies the tree matches.
    gen_textures.write_all()

    print(f"assembled {OUT}")


if __name__ == "__main__":
    main()
