# Actually Additions — Horizon port

Adds Actually Additions' energy machines and gadgets to Horizon — Coal Generator, Crusher, Atomic Reconstructor and more.

## Overview

Actually Additions is a Minecraft tech mod by Ellpeck whose machines turn fuel and crystals into power, ore processing and laser conversions.

This repository is a clean-room Horizon port shipped as one flat `.hmod` package (mod API `0.2`). It carries the Rust for the implemented machines plus the mod’s own blocks, items, models, textures, recipes and lang from the MIT-licensed upstream jar.

## Original mod

| | |
|---|---|
| Upstream mod | Actually Additions 1.3.26 (NeoForge 1.21.1) |
| Original authors | Ellpeck, contributors (upstream MIT notice also names Mrbysco) |
| Port author | AdLf0208 |
| Upstream repository | https://github.com/Ellpeck/ActuallyAdditions |
| Project page | [Modrinth](https://modrinth.com/mod/actually-additions) |
| Port kind | Clean-room Rust rewrite of behaviour plus carried MIT-licensed content from the upstream jar. |

## Features

- **Coal Generator** — burns any fuel the game’s fuel table knows for 20 FE/t into a 60,000 FE buffer that takes no inserts and gives 80 FE a call; a fuelled generator pushes FE to adjacent machines.
- **Crusher** — a 60,000 FE buffer, 40 FE/t and 100 ticks per operation, reading the jar’s `actuallyadditions:crushing` recipes and rolling the chance output.
- **Double Crusher** — six slots, one shared 60,000 FE buffer and two independent crush tracks at 40 FE/t for 150 ticks each, with an auto-split button.
- **Powered Furnace** — four slots, a shared 30,000 FE buffer, two tracks at 25 FE/t for 80 ticks, using the vanilla smelting table.
- **Atomic Reconstructor** — facing machine with a 300,000 CF buffer, lens slot, 100-tick cycle and a ten-block beam for block and dropped-item conversions; pulse-mode redstone control.
- **Lenses** — the ring, miner, detonator, killer and disenchanting lenses ship with their recipes/tags and beam behaviour.
- **Canola Press, Coffee Machine, Fermenting Barrel and Empowerer** — multi-fluid/recipe machines with the jar’s own recipe and fluid behaviour.
- **Crystal blocks and the Enori/Restonia crystal clusters** — the six crystal families’ blocks, shards and 9-to-1 ladders, and the six-facing clusters with their own shape and loot (silk touch takes the block, else 2-8 shards of the cluster’s colour).
- **Persistence and comparators** — broken machines keep FE/burn/progress on the dropped item (never inventory), and supported machines drive vanilla comparator outputs.

### Not yet ported

- GUI/menus (`blocked(no-single-player-mod-screen)` in this tree), the remaining machines, full redstone control, relays/cables, the booklet, and some crafting recipes — see `notes.md` for the current gap table.

## Feature detail

The table below preserves the slice-by-slice technical record from the previous README; newer slice detail is in `notes.md` and `VALIDATION.md`.

| | Upstream | Here |
|---|---|---|
| Generator buffer | `CustomEnergyStorage(60000, 0, 80)` | a 60,000 FE block energy capability that takes no inserts and gives 80 FE a call, every face |
| Generator output | 20 FE/t while burning | the same; any fuel the game's cooking-fuel table knows |
| Crusher buffer | `CustomEnergyStorage(60000, 100, 0)` | a 60,000 FE capability that takes 100 FE a call and gives nothing |
| Crusher cost | 40 FE/t, 100 ticks | the same, reading the jar's own `actuallyadditions:crushing` recipes |
| Crusher outputs | first result + second at `chance` | the same, with `Level.random` |
| Energy link | Energy Laser Relays | a fuelled generator pushes its FE to the machines beside it (a relay is a later slice) |
| Interaction | a container GUI | a right click inserts fuel/a recipe input; a `/actuallyadditions info <pos>` readout for the harness |
| Break a machine | loot copies the `energy` component | the saved compound rides `minecraft:block_entity_data` (an allowlist: FE, burn, progress, cycle; never the inventory) and is clamped on placement |
| Craft a machine | `actuallyadditions:iron_casing` + `basic_coil` + `c:cobblestones` | the same: the Iron Casing block, the Basic Coil item and the `c:cobblestones` tag ship, and the Coal Generator's recipe crafts in a vanilla table |
| Black Quartz | an ore (worldgen) smelted/blasted/crushed into the gem | the ore block, the gem, the loot table (silk touch → the ore) and all three recipes ship; the ore does **not generate** at this pin (`blocked(configured-feature-not-registered)`, a platform gap the e2e asserts) |
| Iron Casing | `WSW / SQS / WSW` from `#c:ingots/iron`, `#c:rods/wooden`, black quartz | the recipe and both convention tags ship and craft |
| Atomic Reconstructor buffer | `CustomEnergyStorage(300000, ceil(300000·0.016666), 0)` | a 300,000 CF capability that takes 5,000 CF a call and gives nothing |
| Atomic Reconstructor shot | `ENERGY_USE = 1000` CF + the recipe's own energy, one attempt a 100-tick `currentTime` cycle, redstone stops it | the same |
| Atomic Reconstructor beam | the first block within the default lens's 10 blocks, converting the 3×3 plane it hits, then stopping | the same, plus a `/actuallyadditions info` line that names the block it sights and what it becomes |
| Atomic Reconstructor results | a `laser/` recipe's block result is placed, an item result is dropped | the same (redstone dust → Restonia Crystal, sands → soul sand, red mushroom → nether wart ship) |
| The crystal chain | `restonia_crystal` from the beam, then the Crusher's recipe | the crystal ships, the Crusher's own recipe now crafts, and `tools/recipe-blockers.json` is empty |
| The beam's item half | `invokeConversionLens` also converts the dropped items in the box from the machine to the block it hit, as many as the buffer pays for, marking each result `aa_cnv` | the same: a dropped redstone becomes a Restonia Crystal (count conserved), one entity per beam step, the remainder of a stack stays convertible, and all six facings work (upstream's box is inverted on three of them) |
| A conversion's order | the result is spawned first, then the source is removed with `removeBlock`'s answer ignored; the energy is charged anyway | the source goes first and its answer is checked, the result arrives only if it did (or the source is put back), and the recipe's energy is charged only when the conversion happened — in the block half and the item half |
| Redstone mode | `isPulseMode`: a rising edge of `getBestNeighborSignal` fires one shot, and the cycle never free-runs; a click with the config's `redstoneConfigurator` (default a redstone torch) toggles it, and the mode travels on the broken item | the same: a `pulse on/off` field in the `/actuallyadditions info` line, one shot per rising edge, the cycle frozen in pulse mode, the flag in the drop's payload |
| Lens slot | `getLens()` takes an `ILensItem` from the reconstructor's one slot; an occupied slot refuses a second lens, and the four lenses form a 5,000 CF laser ring | the four ring items, their recipe and the `c:glass_blocks` tag ship; a right click fills the slot (the `info` line names it), a non-lens and a second lens are refused, and a dropped lens converts to the next one |
| Miner lens | `LensMining.invoke` spends 60,000 CF to swap the sighted `stone_ore_replaceables` block for a weighted-random ore from `actuallyadditions:mining_lens`, then stops the beam | the miner item, the 20 top-level `mining_lens` recipes and their tags ship; with it installed a 61,000 CF shot replaces the sighted stone (the default lens keeps it and spends only the gate). Its own craft needs crystals this package lacks, so the in-game rig **gives** the item |
| Detonator lens | `LensDetonation.invoke` spends 250,000 CF on a sourceless radius-10, `fire=true`, `ExplosionInteraction.NONE` blast at the sighted block, reaches 30 blocks and stops at any non-air sight | the jar's lens item and the `LensEffect::Detonation` branch ship: a 251,000 CF shot sets off the real `LevelRef::explode` (and lights fire) and empties the buffer. `NONE` **keeps blocks at this pin**, so the stone stays — the brief's proposed crater is not artefact-true. The lens's own craft needs crystals this package lacks, so the rig **gives** it |
| Killer lens | `LensKiller` (via `LensDeath.invoke`) hurts every living entity in the sighted block's cell for 20 damage from a fake player's `playerAttack`, at `getUsePerEntity()` 2,500 CF each; reach 15, stop at any non-air sight | `lens_of_the_killer` (not `lens_of_certain_death`, which is plain `LensDeath`) and the `LensEffect::Killer` branch ship: the `entities_in` cell box is queried before the air check, so a cow in an air cell is hurt too; the pin has no NeoForge `DamageSource`, so the source is `minecraft:player_attack` with a connectionless fake player as its causing entity. Its craft needs an enchanted book, so the rig **gives** the lens |
| Disenchanting lens | `LensDisenchanting.invoke` spends its 250,000 CF on a book + enchanted-item pair in the hit cell, moving the first enchantment onto the book; reach 5, stops only when a disenchant happened | `lens_of_disenchanting` and the `LensEffect::Disenchanting` branch ship: the two stacks in the sighted cell are scanned, the first enchantment moves onto the book (`minecraft:stored_enchantments`) and is removed from the item (`minecraft:enchantments`), both item entities are rewritten in place, and the buffer pays 250,000 CF only on success. Its craft needs empowered crystals this package lacks, so the rig **gives** the lens |
| Comparator output | `getComparatorStrength` = `floor(energy / 60000 * 15)` on the generator and the crusher, `clamp(energy / 20000, 0, 15)` on the reconstructor | the three machine Blocks declare `has_analog_output`/`analog_output`; each tick mirrors the artefact's strength from its saved buffer and wakes the comparators beside it when the step changes. The pin's hook only exposes `LevelHost` (which cannot resolve a block entity from a position), so the strength is a tick-fresh per-position mirror, not a direct NBT read |
| Double Crusher | `TileEntityCrusherDouble extends TileEntityCrusher`: six slots (input 1/2, two outputs each), one `CustomEnergyStorage(60000, 100, 0)`, 40 FE/tick per track and `getMaxCrushTime() = 150`; the button toggles `autoSplit` between slots 0 and 3 | the second machine's block entity, six-slot container, shared FE buffer, two independent tracks (each with its own timer and chance roll) and the `/actuallyadditions info` line naming both timers and all six slots ship. Two right clicks feed the two inputs; `/actuallyadditions autosplit <pos>` is the harness route to the GUI button. Its own craft needs `advanced_coil` (an Empowerer-chain item this package does not carry), so the rig **gives** the block |
| Powered Furnace | `TileEntityPoweredFurnace`: four slots (input 0 / output 1 / input 2 / output 3), one `CustomEnergyStorage(30000, 150, 0)`, `ENERGY_USE = 25` FE/tick per track, a fixed `SMELT_TIME = 80`, the vanilla `RecipeType.SMELTING` table and the same `autoSplit(inv, 0, 2)` helper | the fourth machine's block entity, four-slot container, shared 30,000 FE buffer and two smelt tracks ship; `LevelRef::recipe_for` matches vanilla smelting, so no custom recipe type is declared. Two raw-iron inputs become two ingots and spend all 4,000 FE in game against a one-input furnace that makes one ingot and leaves 2,000; `/actuallyadditions autosplit <pos>` is the harness route to the GUI button. Its own craft needs `enori_crystal` (an Empowerer-chain item this package does not carry), so the rig **gives** the block |

