#!/usr/bin/env python3
"""Flax crop data rule (0.2.45): every file the crop family ships resolves.

Checks the wheat-template block declaration (item:false), its loot table
(names minecraft:string and flax_seeds), the seeds item declaration
(wheat_seeds bound to the crop), the 26.3-shaped configured feature
(simple_random_selector placing mature flax), the placed feature and the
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


decl = load(DATA / "horizon/block/flax.json")
if decl is not None and decl.get("template") != "minecraft:wheat":
    failures.append(f"flax block template is {decl.get('template')!r}, want minecraft:wheat")
if decl is not None and decl.get("item") is not False:
    failures.append("flax block declaration must set item:false (AACrops registers no block item)")

seeds = load(DATA / "horizon/item/flax_seeds.json")
if seeds is not None:
    if seeds.get("template") != "minecraft:wheat_seeds":
        failures.append(f"flax_seeds template is {seeds.get('template')!r}, want minecraft:wheat_seeds")
    if seeds.get("block") != "actuallyadditions:flax":
        failures.append(f"flax_seeds block binding is {seeds.get('block')!r}, want actuallyadditions:flax")

loot_text = (DATA / "loot_table/blocks/flax.json")
loot = load(loot_text)
if loot is not None:
    text = loot_text.read_text()
    for name in ("minecraft:string", "actuallyadditions:flax_seeds"):
        if name not in text:
            failures.append(f"flax loot never names {name}")

cfg = load(DATA / "worldgen/feature/flax_patch.json")
if cfg is not None:
    if cfg.get("type") != "minecraft:simple_random_selector":
        failures.append(f"configured feature type is {cfg.get('type')!r}, want minecraft:simple_random_selector (26.3 shape)")
    else:
        feats = cfg.get("features") or []
        to_place = ((feats[0].get("feature") or {}).get("to_place") or {}) if feats else {}
        if to_place.get("id") != "actuallyadditions:flax":
            failures.append(f"configured feature places {to_place.get('id')!r}, want actuallyadditions:flax")
        props = to_place.get("properties") or {}
        if props.get("age") != "7":
            failures.append(f"configured feature age is {props.get('age')!r}, want '7' (mature)")

placed = load(DATA / "worldgen/placed_feature/flax_patch.json")
if placed is not None and placed.get("feature") != "actuallyadditions:flax_patch":
    failures.append(f"placed feature refs {placed.get('feature')!r}, want actuallyadditions:flax_patch")

mod = load(DATA / "neoforge/biome_modifier/add_flax.json")
if mod is not None:
    if mod.get("type") != "neoforge:add_features":
        failures.append(f"biome modifier type is {mod.get('type')!r}, want neoforge:add_features")
    if mod.get("features") != "actuallyadditions:flax_patch":
        failures.append("biome modifier does not name actuallyadditions:flax_patch")
    if mod.get("step") != "vegetal_decoration":
        failures.append(f"biome modifier step is {mod.get('step')!r}, want vegetal_decoration")

for asset in ("blockstates/flax.json", "models/block/flax_1.json", "models/block/flax_4.json",
              "textures/block/flax_stage_1.png", "textures/block/flax_stage_4.png",
              "items/flax_seeds.json", "models/item/flax_seeds.json",
              "textures/item/flax_seeds.png"):
    if not (ROOT / "assets/actuallyadditions" / asset).exists():
        failures.append(f"missing asset {asset}")

if failures:
    for f in failures:
        print(f"FAIL {f}")
    print(f"{len(failures)} failure(s)")
    sys.exit(1)
print("ok flax crop data: block/seeds/loot/feature/placed/modifier/assets all resolve")
