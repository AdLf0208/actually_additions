# Carried content

> **SDK layout (2026-11-18):** the carried files live at the port root as
> `assets/actuallyadditions/` and `data/` and are **inside the one `.hmod`**
> with the code. `horizon-mod.toml` is the only manifest.

Everything here comes from the ATM10 jar
`actuallyadditions-1.3.26+mc1.21.1.jar` (MIT; Modrinth SHA-1
`bd1826f117065dc3d73f0a7197091a4c37829a06`, provenance in
`ports/_shared/carry-work/actuallyadditions/SOURCE.md`), upgraded to 26.3's
data-pack and resource-pack shapes.

The tree is **generated**, never hand-edited: `tools/assemble_content.py` reads
the carry at `ports/_shared/carry-work/actuallyadditions/carry/` (the jar's
`assets/` and `data/`, already upgraded) plus a few files written by hand in 26.3
shape, and writes it out. `tools/stamp_license.py` copies the licence texts into
`data/actuallyadditions/license/`. Re-running the assembler is idempotent:
`sha256sum` of every file before and after differs only for the files a change
touches.

Counts at 0.2.73 (965 files):

| where | files | what |
|---|---:|---|
| `assets/actuallyadditions/` | 535 | blockstates, block/item models, `items/` definitions, textures, `lang/en_us.json` |
| `data/actuallyadditions/` | 366 | `horizon/` declarations, recipes, loot tables, worldgen, advancements, tags, licence copies |
| `data/minecraft/tags/` | 2 | the subset pickaxe tag and the like |
| `data/c/` | 62 | convention tags 26.3 does not ship (declared by this package) |

## What is carried

- **Declarations** (`data/actuallyadditions/horizon/`): every block and item the
  package registers as a `template` of a vanilla block/item, with the jar's
  properties as overrides; one creative tab.
- **Recipes** (`data/actuallyadditions/recipe/`): the vanilla-shaped crafting,
  cooking and machine-own recipes plus the mod's own types
  (`crushing/`, `laser/`, `mininglens/`, `fermenting/`, `liquid_fuel/`,
  `pressing/`), read by the port's matchers.
- **Loot tables** (the jar's, upgraded).
- **Worldgen**: crop patches and the black quartz ore (`configured`/`placed`
  features under 26.3's `worldgen/` folder, `neoforge/biome_modifier/`
  re-typed to a type the loader reads).
- **Assets**: the jar's blockstates, models, textures and lang file, with the
  26.3 `items/` item definitions.

## Patches the carry applies (1.21.1 → 26.3)

- Recipes and loot tables are 26.3's shapes (the carry upgrade: `result.id`
  instead of `item`, a singular `condition`/`modifier`, typed number providers).
- Ingredient entries are strings (26.3's codec) where 1.21.1 wrote
  `{"item": …}`; tag keys stay `#namespace:tag`.
- A jar biome modifier with a custom type is re-typed to `neoforge:add_features`
  with the same biomes, feature and step (the loader reads only the vanilla
  types).
- `minecraft:flowing_water` is dropped from fluid predicates: it is not a 26.3
  fluid id and the fluid-set resolver rejects an unknown one whole.
- Tags the jar ships under `c:` are declared whole by this package, with
  vanilla's members when the convention tag has them in a NeoForge pack.
- The jar's custom machine recipes whose `type` no serializer registers are
  skipped by the loader, so the port registers each type it reads.

## How the content is verified

- `tools/check_recipe_keys.py` — every carried recipe's ingredients resolve
  (a missing tag drops the file, an unknown item leaves it uncraftable), every
  tag is non-empty, and a blocker that has become craftable fails the check.
- `tools/check_rice.py` (and its siblings per family) — the family's own files
  and shapes.
- The in-game legs of `tools/e2e.sh` and `tools/craft_check.py` craft each
  recipe in a real game and assert the output and the consumed ingredients.
