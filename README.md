# Actually Additions — Horizon port

Adds Actually Additions' energy machines and gadgets to Horizon — Coal Generator, Crusher, Atomic Reconstructor and more.

## Overview

Actually Additions is a Minecraft tech mod by Ellpeck whose machines turn fuel and crystals into power, ore processing and laser conversions.

This repository is a clean-room Horizon port shipped as one flat `.hmod` package (mod API `0.2`). It carries the Rust for the implemented machines plus the mod’s own blocks, items, models, textures, recipes and lang from the MIT-licensed upstream jar. Two Minecraft-derived jar textures are replaced by the port’s own: the Black Quartz Ore ships only its own transparent ore spots layered over `minecraft:block/stone` in the block model (layer0 stone, layer1 ore), and the Oil Generator’s top animation is a four-frame oil painting; both are written by `tools/gen_textures.py --check`.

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
- **Energizer and Enervator** — the item-charging pair: a two-slot tile with a 50,000 FE block buffer that fills an energy item (the single battery) or drains it, handing the finished item to its output slot; the drained side shares its FE to its neighbours.
- **Battery Box** — one slot holding a battery, whose own 200,000 FE buffer (1,000 a call each way) is the block’s energy capability; a charged, enabled battery pushes into the disabled batteries of the boxes beside it, split evenly, a redstone pulse toggles the enabled flag, and the comparator steps the charge.
- **Energy Laser Relays** — the basic, advanced and extreme relay network: each relay is an insert-only FE buffer (1,000 / 10,000 / 100,000) that moves what it holds to the energy acceptors beside every relay of its network, capped by the lower tier and paying the higher tier’s 5 / 8 / 10 % loss; the Laser Wrench links two relays within 15 blocks (35 while both carry the range upgrade in their one slot), and a relay’s mode cycles both / output-only / input-only.
- **Item Laser Relays** — the basic and advanced item relay network: the Item Interface beside a relay reaches every item handler beside every relay of the linked network, in the relays’ priority order (the advanced relay is +10), so items pushed into the interface arrive in the inventories at the far end; the Laser Wrench links and unlinks the pair, and only relays of one LaserType connect.
- **Fluid Laser Relay** — the third LaserType: a fill-only tank sharing the relay link graph and the Laser Wrench, moving mB between the fluid handlers beside every relay of its network (an even split, 10,000 mB a tick in the input mode, where it drains the handlers beside it). Its item comes from the Atomic Reconstructor’s 2,000 CF conversion of an energy relay.
- **Shock Suppressor** — a 300,000 FE buffer (400 FE a call in, none out) and the jar’s exact 22-box shape; while no neighbour signal powers it, each of an explosion’s listed positions and entities within five blocks costs 300 FE to spare, paid from the buffer directly until it holds less than 300 FE. Its own craft (`OAO/ACA/OAO`: four `#c:obsidians`, four Empowered Void Crystals, one Advanced Coil) crafts in a vanilla table.
- **Heat Collector** — a 30,000 FE buffer (nothing in, 80 FE a call out) and the jar’s exact 38-box shape: while at least four of its five counted neighbour cells (down and the four sides; the cell above is not counted) hold lava or magma blocks, it makes 40 FE a tick up to the 30,000 FE cap and shares a sixth of its buffer to each of its six neighbours every tick; its own craft (`IRI/AEA/ICI`: four iron bars, a repeater, two Advanced Coils, an Enori Crystal and an Iron Casing) crafts in a vanilla table.
- **Leaf Generator** — a 35,000 FE buffer (nothing in, 450 FE a call out) that harvests one leaf in its 7x7x7 cube every sixth tick for 300 FE while unpowered (only when the buffer has room for the whole leaf), breaks the leaf to air and shares a sixth of its buffer to each of its six neighbours every tick; its own craft (`CIC/ELE/CAC`: four Enori Crystals, one Iron Casing, two Empowered Restonia Crystal Blocks, one leaf and one Advanced Coil) crafts in a vanilla table.
- **Bio Reactor** — eight slots and a 200,000 FE buffer (nothing in, 800 FE a call out): while unpowered, below the cap and not burning, it takes one item from each occupied slot holding a distinct organic fuel type (a Food item, or a bonemealable block item such as a crop or sapling), sets its rate to `(amount * 2)^2` FE a tick and its burn to `200 - (int) 1.8^amount` ticks, burns down adding that rate, shares a sixth of its buffer to each of its six neighbours every tick and reports `floor(FE / 200000 * 15)` to a comparator; its own craft (`EIE/ESE/EIE`: six Empowered Enori Crystals, two Iron Casings and one sapling) crafts in a vanilla table.
- **Firework Box** — a 20,000 FE buffer (200 FE a call in, none out) and a 100-tick timer: while unpowered, a timer reaching 0 with at least 500 FE spawns a firework rocket at y+1 within two blocks of the box carrying a generated `minecraft:fireworks` component (1..4 explosions of 1..5 dye colours, trail/flicker at 0.65/0.25, the weighted shape, flight duration 1) and extracts 500 FE; a redstone signal freezes the timer, and a right click with the redstone configurator switches pulse mode, where the timer never runs and each rising neighbour edge fires one shot. Its shape is the jar's 22-box union, and its own craft (`GFG/SAS/CCC`: two gunpowder, one firework rocket, two sticks, one Iron Casing and three Enori Crystals) crafts in a vanilla table.
- **Lamp Controller and sixteen colored lamps** — a six-facing controller (placed facing away from the player) reads the redstone signal at itself on placement or a neighbour change and floods the face-adjacent lamps of the cell it faces through all six neighbours, setting each lamp’s `lit` (light 15 lit, 0 dark); each lamp toggles `lit` on an empty-hand click and recolours to the dye’s lamp keeping `lit` on a dye click (spending the dye outside creative). Each lamp crafts from four glowstone, two Palis Crystals, two dyes of its colour and one Black Quartz, and the controller from eight Restonia Crystals around any lamp.
- **Crystal blocks and the Enori/Restonia/Palis/Diamatine/Void/Emeradic crystal clusters** — the six crystal families’ blocks, shards and 9-to-1 ladders, and the six-facing clusters with their own shape and loot (silk touch takes the block, else 2-8 shards of the cluster’s colour).
- **Persistence and comparators** — broken machines keep FE/burn/progress on the dropped item (never inventory), and supported machines drive vanilla comparator outputs.

