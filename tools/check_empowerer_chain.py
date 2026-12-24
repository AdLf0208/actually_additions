#!/usr/bin/env python3
"""Empowerer-chain data rule: the Display Stand, the crystal chain items and
the Enori empowering row resolve.

Slice 48 (0.2.49) checks the Display Stand block declaration (a block
entity template with no state properties, upstream's SIMPLE_STAND_SHAPE
and its jar assets/loot), the two chain items (`enori_crystal` from the
Atomic Reconstructor's iron-ingot conversion, `advanced_coil` from a
shaped craft with the Basic Coil), and the three machine recipes that
name them as keys (Canola Press, Double Crusher, Powered Furnace), each
asserted by shape - a wrong pattern or key would still be "a carried
recipe" but not the mod's.

Slice 49 (0.2.50) adds the `empowered_enori_crystal` item (the jar's item
definition, model, animated texture and its Horizon declaration) and the
two convention tags its carried Empowerer row keys on: `c:dyes/gray`
(declared by this package, with the gray dye member) and `c:cobblestones`
(already carried - non-empty, because an empty tag never matches).

Slice 50 (0.2.51) adds the Diamatine chain: the `diamatine_crystal` item
(the Atomic Reconstructor's `#c:gems/diamond` conversion at 60 CF), the
`empowered_diamatine_crystal` item (the output of the jar's third carried
empowering row - the first with a repeated modifier, two clay balls), the
carried `laser/crystalize_diamatine_crystal` recipe asserted by shape, and
the two tags they key on (`c:gems/diamond`, `c:dyes/light_blue`).

Slice 51 (0.2.52) adds the Palis chain: the `palis_crystal` item (the
Atomic Reconstructor's `#c:gems/lapis` conversion at 40 CF), the
`empowered_palis_crystal` item (the output of the jar's fourth carried
empowering row - the first whose modifier repeats three times, three
prismarine shards), the carried `laser/crystalize_palis_crystal` recipe
asserted by shape, and the two tags they key on (`c:gems/lapis`,
`c:dyes/cyan`).

Slice 52 (0.2.53) adds the Emeradic chain: the `emeradic_crystal` item
(the Atomic Reconstructor's `#c:gems/emerald` conversion at 100 CF), the
`empowered_emeradic_crystal` item (the output of the jar's fifth carried
empowering row - the first whose modifiers mix plain items and tags: a
lime dye tag, short grass, a `minecraft:saplings` tag and a
`c:slimeballs` tag), the carried `laser/crystalize_emeradic_crystal`
recipe asserted by shape, and the three `c:` tags they key on
(`c:gems/emerald`, `c:dyes/lime`, `c:slimeballs`; `minecraft:saplings`
is vanilla).

Slice 53 (0.2.54) adds the Void chain, the last crystal row of the ring:
the `void_crystal` item (the Atomic Reconstructor's `#minecraft:coals`
conversion at 60 CF - the first laser ingredient that is a vanilla tag),
the `empowered_void_crystal` item (the output of the jar's sixth carried
empowering row: `#c:dyes/black`, `#minecraft:coals`, flint and
`#c:stones`), the carried `laser/crystalize_void_crystal` recipe asserted
by shape, and the two `c:` tags the row keys on (`c:dyes/black`,
`c:stones`; `minecraft:coals` is vanilla). Exits 1 listing every missing
piece.

Slice 54 (0.2.55) adds the Restonia crystal block family: the two crystal
blocks (plain full blocks, strength 1.5/10, amethyst sounds, the empowered
one's item foil), the `restonia_crystal_shard` item, their loot tables and
the jar's compress/decompress ladder (nine shards -> one crystal -> one
block and back), plus the `c:storage_blocks` tags.

Slice 55 (0.2.56) adds the Palis crystal block family: the same shape over
`palis_crystal`, so the rule now checks every family in one loop and the
`crystal_blocks` tag must list exactly the blocks this package ships.

Slice 58 (0.2.59) adds the Emeradic crystal block family: the same shape over
`emeradic_crystal`, the fifth family in the loop.

Slice 59 (0.2.60) adds the Enori crystal block family: the same shape over
`enori_crystal`, the sixth and last family - so the `crystal_blocks` tag now
lists every block the jar does.

Slice 60 (0.2.61) adds the Enori crystal cluster: the six-facing
`CrystalClusterBlock` declaration (amethyst-cluster template, light 7,
strength 0.25/1.0, its own shape per facing) and its loot table's two
alternatives (the block under silk touch, else 2-8 shards).

Slice 61 (0.2.62) adds the Restonia crystal cluster: the same block class
one colour over, so the cluster rule now loops over every carried colour
(its own shard in the loot's second alternative, its own palette texture).

Slice 63 (0.2.64) adds the Diamatine crystal cluster: one more colour in
the same loop (its own `diamatine_crystal_shard` in the loot's second
alternative, its own palette texture).

Slice 65 (0.2.66) adds the Emeradic crystal cluster, the sixth and last
`CrystalClusterBlock` colour: the same loop with its own
`emeradic_crystal_shard` in the loot's second alternative and its own
palette texture.
"""
from __future__ import annotations

import json
import os
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data/actuallyadditions"
ASSETS = ROOT / "assets/actuallyadditions"
failures: list[str] = []


