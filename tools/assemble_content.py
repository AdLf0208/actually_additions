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

Run from the campaign root; it writes `assets/` and `data/` at the package root (the SDK
layout — there is no `content/` folder any more, and the root `horizon-mod.toml` is the only
manifest):

    python3 ports/actuallyadditions/tools/assemble_content.py
"""
from __future__ import annotations

import json
import shutil
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
CARRY = ROOT / "ports/_shared/carry-work/actuallyadditions/carry"
OUT = ROOT / "ports/actuallyadditions"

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
# Slice 5 carried the three recipes whose terms this package resolves *for a block*; slice 6
# (0.2.7) adds the two whose terms only ever match a dropped item (`leather ← rotten flesh`,
# `prismarine_shard ← quartz`), now that the beam's item half converts item entities. The other
# seventeen name items or blocks this package does not ship (the other crystals and their blocks,
# the lenses, the relays, the ethetic blocks, the canola seed).
LASER_RECIPES = (
    "crystalize_restonia_crystal",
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
        "oil_generator_top_animation.png",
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
                        ITEM_INTERFACE,
                        HOPPING_ITEM_INTERFACE,
                        PLAYER_INTERFACE,
                        PHANTOM_ITEMFACE,
                        PHANTOM_BOOSTER,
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
    copy(
        CARRY / f"assets/actuallyadditions/models/block/{ORE}.json",
        assets / f"models/block/{ORE}.json",
    )
    for model in (f"models/item/{ORE}.json", f"models/item/{GEM}.json"):
        copy(CARRY / f"assets/actuallyadditions/{model}", assets / model)
    copy(
        CARRY / f"assets/actuallyadditions/items/{GEM}.json",
        assets / f"items/{GEM}.json",
    )
    copy(
        CARRY / f"assets/actuallyadditions/textures/block/{ORE}.png",
        assets / f"textures/block/{ORE}.png",
    )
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
    for feature in ("configured_feature", "placed_feature"):
        copy(
            CARRY / f"data/actuallyadditions/worldgen/{feature}/ore_black_quartz.json",
            data / f"worldgen/{feature}/ore_black_quartz.json",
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

    # Upstream's creative tab is code; one tab for the slice, with the two
    # crafting-chain pieces the machine recipes are made of.
    write(
        data / "horizon/creative_tab/machines.json",
        json.dumps(
            {
                "title": "itemGroup.actuallyadditions.machines",
                "icon": "actuallyadditions:coal_generator",
                "items": [f"actuallyadditions:{b}" for b in BLOCKS + (DOUBLE_CRUSHER, POWERED_FURNACE, CANOLA_PRESS, CASING, ORE)] + [f"actuallyadditions:{GEM}"] + [f"actuallyadditions:{i}" for i in ITEMS] + [f"actuallyadditions:{CANOLA}"] + [f"actuallyadditions:{COFFEE_MACHINE}", f"actuallyadditions:{COFFEE_BEANS}", f"actuallyadditions:{COFFEE_CUP}", f"actuallyadditions:{EMPTY_CUP}", f"actuallyadditions:{FERMENTING_BARREL}"] + [f"actuallyadditions:{RECONSTRUCTOR}", f"actuallyadditions:{CRYSTAL}"] + [f"actuallyadditions:{i}" for i in LENS_ITEMS] + [f"actuallyadditions:{MINER_LENS}", f"actuallyadditions:{KILLER_LENS}", f"actuallyadditions:{DISENCHANT_LENS}"] + [f"actuallyadditions:{OIL_GENERATOR}"] + [f"actuallyadditions:{FLUID_COLLECTOR}", f"actuallyadditions:{FLUID_PLACER}"] + [f"actuallyadditions:{LAVA_FACTORY_CONTROLLER}", f"actuallyadditions:{LAVA_FACTORY_CASING}"] + [f"actuallyadditions:{XP_SOLIDIFIER}", f"actuallyadditions:{SOLIDIFIED_EXPERIENCE}"] + [f"actuallyadditions:{BREAKER}", f"actuallyadditions:{PLACER}", f"actuallyadditions:{LONG_RANGE_BREAKER}", f"actuallyadditions:{RANGED_COLLECTOR}", f"actuallyadditions:{VERTICAL_DIGGER}", f"actuallyadditions:{DROPPER}"] + [f"actuallyadditions:{FEEDER}"] + [f"actuallyadditions:{ITEM_INTERFACE}", f"actuallyadditions:{HOPPING_ITEM_INTERFACE}"] + [f"actuallyadditions:{PLAYER_INTERFACE}"] + [f"actuallyadditions:{PHANTOM_ITEMFACE}", f"actuallyadditions:{PHANTOM_BOOSTER}", f"actuallyadditions:{PHANTOM_CONNECTOR}"],
            },
            indent=2,
        )
        + "\n",
    )

    # The full upstream language file, plus the tab title and the tooltip key.
    lang = json.loads((CARRY / "assets/actuallyadditions/lang/en_us.json").read_text())
    lang["itemGroup.actuallyadditions.machines"] = "Actually Additions: Machines"
    write(assets / "lang/en_us.json", json.dumps(lang, indent=2, sort_keys=True) + "\n")

    print(f"assembled {OUT}")


if __name__ == "__main__":
    main()