## Install

1. Install the [Horizon launcher](https://github.com/horizon-rust/horizon/releases).
2. Download `actuallyadditions.hmod` from the latest release (or build it below).
3. Add the package to the instance's mods; the launcher checks the manifest pin.

## Compatibility

- Horizon `7ec3f5b46c2cd06bff377e8080bffef3e7edff19` + horizon-mixins `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, Minecraft Java 26.3
- Mod API `0.2`; package kind `native-mod`; side `both`
- Package file `actuallyadditions.hmod`; pins are owned by `horizon-mod.toml`.

## Build, test and verification

Validation history is recorded per version in `VALIDATION.md`, `notes.md` and (where present) `RECEIPT.md`; the campaign runs slice acceptance in hosted GitHub Actions and the recorded logs remain the source of truth.

For maintainers inspecting a checkout: `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, then `cargo horizon-mod build`, `cargo horizon-mod check` and `cargo horizon-mod fits --build <pin>`.

Verification record:
- The ladder, package digest and in-game assertions (including fail-capable counterfactuals where recorded) for each version are in `VALIDATION.md`, `notes.md` and `RECEIPT.md` when present.

## Licensing

**Code licence:** MIT — see [`LICENSE`](LICENSE).

**Assets:** The carried blocks, items, models, textures, recipes and lang are from the MIT-licensed upstream jar; provenance and attribution are recorded in `LICENSE-NOTICE.md`.

**Attribution / source:** Actually Additions by Ellpeck and contributors. The upstream copyright and MIT notice are preserved verbatim in `LICENSE`; the Rust is a clean-room rewrite, not a translation of the Java.

**Files:** `LICENSE`, `LICENSE-NOTICE.md`.

## Links and media

- Upstream repository: https://github.com/Ellpeck/ActuallyAdditions
- Official Modrinth page: https://modrinth.com/mod/actually-additions

**Media policy:** No upstream screenshots or ARR images are copied into this repository; link the official gallery instead or use generated visuals with a recorded licence basis.

## Project guide

- `notes.md` — scope, retired-hook → SDK mapping, verification, deviations and gaps.
- `FINDINGS.md` — upstream behaviour read from the source and remaining machine list.
- `VALIDATION.md` — ladder and in-game evidence per version.
- `RECEIPT.md` — package digest and exact verification record.