def load(p: Path):
    try:
        return json.loads(p.read_text())
    except Exception as e:  # noqa: BLE001 - report as failure line
        failures.append(f"{p.relative_to(ROOT)}: unreadable ({e})")
        return None


def item_of(entry) -> str:
    """The item id an ingredient entry names (a plain string, {"item": ...} or {"tag": ...})."""
    if isinstance(entry, str):
        return entry
    if isinstance(entry, dict) and "item" in entry:
        return str(entry["item"])
    if isinstance(entry, dict) and "tag" in entry:
        return f"#{entry['tag']}"
    return repr(entry)


# --- the Display Stand block -------------------------------------------------
stand = load(DATA / "horizon/block/display_stand.json")
if stand is not None:
    if stand.get("template") != "minecraft:beacon":
        failures.append(
            f"display_stand template is {stand.get('template')!r}, want minecraft:beacon "
            "(a block entity holder with no state properties)"
        )
    if stand.get("item") is not True:
        failures.append("display_stand declaration must keep its block item (item:true)")
    shapes = (stand.get("shapes") or {}).get("default") or []
    if shapes != [[0.0, 0.0, 0.0, 1.0, 0.5, 1.0], [0.3125, 0.5, 0.3125, 0.6875, 0.5625, 0.6875]]:
        failures.append(f"display_stand shapes are {shapes!r}, want upstream's SIMPLE_STAND_SHAPE")

for asset in (
    "blockstates/display_stand.json",
    "models/block/display_stand.json",
    "models/item/display_stand.json",
    "items/display_stand.json",
    "textures/block/display_stand_side.png",
    "textures/block/display_stand_top.png",
):
    if not (ASSETS / asset).exists():
        failures.append(f"missing asset {asset}")

stand_loot = DATA / "loot_table/blocks/display_stand.json"
loot = load(stand_loot)
if loot is not None:
    text = stand_loot.read_text()
    if "actuallyadditions:display_stand" not in text:
        failures.append("display_stand loot never names actuallyadditions:display_stand")
    if "actuallyadditions:energy" in text:
        failures.append("display_stand loot still copies the unregistered actuallyadditions:energy component")

# --- the two chain items -----------------------------------------------------
for item in ("enori_crystal", "advanced_coil"):
    decl = load(DATA / f"horizon/item/{item}.json")
    if decl is not None and "template" not in decl:
        failures.append(f"{item} item declaration has no template")
    for asset in (f"items/{item}.json", f"models/item/{item}.json", f"textures/item/{item}.png"):
        if not (ASSETS / asset).exists():
            failures.append(f"missing asset {asset}")

# --- slice 49: the empowered enori crystal ------------------------------------
# Empowered Enori Crystal (0.2.50): the output of the carried `empowering/enori`
# row. Its texture is animated, so the `.png.mcmeta` is part of the item.
decl = load(DATA / "horizon/item/empowered_enori_crystal.json")
if decl is not None and "template" not in decl:
    failures.append("empowered_enori_crystal item declaration has no template")
for asset in (
    "items/empowered_enori_crystal.json",
    "models/item/empowered_enori_crystal.json",
    "textures/item/empowered_enori_crystal.png",
    "textures/item/empowered_enori_crystal.png.mcmeta",
):
    if not (ASSETS / asset).exists():
        failures.append(f"missing asset {asset}")
tab = load(DATA / "horizon/creative_tab/machines.json")
if tab is not None and "actuallyadditions:empowered_enori_crystal" not in (tab.get("items") or []):
    failures.append("the creative tab does not list actuallyadditions:empowered_enori_crystal")

# --- the recipes -------------------------------------------------------------
def recipe(name: str):
    return load(DATA / f"recipe/{name}.json")


laser = recipe("laser/crystalize_enori_crystal")
if laser is not None:
    if laser.get("type") != "actuallyadditions:laser":
        failures.append(f"crystalize_enori_crystal type is {laser.get('type')!r}, want actuallyadditions:laser")
    if item_of(laser.get("ingredient")) != "#c:ingots/iron":
        failures.append(f"crystalize_enori_crystal ingredient is {laser.get('ingredient')!r}, want #c:ingots/iron")
    if (laser.get("result") or {}).get("id") != "actuallyadditions:enori_crystal":
        failures.append(f"crystalize_enori_crystal result is {laser.get('result')!r}, want actuallyadditions:enori_crystal")

coil = recipe("advanced_coil")
if coil is not None:
    if coil.get("type") != "minecraft:crafting_shaped":
        failures.append(f"advanced_coil type is {coil.get('type')!r}, want minecraft:crafting_shaped")
    if coil.get("pattern") != ["GGG", "GCG", "GGG"]:
        failures.append(f"advanced_coil pattern is {coil.get('pattern')!r}, want the jar's ring")
    key = coil.get("key") or {}
    if item_of(key.get("C")) != "actuallyadditions:basic_coil":
        failures.append(f"advanced_coil key C is {key.get('C')!r}, want actuallyadditions:basic_coil")
    if item_of(key.get("G")) != "minecraft:gold_nugget":
        failures.append(f"advanced_coil key G is {key.get('G')!r}, want minecraft:gold_nugget")
    if (coil.get("result") or {}).get("id") != "actuallyadditions:advanced_coil":
        failures.append(f"advanced_coil result is {coil.get('result')!r}, want actuallyadditions:advanced_coil")

