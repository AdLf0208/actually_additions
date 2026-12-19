#!/usr/bin/env python3
"""Rice data rule: every file the rice family ships resolves.

Checks the wheat-template block declaration (item:false), the rice produce
item and the bound rice_seeds item, the loot table (names rice and
rice_seeds), the 26.3-shaped configured feature (simple_random_selector
placing mature rice with the water-adjacency matching_fluids predicate
filtered to 26.3's water fluid), the placed feature and the add_features
biome modifier. Since 0.2.47 it also checks the rice products (rice_dough,
rice_slimeball): their item declarations, jar assets, the four recipes the
jar generates (shapeless dough, its smelting, the two slimeball crosses)
and the c:slime_balls tag. Since 0.2.48 it checks the two remaining rice
recipes by shape: rice_paper (3 rice on the diagonal -> 3 paper) and
rice_seeds (1 rice -> 1 rice_seeds). Exits 1 listing every missing piece.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data/actuallyadditions"
failures: list[str] = []


def load(p: Path):
    try:
        return json.loads(p.read_text())
    except Exception as e:  # noqa: BLE001 - report as failure line
        failures.append(f"{p.relative_to(ROOT)}: unreadable ({e})")
        return None


decl = load(DATA / "horizon/block/rice.json")
if decl is not None and decl.get("template") != "minecraft:wheat":
    failures.append(f"rice block template is {decl.get('template')!r}, want minecraft:wheat")
if decl is not None and decl.get("item") is not False:
    failures.append("rice block declaration must set item:false (AACrops registers no block item)")

produce = load(DATA / "horizon/item/rice.json")
if produce is not None and "template" not in produce:
    failures.append("rice item declaration has no template")

seeds = load(DATA / "horizon/item/rice_seeds.json")
if seeds is not None:
    if seeds.get("template") != "minecraft:wheat_seeds":
        failures.append(f"rice_seeds template is {seeds.get('template')!r}, want minecraft:wheat_seeds")
    if seeds.get("block") != "actuallyadditions:rice":
        failures.append(f"rice_seeds block binding is {seeds.get('block')!r}, want actuallyadditions:rice")

loot_text = DATA / "loot_table/blocks/rice.json"
loot = load(loot_text)
if loot is not None:
    text = loot_text.read_text()
    for name in ("actuallyadditions:rice", "actuallyadditions:rice_seeds"):
        if name not in text:
            failures.append(f"rice loot never names {name}")

cfg = load(DATA / "worldgen/feature/rice_patch.json")
if cfg is not None:
    if cfg.get("type") != "minecraft:simple_random_selector":
        failures.append(f"configured feature type is {cfg.get('type')!r}, want minecraft:simple_random_selector (26.3 shape)")
    else:
        feats = cfg.get("features") or []
        to_place = ((feats[0].get("feature") or {}).get("to_place") or {}) if feats else {}
        if to_place.get("id") != "actuallyadditions:rice":
            failures.append(f"configured feature places {to_place.get('id')!r}, want actuallyadditions:rice")
        props = to_place.get("properties") or {}
        if props.get("age") != "7":
            failures.append(f"configured feature age is {props.get('age')!r}, want '7' (mature)")
        text = json.dumps(cfg)
        if "matching_fluids" not in text:
            failures.append("configured feature lost the water-adjacency matching_fluids predicate")
        if "flowing_water" in text:
            failures.append("configured feature still names minecraft:flowing_water (not a 26.3 fluid; decode rejects unknown fluids)")

placed = load(DATA / "worldgen/placed_feature/rice_patch.json")
if placed is not None and placed.get("feature") != "actuallyadditions:rice_patch":
    failures.append(f"placed feature refs {placed.get('feature')!r}, want actuallyadditions:rice_patch")

mod = load(DATA / "neoforge/biome_modifier/add_rice.json")
if mod is not None:
    if mod.get("type") != "neoforge:add_features":
        failures.append(f"biome modifier type is {mod.get('type')!r}, want neoforge:add_features")
    if mod.get("features") != "actuallyadditions:rice_patch":
        failures.append("biome modifier does not name actuallyadditions:rice_patch")
    if mod.get("step") != "vegetal_decoration":
        failures.append(f"biome modifier step is {mod.get('step')!r}, want vegetal_decoration")

for asset in ("blockstates/rice.json", "models/block/rice_1.json", "models/block/rice_4.json",
              "textures/block/rice_stage_1.png", "textures/block/rice_stage_4.png",
              "items/rice.json", "models/item/rice.json", "textures/item/rice.png",
              "items/rice_seeds.json", "models/item/rice_seeds.json", "textures/item/rice_seeds.png"):
    if not (ROOT / "assets/actuallyadditions" / asset).exists():
        failures.append(f"missing asset {asset}")

# The rice products (0.2.47): rice_dough and rice_slimeball, their jar assets, the
# vanilla recipes the jar generates for them and the slime-balls tag. The recipes are
# asserted by shape, not just presence: a wrong count or a key naming another item
# would still be a "carried recipe" but not the mod's.
PRODUCTS = ("rice_dough", "rice_slimeball")
for product in PRODUCTS:
    decl = load(DATA / f"horizon/item/{product}.json")
    if decl is not None and "template" not in decl:
        failures.append(f"{product} item declaration has no template")
    for asset in (f"items/{product}.json", f"models/item/{product}.json",
                  f"textures/item/{product}.png"):
        if not (ROOT / "assets/actuallyadditions" / asset).exists():
            failures.append(f"missing asset {asset}")


def recipe(name: str):
    return load(DATA / f"recipe/{name}.json")


def item_of(entry) -> str:
    """The item id an ingredient entry names (a plain string or {"item": ...})."""
    if isinstance(entry, str):
        return entry
    if isinstance(entry, dict) and "item" in entry:
        return str(entry["item"])
    return repr(entry)


dough = recipe("rice_dough")
if dough is not None:
    if dough.get("type") != "minecraft:crafting_shapeless":
        failures.append(f"rice_dough recipe type is {dough.get('type')!r}, want minecraft:crafting_shapeless")
    if [item_of(e) for e in dough.get("ingredients") or []] != ["actuallyadditions:rice"] * 3:
        failures.append(f"rice_dough recipe is not 3 x actuallyadditions:rice: {dough.get('ingredients')!r}")
    if (dough.get("result") or {}).get("id") != "actuallyadditions:rice_dough" \
            or (dough.get("result") or {}).get("count") != 2:
        failures.append(f"rice_dough recipe result is {dough.get('result')!r}, want 2 x actuallyadditions:rice_dough")

dough_smelt = recipe("rice_dough_smelting")
if dough_smelt is not None:
    if dough_smelt.get("type") != "minecraft:smelting":
        failures.append(f"rice_dough_smelting type is {dough_smelt.get('type')!r}, want minecraft:smelting")
    if item_of(dough_smelt.get("ingredient")) != "actuallyadditions:rice_dough":
        failures.append(f"rice_dough_smelting ingredient is {dough_smelt.get('ingredient')!r}")
    if (dough_smelt.get("result") or {}).get("id") != "minecraft:bread":
        failures.append(f"rice_dough_smelting result is {dough_smelt.get('result')!r}, want minecraft:bread")

for name, filler in (("rice_slime", "minecraft:water_bucket"),
                     ("rice_slime_potion", "minecraft:potion")):
    slime = recipe(name)
    if slime is None:
        continue
    if slime.get("type") != "minecraft:crafting_shaped":
        failures.append(f"{name} type is {slime.get('type')!r}, want minecraft:crafting_shaped")
    if slime.get("pattern") != [" R ", "RBR", " R "]:
        failures.append(f"{name} pattern is {slime.get('pattern')!r}, want the jar's cross")
    key = slime.get("key") or {}
    if item_of(key.get("R")) != "actuallyadditions:rice_dough":
        failures.append(f"{name} key R is {key.get('R')!r}, want actuallyadditions:rice_dough")
    if item_of(key.get("B")) != filler:
        failures.append(f"{name} key B is {key.get('B')!r}, want {filler}")
    if (slime.get("result") or {}).get("id") != "actuallyadditions:rice_slimeball":
        failures.append(f"{name} result is {slime.get('result')!r}, want actuallyadditions:rice_slimeball")

slime_tag = load(ROOT / "data/c/tags/item/slime_balls.json")
if slime_tag is not None and "actuallyadditions:rice_slimeball" not in (slime_tag.get("values") or []):
    failures.append("c:slime_balls does not name actuallyadditions:rice_slimeball")

crushed = load(DATA / "recipe/crushing/rice.json")
if crushed is not None:
    results = (crushed.get("result") or [{}])[0].get("result") or {}
    if results.get("id") != "minecraft:sugar" or results.get("count") != 2:
        failures.append(f"crushing/rice result is {results!r}, want 2 x minecraft:sugar")

# The two remaining rice recipes (0.2.48): the jar's rice_paper (3 rice on the
# diagonal -> 3 paper) and rice_seeds (1 rice -> 1 rice_seeds). Asserted by
# shape - a wrong pattern, key or count would still be "a carried recipe" but
# not the mod's.
paper = recipe("rice_paper")
if paper is not None:
    if paper.get("type") != "minecraft:crafting_shaped":
        failures.append(f"rice_paper type is {paper.get('type')!r}, want minecraft:crafting_shaped")
    if paper.get("pattern") != ["R  ", " R ", "  R"]:
        failures.append(f"rice_paper pattern is {paper.get('pattern')!r}, want the jar's diagonal")
    if item_of((paper.get("key") or {}).get("R")) != "actuallyadditions:rice":
        failures.append(f"rice_paper key R is {(paper.get('key') or {}).get('R')!r}, want actuallyadditions:rice")
    if (paper.get("result") or {}).get("id") != "minecraft:paper" \
            or (paper.get("result") or {}).get("count") != 3:
        failures.append(f"rice_paper result is {paper.get('result')!r}, want 3 x minecraft:paper")

seed_recipe = recipe("rice_seeds")
if seed_recipe is not None:
    if seed_recipe.get("type") != "minecraft:crafting_shapeless":
        failures.append(f"rice_seeds recipe type is {seed_recipe.get('type')!r}, want minecraft:crafting_shapeless")
    if [item_of(e) for e in seed_recipe.get("ingredients") or []] != ["actuallyadditions:rice"]:
        failures.append(f"rice_seeds recipe is not 1 x actuallyadditions:rice: {seed_recipe.get('ingredients')!r}")
    if (seed_recipe.get("result") or {}).get("id") != "actuallyadditions:rice_seeds" \
            or (seed_recipe.get("result") or {}).get("count") != 1:
        failures.append(f"rice_seeds recipe result is {seed_recipe.get('result')!r}, want 1 x actuallyadditions:rice_seeds")

if failures:
    for f in failures:
        print(f"FAIL {f}")
    print(f"{len(failures)} failure(s)")
    sys.exit(1)
print("ok rice crop data: block/items/loot/feature/placed/modifier/assets all resolve")
print("ok rice products: rice_dough/rice_slimeball items, assets, the four recipes and the slime-balls tag resolve")
print("ok rice paper/seeds: rice_paper (diagonal 3 rice -> 3 paper) and rice_seeds (1 rice -> 1 seeds) resolve")