### Not yet ported

- GUI/menus (`blocked(no-single-player-mod-screen)` in this tree), the remaining machines, full redstone control, the booklet, and some crafting recipes — see `notes.md` for the current gap table.

## Feature detail

The table below preserves the slice-by-slice technical record from the previous README; newer slice detail is in `notes.md` and `VALIDATION.md`.

| | Upstream | Here |
|---|---|---|
| Generator buffer | `CustomEnergyStorage(60000, 0, 80)` | a 60,000 FE block energy capability that takes no inserts and gives 80 FE a call, every face |
| Generator output | 20 FE/t while burning | the same; any fuel the game's cooking-fuel table knows |
| Crusher buffer | `CustomEnergyStorage(60000, 100, 0)` | a 60,000 FE capability that takes 100 FE a call and gives nothing |
| Crusher cost | 40 FE/t, 100 ticks | the same, reading the jar's own `actuallyadditions:crushing` recipes |
| Crusher outputs | first result + second at `chance` | the same, with `Level.random` |
| Energy link | Energy Laser Relays | the Energy Laser Relay network (0.2.69): linked relays carry FE to the machines beside every relay of the network with their tier cap and 5/8/10% loss; the Laser Wrench links a pair within 15 blocks, or 35 with the range upgrade in both relays (0.2.70) |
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
| Energizer / Enervator | `TileEntityEnergizer` `CustomEnergyStorage(50000, 1000, 0)` and `TileEntityEnervator` `(50000, 0, 1000)`, two slots each; the Energizer pushes its buffer into the energy item in slot 0, the Enervator pulls from it (and shares its FE to all sides); a finished item (full or empty) moves to slot 1 | the two blocks, the single battery (`ItemBattery(200000, 1000)`, an item energy capability over `actuallyadditions:energy`), the three resolving recipes and both buffers ship; in game a 4,000 FE buffer charges a battery to exactly 4,000 (read back from its components), a stick leaves the buffer full, and the Enervator drains that battery into a neighbouring Crusher, all 4,000 arriving |
| Battery Box | `TileEntityBatteryBox`: one slot; `getEnergyStorage` returns the slot battery's `Capabilities.EnergyStorage.ITEM`; each tick a charged, enabled battery pushes into the disabled batteries of the adjacent battery boxes (a chain of at most 15, split evenly); a redstone pulse toggles the enabled flag; comparator `(int)(stored / max * 15)` | the block, its carried model/textures/loot and the shapeless recipe (Energizer + Enervator + Basic Coil) ship; the pin's block energy capability is static, so the battery's buffer is declared on the block and mirrored into the slot battery every tick (one tick of lag, recorded in `notes.md`), the push runs at `level_tick_post`, and in game a charged enabled battery fills the disabled one beside it by exactly what it loses, a stick in the source slot moves nothing and a lone box keeps its charge |
| Energy Laser Relay | `TileEntityLaserRelayEnergy`: a 1,000 / 10,000 / 100,000 FE cap per tier at 5 / 8 / 10 % loss, an insert-only handler on six faces, a per-world network of connection pairs, the receivers around every relay of the network split evenly with the lower cap and higher loss; `ItemLaserWrench` links two relays within the shorter range (`MAX_DISTANCE` 15, `MAX_DISTANCE_RANGED` 35 while the relay's one slot holds the range upgrade) | the three relay blocks, the wrench and the four resolving recipes ship; the link table lives in each relay's saved compound (the pin has no network helper), the transfer runs at `level_tick_post` from the relay's buffer, and in game a 100 FE charge over one basic relay delivers exactly 95 to the far crusher (92 advanced, 90 extreme), an unlinked relay keeps its FE, and a fuelled generator feeds a linked network. The range upgrade (0.2.70) ships with its recipe: a click puts it in the slot (the `info` line names it), a 20-block pair links only when both relays carry one (the shorter reach is the limit), and taking it out prunes the link so the next charge stays in the relay |
| Item Laser Relay | `TileEntityLaserRelayItem`: the same relay graph at `LaserType.ITEM`, collecting the item handlers around every relay of its network for the Item Interface, with a saved priority the advanced relay raises by ten and empty whitelist filters (the GUI configures them) | the basic and advanced blocks, their carried models/loot and the advanced relay's shapeless craft ship; the Item Interface beside a relay proxies the network's handlers in priority order, and in game a fed coal crossed a linked pair into the far chest (the interface left empty) while an unlinked pair held it, the advanced relay's chest was served before the basic one's, and the wrench refused an item-to-energy link. The basic relay's own recipe is a laser conversion of the fluid relay; `actuallyadditions:laser/laser_relay_item` (2,000 CF plus the gate) now ships (0.2.74) and is proved in game by dropping a fluid relay in the Atomic Reconstructor's beam |
| Fluid Laser Relay | `TileEntityLaserRelayFluids`: `LaserType.FLUID`, six forwarding fluid handlers (a fill transmits through the network, a drain is empty), the receivers around every relay of the network probed by a simulated fill and split evenly, and in the input mode `doFluidInteraction` drains the neighbouring handlers at `FLUID_LASER_TRANSFER_RATE` (10,000 mB) | the block, its carried model/texture/loot and the 2,000 CF laser conversion from an energy relay ship; the port has no synchronous proxy, so the relay stages in a fill-only 10,000 mB tank that its level tick moves over the network (recorded in `notes.md`), and in game a water cauldron beside an input-mode relay drained through a linked pair into the cauldron beside the far relay while an unlinked pair held both |
| Lamp Controller and lamps | `BlockLampController` (`FullyDirectionalBlock`, `defaultPickProps()`) and `BlockColoredLamp` (`mapColor NONE`, `instrument HAT`, `strength(0.5, 3.0)`, `lit` state, light 15 lit / 0 dark): `onPlace`/`neighborChanged` flood the face-adjacent `BlockColoredLamp`s from `pos.relative(FACING)` through all six neighbours with `getBestNeighborSignal(pos) > 0`; an empty main-hand click toggles `lit` (`UPDATE_INVISIBLE`) and a `DyeItem` click recolours keeping `lit` (`UPDATE_CLIENTS`), spending the dye outside creative | the controller (end-rod template, default facing north, full-cube shape, placement facing away from the player) and all sixteen lamps (stone template with `lit`, `state_light` 15/0 and `map_color` 0, `instrument HAT`, hardness 0.5 / resistance 3.0) ship with their loot tables, the `#actuallyadditions:lamps` tag and all seventeen crafts; in game the north-facing controller lit its faced chain (including a branch, an upper lamp and two colours) from a redstone block while a gapped lamp, a lamp behind it and a far lamp stayed dark, unpowering darkened the chain, an empty-hand click toggled one lamp, a survival red dye click made `lamp_red` keeping `lit=true` and spent one dye, a creative blue dye click kept its dye, and a player-placed controller read `facing=north` |

## Install

1. Install the [Horizon launcher](https://github.com/horizon-rust/horizon/releases).
2. Download `actuallyadditions.hmod` from the latest release (or build it below).
3. Add the package to the instance's mods; the launcher checks the manifest pin.

## Compatibility

- Horizon `0632bb989214233e82dcd837950a521c15d97d02` + horizon-mixins `4b21053b491513f3991272cca1898e39889de06c`, Minecraft Java 26.4.1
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