# The three machine recipes that named unshipped keys until this slice.
for name, key, want in (
    ("canola_press", "A", "actuallyadditions:advanced_coil"),
    ("canola_press", "E", "actuallyadditions:enori_crystal"),
    ("crusher_double", "A", "actuallyadditions:advanced_coil"),
    ("powered_furnace", "E", "actuallyadditions:enori_crystal"),
):
    carried = recipe(name)
    if carried is None:
        continue
    got = item_of((carried.get("key") or {}).get(key))
    if got != want:
        failures.append(f"{name} key {key} is {got!r}, want {want}")

# The tag the enori conversion's ingredient names must exist and have members.
iron_tag = load(ROOT / "data/c/tags/item/ingots/iron.json")
if iron_tag is not None and not (iron_tag.get("values") or []):
    failures.append("c:ingots/iron is empty (the enori conversion's ingredient would never match)")

# The two tags the carried `empowering/enori` row keys on (0.2.50). An unknown tag
# resolves to an empty ingredient and the recipe can never match, silently.
for tag, member in (
    ("dyes/gray", "minecraft:gray_dye"),
    ("cobblestones", "minecraft:cobblestone"),
):
    values = load(ROOT / f"data/c/tags/item/{tag}.json")
    if values is not None:
        listed = values.get("values") or []
        if not listed:
            failures.append(f"c:{tag} is empty (the enori empowering row would never match)")
        elif member not in listed:
            failures.append(f"c:{tag} does not list {member}: {listed!r}")

# --- slice 50: the Diamatine chain -------------------------------------------
# Diamatine Crystal is the Atomic Reconstructor's diamond conversion and
# Empowered Diamatine Crystal the output of the third carried empowering row,
# the first whose modifiers repeat (two clay balls in two slots).
decl = load(DATA / "horizon/item/diamatine_crystal.json")
if decl is not None and "template" not in decl:
    failures.append("diamatine_crystal item declaration has no template")
for asset in (
    "items/diamatine_crystal.json",
    "models/item/diamatine_crystal.json",
    "textures/item/diamatine_crystal.png",
):
    if not (ASSETS / asset).exists():
        failures.append(f"missing asset {asset}")

decl = load(DATA / "horizon/item/empowered_diamatine_crystal.json")
if decl is not None and "template" not in decl:
    failures.append("empowered_diamatine_crystal item declaration has no template")
for asset in (
    "items/empowered_diamatine_crystal.json",
    "models/item/empowered_diamatine_crystal.json",
    "textures/item/empowered_diamatine_crystal.png",
    "textures/item/empowered_diamatine_crystal.png.mcmeta",
):
    if not (ASSETS / asset).exists():
        failures.append(f"missing asset {asset}")

if tab is not None:
    for item in (
        "actuallyadditions:diamatine_crystal",
        "actuallyadditions:empowered_diamatine_crystal",
    ):
        if item not in (tab.get("items") or []):
            failures.append(f"the creative tab does not list {item}")

diamatine_laser = recipe("laser/crystalize_diamatine_crystal")
if diamatine_laser is not None:
    if diamatine_laser.get("type") != "actuallyadditions:laser":
        failures.append(
            f"crystalize_diamatine_crystal type is {diamatine_laser.get('type')!r}, want actuallyadditions:laser"
        )
    if diamatine_laser.get("energy") != 60:
        failures.append(
            f"crystalize_diamatine_crystal energy is {diamatine_laser.get('energy')!r}, want 60"
        )
    if item_of(diamatine_laser.get("ingredient")) != "#c:gems/diamond":
        failures.append(
            f"crystalize_diamatine_crystal ingredient is {diamatine_laser.get('ingredient')!r}, want #c:gems/diamond"
        )
    if (diamatine_laser.get("result") or {}).get("id") != "actuallyadditions:diamatine_crystal":
        failures.append(
            f"crystalize_diamatine_crystal result is {diamatine_laser.get('result')!r}, want actuallyadditions:diamatine_crystal"
        )

# The two tags the diamatine conversion and the diamatine empowering row key on
# (0.2.51), plus the two plain items the row's repeated modifier names.
for tag, member in (
    ("gems/diamond", "minecraft:diamond"),
    ("dyes/light_blue", "minecraft:light_blue_dye"),
):
    values = load(ROOT / f"data/c/tags/item/{tag}.json")
    if values is not None:
        listed = values.get("values") or []
        if not listed:
            failures.append(
                f"c:{tag} is empty (the diamatine conversion or row would never match)"
            )
        elif member not in listed:
            failures.append(f"c:{tag} does not list {member}: {listed!r}")

VANILLA = (
    Path(
        os.environ.get(
            "HORIZON_RES", "/home/adlf/Desktop/horizon/.local/horizon-client/26.3"
        )
    )
    / "items.json"
)
if VANILLA.is_file():
    known = set(json.loads(VANILLA.read_text()))
    for item in ("minecraft:clay", "minecraft:clay_ball", "minecraft:prismarine_shard"):
        if item not in known:
            failures.append(
                f"{item} is not an item of the target game (an empowerer row's modifier)"
            )

# --- slice 51: the Palis chain ------------------------------------------------
# Palis Crystal is the Atomic Reconstructor's lapis conversion and Empowered
# Palis Crystal the output of the fourth carried empowering row, the first
# whose modifier repeats in three slots (three prismarine shards).
decl = load(DATA / "horizon/item/palis_crystal.json")
if decl is not None and "template" not in decl:
    failures.append("palis_crystal item declaration has no template")
