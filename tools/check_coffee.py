#!/usr/bin/env python3
"""Coffee crop data rule (0.2.44): every file the coffee family ships resolves.

Checks the wheat-template block declaration (item:false — AACrops has no block
item), the beans seed binding (coffee_beans is the crop's seed upstream), the
loot table (names coffee_beans), the 26.3-shaped configured feature
(simple_random_selector placing mature coffee), the placed feature and the
add_features biome modifier. Exits 1 listing every missing piece.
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


decl = load(DATA / "horizon/block/coffee.json")
if decl is not None and decl.get("template") != "minecraft:wheat":
    failures.append(f"coffee block template is {decl.get('template')!r}, want minecraft:wheat")
if decl is not None and decl.get("item") is not False:
    failures.append("coffee block declaration must set item:false (AACrops registers no block item)")

beans = load(DATA / "horizon/item/coffee_beans.json")
if beans is not None:
    if beans.get("template") != "minecraft:wheat_seeds":
        failures.append(f"coffee_beans template is {beans.get('template')!r}, want minecraft:wheat_seeds (it is the crop's seed)")
    if beans.get("block") != "actuallyadditions:coffee":
        failures.append(f"coffee_beans block binding is {beans.get('block')!r}, want actuallyadditions:coffee")

loot_text = DATA / "loot_table/blocks/coffee.json"
loot = load(loot_text)
if loot is not None and "actuallyadditions:coffee_beans" not in loot_text.read_text():
    failures.append("coffee loot never names actuallyadditions:coffee_beans")

cfg = load(DATA / "worldgen/feature/coffee_patch.json")
if cfg is not None:
    if cfg.get("type") != "minecraft:simple_random_selector":
        failures.append(f"configured feature type is {cfg.get('type')!r}, want minecraft:simple_random_selector (26.3 shape)")
    else:
        feats = cfg.get("features") or []
        to_place = ((feats[0].get("feature") or {}).get("to_place") or {}) if feats else {}
        if to_place.get("id") != "actuallyadditions:coffee":
            failures.append(f"configured feature places {to_place.get('id')!r}, want actuallyadditions:coffee")
        props = to_place.get("properties") or {}
        if props.get("age") != "7":
            failures.append(f"configured feature age is {props.get('age')!r}, want '7' (mature)")

placed = load(DATA / "worldgen/placed_feature/coffee_patch.json")
if placed is not None and placed.get("feature") != "actuallyadditions:coffee_patch":
    failures.append(f"placed feature refs {placed.get('feature')!r}, want actuallyadditions:coffee_patch")

mod = load(DATA / "neoforge/biome_modifier/add_coffee.json")
if mod is not None:
    if mod.get("type") != "neoforge:add_features":
        failures.append(f"biome modifier type is {mod.get('type')!r}, want neoforge:add_features")
    if mod.get("features") != "actuallyadditions:coffee_patch":
        failures.append("biome modifier does not name actuallyadditions:coffee_patch")
    if mod.get("step") != "vegetal_decoration":
        failures.append(f"biome modifier step is {mod.get('step')!r}, want vegetal_decoration")

for asset in ("blockstates/coffee.json", "models/block/coffee_1.json", "models/block/coffee_4.json",
              "textures/block/coffee_stage_1.png", "textures/block/coffee_stage_4.png"):
    if not (ROOT / "assets/actuallyadditions" / asset).exists():
        failures.append(f"missing asset {asset}")

if failures:
    for f in failures:
        print(f"FAIL {f}")
    print(f"{len(failures)} failure(s)")
    sys.exit(1)
print("ok coffee crop data: block/beans/loot/feature/placed/modifier/assets all resolve")