for asset in (
    "items/palis_crystal.json",
    "models/item/palis_crystal.json",
    "textures/item/palis_crystal.png",
):
    if not (ASSETS / asset).exists():
        failures.append(f"missing asset {asset}")

decl = load(DATA / "horizon/item/empowered_palis_crystal.json")
if decl is not None and "template" not in decl:
    failures.append("empowered_palis_crystal item declaration has no template")
for asset in (
    "items/empowered_palis_crystal.json",
    "models/item/empowered_palis_crystal.json",
    "textures/item/empowered_palis_crystal.png",
    "textures/item/empowered_palis_crystal.png.mcmeta",
):
    if not (ASSETS / asset).exists():
        failures.append(f"missing asset {asset}")

if tab is not None:
    for item in (
        "actuallyadditions:palis_crystal",
        "actuallyadditions:empowered_palis_crystal",
    ):
        if item not in (tab.get("items") or []):
            failures.append(f"the creative tab does not list {item}")

palis_laser = recipe("laser/crystalize_palis_crystal")
if palis_laser is not None:
    if palis_laser.get("type") != "actuallyadditions:laser":
        failures.append(
            f"crystalize_palis_crystal type is {palis_laser.get('type')!r}, want actuallyadditions:laser"
        )
    if palis_laser.get("energy") != 40:
        failures.append(
            f"crystalize_palis_crystal energy is {palis_laser.get('energy')!r}, want 40"
        )
    if item_of(palis_laser.get("ingredient")) != "#c:gems/lapis":
        failures.append(
            f"crystalize_palis_crystal ingredient is {palis_laser.get('ingredient')!r}, want #c:gems/lapis"
        )
    if (palis_laser.get("result") or {}).get("id") != "actuallyadditions:palis_crystal":
        failures.append(
            f"crystalize_palis_crystal result is {palis_laser.get('result')!r}, want actuallyadditions:palis_crystal"
        )

# The two tags the palis conversion and the palis empowering row key on
# (0.2.52). An unknown tag resolves to an empty ingredient and the recipe can
# never match, silently.
for tag, member in (
    ("gems/lapis", "minecraft:lapis_lazuli"),
    ("dyes/cyan", "minecraft:cyan_dye"),
):
    values = load(ROOT / f"data/c/tags/item/{tag}.json")
    if values is not None:
        listed = values.get("values") or []
        if not listed:
            failures.append(
                f"c:{tag} is empty (the palis conversion or row would never match)"
            )
        elif member not in listed:
            failures.append(f"c:{tag} does not list {member}: {listed!r}")

# --- slice 52: the Emeradic chain ---------------------------------------------
# Emeradic Crystal is the Atomic Reconstructor's emerald conversion and Empowered
# Emeradic Crystal the output of the fifth carried empowering row - the first whose
# modifiers mix plain items and tags (a lime dye tag, short grass, a saplings tag,
# a slimeballs tag).
decl = load(DATA / "horizon/item/emeradic_crystal.json")
if decl is not None and "template" not in decl:
    failures.append("emeradic_crystal item declaration has no template")
for asset in (
    "items/emeradic_crystal.json",
    "models/item/emeradic_crystal.json",
    "textures/item/emeradic_crystal.png",
):
    if not (ASSETS / asset).exists():
        failures.append(f"missing asset {asset}")

decl = load(DATA / "horizon/item/empowered_emeradic_crystal.json")
if decl is not None and "template" not in decl:
    failures.append("empowered_emeradic_crystal item declaration has no template")
for asset in (
    "items/empowered_emeradic_crystal.json",
    "models/item/empowered_emeradic_crystal.json",
    "textures/item/empowered_emeradic_crystal.png",
    "textures/item/empowered_emeradic_crystal.png.mcmeta",
):
    if not (ASSETS / asset).exists():
        failures.append(f"missing asset {asset}")

if tab is not None:
    for item in (
        "actuallyadditions:emeradic_crystal",
        "actuallyadditions:empowered_emeradic_crystal",
    ):
        if item not in (tab.get("items") or []):
            failures.append(f"the creative tab does not list {item}")

emeradic_laser = recipe("laser/crystalize_emeradic_crystal")
if emeradic_laser is not None:
    if emeradic_laser.get("type") != "actuallyadditions:laser":
        failures.append(
            f"crystalize_emeradic_crystal type is {emeradic_laser.get('type')!r}, want actuallyadditions:laser"
        )
    if emeradic_laser.get("energy") != 100:
        failures.append(
            f"crystalize_emeradic_crystal energy is {emeradic_laser.get('energy')!r}, want 100"
        )
    if item_of(emeradic_laser.get("ingredient")) != "#c:gems/emerald":
        failures.append(
            f"crystalize_emeradic_crystal ingredient is {emeradic_laser.get('ingredient')!r}, want #c:gems/emerald"
        )
    if (emeradic_laser.get("result") or {}).get("id") != "actuallyadditions:emeradic_crystal":
        failures.append(
            f"crystalize_emeradic_crystal result is {emeradic_laser.get('result')!r}, want actuallyadditions:emeradic_crystal"
        )

# The three `c:` tags the emeradic conversion and row key on (0.2.53); the row
# also names vanilla's `minecraft:saplings`. The jar spells the slimeball tag
# `c:slimeballs` (the older convention name) while this package already carries
# `c:slime_balls` for 1.21.x, so both are declared.
for tag, member in (
    ("gems/emerald", "minecraft:emerald"),
    ("dyes/lime", "minecraft:lime_dye"),
    ("slimeballs", "minecraft:slime_ball"),
):
    values = load(ROOT / f"data/c/tags/item/{tag}.json")
    if values is not None:
        listed = values.get("values") or []
        if not listed:
            failures.append(
                f"c:{tag} is empty (the emeradic conversion or row would never match)"
            )
        elif member not in listed:
            failures.append(f"c:{tag} does not list {member}: {listed!r}")

if VANILLA.is_file():
    known = set(json.loads(VANILLA.read_text()))
    for item in (
        "minecraft:short_grass",
        "minecraft:oak_sapling",
        "minecraft:slime_ball",
        "minecraft:lime_dye",
        "minecraft:emerald",
    ):
        if item not in known:
            failures.append(
                f"{item} is not an item of the target game (the emeradic conversion or row)"
            )

# --- slice 53: the Void chain --------------------------------------------------
# Void Crystal is the Atomic Reconstructor's coal conversion and Empowered Void
# Crystal the output of the sixth carried empowering row - the first whose laser
# ingredient is a vanilla tag (`minecraft:coals`) and whose modifiers are two
# vanilla tags (`minecraft:coals` here, `minecraft:saplings` before) beside two
# convention ones (`c:dyes/black`, `c:stones`) and one plain item (flint).
decl = load(DATA / "horizon/item/void_crystal.json")
if decl is not None and "template" not in decl:
    failures.append("void_crystal item declaration has no template")
for asset in (
    "items/void_crystal.json",
    "models/item/void_crystal.json",
    "textures/item/void_crystal.png",
):
    if not (ASSETS / asset).exists():
        failures.append(f"missing asset {asset}")

decl = load(DATA / "horizon/item/empowered_void_crystal.json")
if decl is not None and "template" not in decl:
    failures.append("empowered_void_crystal item declaration has no template")
for asset in (
    "items/empowered_void_crystal.json",
    "models/item/empowered_void_crystal.json",
    "textures/item/empowered_void_crystal.png",
    "textures/item/empowered_void_crystal.png.mcmeta",
):
    if not (ASSETS / asset).exists():
        failures.append(f"missing asset {asset}")

if tab is not None:
    for item in (
        "actuallyadditions:void_crystal",
        "actuallyadditions:empowered_void_crystal",
    ):
        if item not in (tab.get("items") or []):
            failures.append(f"the creative tab does not list {item}")

void_laser = recipe("laser/crystalize_void_crystal")
if void_laser is not None:
    if void_laser.get("type") != "actuallyadditions:laser":
        failures.append(
            f"crystalize_void_crystal type is {void_laser.get('type')!r}, want actuallyadditions:laser"
        )
    if void_laser.get("energy") != 60:
        failures.append(
            f"crystalize_void_crystal energy is {void_laser.get('energy')!r}, want 60"
        )
    if item_of(void_laser.get("ingredient")) != "#minecraft:coals":
        failures.append(
            f"crystalize_void_crystal ingredient is {void_laser.get('ingredient')!r}, want #minecraft:coals"
        )
    if (void_laser.get("result") or {}).get("id") != "actuallyadditions:void_crystal":
        failures.append(
            f"crystalize_void_crystal result is {void_laser.get('result')!r}, want actuallyadditions:void_crystal"
        )

# The two `c:` tags the void row keys on (0.2.54); `minecraft:coals` is the
# game's own tag (declared by 26.3, not here). An unknown tag resolves to an
# empty ingredient and the recipe can never match, silently.
for tag, member in (
    ("dyes/black", "minecraft:black_dye"),
    ("stones", "minecraft:stone"),
):
    values = load(ROOT / f"data/c/tags/item/{tag}.json")
    if values is not None:
        listed = values.get("values") or []
        if not listed:
            failures.append(
                f"c:{tag} is empty (the void row would never match)"
            )
        elif member not in listed:
            failures.append(f"c:{tag} does not list {member}: {listed!r}")

if VANILLA.is_file():
    known = set(json.loads(VANILLA.read_text()))
    for item in (
        "minecraft:coal",
        "minecraft:charcoal",
        "minecraft:flint",
        "minecraft:black_dye",
        "minecraft:stone",
    ):
        if item not in known:
            failures.append(
                f"{item} is not an item of the target game (the void conversion or row)"
            )


# --- slices 54-55: the crystal block families --------------------------------
# `BlockCrystal` is a plain full block: `ActuallyBlocks.defaultPickProps()`
# (stone copied, strength 1.5/10) with `SoundType.AMETHYST`; its loot drops
# itself. The items are the blocks' own and the shard, a plain item. The
# compress/decompress pair is the jar's 9-to-1 ladder for every crystal, and
# every family has the same shape: slice 54 carried Restonia's, slice 55
# Palis's, so one loop checks each.
pickaxe_tag = load(ROOT / "data/minecraft/tags/block/mineable/pickaxe.json") or {}
pickaxe_values = pickaxe_tag.get("values") or []
for block, foil in (
    ("restonia_crystal_block", False),
    ("empowered_restonia_crystal_block", True),
    ("palis_crystal_block", False),
    ("empowered_palis_crystal_block", True),
    ("diamatine_crystal_block", False),
    ("empowered_diamatine_crystal_block", True),
    ("void_crystal_block", False),
    ("empowered_void_crystal_block", True),
    ("emeradic_crystal_block", False),
    ("empowered_emeradic_crystal_block", True),
    ("enori_crystal_block", False),
    ("empowered_enori_crystal_block", True),
):
    decl = load(DATA / f"horizon/block/{block}.json")
    if decl is not None:
        if decl.get("template") != "minecraft:stone":
            failures.append(f"{block} template is {decl.get('template')!r}, want minecraft:stone")
        props = decl.get("properties") or {}
        for key, want in (
            ("hardness", 1.5),
            ("explosion_resistance", 10.0),
            ("sounds", "minecraft:amethyst_block"),
            ("requires_tool", True),
        ):
            if props.get(key) != want:
                failures.append(f"{block} property {key} is {props.get(key)!r}, want {want!r}")
        if decl.get("item") is not True:
            failures.append(f"{block} declaration must keep its block item (item:true)")
        if f"actuallyadditions:{block}" not in pickaxe_values:
            failures.append(
                f"{block} is not in mineable/pickaxe: requires_tool then drops nothing"
            )
        glint = (decl.get("components") or {}).get("minecraft:enchantment_glint_override")
        if foil and glint is not True:
            failures.append(f"{block} is foil upstream; its item needs the glint component")
        if not foil and glint:
            failures.append(f"{block} is not foil upstream; it must not carry the glint component")
    for asset in (
        f"blockstates/{block}.json",
        f"items/{block}.json",
        f"models/block/{block}.json",
        f"models/item/{block}.json",
        f"textures/block/{block}.png",
    ):
        if not (ASSETS / asset).exists():
            failures.append(f"missing asset {asset}")
    loot = load(DATA / f"loot_table/blocks/{block}.json")
    if loot is not None and f"actuallyadditions:{block}" not in json.dumps(loot):
        failures.append(f"{block} loot never names actuallyadditions:{block}")

for shard in (
    "restonia_crystal_shard",
    "palis_crystal_shard",
    "diamatine_crystal_shard",
    "void_crystal_shard",
    "emeradic_crystal_shard",
    "enori_crystal_shard",
):
    decl = load(DATA / f"horizon/item/{shard}.json")
    if decl is not None and decl.get("template") != "minecraft:stick":
        failures.append(f"{shard} template is {decl.get('template')!r}, want minecraft:stick")
    for asset in (
        f"items/{shard}.json",
        f"models/item/{shard}.json",
        f"textures/item/{shard}.png",
    ):
        if not (ASSETS / asset).exists():
            failures.append(f"missing asset {asset}")

# id, type, the one ingredient, the result id and count, the shaped pattern
def crystal_family(crystal: str) -> tuple:
    block = f"{crystal}_crystal_block"
    empowered_block = f"empowered_{crystal}_crystal_block"
    shard = f"{crystal}_crystal_shard"
    return (
        (f"compress/{crystal}_crystal", "minecraft:crafting_shaped",
         f"actuallyadditions:{shard}", f"actuallyadditions:{crystal}_crystal", 1,
         ["xxx", "xxx", "xxx"]),
        (f"compress/{crystal}_crystal_block", "minecraft:crafting_shaped",
         f"actuallyadditions:{crystal}_crystal", f"actuallyadditions:{block}", 1,
         ["xxx", "xxx", "xxx"]),
        (f"compress/empowered_{crystal}_crystal_block", "minecraft:crafting_shaped",
         f"actuallyadditions:empowered_{crystal}_crystal",
         f"actuallyadditions:{empowered_block}", 1, ["xxx", "xxx", "xxx"]),
        (f"decompress/{crystal}_crystal", "minecraft:crafting_shapeless",
         f"actuallyadditions:{block}", f"actuallyadditions:{crystal}_crystal", 9, None),
        (f"decompress/{crystal}_crystal_shard", "minecraft:crafting_shapeless",
         f"actuallyadditions:{crystal}_crystal", f"actuallyadditions:{shard}", 9, None),
        (f"decompress/empowered_{crystal}_crystal", "minecraft:crafting_shapeless",
         f"actuallyadditions:{empowered_block}",
         f"actuallyadditions:empowered_{crystal}_crystal", 9, None),
    )


for name, kind, ingredient, result_id, result_count, pattern in (
    crystal_family("restonia")
    + crystal_family("palis")
    + crystal_family("diamatine")
    + crystal_family("void")
    + crystal_family("emeradic")
    + crystal_family("enori")
):
    r = recipe(name)
    if r is None:
        continue
    if r.get("type") != kind:
        failures.append(f"{name} type is {r.get('type')!r}, want {kind}")
    if pattern is not None:
        if r.get("pattern") != pattern:
            failures.append(f"{name} pattern is {r.get('pattern')!r}, want {pattern!r}")
        if item_of((r.get("key") or {}).get("x")) != ingredient:
            failures.append(f"{name} key x is {(r.get('key') or {}).get('x')!r}, want {ingredient}")
    else:
        listed = [item_of(e) for e in (r.get("ingredients") or [])]
        if listed != [ingredient]:
            failures.append(f"{name} ingredients are {listed!r}, want [{ingredient!r}]")
    result = r.get("result") or {}
    if result.get("id") != result_id or result.get("count") != result_count:
        failures.append(
            f"{name} result is {result!r}, want {result_count} x {result_id}"
        )

for kind, block in (
    ("block", "restonia_crystal_block"),
    ("item", "restonia_crystal_block"),
    ("block", "empowered_restonia_crystal_block"),
    ("item", "empowered_restonia_crystal_block"),
    ("block", "palis_crystal_block"),
    ("item", "palis_crystal_block"),
    ("block", "empowered_palis_crystal_block"),
    ("item", "empowered_palis_crystal_block"),
    ("block", "diamatine_crystal_block"),
    ("item", "diamatine_crystal_block"),
    ("block", "empowered_diamatine_crystal_block"),
    ("item", "empowered_diamatine_crystal_block"),
    ("block", "void_crystal_block"),
    ("item", "void_crystal_block"),
    ("block", "empowered_void_crystal_block"),
    ("item", "empowered_void_crystal_block"),
    ("block", "emeradic_crystal_block"),
    ("item", "emeradic_crystal_block"),
    ("block", "empowered_emeradic_crystal_block"),
    ("item", "empowered_emeradic_crystal_block"),
    ("block", "enori_crystal_block"),
    ("item", "enori_crystal_block"),
    ("block", "empowered_enori_crystal_block"),
    ("item", "empowered_enori_crystal_block"),
):
    name = block.removesuffix("_block")
    values = load(ROOT / f"data/c/tags/{kind}/storage_blocks/{name}.json")
    if values is not None:
        listed = values.get("values") or []
        if listed != [f"actuallyadditions:{block}"]:
            failures.append(
                f"c:storage_blocks/{name} ({kind}) is {listed!r}, want [actuallyadditions:{block}]"
            )

declared = {
    "actuallyadditions:restonia_crystal_block",
    "actuallyadditions:palis_crystal_block",
    "actuallyadditions:diamatine_crystal_block",
    "actuallyadditions:void_crystal_block",
    "actuallyadditions:emeradic_crystal_block",
    "actuallyadditions:enori_crystal_block",
}
values = load(DATA / "tags/item/crystal_blocks.json")
if values is not None:
    listed = values.get("values") or []
    for value in listed:
        if value not in declared:
            failures.append(
                f"the crystal_blocks tag names {value}, which this package does not declare"
                " (a tag naming an undeclared id is dropped)"
            )
    for value in sorted(declared - set(listed)):
        failures.append(f"the crystal_blocks tag does not list {value} (a shipped crystal block)")

# --- slices 60-63: the crystal clusters --------------------------------------
# `CrystalClusterBlock extends FullyDirectionalBlock`: six `facing` values, its
# own multi-box shape per facing, light 7, strength 0.25/1.0, amethyst-cluster
# sound, no tool requirement, no occlusion. The loot table has two
# alternatives: the block itself under silk touch, else 2-8 shards of the
# cluster's own colour. Every colour is the same block class, so one loop.
for CLUSTER, CRYSTAL in (
    ("enori_crystal_cluster", "enori_crystal"),
    ("restonia_crystal_cluster", "restonia_crystal"),
    ("palis_crystal_cluster", "palis_crystal"),
    ("diamatine_crystal_cluster", "diamatine_crystal"),
    ("void_crystal_cluster", "void_crystal"),
    ("emeradic_crystal_cluster", "emeradic_crystal"),
):
    cluster = load(DATA / f"horizon/block/{CLUSTER}.json")
    if cluster is not None:
        if cluster.get("template") != "minecraft:amethyst_cluster":
            failures.append(
                f"{CLUSTER} template is {cluster.get('template')!r}, want minecraft:amethyst_cluster"
                " (six-way facing, sturdy-face survival, no occlusion)"
            )
        props = cluster.get("properties") or {}
        for key, want in (
            ("hardness", 0.25),
            ("explosion_resistance", 1.0),
            ("light", 7),
            ("sounds", "minecraft:amethyst_cluster"),
            ("requires_tool", False),
            ("occludes", False),
        ):
            if props.get(key) != want:
                failures.append(f"{CLUSTER} property {key} is {props.get(key)!r}, want {want!r}")
        if cluster.get("item") is not True:
            failures.append(f"{CLUSTER} declaration must keep its block item (item:true)")
        shapes = cluster.get("shapes") or {}
        if shapes.get("property") != "facing":
            failures.append(f"{CLUSTER} shapes select by {shapes.get('property')!r}, want facing")
        # Upstream's VoxelShapes.CrystalClusterShapes: SHAPE_U from the source, the
        # other five are VoxelShapeUtils rotations of it (Minecraft's AABB orders
        # each rotated box's corners).
        expected_shapes = {
            "up": [
                [0.25, 0.375, 0.25, 0.5, 0.625, 0.5],
                [0.375, 0.125, 0.375, 0.625, 0.875, 0.625],
                [0.25, 0.0, 0.25, 0.875, 0.125, 0.875],
                [0.125, 0.0, 0.125, 0.5, 0.375, 0.5],
                [0.5, 0.125, 0.5, 0.75, 0.5, 0.75],
                [0.5, 0.0, 0.125, 0.75, 0.25, 0.375],
            ],
            "down": [
                [0.25, 0.375, 0.5, 0.5, 0.625, 0.75],
                [0.375, 0.125, 0.375, 0.625, 0.875, 0.625],
                [0.25, 0.875, 0.125, 0.875, 1.0, 0.75],
                [0.125, 0.625, 0.5, 0.5, 1.0, 0.875],
                [0.5, 0.5, 0.25, 0.75, 0.875, 0.5],
                [0.5, 0.75, 0.625, 0.75, 1.0, 0.875],
            ],
            "north": [
                [0.25, 0.25, 0.375, 0.5, 0.5, 0.625],
                [0.375, 0.375, 0.125, 0.625, 0.625, 0.875],
                [0.25, 0.25, 0.875, 0.875, 0.875, 1.0],
                [0.125, 0.125, 0.625, 0.5, 0.5, 1.0],
                [0.5, 0.5, 0.5, 0.75, 0.75, 0.875],
                [0.5, 0.125, 0.75, 0.75, 0.375, 1.0],
            ],
            "east": [
                [0.375, 0.25, 0.25, 0.625, 0.5, 0.5],
                [0.125, 0.375, 0.375, 0.875, 0.625, 0.625],
                [0.0, 0.25, 0.25, 0.125, 0.875, 0.875],
                [0.0, 0.125, 0.125, 0.375, 0.5, 0.5],
                [0.125, 0.5, 0.5, 0.5, 0.75, 0.75],
                [0.0, 0.125, 0.5, 0.25, 0.375, 0.75],
            ],
            "south": [
                [0.5, 0.25, 0.375, 0.75, 0.5, 0.625],
                [0.375, 0.375, 0.125, 0.625, 0.625, 0.875],
                [0.125, 0.25, 0.0, 0.75, 0.875, 0.125],
                [0.5, 0.125, 0.0, 0.875, 0.5, 0.375],
                [0.25, 0.5, 0.125, 0.5, 0.75, 0.5],
                [0.25, 0.125, 0.0, 0.5, 0.375, 0.25],
            ],
            "west": [
                [0.375, 0.25, 0.5, 0.625, 0.5, 0.75],
                [0.125, 0.375, 0.375, 0.875, 0.625, 0.625],
                [0.875, 0.25, 0.125, 1.0, 0.875, 0.75],
                [0.625, 0.125, 0.5, 1.0, 0.5, 0.875],
                [0.5, 0.5, 0.25, 0.875, 0.75, 0.5],
                [0.75, 0.125, 0.25, 1.0, 0.375, 0.5],
            ],
        }
        values = shapes.get("values") or {}
        for facing, boxes in expected_shapes.items():
            got = values.get(facing)
            if got is None:
                failures.append(f"{CLUSTER} shapes have no {facing} value")
            elif [[round(v, 6) for v in box] for box in got] != boxes:
                failures.append(f"{CLUSTER} {facing} shape is {got!r}, want upstream's boxes {boxes!r}")
    for asset in (
        f"blockstates/{CLUSTER}.json",
        f"items/{CLUSTER}.json",
        f"models/block/{CLUSTER}.json",
        f"models/item/{CLUSTER}.json",
        "models/block/raw_ore_template.json",
        f"textures/block/models/{CRYSTAL}.png",
    ):
        if not (ASSETS / asset).exists():
            failures.append(f"missing asset {asset}")
    cluster_loot = load(DATA / f"loot_table/blocks/{CLUSTER}.json")
    if cluster_loot is not None:
        text = json.dumps(cluster_loot)
        for want in (
            f"actuallyadditions:{CLUSTER}",
            f"actuallyadditions:{CRYSTAL}_shard",
            "minecraft:tool/can_silk_touch",
            '"min": 2.0',
            '"max": 8.0',
        ):
            if want not in text:
                failures.append(f"{CLUSTER} loot has no {want} (the jar's silk/shards alternatives)")

if tab is not None:
    for item in (
        "actuallyadditions:enori_crystal_cluster",
        "actuallyadditions:restonia_crystal_cluster",
        "actuallyadditions:palis_crystal_cluster",
        "actuallyadditions:diamatine_crystal_cluster",
        "actuallyadditions:void_crystal_cluster",
        "actuallyadditions:emeradic_crystal_cluster",
        "actuallyadditions:restonia_crystal_block",
        "actuallyadditions:empowered_restonia_crystal_block",
        "actuallyadditions:restonia_crystal_shard",
        "actuallyadditions:palis_crystal_block",
        "actuallyadditions:empowered_palis_crystal_block",
        "actuallyadditions:palis_crystal_shard",
        "actuallyadditions:diamatine_crystal_block",
        "actuallyadditions:empowered_diamatine_crystal_block",
        "actuallyadditions:diamatine_crystal_shard",
        "actuallyadditions:void_crystal_block",
        "actuallyadditions:empowered_void_crystal_block",
        "actuallyadditions:void_crystal_shard",
        "actuallyadditions:emeradic_crystal_block",
        "actuallyadditions:empowered_emeradic_crystal_block",
        "actuallyadditions:emeradic_crystal_shard",
        "actuallyadditions:enori_crystal_block",
        "actuallyadditions:empowered_enori_crystal_block",
        "actuallyadditions:enori_crystal_shard",
    ):
        if item not in (tab.get("items") or []):
            failures.append(f"the creative tab does not list {item}")


if failures:
    for f in failures:
        print(f"FAIL {f}")
    print(f"{len(failures)} failure(s)")
    sys.exit(1)
print("ok empowerer chain data: display stand block/assets/loot, the crystal-chain items,")
print("   the laser conversions, the coil craft, the machine recipes and every carried")
print("   empowering row's tags resolve")
