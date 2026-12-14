# Actually Additions → Horizon — port notes

Ported from **Actually Additions 1.3.26** (`Ellpeck/ActuallyAdditions`, **MIT**),
Minecraft Java 1.21.1 NeoForge, from the ATM10 jar
`actuallyadditions-1.3.26+mc1.21.1.jar` (Modrinth SHA-1
`bd1826f117065dc3d73f0a7197091a4c37829a06`; provenance:
`ports/_shared/carry-work/actuallyadditions/SOURCE.md`). Upstream source read
for behaviour only (commit `cd9d9c63…`), this is a clean-room Rust rewrite.

**Licence:** MIT → **rank 0 (permissive)**. Local-only until the maintainer
approves publishing (ARCHITECTURE.md §8); MIT allows derivatives, approval is
still required. Ported now because it is the next P0 `content/machines` row
with no mod dependency and a permissive licence.

**Class + tier:** `content` · **machines** (`ports/ledger.csv`). Approach per the
pin's `docs/modpacks.md` ("What packs need and what runs today"): block entities
with ticks, containers, a capability (energy), a custom recipe type and a
command — not a data-only carry. Details: [`FINDINGS.md`](FINDINGS.md).

## Slice 1 scope

The **Coal Generator** and the **Crusher** only:

- their blocks/items, loot tables, names, models/textures (carried from the jar),
  the two machine crafting recipes, 49 `actuallyadditions:crushing` recipes and
  the two advancements;
- a block entity per machine (API 15/17), a container (API 16), an FE buffer
  (API 142), the generator's tick and the crusher's recipe/energy tick;
- the generator→adjacent-crusher energy link, a right-click insert/refusal
  surface (no GUI in this slice) and `/actuallyadditions info <x> <y> <z>`.

Everything else in the mod — Double Crusher, the other ~45 machines, the GUI,
redstone control, energy relays/cables, the crafting chain, worldgen, booklet —
is a recorded gap below, not a silent claim.

## Behaviour read from upstream

| Area | Upstream | This port |
|---|---|---|
| generator buffer | `CustomEnergyStorage(60000, 0, 80)` | API 142 buffer `energy`, capacity 60,000, insert 0, extract 80, all faces |
| generator output | 20 FE/t while burning | same |
| fuel | `stack.getBurnTime(RecipeType.SMELTING)` | the engine's `minecraft:cooking_fuel` via `Providers::burn_time` (so modded fuels work) |
| refuel gate | not powered, burn 0, buffer not full | same (`runtime::Generator::wants_fuel`) |
| fuel consumption | one item; containers return (lava bucket → bucket) | same (`ItemInfo::remainder`) |
| crusher buffer | `CustomEnergyStorage(60000, 100, 0)` | API 142 buffer, insert 100, extract 0 |
| crusher cost | 40 FE/t while crushing | same |
| duration | 100 ticks | same |
| outputs | first result + second at `roll <= chance` | same, `level.random.nextFloat()` |
| output room | same item with room in slot 1, and slot 2 when there is a bonus | same (`runtime::can_crush`) |
| slots | generator 1 (fuel); crusher 3 (input, out1, out2) | same; automation inputs `[0]`, crusher outputs `[1,2]` |
| comparator | `floor(energy / 60000 * 15)` | in the info line; **not** exposed to vanilla comparators (gap) |
| `lit` | crusher `lit` = energy ≥ 40, light 12 | not set (gap) |
| break | item carries the `actuallyadditions:energy` component | not carried (gap): a broken machine loses its FE |

## Hooks

| Hook (API) | Helper | What it does |
|---|---|---|
| `block_entity` (15) | `block_entity.rs` | Both machines get a block entity. |
| `block_entity_ticks` (15) | `ticks.rs` | Both tick on the server. |
| `block_entity_container` (16) | `container.rs` | 1 fuel slot / 3 crusher slots, all faces. |
| `block_entity_energy` (142) | `energy.rs` | FE buffers (`Capabilities.Energy.BLOCK`). |
| `block_entity_tick` (17) | `tick.rs` | Generator burn/FE, crusher recipe/energy/progress. |
| `level_tick_post` (23) | `level_tick_post.rs` | Move queued generator FE into adjacent crushers (`native_move_energy`). |
| `right_click_block` (21) | `right_click.rs` | Insert fuel/recipe input; claim the click (no GUI); refuse non-fuel/non-recipe. |
| `register_commands` (8) | `register.rs` | `/actuallyadditions info`. |
| `perform_command` (8) | `perform.rs` | The command body. |
| `world_lifecycle` (v1) | `world.rs` | Drop the parsed recipe cache and the push queue per world. |

**The pin has an FE hook.** The brief's "no FE hook exists" was true at older
pins; at `1d63e0a5` **API 142** declares a `Capabilities.Energy.BLOCK` buffer
whose amount is the int `energy` in the block entity's saved compound, with
`native_energy`, `native_energy_insert/extract` and `native_move_energy`
(`crates/horizon-client/src/game/machines/native_energy.rs`). Using it keeps the
energy in the BE's NBT as the brief says, while making the buffers real FE for
other mods. Cross-block exchange stays inside this mod (a generator→crusher
link), per ARCHITECTURE.md §3.

`native_energy_at` refuses a block entity that is ticking at that moment, so the
generator queues its adjacent crushers and the transfer runs at
`level_tick_post`, where both are in the world. There is no Energy Laser Relay in
slice 1: adjacency is the documented stand-in for a relay.

## Command (harness addition)

`/actuallyadditions info <x> <y> <z>` (no permission level) prints, for the
machine at that position:

```
Coal Generator at 0,100,0: 1940/60000 FE (comparator 0, burning 1503/1600 ticks, t=324)
Crusher at 1,100,0: 3600/60000 FE (comparator 0, progress 0/100, input empty, crushing into nothing, bonus none, t=607)
```

It is a **harness/observability addition**, not upstream gameplay: there is no
FE hook readout for players and no GUI in this slice; the thread needs a way to
see stored FE, burn and progress. It is recorded here so nobody mistakes it for
an upstream command. (`t=` is the world game time, added so the e2e can tell a
fresh reply from a stale one.)

## Verification

Pin **`1d63e0a5a37a7a708eb0b32b49bf0dfeb28ed8a9`**, mixins
**`5a64af938ec86b00d53d16a408aabc0038fb3e57`** (schema 6); checkouts
`ports/_shared/pins/horizon-1d63e0a` / `horizon-mixins-5a64af9`. Every build ran
through `ports/tools/build-slot.sh` with `CARGO_INCREMENTAL=0 HORIZON_MIXINS=…`,
never a bare cargo; the e2e ran with the pin-matched shared `horizon-ctl`
(`ports/_shared/bin/horizon-1d63e0a5/horizon-ctl`) and the port's fast game.

### Ladder

| Step | Command | Result |
|---|---|---|
| format | `cargo fmt --all` + `rustfmt` on the helpers | clean |
| lints | `cargo clippy --all-targets --locked --offline -- -D warnings` | exit 0, 0 warnings |
| runtime tests | `cargo test --locked --offline` | **15 passed**, 0 failed (TDD: 14 red first, then 15 green incl. the ingredient upgrade) |
| staged check | `python3 tools/horizon.py check --horizon …/pins/horizon-1d63e0a` | `cargo_exit: 0`, **0 warnings** (`target/horizon-check.log`) |
| embedded tests | `python3 tools/horizon.py test …` | `15 passed; 0 failed; 1240 filtered out` (`target/horizon-test.log`) |
| fast build | `python3 tools/horizon.py build …` | `cargo_exit: 0`, binary in the slot target |
| e2e | `build-slot.sh e2e … -- tools/e2e.sh` | **PASS**, `EXIT:0` |
| fail-capability | `SELFTEST=1 tools/e2e.sh` | **exit 1** at the generator assertion |
| content `.hmod` | `horizon-mod build` + `check` | **62,930 B**, SHA-256 `8435a3da…3ee7`, **80 files**, content only, API 0.2 |
| native `.hnmod` | `python3 tools/package.py` | **16,463 B**, SHA-256 `a7b7c9b8…dcb14` |
| load-check | `tools/hmod-load.sh` (shared 1d63e0a5 game) | **PASS** with `--dev-mod <hmod>`; the same ids are refused without it (block stays bedrock) |

Evidence: `ports/_shared/evidence/actuallyadditions/{e2e,e2e-selftest,hmod-load,horizon-check,horizon-test,horizon-build}.log`.

### In-game scenario (quoted from `e2e.log`)

```
  arena: y=100.0 floor(0,99,3)=minecraft:stone feet(0,100,3)=minecraft:air
  block(0,100,0) = actuallyadditions:coal_generator
  block(4,100,0) = actuallyadditions:crusher
  after 40 ticks: Coal Generator at 0,100,0: 0/60000 FE (comparator 0, burning 0/0 ticks, t=198)
  click: {"ok":true,"block":"actuallyadditions:coal_generator","inventory_change":{}}
  after the click: Coal Generator at 0,100,0: 920/60000 FE (comparator 0, burning 1554/1600 ticks, t=273)
  has(0,100,0) minecraft:coal x4: ok
  generator alone: 1940 FE, burn 1503
  far crusher: no output
  started: Crusher at 1,100,0: 1640/60000 FE (comparator 0, progress 9/100, input minecraft:coal_ore x1, crushing into minecraft:coal x3, bonus none, t=488)
  finished: Crusher at 1,100,0: 3600/60000 FE (comparator 0, progress 0/100, input empty, crushing into nothing, bonus none, t=607)
  has(1,100,0) minecraft:coal x3: ok
  stone refused by both machines (no item taken, no block placed)
  after relaunch: Coal Generator at 0,100,0: 0/60000 FE (comparator 0, burning 1072/1600 ticks, t=756)
  crusher after relaunch: Crusher at 1,100,0: 6740/60000 FE (comparator 1, progress 0/100, input empty, crushing into nothing, bonus none, t=765)
PASS: a fuelled generator made FE, the adjacent crusher took it and crushed coal ore into 3 coal, an unfuelled generator made nothing, a crusher without FE crushed nothing, stone was refused by both, and the machines survived a relaunch
EXIT:0
```

Controls in the run: an unfuelled generator stores 0 FE for 40 ticks; a crusher
with no source stays at 0 FE and crushes nothing (its coal ore is untouched); a
stone click is refused by both machines and places no block; the coal stack
shrinks by one when the burn starts. `SELFTEST=1` flips the generator's energy
expectation and the run fails at it (`FAIL: SELFTEST flipped: the generator made
1920 FE, not 0`, exit 1), so the scenario can fail.

## Deviations and gaps (slice 1)

1. **No GUI/screen.** Upstream opens a container screen; this slice inserts by
   right-click or automation and reads state through `/actuallyadditions info`.
   The GUI, its textures and shift-click routing are deferred.
2. **`lit` is never set.** Upstream sets the crusher's `lit` (light 12) and the
   generator's smoke/`CRIT` random-tick particles; this slice writes no block
   state (the carried `lit=false` model is what shows). The furnace template's
   `lit` light 13 would apply if it were set.
3. ~~**Breaking a machine loses its FE.**~~ **Closed by slice 2 (0.2.2)**: a broken machine's
   saved compound travels as vanilla `minecraft:block_entity_data` and is clamped back when the
   item is placed again (see "Slice 2" below).
4. **The two machine recipes ship but do not craft yet.** They need
   `black_quartz`, `restonia_crystal`, `iron_casing` and `basic_coil` (later
   slices); the `c:` tags those recipes use are not in 26.3 either.
5. **2 of the 49 crushing recipes are skipped**: `black_quartz_ore` and `rice`
   name Actually Additions items not in this slice (one debug log line per
   cache rebuild).
6. **The bonus roll is unit-tested, not asserted in-game**: the 50 % gravel
   bonus is random; the run proves the guaranteed output (coal ore → 3 coal).
7. **No comparator output.** `comparator_strength` is computed (and printed), but
   no `has_analog_output` hook is declared, so a vanilla comparator beside a
   machine reads its container fullness, not its FE.
8. **No client sync** of energy/progress (`block_entity_update_tag` is not
   used); there is no GUI to show them anyway.
9. **No sounds/particles/animations** beyond the carried block models'
   `.mcmeta` animations (`crusher_rotation_animation`, generator fire).
10. **The energy link is adjacency, not a relay.** Upstream machines move FE
    through Energy Laser Relays; slice 1 moves generator→crusher at
    `level_tick_post`, 80 FE/call from the generator, 100 FE/call into the
    crusher (the buffer limits).
11. **Fuel-slot automation is insert-only** (`outputs: []`); upstream lets
    automation take a non-fuel item back out.
12. **No Double Crusher, auto-split, redstone gating, config, JEI/booklet,
    worldgen, or any of the other machines** listed in `FINDINGS.md`.
13. `ctl container` reports mod containers and inserts into their `inputs`
    slots; on a block with no `inputs` (none here) it would refuse. A hopper path
    was not exercised in-game in this slice.

## Harness findings (for the next machine port)

- `ctl messages` lists chat **newest first**: the newest reply is `head -1`, not
  `tail -1` (a `tail -1` picked the previous reply for several runs).
- Chat command replies arrived ~2 s (≈40–60 ticks) after the send in this
  environment: poll for a *new, different* line (the `t=` field makes each reply
  unique) instead of waiting a fixed 4 ticks.
- The action-bar field (`messages.action_bar`) was `null` for the refusal
  messages in a headless run; the refusals are proven by state (no item taken, no
  block placed), not by the message.
- An **Overworld arena at y=100** (`ctl tp` + `fill`) is reliable; the earlier
  `execute in minecraft:the_end run tp @s` left the player in the void when the
  End chunk was not loaded yet.
- The shared build-slot target holds the **last port's** game binary: a `run`
  without a build can execute another port's game. Always run the e2e through
  `build-slot.sh e2e` (or build + e2e in one lease); the run above checked
  `strings <game> | grep 'actuallyadditions info'` = 1 before launching.
- `ctl container X Y Z` lists slots and inserts into the container's `inputs`;
  it needs the block to be a registered mod container at that state.
- `ctl chat "/actuallyadditions …"` is required (`ctl command` runs the console
  path and bypasses `perform_command`).

## Artifact rebuild at the campaign pin (2026-11-09)

**Mode B** — the pin was already the campaign pin (`1d63e0a5` / mixins
`5a64af93`); the delivered packages were older than the sources and the port
had no `.hnmod`, so a port with 10 injections had no valid native artifact.
Rebuilt both from the tree in one build-slot lease, then re-ran the ladder and
the e2e.

| Step | Command (through `ports/tools/build-slot.sh`) | Result |
|---|---|---|
| fmt | `cargo fmt --all -- --check` | exit 0 |
| clippy | `cargo clippy --all-targets --locked --offline -- -D warnings` | exit 0, **0 warnings** |
| runtime tests | `cargo test --locked --offline` | **15 passed**, 0 failed |
| stage | `python3 tools/horizon.py stage` | exit 0, `stage_changed: true`, revision `1d63e0a5a37a` |
| staged check | `python3 tools/horizon.py check` | `cargo_exit: 0`, **0 warnings** |
| embedded tests | `python3 tools/horizon.py test` | `cargo_exit: 0`, **15 passed / 0 failed / 1240 filtered** (`game::actuallyadditions::`) |
| package | `tools/package.sh` | both artifacts built (hashes below) |
| e2e default | `build-slot.sh e2e … -- tools/e2e.sh` | `PASS` + `EXIT:0` (see below) |
| e2e selftest | `SELFTEST=1` | `FAIL: SELFTEST flipped: the generator made 1920 FE, not 0` + `EXIT:1` |

Artifacts (delivered in the port, never `target/`):

| File | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `content/actuallyadditions.hmod` | 62,930 B | `8435a3da0638c1a5b8818f82dbe2dfef51bae3c185759aff332776753ee762e7` | 80 |
| `actuallyadditions.hnmod` | 16,463 B | `a7b7c9b815a0607a5fad6bfed02fbc36bb2822779296e41c73f618817e6dcb14` | 14 |

The e2e (Overworld arena, y=100, `--dev-mod content`, shared `1d63e0a5`
`horizon-ctl`, the port's own fast game) printed: an unfuelled generator stays
`0/60000 FE`; a coal right-click starts the burn (`1555/1600` ticks) and FE
reaches `1920`; an adjacent crusher takes the FE and turns `coal_ore ×1` into
`coal ×3`; a crusher with no source stays at `0 FE` and crushes nothing; stone
is refused by both machines without taking an item or placing a block; the
generator's burn and the crusher's FE/output survive `save` + quit + relaunch.
The selftest asserts the false `0 FE` expectation and exits 1, so the scenario
can fail.

`python3 ports/tools/check-e2e-logs.py actuallyadditions --strict` →
`ok e2e-selftest.log FAIL + EXIT:1`, `ok e2e.log PASS + EXIT:0`, rc 0.

Skills: superpowers/using-superpowers, brainstorming, writing-plans, test-driven-development, systematic-debugging, verification-before-completion; BeautifulRust/rust-best-practices

## Content embedded in the bundle; re-verified in game (2026-11-10)

**Beat: one file per project.** The registry takes one `file` per version, so a
port that ships a `.hmod` *and* a `.hnmod` cannot be listed faithfully. This port
now follows the AE2 pattern proved on `charginggadgets` (PR #526): the built
content mod travels **inside** the bundle at
`mixins/actuallyadditions/data/actuallyadditions-content.hmod`, and `mixins/actuallyadditions/embedded_content.rs`
compiles it in with `horizon_client::native_data!` and injects it at
`content_root` (`target = "horizon_client::game::mods::content_root"`,
`kind = "HEAD"`, `cancellable = true`). The helper writes the file to
`.horizon-cache/actuallyadditions-embedded-content.hmod` once, appends it to the dev-mod list
and returns the merged root; the recursive call stops at its own
`dev.contains(&file)` guard, so the vanilla body runs once. The `.hmod` stays in
`content/` as the build input; `tools/package.py` refuses a stale copy in `data/`.

**Proved with no `--dev-mod`:** the e2e launches the game *without* passing the
content folder, so every content id and every behaviour it asserts comes from the
bundle. `EMBEDDED=1` is the flag; the launch line passes an empty dev-mod list.

| Artifact | Size | SHA-256 | Entries |
|---|---:|---|---:|
| `content/actuallyadditions.hmod` (input) | 62,930 B | `8435a3da0638c1a5b8818f82dbe2dfef51bae3c185759aff332776753ee762e7` | 80 |
| `actuallyadditions.hnmod` (deliverable, embeds it) | 67,354 B | `5556eb05a06e27ad5770bc6464c5424536d6da0da5cd147fedaf2a5177e215d8` | 16 |

E2E (one lease each, `CARGO_INCREMENTAL=0`, shared `1d63e0a5` `horizon-ctl`, the
port's own fast game): default `PASS` + `EXIT:0`; `SELFTEST=1` `FAIL` + `EXIT:1`.

`python3 ports/tools/check-e2e-logs.py actuallyadditions --strict` → every log carries its
own `PASS`/`FAIL` + `EXIT:` pair. `python3 ports/tools/upstream_ready.py actuallyadditions` →
**READY (exit 0)**.

## Reviewer repairs (2026-11-11) — PR review items and what changed


Each item below is quoted from `ports/_shared/horizon-mods/reviews/pr-*-actuallyadditions.md` (the review is the specification), with what this repair did about it.

- **Reviewer:** registry artifact delivery
  **Repair:** **Staging (orchestrator, not ours)**: the artifact is not in registry release/staging as `<sha256>.<ext>`; the orchestrator answers it with `horizon-mods#686` (no write access to the registry's releases). Every repackaged artifact below has a fresh sha256 for that re-push, and the author release must be re-uploaded from the port repository.
- **Reviewer:** licence notice
  **Repair:** `LICENSE` + `LICENSE-NOTICE.md` in the `.hnmod`, `data/actuallyadditions/license/` in the carried `.hmod`.

Skills: superpowers/using-superpowers,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Migration to the SDK format (0.2.0, 2026-11-18)

Horizon's mod-API merge (#16941, launcher ≥ 0.2.70; PR #17992 cleans up the old files) retired
`.hnmod`: the registry closed this port's former submission **#790** (`actuallyadditions` 0.1.0)
on 2026-11-18 with the format purge. **0.2.0** is the same behaviour republished as one flat SDK
`.hmod`; `src/runtime.rs` and its 15 tests are **byte-identical**. The reference recipes were
`ports/enderstorage/notes.md` and `ports/naturesaura/notes.md` → "Migration to the SDK format"
(block entities, containers, commands) and `ports/mekanismgenerators/src/{lib,heat_generator}.rs`
for a *generator* with a fuel slot, an output-only FE buffer and a `/… info` command at this SDK.

Pins: SDK nightly **`0b14f8acfd97fa2c750e42795249dcc981178ca4`** (2026-11-18, `package_format` 6,
`content_api` "0.2", rust 1.99.1), mixins **`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`**,
`cargo-horizon-mod` from `horizon-rust/horizon@main`. The pinned SDK is cached in-tree at
`../_shared/sdk/0b14f8a/` and copied into `.horizon/sdk/` (gitignored) for offline builds.

### What moved, and where the retired tree is

The retired layout was **moved** (never copied) into
`ports/_shared/evidence/actuallyadditions/retired-hnmod-0.1.0/` **before the first
`cargo horizon-mod build`** — the tool refuses any root that holds a non-package path
(`unexpected package path: tools/audit/src/main.rs` was the last such refusal in this campaign).
Nothing was deleted: `mixins/`, `actuallyadditions.hnmod`, `compatibility.json`,
`rust-toolchain.toml`, `Cargo.lock`, the repo `AGENTS.md`, `.github/`, the retired `tools/`
(`horizon.py`, `package.py`, `package.sh`, `test_stage.py`, `test_template.py`,
`stamp_license.py`, `hmod-load.sh`, `audit/`), and the old `content/` (with its own
`horizon-mod.toml`, `README.md`, built `actuallyadditions.hmod` and `patches/`) are all there.

| 0.1.0 path | Now | Evidence |
|---|---|---|
| `mixins/actuallyadditions/runtime.rs` | `src/runtime.rs`, **copied with `cp`, `cmp`-checked** | `retired-hnmod-0.1.0/mixins/actuallyadditions/runtime.rs` |
| `mixins/actuallyadditions/support.rs` (664 lines) + 11 hook helpers | `src/support.rs` (glue, 2 Parts) + `src/lib.rs` (the one `Hooks`) | `retired-hnmod-0.1.0/mixins/actuallyadditions/` |
| `mixins/actuallyadditions/horizon-mixin.toml` (11 `[[injection]]`, 2 `[[module]]`) | no plan: `Registrar` declarations + typed `Hooks`/Part methods | `retired-hnmod-0.1.0/mixins/` |
| `mixins/actuallyadditions/data/actuallyadditions-content.hmod` + `embedded_content.rs` (AE2 pattern) | **gone**: the package carries `assets/` and `data/` itself | `retired-hnmod-0.1.0/mixins/` |
| `content/assets/`, `content/data/` | the package root: `assets/`, `data/` (79 files, diffed byte for byte) | `retired-hnmod-0.1.0/content/` |
| `content/horizon-mod.toml` (id 1.3.26, content only) | merged into the root `horizon-mod.toml` (`version = "0.2.0"`, `[native]`) | `retired-hnmod-0.1.0/content-manifest/` |
| `content/actuallyadditions.hmod` (62,930 B, content carry) | not needed: content and code are one package | `retired-hnmod-0.1.0/content-manifest/` |
| `content/patches/assemble.py` | `tools/assemble_content.py`, writing `assets/` + `data/` at the root | re-run: 79 files unchanged |
| `actuallyadditions.hnmod` (67,354 B, 16 entries, embeds the content) | `actuallyadditions.hmod` (95,503 B, 90 entries, native + content) | `retired-hnmod-0.1.0/` |
| `compatibility.json`, `rust-toolchain.toml` | `[native]` in `horizon-mod.toml`; the launcher's toolchain builds | `retired-hnmod-0.1.0/` |
| `tools/stamp_license.py` (wrote `content/data/…/license/`) | `tools/stamp_license.py`, now writing `data/actuallyadditions/license/` at the root | retained |

**Kept and updated:** `tools/e2e.sh` (now drives a launcher-built game), `tools/assemble_content.py`,
`tools/stamp_license.py`, `FINDINGS.md`, `VALIDATION.md`, `README.md` (rewritten),
`LICENSE`, `LICENSE-NOTICE.md`. **Not kept:** `Cargo.lock` (trap 2).

### File map (0.2.0)

| Path | What it is |
|---|---|
| `horizon-mod.toml` | the only manifest and identity: `id = "actuallyadditions"`, `version = "0.2.0"`, `api = "0.2"`, `side = "both"`, `capabilities = ["registries"]`, `[native]` pinned to `0b14f8a`/`e59da90` |
| `Cargo.toml` | one crate, `edition = "2024"`; `horizon-mod-api` from `.horizon/sdk/` **only** — the `serde_json = "=1.0.151"` this row used to carry was removed in 0.2.9, when the registry's R9 refused it (see "The registry's R9") |
| `src/lib.rs` | the one `#[mod_api::horizon_mod] impl Hooks`: `register`, `register_commands`, `run_mod_command`, `level_tick_post`, `world_lifecycle` — five methods, each one line into `support` |
| `src/support.rs` | all the game glue: the two block-entity Parts (click + tick), the container/energy declarations, the recipe cache, the energy push, the command body. 11 unit tests |
| `src/runtime.rs` | the pure truth (generator, crusher, recipe parser), **byte-identical**, 15 tests |
| `assets/`, `data/` | the carried content (20 + 61 files): blocks, items, models, textures, lang, loot, the two machine recipes, 49 crushing recipes, advancements, the pickaxe tag, the licence copies |
| `tools/` | `assemble_content.py` (the carry and its five patches), `stamp_license.py`, `e2e.sh` |
| `actuallyadditions.hmod` | the deliverable (95,503 B, sha256 `2367bd09…c311`) |

### Helper → hook table

Each former `[[injection]]` helper is now one typed method, a Part method or a `Registrar`
declaration; the helper file itself is gone. A hook with no home is a gap, not a silent deletion.

| 0.1.0 injection (hook, API) | 0.2.0 | Mapping notes |
|---|---|---|
| `embedded-content` (`content_root` HEAD, cancellable) | **none** | one flat `.hmod` carries the content: nothing to write out or append to the dev list |
| `block-entity` (15) | the two **block entity types** in `Hooks::register` (`block_entity_type("coal_generator"/"crusher").blocks(…)`) | the declaration owns the type id; `BlockEntityPart::block_entity` answers the empty starting compound |
| `block-entity-ticks` (15) | `BlockEntityPart::block_entity_ticks` → `event.ticks = true` | asked per block state when a world opens |
| `block-entity-container` (16) | `Registrar::block_container` with `support::generator_container()` / `crusher_container()` | a declaration keyed by the block, not a hook with a shared output: the PR #674 review's hazard cannot recur |
| `block-entity-energy` (142) | `Registrar::block_energy` with `support::generator_battery()` / `crusher_battery()` | the amount is still the int `energy` in the saved compound; the buffers are upstream's `CustomEnergyStorage(60000, 0, 80)` / `(60000, 100, 0)` |
| `block-entity-tick` (17) | `BlockEntityPart::block_entity_tick` on `GeneratorPart` / `CrusherPart` | two Parts, so neither has to check its own id; `event.entity.nbt` (a checked view) and `event.entity.items` are the payload |
| `level-tick-post` (23) | `Hooks::level_tick_post` → `support::on_level_tick_post` | the queue holds `(LevelRef, pos)` instead of `(dimension, pos)`; the move is `fn:move_energy` over `level.capability(&ENERGY, …)`, the counterpart of `native_move_energy` |
| `right-click-block` (21) | `BlockPart::use_item_on` + `use_without_item` on both Parts | the SDK splits the two hands into two methods; `Some(Success)` replaces the 0.1.0 `*canceled = true`. `use_item_on` is the block's own method, i.e. after the engine's sneak/place checks (recorded difference) |
| `register-commands` (8) | `Hooks::register_commands` → `support::declare_commands` | `NativeCommand::new` → `Command::new`, same usage string (`<pos:block_pos>` parses the 0.1.0's three words) |
| `perform-command` (8) | `Hooks::run_mod_command` → `support::run_command` | typed `CommandInvocation` (`BlockPos([i32; 3])`), not a split line; the printed text is byte-identical |
| `world-lifecycle` (v1) | `Hooks::world_lifecycle` → `reset_recipes()` + `clear_push_queue()` | the SDK's `WorldPhase` has only close/fail variants; the 0.1.0 code also reset on every phase, so nothing is lost |
| `[[module]] runtime` / `[[module]] state` | `pub mod runtime;` / `pub mod support;` | same two roles, now ordinary modules of the package crate |

### Behaviour that changed with the format (deliberate, and why)

- **The click is the block's `useItemOn`, not a pre-block `RightClickBlock`.** A sneaking player
  holding a placeable stack now places it instead of having the click claimed by the machine
  (vanilla skips block use for that case); a normal click, a refusal (stone) and the empty-hand
  status are unchanged, and the item is still never placed on the machine.
- **No log line for an unreadable crushing recipe.** The SDK exports no logger and a mod may not
  add a crate, so the one `log::debug!` ("N crushing recipes of M were unreadable") is gone; the
  recipe is still skipped, and the `/actuallyadditions info` line still names what the input slot
  crushes into, so a missing recipe is visible in the readout.
- **The chunk is marked changed only when something moved.** 0.1.0 called `mark_modified`
  unconditionally after `store_*`; the Part answers `BlockEntityTickReply::Unchanged` when the
  state and the fuel slot came out the same, so an idle machine no longer dirties its chunk
  (a performance difference only).
- **The creative hand is the SDK's own rule.** `ItemPlace::extract` gives from a creative player's
  hand without losing any, so the explicit `game.creative` check is gone; the behaviour is the same.
- **`/actuallyadditions info` keeps its exact bytes** (the 0.1.0 e2e assertions still match): the
  generator and crusher lines, the `t=` field and "No Actually Additions machine there." are pinned
  by tests in `src/support.rs`.

### The ladder (all inside one build slot, `CARGO_INCREMENTAL=0`, no `--target-dir`)

`build-slot.sh` speaks the retired staging tool, so the SDK ladder runs **directly in the port**
inside the lease (the slot is the guard, not the driver; `BUILD_LOCAL=1`, since the far box is not
the one holding the SDK copy).

| Step | Command | Result |
|---|---|---|
| runtime only, before any glue | `cargo test --offline` | **15 passed**, 0 failed (`evidence/actuallyadditions/sdk-test-runtime-only.log`) |
| glue first red | `cargo test --offline` with the glue's bodies at `todo!()` | **15 passed, 11 failed** — every glue test panicked at `not yet implemented` (`sdk-test-glue-red.log`) |
| tests | `cargo test --offline` | **26 passed**, 0 failed (15 `runtime::`, 11 `support::`) — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check` (**not** `--all`: that checks the fetched SDK) | exit 0, empty diff — `sdk-fmt.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build` | `SDK 0b14f8a … in ./.horizon/sdk`, `Built ./target/horizon-mod/actuallyadditions.hmod` — `sdk-build.log` |
| same package twice | the same build again | 95,503 B, `2367bd09…c311` both times — `sdk-build-second.log`, `sdk-sha256.txt` |
| registry check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.0 (native-mod, format native-1/0b14f8a…/e59da90…, for 26.3)`, **95,503 bytes**, sha256 `2367bd09…`, **EXIT 0** — `sdk-check.log` |
| machine form | `… check … --json` | `sdk-check-json.log` |
| fits the pinned build | `cargo horizon-mod fits actuallyadditions.hmod --build nightly` | `Actually Additions:` / `0b14f8a  made for`, **EXIT 0** — `sdk-fits.log` |
| runtime untouched | `unzip -p actuallyadditions.hmod src/runtime.rs \| sha256sum` | `df6c993a…c683` = `src/runtime.rs` = the retired file, byte for byte — `sdk-runtime-sha256.txt` |
| content carry unchanged | re-ran `tools/assemble_content.py` + `tools/stamp_license.py` | 79 carried files identical (`sha256sum` diff empty); the two licence copies added under `data/actuallyadditions/license/` |

`check` output:

```
actuallyadditions 0.2.0 (native-mod, format native-1/0b14f8acfd97fa2c750e42795249dcc981178ca4/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)
  95503 bytes, SHA-256 2367bd09250116d2f57496b99212276f70399610965cc60feae52256fbb3c311, unsigned
  native source: unsandboxed; not executed by the registry check. Compile and test against the exact pinned Horizon and Mixins revisions before review.
```

`fits` output:

```
Actually Additions:
0b14f8a  made for
```

The archive is **90 entries**: `horizon-mod.toml`, `Cargo.toml`, `README.md`, `LICENSE`,
`LICENSE-NOTICE.md`, `uses.json`, `src/{lib,runtime,support}.rs`, `assets/actuallyadditions/**`
(20), `data/actuallyadditions/**` (60), `data/minecraft/tags/block/mineable/pickaxe.json` (1).
**No `Cargo.lock`** (`sdk-entries.txt`).

### `uses.json` (from the package)

`sdk-uses-summary.txt`: **397 surface entries** for `made_for 0b14f8a` — **9 hooks**
(`block_entity`, `block_entity_ticks`, `block_entity_tick`, `use_item_on`, `use_without_item`,
`level_tick_post`, `register_commands`, `run_mod_command`, `world_lifecycle`), 5 part kinds,
**42 methods** (`Register`'s `block_key`/`block_container`/`block_energy`/`block_entity_type`/
`block_entity_part`/`block_part`, `LevelRef::capability`/`block`/`game_time`/`with_random`/
`has_neighbor_signal`/`in_place`, `BlockEntityRef::{data,item_slot,set_item_slot,set_changed}`,
`ItemPlace::extract`, `HostTransaction::transaction`, `RecipesHost::{recipes_of_type,
recipe_ingredient}`, `ItemsHost::{item_key,max_stack_size,item_burn_time}`,
`Commands::feedback`, `RandomSource::next_float`, …), the **`horizon:energy`** and **`registries`**
capabilities, `fn:move_energy`, and the `horizon_mod` / `horizon_part` macros. Types 190, handles
92, traits 28 — the full list is `evidence/actuallyadditions/sdk-uses-from-package.json`.

### Traps this migration hit (the next port must know)

1. **Move the retired paths before the first build, and move `content/` last.** `mixins/`,
   `content/`, `compatibility.json`, `rust-toolchain.toml`, the repo `AGENTS.md`, `.github/` and
   the old `tools/` are non-package paths; `cargo horizon-mod build` refuses a root that holds
   them. Copy `content/` into the evidence folder **first**, then move `content/assets` and
   `content/data` to the package root — that leaves the retired copy intact to diff against (79
   files, identical).
2. **`src/runtime.rs` parses JSON, so the package needs `serde_json` — and then the lock question
   flips.** The carried file's `use serde_json::Value;` cannot change, so `Cargo.toml` gained one
   registry dependency, pinned `=1.0.151` (the version in the SDK's own `Cargo.lock`; a plain
   `"1"` resolved to 1.0.154). `cargo horizon-mod build` packs **no** `Cargo.lock` even though
   `cargo test` wrote one, so the delivered archive is the same 95,503 B either way — but the
   launcher-side pin the SDK documents (`horizon-launcher native-lock .`) is **not installed
   here** and could not run: the exact `=` pin in `Cargo.toml` is what carries the version. Verify
   this at the first real launcher build.
   **Superseded in 0.2.9, and the reversal is the point:** the registry refuses a package that
   declares *any* dependency but the SDK path dep (rule R9), so a package with a registry
   dependency cannot be published at all. The dependency is gone and `src/runtime.rs` reads the
   recipe JSON with its own reader (see "The registry's R9").
3. **`Compound` and `Tag` are two different `get`s.** `Compound` *is* the `BTreeMap<JavaString,
   Tag>`, so `nbt.get("energy")` does not compile (`expected &JavaString`). Keep the codec on
   `Tag` (`Tag::get(&str)`, as `mekanismgenerators` does) and wrap at the boundary:
   `Tag::Compound(std::mem::take(&mut event.entity.nbt))` and back out again.
4. **`host.levels()` is on `ServerHost`, not on `Host`.** `in_place_level` takes
   `&dyn ServerHost`; a helper that only needs `&dyn Host` cannot find the level a tick is in.
5. **`transaction` needs `use mod_api::HostTransaction`.** Without it rustc reports "no method
   named `transaction` … there is a method `transaction_open`".
6. **A status read borrows the host twice.** `player.action_bar(host, Text::literal(status_line(host,
   pos)))` is E0499; compute the line first, then hand it to the player.
7. **`fn:move_energy` wants the capability handles from *inside* the transaction.** Reading
   `level.capability(…)` outside and moving inside is stale; re-read both handles inside the
   `host.transaction` closure (this is what `bigreactors` learned the same way).
8. **A tick is not told its level, so the roll needs it too.** `LevelRef::with_random(host,
   RandomSource::next_float)` gives upstream's `Level.random.nextFloat()`; without a level the
   crusher uses `1.0` (no chance result) rather than `0.0` (always), because `bonus_for` is
   `roll <= chance`.
9. **A `BlockEntityPart` still needs an empty `impl BlockPart`** beside it — the click Part is the
   same struct attached twice (`Registrar::block_part` on the block, `block_entity_part` on the
   type), and `#[horizon_part]` derives subscriptions rather than implementing the supertrait.
10. **`cargo fmt --check`, never `--all`**, and check afterwards that `runtime.rs` did not move:
    `cmp` against the retired file and `unzip -p … src/runtime.rs | sha256sum` are the proof.
11. **A root `*.hmod` is not packed into the next build.** The deliverable can live beside the
    sources (as the campaign requires) and the second build still hashes identically — verified,
    not assumed.
12. **The e2e cannot run here.** A native `.hmod` needs a game built by `horizon-launcher
    native-build`, and the launcher is not installed; `tools/e2e.sh` now takes `GAME=` (and an
    optional `CONTROL_GAME=` for the unmodded negative control), drops `--dev-mod`, and is kept
    for the next slice. The 0.1.0 logs are **historical**: they prove the behaviour of a
    `runtime.rs` that did not change, and no 0.2.0 in-game claim is made.

### Gaps after the migration

Everything in the 0.1.0 gap list above still stands (no GUI, `lit`, comparator, particles, client
sync, the FE lost on break, the relay, the remaining machines). Added by this format:

1. **No 0.2.0 in-game run.** See trap 12. The scenario, its controls and its `SELFTEST=1`
   fail-capability are unchanged and ready for a launcher-built game.
2. **The unreadable-recipe log line is gone** (no logger in the SDK); the skip itself and the
   readout are unchanged.
3. **~~`serde_json` is the package's one registry dependency~~ — removed in 0.2.9.** It was pinned
   by `Cargo.toml` rather than by a lock (trap 2); the registry's R9 then refused the package for
   it, and the reader now lives in `src/runtime.rs` (see "The registry's R9").
4. **The click is the block's `useItemOn`** (deliberate; see "Behaviour that changed").

### Changelog (0.2.0)

> **0.2.0 — republished as an SDK `.hmod`.** Supersedes **#790**, closed on 2026-11-18 because
> Horizon retired the `.hnmod` container (#16941; PR #17992 cleans up the old files). 0.2.0 is one
> flat package: `api = "0.2"`, `[native]` pinned to nightly
> `0b14f8acfd97fa2c750e42795249dcc981178ca4` and mixins
> `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, for 26.3. The eleven old injections became nine typed
> hooks (`block_entity`, `block_entity_ticks`, `block_entity_tick`, `use_item_on`,
> `use_without_item`, `level_tick_post`, `register_commands`, `run_mod_command`, `world_lifecycle`)
> plus two block-entity types, two containers and two energy buffers declared through `Registrar`;
> the content half now travels in the same package instead of an embedded `.hmod`; `src/runtime.rs`
> and its 15 tests are unchanged, byte for byte. Package: 90 entries, **95,503 B**, sha256
> `2367bd09250116d2f57496b99212276f70399610965cc60feae52256fbb3c311`; `check` and `fits` exit 0,
> two builds hash identically. No 0.2.0 in-game run: the launcher is not installed here.

### Publication route (campaign ruling 2026-11-18)

The submission form is gone; publishing is `horizon-rust/horizon-mods#1147` — the artifact is
attached to a release of the author's own repository under the entry's exact `file` name, a PR adds
the `[[versions]]` record and links the file, and a **maintainer** runs `scripts/stage.sh` (a red
`check` before that is the expected `fetch.sh` failure). The orchestrator's
`python3 ports/tools/publish-ready.py actuallyadditions` does the bookkeeping; this job owns no
submission. The port stays local-only until the maintainer approves publishing (ARCHITECTURE.md §8).

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Review fixes (2026-11-18) — registry source review #1230

Skills: superpowers/using-superpowers,systematic-debugging,test-driven-development,verification-before-completion; BeautifulRust/rust-best-practices

File: `var/review-all/1230-actuallyadditions.md`. Package **0.2.1**, `actuallyadditions.hmod`
97,276 B, sha256 `0ce6483c0e7fbcbfac4bb3c8c74ff9f0fbb2aacfddd5ac52e78834aa43110854`.

1. **`src/support.rs:655` the public coordinate readout revealed a crusher's input id/count and
   its recipe anywhere in the level.** `info` is declared `Command::op(…, 2)` (the level
   `/data get block` needs) and its body re-checks `may_read(permission)`; a non-machine still
   gets the generic `No Actually Additions machine there.` Pinned by
   `the_readout_needs_an_operator`, the updated `the_command_is_the_readout_at_the_operator_level`,
   the in-game de-op phase, and the non-machine control (the command test now asserts the level).
2. **`src/support.rs:620` input insertion rebuilt the stack from its item id and count (stripping
   components), merged on id alone, and committed without checking the hand supplied the full
   amount.** The slot now keeps the caller's own stack (`held.clone()` with the new count), only
   merges with a stack that `is_stackable_with` (same item **and** component patch), extracts
   from the hand **first** and aborts the transaction unless the full amount came out (the slot
   never gains items the player did not pay). Pinned in game by the new phase: a named coal must
   not merge into the plain coal in the fuel slot (the slot stays at four, the hand keeps the
   named one). `cargo test`: **27 passed**.

**Found by the in-game leg (fixed here, not in the reviewer's list).**

1. **The package could not load.** `declare` registered each Part twice (`block_part` *and*
   `block_entity_part`, which already expands to the type's blocks), and the game refused it
   (*"GeneratorPart is attached to actuallyadditions:coal_generator twice"*); and the carried
   `data/actuallyadditions/recipe/crushing/*.json` had no serializer (*"unregistered recipe
   serializer actuallyadditions:crushing"*). The Part is now attached once (through its type) and
   `declare` registers the recipe type with an object-preserving raw serializer.
2. **The harness's container path does not reach a mod block entity** (`ctl container` reads the
   engine's vanilla container map, which these machines do not use). The e2e now feeds by the
   player's right click and reads the `/actuallyadditions info` line; that line gained the slot
   counts it needed (`fuel …` on the generator, `out0`/`out1` on the crusher) so every assertion is
   still on real contents.

In-game: `PASS` + `E2E EXIT:0` (`ports/_shared/evidence/actuallyadditions-e2e/e2e-launcher.log`),
control `EXIT:1`. The component test is the phase after the fuel click (a named coal stays in the
hand, the four plain coal stay in the slot) and the de-op phase is the readout gate.

## Slice 2 (0.2.2, 2026-11-21) — a broken machine keeps its FE, burn and progress

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` (Nightly 2026-11-20) + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`, SDK `package_format` 6 / `content_api` 0.2. The
previous package (0.2.1) was built at `0b14f8a`; 0.2.2 is the same behaviour **repinned** plus
this slice. `src/runtime.rs` gained the restored-state rules and is otherwise unchanged.

**The gap line** (`## Deviations and gaps (slice 1)` item 3): *"Breaking a machine loses its FE.
Upstream's loot copies the `actuallyadditions:energy` component; the component type is not
registered in this slice, and the loot tables were patched to drop the block (an unknown
component would have dropped nothing)."* Upstream `TileEntityCoalGenerator`/`TileEntityCrusher`
save `Energy`/`BurnTime`/`MaxBurnTime`/`FirstCrushTime`, and the mod's loot copies them onto the
dropped item, so a player who picks a machine up and places it again finds it as it was. This
slice restores that with the carrier the pin documents, not a bespoke component: the block
entity's saved compound travels as vanilla **`minecraft:block_entity_data`** (the route proved in
game by `rftoolsutility` and recorded in `ARCHITECTURE.md` §3).

### Why this family, and what was tried first

The scoreboard said the #1 gap was the **GUI/screen** (`machines` tier lists menus/screens), so
that was built first: two content menu types (`data/actuallyadditions/horizon/menu/`), the
containers naming them, `menu_slot_rules` for the fuel/input filters, a `screen` layout at
upstream's `Slot` coordinates and a `screen_draw` over the carried `gui_coal_generator` /
`gui_grinder` / `gui_inventory` textures. It **cannot work at this pin in single player**, and the
measurement is worth keeping for the campaign:

- a right click *does* open the content menu (`ctl interact` answers `"screen":"container"`), but
  the client has no mod screen: `BlockEntity::Mod` then contributes **zero** container slots
  (`game.rs::slots`/`slot_count` fall back to the player's 36), so `ctl menu` lists no slot 300
  and the machine cannot be fed through it;
- the reason is in the engine: `open_native_screen` (which asks the mod's `screen` hook) is called
  only from the **remote client's** container-open path (`game/remote.rs`, `handleOpenScreen`); the
  single-player use path (`game.rs::open_menu` → `open_mod_menu`) sets `self.container` and
  `Screen::Inventory` without it, and `self.remote` is `None` in single player. The docs agree:
  *"a Horizon client shows it through the mod's own screen; without one it closes again."*
- `ctl screen` **hangs** (no reply, killed by the e2e guard) with a mod container open in
  `--headless`, so the screen also cannot be read through the harness.

The GUI code was reverted rather than shipped: a single-player machine whose right click opens a
container with no machine slots is worse than the slice-1 right-click insert. Recorded as
`blocked(no-single-player-mod-screen)` for the campaign — every `machines`-tier port that wants a
content menu hits it. The next slice below keeps the right-click insert and closes the
state-persistence gap.

### Behaviour (read from upstream, implemented in Rust)

| Item | Upstream | This port |
|---|---|---|
| generator saved state | `Energy`, `BurnTime`, `MaxBurnTime` | the same ints in the BE's saved compound (`energy`, `burn`, `burn_max`) |
| crusher saved state | `Energy`, `FirstCrushTime` | `energy`, `progress` |
| carry on break | loot copies the `actuallyadditions:energy` component | `Hooks::block_drops` writes the saved compound as `minecraft:block_entity_data`, tagged with the BE type id |
| restore on place | `BlockItem.updateCustomBlockEntityTag` applies it | vanilla applies the component when the item is placed; the item's Part clamps it |
| clamp | upstream trusts the component | `runtime::restored_generator` / `restored_crusher`: buffer clamped to 60,000, burn to `0..=burn_max`, progress to `0..=99` (never at the tick that would finish) |

The clamp is not cosmetic: a stale or edited item can name any int, and a progress of `100` would
finish an operation on its next tick without the input the operation needs.

### TDD

The two rules were written as failing tests first (`todo!()` bodies), then implemented:

```
---- runtime::tests::a_restored_crusher_cannot_start_at_the_end_of_an_operation stdout ----
thread 'runtime::tests::a_restored_crusher_cannot_start_at_the_end_of_an_operation' (105755) panicked at src/runtime.rs:323:5:
not yet implemented: a restored progress must not begin at the operation's end

---- runtime::tests::a_restored_generator_is_clamped_into_its_buffer_and_burn stdout ----
thread 'runtime::tests::a_restored_generator_is_clamped_into_its_buffer_and_burn' (105756) panicked at src/runtime.rs:316:5:
not yet implemented: the saved burn and buffer need clamping on placement

test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 28 filtered out
```

Green afterwards: **30 passed, 0 failed** (`runtime::` 17, `support::` 13).

### Ladder (slot `W1-actuallyadditions`, `CARGO_INCREMENTAL=0`)

| Step | Command | Result |
|---|---|---|
| tests | `cargo test --offline` | **30 passed**, 0 failed — `evidence/actuallyadditions/sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **100,946 B** both, `cmp` identical, `sha256 483f4e11…e253ad` — `sdk-build.log`, `sdk-build-second.log` |
| registry check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.2 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, **100,946 bytes**, EXIT 0 — `sdk-check.log` |
| fits, the pin | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 (a tautology) — `sdk-fits.log` |
| fits, a different build | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` | **1/1** |

Every log above prints the package's sha256 and size, and the source hashes in `sdk-test.log`.
The archive is **90 entries** with **no `Cargo.lock`** (the lock stays in the source tree because
`launcher native-build` reads it; `cargo horizon-mod build` packs it only when present, so the
delivered build is made with it removed and the tree's lock restored afterwards).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.2)

```
package: …/actuallyadditions.hmod, 100946 bytes, sha256 483f4e112a6277cdb7e49026a01e6bb4faeb69811614eeff64c6cde32fe253ad
  before the break: Coal Generator at 10,100,-2: 1800/60000 FE (comparator 0, burning 1510/1600 ticks, fuel empty, t=972)
  dropped: [{"count":1,"item":"actuallyadditions:coal_generator"}]
  held after the walk: actuallyadditions:coal_generator
  after placing it again: Coal Generator at 6,100,-2: 2840/60000 FE (comparator 0, burning 1458/1600 ticks, fuel empty, t=1138)
  FE 1800 -> 2840, burn 1509/1600 -> 1458/1600
  the broken machine kept its FE and its burn
  a harness-given machine: Coal Generator at 8,100,-2: 0/60000 FE (comparator 0, burning 0/0 ticks, fuel empty, t=1157)
PASS: …
EXIT:0
```

The FE rises after placement because the machine resumes burning (1800 → 2840 over the ten seconds
between the two reads); the differential is the fresh machine beside it at `0/0`, so the value is
the broken machine's own state and not a default.

Legs (all `check-e2e-logs.py actuallyadditions-e2e --strict` → **logs=3 ok=3**):

| Leg | Verdict |
|---|---|
| `e2e-launcher.log` | `PASS` + `EXIT:0` |
| `e2e-launcher-selftest.log` | `FAIL: SELFTEST flipped: the placed machine kept 2820 FE, not 0` + `EXIT:1` |
| `e2e-launcher-control.log` | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` (the same Nightly without the package) |

Harness facts measured while getting there:

- `ctl entities`/`ctl inventory` print a stack's components through `encode_components`, which
  **omits `minecraft:block_entity_data`**; a probe that looked for it there read "no component"
  while placement proved the component was there. Assert the behaviour (place it again), not the
  JSON patch.
- `ctl screen` does not answer with a mod container open in `--headless` (the e2e guard killed the
  run after 900 s); `ctl menu` is the working readout.
- `ctl look-at-block` refuses a position that holds air, so the restore step places at the target
  coordinates without looking at them first; and the drop is picked up by walking to the block's
  *centre* (`x+0.5, z+0.5`), not to the block coordinate.
- A survival break needs a real tool (`iron_pickaxe`) and the player within reach; the scenario
  returns to creative before the pickup so a wandering mob cannot decide the run.
- **The operator readout phase was vacuous and is fixed.** It used `deop` + a grep, and both
  `op`/`deop` are dedicated-server commands an integrated server refuses, so the grep matched the
  failed `deop`'s own refusal (HANDOVER §9d 6). It is now a LAN guest at permission level 0 with a
  differential: the same guest runs `/help` and `/list` (so its command path is alive) and only
  then asks `/actuallyadditions info`, which is refused with no readout in its window. From the
  delivered run: `the level-0 guest runs /help: /trigger <objective> [add|set]`,
  `the level-0 guest runs /list: There are 2 of a max of 8 players online: …`, `as a level-0
  guest: … Unknown or incomplete command …` — and the owner reads the crusher again afterwards.

### Coverage (slice 2)

| Family | State |
|---|---|
| generator tick, burn, FE, fuel consumption, refusal | tested (slice 1 phases, unchanged) |
| crusher recipe/progress/FE/outputs, bonus roll unit-tested | tested (slice 1 phases; bonus roll remains unit-only) |
| generator→crusher FE move at `level_tick_post` | tested (adjacent pair, slice 1) |
| `/actuallyadditions info` (parsed reply, level-2 gate) | **tested** — owner reads the line, a level-0 LAN guest is refused after `/help` and `/list` answer the same guest |
| break carries a machine's saved state (generator) | **tested** — break → drop → pick up → place → `info` keeps FE and burn, fresh machine at 0 |
| break carries a machine's saved state (crusher, loaded) | **tested (0.2.3)** — a survival break of a crusher with 7,300 FE, progress 36 and a coal ore inside drops an item whose `Item` tag is `{energy: 5180, progress: 89, id: …}` with **no `Items`**; the ore spills as its own plain drop; placing it again reads 5,180 FE with an empty container; an empty crusher's payload is only `{id}` and comes back at 0 — `SELFTEST=drops` flips it to `EXIT:1` |
| clamp on placement (corrupt `burn`, `progress`, buffer) | unit-tested (`restored_generator`, `restored_crusher`); not reachable from `ctl` |
| GUI / menu / screen | **blocked(no-single-player-mod-screen)** — see above, code reverted |
| machine recipes | **the Coal Generator's crafts (0.2.4)** — see slice 3; the Crusher's is `blocked(restonia_crystal_growth)`. In 0.2.2/0.2.3 both were dropped: `recipes: invalid ingredient (unresolved tag or malformed input): "#c:cobblestones"` |

### Gaps after slice 2

Everything in the 0.1.0/0.2.0 lists still stands except item 3 of the slice-1 deviation list
(**breaking a machine loses its FE — closed**). Added/changed here:

1. **No GUI** — now `blocked(no-single-player-mod-screen)` rather than "deferred": the pin cannot
   show a content menu's slots on the single-player host, so the right-click insert stays.
2. **The crusher's own break/place leg** was unit-tested only after slice 2; **closed by the
   review fix below (0.2.3)**: the leg now breaks a loaded crusher in game and asserts its payload,
   its spill and its restore.
3. ~~**The two machine recipes still do not craft**, and the load log names the unresolved
   `#c:cobblestones`~~ — **closed for the Coal Generator by slice 3 (0.2.4)**: the tag, the Iron
   Casing and the Basic Coil ship and its recipe crafts in game. The Crusher's recipe is still
   `blocked(restonia_crystal_growth)` (it registers and never crafts — measured; see slice 3).
4. `minecraft:block_entity_data` carried the **whole** saved compound in 0.2.2, including any
   future keys — **closed by the review fix below (0.2.3)**: the payload is an allowlist of the
   values the port reads back, so a later key cannot ride along unnoticed.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

## Review fixes (2026-11-22/23) — `horizon-mods#1557` round 1 (`NikitaMGrimm`) → 0.2.3

**Package 0.2.3**, `actuallyadditions.hmod` **105,538 B**, sha256
`e0b1f95ad260a2a8fc81ab0906cf902a42a11a07db3aae3161b8b21a88369600`, **91 entries** (0.2.2: 90, the
lock is the new one). Three items, each answered with what changed and where.

### 1. BLOCKER — the drop hook duplicated the container's inventory (`src/support.rs`)

Quoted: *the drop hook duplicates inventory … `let mut payload = saved.clone()` … the crusher's
saved `Items` ride on the dropped item, on top of what the engine already spills.* That was true:
`event.block_entity` is the **pre-removal** snapshot (`HANDOVER.md` §9m), so the payload carried
`Items` on every drop the loot table made.

**Red first** (`evidence/actuallyadditions/sdk-test-red-payload.log`; the function was given its
`keys` parameter with the old body so the failure is the assertion, not a compile error):

```
---- support::tests::a_broken_machines_payload_carries_its_state_and_never_its_stacks stdout ----

thread 'support::tests::a_broken_machines_payload_carries_its_state_and_never_its_stacks' (6175) panicked at src/support.rs:1322:9:
assertion `left == right` failed: the container's stacks are the engine's to spill, never the payload's
  left: Some(List([Compound({JavaString([99, 111, 117, 110, 116]): Byte(1), JavaString([105, 100]): String(JavaString([109, 105, 110, 101, 99, 114, 97, 102, 116, 58, 99, 111, 97, 108, 95, 111, 114, 101]))})]))
 right: None
test result: FAILED. 30 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
```

**What changed.** `entity_data_patch(saved, type_id, keys)` no longer clones the compound: it
copies **only** the allowlist (`GENERATOR_STATE_KEYS = ["energy", "burn", "burn_max"]`,
`CRUSHER_STATE_KEYS = ["energy", "progress"]` — exactly what `read_generator`/`read_crusher` read
back) plus the `id`, and nothing else can travel. `on_block_drops` resolves the machine's own
`ItemKey` **once at registration** (`GENERATOR_ITEM`/`CRUSHER_ITEM` `OnceLock`s — `block_drops`
gets a read-only `LevelHost`, which cannot name an item) and applies the patch **only** to the
drop whose `stack.item()` is that key, not to every drop the table made. Green: **31 passed**.

**In game** (`evidence/actuallyadditions-e2e/e2e-launcher.log`), a loaded crusher broken in
survival:

```
  before breaking the loaded crusher: Crusher at 12,100,5: 7300/60000 FE (comparator 1, progress 36/100, input minecraft:coal_ore x1, …)
  items near the break: [{"item":"actuallyadditions:crusher","count":1}, {"item":"minecraft:coal_ore","count":1}]
  the crusher drop's Item tag: {"chat":["Crusher has the following entity data: {components: {\"minecraft:block_entity_data\": {progress: 89, id: \"actuallyadditions:crusher_block_entity\", energy: 5180}}, count: 1, id: \"actuallyadditions:crusher\"}"],"ok":true}
  payload: energy 5180 (machine 7300), progress 89 (machine 36)
  the drop carries energy and progress and no Items
  the spilled input's Item tag: {"chat":["Coal Ore has the following entity data: {count: 1, id: \"minecraft:coal_ore\"}"],"ok":true}
  held after the walk: actuallyadditions:crusher
  after placing it again: Crusher at 14,100,5: 5180/60000 FE (comparator 1, progress 0/100, input empty, out0 empty, out1 empty, …)
  crusher FE 7300 -> 5180
  the placed crusher kept its FE and came back with an empty container
  a harness-given crusher: Crusher at 16,100,5: 0/60000 FE (comparator 0, progress 0/100, …)
  items near the empty break: ["actuallyadditions:crusher"]
  the empty crusher's Item tag: {"chat":["Crusher has the following entity data: {components: {\"minecraft:block_entity_data\": {id: \"actuallyadditions:crusher_block_entity\"}}, count: 1, id: \"actuallyadditions:crusher\"}"],"ok":true}
  the empty crusher placed again: Crusher at 18,100,5: 0/60000 FE (comparator 0, progress 0/100, input empty, …)
```

The payload's numbers are the machine's own **at the moment of the break** (the machine keeps
ticking while the pickaxe swings: 36 → 89), which is why the assertion is "the charged machine's
own" plus the empty-machine differential rather than an equality against the earlier read. Two
further facts the leg measured:

- `data get entity @e[type=minecraft:item,…] Item` **does** show `minecraft:block_entity_data`
  (unlike `ctl entities`, whose `encode_components` omits it, the slice-2 trap), so the carrier is
  asserted directly. The nbt-filtered selector was flaky in one run; the leg now clears item
  entities and reads the nearest one (`distance=..8`).
- An **idle** machine answers `BlockEntityTickReply::Unchanged`, so its saved compound holds **no**
  `energy`/`progress` keys at all: an empty machine's payload is `{id}` only, and both values read
  back as 0. That is what the differential asserts (no non-zero state), not a literal `energy: 0`.

**Fail-capability.** `SELFTEST=drops` flips the payload assertion ("the container's `Items`
travel"), which passes only on the defect:
`FAIL: SELFTEST drops: the payload carries no Items (the fixed behaviour); …` + `EXIT:1`
(`e2e-launcher-selftest-drops.log`).

### 2. The registry `Cargo.lock` now ships — and 0.2.9 reverses it

**The rule this section stated is dead for the registry.** It read: *the crate declares
`serde_json = "=1.0.151"`, so the package must pack its lock (`verify-sdk-package.py` refuses an
unlocked package that declares a registry dependency; the launcher's clean build needs it)*. That
was true for the **launcher**, and 0.2.3–0.2.8 acted on it: 0.2.3 kept the tree's lock
(`sha256 4938025f0ffa737da852043f35a5b7a190fe071f0719af4f597279c7d06e35fd`, 8,850 B), the archive
became **91 entries instead of 90**, and every later version packed it (0.2.8: 152 entries).

The **registry** closed the door instead of opening it. Its `tools/native-subset/README.md`, rule
R9, verbatim:

> `Cargo.toml` has a dependency other than `horizon-mod-api = { path = ".horizon/sdk/api/crates/horizon-mod-api" }`, a build script, a proc-macro or a `lib.path` other than `src/lib.rs`, or a table other than `[package]`, `[dependencies]`, `[lib]` and `[lints]`.

and the automated check at `495701cf` refused 0.2.8 with **`rules R9`**. So a package with a
registry dependency **cannot be published at all** — the lock it forces is not a workaround, it is
the evidence of the violation. `Cargo.toml` now declares the SDK path dependency and nothing else,
`src/` uses no crate, and the archive carries **no `Cargo.lock`**
(`rm -f Cargo.lock` before `cargo horizon-mod build`; 0.2.2's shape, now for a different reason).
The 0.2.0 migration trap 2 stands only for the launcher's own clean build, which applies to no
package this campaign ships.

### 3. The upstream MIT notice is verbatim

`LICENSE` is now the upstream file byte for byte — 1,063 B, sha256
`82ea451b20be461c2bbf279262d4a28c34bed3edc3197b90ae902b77fb22c560`, including
`Copyright (c) 2019 Mrbysco`, from
<https://github.com/Ellpeck/ActuallyAdditions/blob/v1.3.26/LICENSE>. Our provenance (the jar's
SHA-1, the "clean-room Rust" statement) and our own copyright moved to `LICENSE-NOTICE.md`,
separate from the notice; `tools/stamp_license.py` re-stamped
`data/actuallyadditions/license/{license.txt,notice.txt}`, and `license.txt`'s hash equals the
upstream file's. The previous `LICENSE` had rewritten the copyright lines and named the wrong
project.

### Ladder (0.2.3, slot `W2-actuallyadditions`, `CARGO_INCREMENTAL=0`)

| Step | Command | Result |
|---|---|---|
| tests | `cargo test --offline` | **31 passed**, 0 failed (`Compiling actuallyadditions v0.2.3`, not a cached artefact) — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --manifest-path … --check` | exit 0 — `sdk-fmt.log` |
| package ×2 | `cargo horizon-mod build`, twice, **lock kept** | **105,538 B** both, `cmp` identical — `sdk-build.log`, `sdk-build-second.log` |
| registry check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.3 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 105,538 bytes, EXIT 0 — `sdk-check.log` |
| fits, the pin | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` | **1/1** (includes `packed Cargo.lock (declares a dependency) 91 entries`) |
| in-game | `tools/e2e.sh` on the launcher-built game | `PASS` + `EXIT:0` — `actuallyadditions-e2e/e2e-launcher.log` |
| counterfactual | `SELFTEST=drops` | `FAIL: SELFTEST drops: the payload carries no Items …` + `EXIT:1` |
| counterfactual | `SELFTEST=1` | `FAIL: SELFTEST flipped: the placed machine kept 2820 FE, not 0` + `EXIT:1` |
| control | the same script on the same Nightly **without** the package | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=4 ok=4` |

The launcher build is `native-0a875da-…` and the leg's first line names the sha256 above, so the
game ran the delivered archive.

## Slice 3 (0.2.4, 2026-11-23) — the crafting chain's first two pieces, and the tag its recipes need

**Family:** the crafting chain's first two pieces — `actuallyadditions:iron_casing` (a block
upstream, `Blocks.IRON_CASING`, `ActuallyBlocks.java:42`) and `actuallyadditions:basic_coil` (a
plain item) — plus the **`c:cobblestones` item tag**, so the **Coal Generator's own recipe crafts
in game**. The Crusher's recipe still cannot: it needs `restonia_crystal`, which upstream grows
from a seed in water rather than crafts.

- **Gap line** (`Gaps after slice 2`, item 3): *"The two machine recipes still do not craft, and
  the load log names the unresolved `#c:cobblestones`. The crafting chain (`iron_casing`,
  `basic_coil`, `restonia_crystal`, `black_quartz`) is the next family; `black_quartz` needs the
  ore, which is worldgen."*
- **Why it fits `machines`:** carried content (one block, one item, one loot table, one tag) on a
  machines-tier port, proven through the machine the port already ships — no GUI, no new hook, no
  renderer, no Rust change.

**Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. `src/runtime.rs`, `src/support.rs` and `src/lib.rs`
are **byte-identical** to 0.2.3 (`215aa1be…`, `60e809d1…`, `e18ecd36…`).

### Behaviour (from the jar and the platform)

| Item | Upstream | This port |
|---|---|---|
| `actuallyadditions:iron_casing` | a block: `Blocks.STONE` copied, `strength(1.5f, 10f)`, `SoundType.METAL`; in `minecraft:mineable/pickaxe`; drops itself (loot table) | `horizon/block/iron_casing.json`: template `minecraft:stone`, `hardness 1.5`, `explosion_resistance 10.0`, `sounds minecraft:iron_block`, `requires_tool`, `item: true`; the jar's blockstate/model/loot table, and the id joins the port's subset pickaxe tag |
| `actuallyadditions:basic_coil` | a plain item, stack 64 | `horizon/item/basic_coil.json`: template `minecraft:stick`, the jar's model and texture; joins the machines creative tab |
| `c:cobblestones` | a NeoForge convention tag (not a jar file) | `data/c/tags/item/cobblestones.json` with NeoForge 1.21.x's four members — `minecraft:cobblestone`, `mossy_cobblestone`, `cobbled_deepslate`, `infested_cobblestone` (the same list `ports/theurgy/tools/tag_members.json` records); all four exist in 26.3, and 26.3 ships no `c:` namespace, so the tag has to be declared |

`tools/assemble_content.py` carries the two pieces and writes the tag, the pickaxe subset and the
tab; re-running it changes no other carried byte (checked with a before/after `sha256sum` of every
file under `assets/` and `data/`: 81 files before, 93 after, the other 81 identical).

### The loader's two failure shapes — measured, not assumed

The 0.2.3 note said both recipes were "dropped". 0.2.4 measured what actually happens, and the two
cases differ:

- **a missing `#tag` is fatal to the file.** 0.2.3's load log: `recipes: invalid ingredient
  (unresolved tag or malformed input): "#c:cobblestones"`, and `recipe give @s
  actuallyadditions:coal_generator` would have answered `Unknown`. That is why **neither** machine
  recipe existed in 0.2.2/0.2.3.
- **an unknown item id leaves the recipe registered but unsatisfiable.** With the tag in place,
  `recipe give @s actuallyadditions:crusher` answers `Unlocked 1 recipe(s)` even though
  `give actuallyadditions:restonia_crystal` answers `unknown item`, and the crusher's grid stays
  empty with its two crystal cells unfilled. So the Crusher's recipe is in the book and can never
  craft — the record is `blocked(restonia_crystal_growth)`, and the in-game leg asserts exactly
  that (not "the recipe is absent", which would be wrong).

### TDD (content slice): the rule first, red, then the in-game assertion

The family's rule is "every carried crafting recipe's ingredients resolve, or the recipe is a
recorded blocker". It is machine-checked by the new `tools/check_recipe_keys.py` (vanilla
`items.json` + the package's own item/block declarations + its `tags/item` files, and
`tools/recipe-blockers.json`); it reads the 26.3 item registry, so a tag or item that only *looks*
right fails.

**Red** (`evidence/actuallyadditions/check-recipe-keys-red.log`, run against a copy of the
pre-slice `data/` — the real 0.2.3 tree — with the blocker file present):

```
FAIL     actuallyadditions:coal_generator: unresolved #c:cobblestones, actuallyadditions:iron_casing (a missing tag drops the recipe at load, an unknown item leaves it uncraftable; declare the item/tag or add a blocker)
blocked  actuallyadditions:crusher: restonia_crystal_growth — actuallyadditions:basic_coil, #c:cobblestones, actuallyadditions:iron_casing, actuallyadditions:restonia_crystal
2 recipe(s), 0 craftable, 1 blocked, 1 failure(s)
exit=1
```

**Green** (`check-recipe-keys.log`):

```
ok       actuallyadditions:coal_generator: every ingredient resolves
blocked  actuallyadditions:crusher: restonia_crystal_growth — actuallyadditions:restonia_crystal
2 recipe(s), 1 craftable, 1 blocked, 0 failure(s)
exit=0
```

The tool also refuses an **empty** `tags/item` file (the loader drops a tag with no values) and a
**stale** blocker whose recipe now resolves, so the record cannot rot.

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.4)

`tools/craft_check.py` (the same shape as `bigreactors/tools/craft_check.py`) drives a real crafting
table (grid slots 100-108, result 200; `ctl screen` reports `craft_size` 3):

```
  recipe give actuallyadditions:coal_generator -> {"chat": ["Unlocked 1 recipe(s) for Player73342"], "ok": true}
  (recorded, not asserted) crusher recipe in the book: {"chat": ["Unlocked 1 recipe(s) for Player73342"], "ok": true}
  give actuallyadditions:restonia_crystal -> {"error": "unknown item actuallyadditions:restonia_crystal"}
  coal generator (6 cobblestone + 2 iron casings + 1 coal): result {"count": 1, "item": "actuallyadditions:coal_generator", "slot": 200}
  coal generator (6 cobblestone + 2 iron casings + 1 coal): inventory after the craft {"minecraft:cobblestone": 2, "actuallyadditions:iron_casing": 2, "minecraft:coal": 1, "actuallyadditions:coal_generator": 1}
  control: iron ingots where the casings go: result null
  coal generator from mossy cobblestone (a c:cobblestones member): result {"count": 1, "item": "actuallyadditions:coal_generator", "slot": 200}
  coal generator from mossy cobblestone (a c:cobblestones member): inventory after the craft {"minecraft:mossy_cobblestone": 2, "actuallyadditions:iron_casing": 2, "minecraft:coal": 1, "actuallyadditions:coal_generator": 1}
  control: stone in the cobblestone cells (not a c:cobblestones member): result null
  control: the Crusher's own recipe without restonia_crystal (blocked): result null
recipe PASS: the Coal Generator's own recipe unlocks, crafts one machine from six cobblestone, two iron casings and a coal (all consumed, empty grid), also crafts from a mossy cobblestone tag member, stays empty for iron ingots in the casing cells and for stone in the cobblestone cells, and the Crusher's recipe stays uncraftable (blocked(restonia_crystal_growth))
```

Every assertion can fail: the recipe unlock is the pre-0.2.4 red state (`NEGATIVE=1` flips it and
the run fails at it — `e2e-launcher-negative.log`); the iron-ingot differential is the brief's own;
mossy cobblestone proves the key is a **tag** and not the plain block; stone proves it is not a
wildcard.

The new block leg (also in the same log):

```
  block(22,100,-6) = actuallyadditions:iron_casing
  given: {"actuallyadditions:iron_casing":1}
  give an unknown id: {"error":"unknown item actuallyadditions:does_not_exist"}
  at [22.5,100.0,-3.5]
  break: {"drops":{"actuallyadditions:iron_casing":1},"picked_up":{},"items_left_on_ground":1}
  the Iron Casing dropped itself (asserted from the break's own drop record)
```

### Ladder (0.2.4, slot `W3-actuallyadditions`, `CARGO_INCREMENTAL=0`, `BUILD_LOCAL=1`)

| Step | Command | Result |
|---|---|---|
| tests | `cargo test --offline` | **31 passed**, 0 failed — `Compiling actuallyadditions v0.2.4` (not a cached artefact) — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `tools/check_recipe_keys.py` | red then green (above) — `check-recipe-keys{,-red}.log` |
| package ×2 | `cargo horizon-mod build`, twice, **lock kept** | **110,156 B** both, `cmp` identical — `sdk-build.log`, `sdk-build-second.log` |
| registry check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.4 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 110,156 bytes, `f7767eba…dd1d67`, EXIT 0 — `sdk-check.log` |
| fits, the pin | `cargo horizon-mod fits … --build 0a875da` | `Actually Additions:` / `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` | **1/1** |
| in-game | `tools/e2e.sh` on the launcher-built game (`--offscreen`) | `PASS` + `EXIT:0` — `actuallyadditions-e2e/e2e-launcher.log` |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour) …` + `EXIT:1` — `e2e-launcher-negative.log` |
| counterfactual | `SELFTEST=1` | `FAIL: SELFTEST flipped: the placed machine kept 2620 FE, not 0` + `EXIT:1` |
| counterfactual | `SELFTEST=drops` | `FAIL: SELFTEST drops: the payload carries no Items …` + `EXIT:1` |
| control | the same script on the same Nightly **without** the package | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=5 ok=5` |

Artifact: `actuallyadditions.hmod`, **110,156 B**, sha256
`f7767ebadf65127b0f0d5b38d0152296051a49243d9b0c98251e54fbaadd1d67`, **103 entries** (0.2.3: 91; the
12 new data/asset files), `Cargo.lock` packed and equal to the tree's (8,850 B,
`ef8de232…78e4` — the lock's own `actuallyadditions` version line moved to 0.2.4). The launcher build
is `native-0a875da-b89ef4c3ade8` (the exported package's README is byte-identical to the tree's), exported to `~/.cache/horizon-e2e/0a875da/actuallyadditions/`, and
the leg's first line names the sha256 above.

### Coverage (slice 3)

| Family | State |
|---|---|
| `actuallyadditions:coal_generator` recipe (`CIC/CAC/CIC`) | **tested** — `recipe give` unlocks 1; the grid crafts 1 machine and consumes all nine items (six cobblestone, two casings, one coal); the grid is empty afterwards |
| `c:cobblestones` tag | **tested** — its `mossy_cobblestone` member crafts the machine; `stone` (not a member) leaves the result empty; the tool refuses an empty tag file |
| `actuallyadditions:iron_casing` block + item | **tested** — places and reads back, is give-able, drops itself from its carried loot table (`ctl break`'s own `drops` record), and an undeclared id is refused (`unknown item`) |
| `actuallyadditions:basic_coil` item | **tested** — give-able and used as a key in the Crusher's blocked recipe; it has no other behaviour |
| `actuallyadditions:crusher` recipe | **blocked(restonia_crystal_growth)** — registers, `recipe give` unlocks it, and it never crafts (the grid with its crystal cells unfilled stays empty; `give restonia_crystal` is refused) |
| `iron_casing` / `basic_coil` own recipes | **not carried** — `iron_casing` needs `black_quartz` (the ore is worldgen) and `basic_coil` needs `black_quartz` + `restonia_crystal` (grown, not crafted); a recipe that cannot craft is not shipped as dead data. Added to `tools/recipe-blockers.json`'s rationale in this section, not as files |
| everything slice 1/2 shipped | unchanged and re-proved in the same run (machines, FE link, break state, operator readout) |

### Deviations and gaps this slice adds

1. **A player cannot yet obtain an Iron Casing or a Basic Coil in survival.** Both are only
   craftable from `black_quartz` (worldgen) and `restonia_crystal` (grown); the in-game proof
   supplies them with `give`. The Coal Generator recipe is therefore *correct and craftable* but not
   yet *reachable* from raw materials — the next two chain pieces close that.
2. **The Iron Casing is a block, so it has a blockstate/model/loot table**, not just an item; the
   jar's model is `cube_all` on its own texture and its item model parents the block model.
3. **`c:cobblestones` carries vanilla's four vanilla members only.** A 1.21.1 pack's tag would also
   have modded cobblestones; 26.3 has none to name, and `Known::keeps` drops an id a content root
   does not have, so naming one would only log a removal.
4. **The block-leg's aim refuses an obstructed line of sight** (`no face of block … is visible from
   here: … is in the way`) — the casing is placed at `z=-6`, clear of the crafting table at
   `(20, 100, 8)`.

### Harness facts measured while getting there (worth keeping)

1. **`click-slot` needs a renderer**: the whole leg now launches `--offscreen` (a crafting-table
   slot click under `--headless` answers "no renderer yet"). The machines and loot legs are
   unaffected.
2. **`ctl break` is the drop record**: its reply carries `drops` (counts of the item entities the
   break made, watched for 20 ticks), `picked_up` (the inventory delta) and `items_left_on_ground`.
   Reading the ground with `data get entity @e[…]` afterwards races the player's pickup and cost this
   wave three red runs; the legs now assert the break's own record.
3. **A player within ~1 block picks an item up after its 10-tick delay** (`getBoundingBox()
   .inflate(1.0, 0.5, 1.0)`), and a drop drifts: standing two blocks off a machine sometimes put its
   drop in the inventory before the reads (the drop's advancement fired mid-leg). Break from 3.5
   blocks.
4. **`ctl interact` on a vanilla crafting table opens the ordinary inventory screen with
   `craft_size` 3** — the grid is 100-108 and the result 200, and `ctl screen` lists them.
5. **`recipe give @s <id>` is a presence test for a recipe**, but it says nothing about whether the
   recipe can craft: an unknown *item* key leaves it registered and unlockable (the Crusher), while
   an unknown *tag* had dropped it entirely.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Changelog (0.2.4):**

> **0.2.4 — the crafting chain's first two pieces, and the tag the machine recipes need.** Adds the
> Iron Casing block and the Basic Coil item (the jar's blockstate, models, textures, loot table and
> declarations) and the `c:cobblestones` item tag 26.3 does not ship, so the Coal Generator's own
> recipe resolves and crafts in a vanilla crafting table: six cobblestone (any tag member), two
> iron casings and a coal make one machine, all consumed. The Crusher's recipe still cannot craft —
> it waits on `restonia_crystal`, which upstream grows rather than crafts
> (`blocked(restonia_crystal_growth)`; it registers and the grid stays empty). No Rust change
> (`src/*.rs` byte-identical); `tools/check_recipe_keys.py` now fails a build whose recipe key names
> an item or tag the package cannot resolve; the e2e runs `--offscreen` and gains the crafting and
> block legs. 103 entries, 110,156 B, sha256 `f7767eba…dd1d67`.

## Next slice after 0.2.4 (the list the 0.2.5 investigation came from)

**Family:** the rest of the crafting chain that is *craftable* — the `c:ingots/iron` and
`c:rods/wooden` item tags, wherever they are needed — starting with **`black_quartz`**, which gates
both `iron_casing` and `basic_coil`: with it, the two pieces become survival-reachable and their own
recipes can ship and be crafted.

- **Gap line** (`Deviations and gaps this slice adds`, item 1): *"A player cannot yet obtain an Iron
  Casing or a Basic Coil in survival. Both are only craftable from `black_quartz` (worldgen) and
  `restonia_crystal` (grown)…"*
- **Blocker to check first:** `black_quartz` comes from **Black Quartz Ore**, which is worldgen
  (`data/actuallyadditions/...` ore + `c:ores/black_quartz`). This pin has a worldgen API
  (`ARCHITECTURE.md` §8, 2026-11-18: the worldgen-last ruling is lifted), so the question is whether
  this port's tier (`machines`) should grow an ore: if yes, the `worldgen` slice; if not, a
  **`black_quartz` item via the crusher's `black_quartz_ore` recipe** stays blocked and the next
  craftable piece is `restonia_crystal`'s growth (a block/seed mechanic, `machines`-shaped: a
  water-placed seed that grows — a `random_ticks` block with a growth state, proved by ticking one
  in game).
- **In-game assertion that can fail:** for `restonia_crystal` growth: place the seed block in water,
  tick it, assert the cluster appears and a wrong fluid (lava) does not; for `black_quartz`: mine a
  generated ore in a loaded chunk and assert the drop, or `give` the item and craft `iron_casing`
  with `c:rods/wooden` + `c:ingots/iron` (which this slice must then declare).
- **Out of scope:** the remaining chain (`empowered_*` crystals, the Empowerer), the Double
  Crusher, the GUI (`blocked(no-single-player-mod-screen)`).

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## 0.2.5 investigation #1 (2026-11-23) — the water-growth premise is not in the artefact; **that** slice was blocked

> **What happened next:** the version number 0.2.5 was not spent on that dispatch (nothing artefact-true was
> left to ship). The next dispatch was the **Black Quartz Ore** — the slice the investigation's own
> "next slice, in artefact order" list ranked first — and it is what 0.2.5 is; see "Slice 4 (0.2.5)"
> at the end of this file.

The 0.2.5 brief asked for "the restonia crystal growth: a seed planted in water grows into the crystal
cluster". **1.3.26 has no such mechanic**, and the gap line that produced it was this port's own wrong
inference — the 0.2.4 note and `tools/recipe-blockers.json` both said "upstream grows rather than
crafts". This section records what the jar and the matching source actually say, retracts the claim, and
states why the chain cannot close with the crystal alone either. Everything below is reproducible:

```sh
ports/actuallyadditions/tools/audit_restonia_source.sh \
    > ports/_shared/evidence/actuallyadditions/restonia-source-audit.log   # 499 lines
```

### The growth rule as read — there is none

| Question the brief asked | What the artefact answers |
|---|---|
| `random_ticks`? | **No.** The only `randomTick`/`isRandomlyTicking` in the source are the Coal Generator, the Crusher, Greenhouse Glass, the Oil Generator and the Powered Furnace. No crystal block has one (`CrystalClusterBlock` extends `FullyDirectionalBlock`, whose base classes have none). |
| a growth state? | **No.** `restonia_crystal_cluster`'s only property is `facing` (the jar's blockstate has six variants, all one model). The constructor takes a `Crystals` argument and **never uses it** (`CrystalClusterBlock.java:48`); the enum itself carries only colours. |
| how many stages? | **Zero.** A cluster is one block with one shape per facing. |
| a seed? | **No.** Every registered id containing `seed` is a plant seed (`canola`, `coffee`, `flax`, `rice`, `crystallized/empowered_canola_seed`), and every jar entry containing `seed` is one of those or its texture. |
| where clusters come from | **A worldgen feature that no longer exists at 1.21.1.** The jar's whole `data/actuallyadditions/worldgen/` tree is 5 configured features (4 crops + `ore_black_quartz`), 5 placed features and one processor list — **no cluster feature**. `WorldGenLushCaves`, which once placed `CRYSTAL_CLUSTERS` on cave walls, is commented out **end to end (194 of 194 lines)**. |
| what makes a crystal, then | **The Atomic Reconstructor**, in the mod's own words: *"The Atomic Reconstructor is used to craft Crystals … Upon being supplied with power, it shoots out a Laser. It will convert all surrounding items and blocks along the beam's path"* (`booklet.actuallyadditions.chapter.crystals.text.1/2`). The recipe is `laser/crystalize_restonia_crystal`: `#c:dusts/redstone → restonia_crystal`, **40 CF** of a **1000 CF** shot; the shot fires once per **100 ticks** and the default lens reaches **10 blocks**. |

So the 0.2.4 next-slice's "water-placed seed that grows" is not upstream behaviour: crystals come out of
a machine, not out of water. The **lava** half of the proposed assertion has the same problem — no fluid
participates in this mechanic at all, so "lava does not grow it" cannot be made fail-capable.

### Why the crystal would not close the chain anyway (an independent blocker)

| Recipe | Keys | Gate |
|---|---|---|
| `actuallyadditions:iron_casing` | `W S W / S Q S / W S W`, W=`#c:ingots/iron`, S=`#c:rods/wooden`, **Q=`actuallyadditions:black_quartz`** | black_quartz |
| `actuallyadditions:basic_coil` | `_ R _ / R I R / _ R _`, R=`restonia_crystal`, **I=`black_quartz`** | black_quartz **and** the crystal |
| `actuallyadditions:crusher` | 2 `basic_coil` + 2 `iron_casing` + 2 `restonia_crystal` + 2 flint + 4 `#c:cobblestones` | both of the above |

`black_quartz` has exactly two sources in the jar and **both are worldgen**: the `ore_black_quartz`
configured/placed feature (`count 8`, trapezoid −25…45, `stone_ore_replaceables` +
`deepslate_ore_replaceables`) attached by the `add_black_quartz` biome modifier, and the **engineer
house's chest table** (a structure's loot, which also carries an `iron_casing`). The ore's smelting,
blasting and crushing recipes all take the ore. Nothing crafts `black_quartz`.

So the 0.2.4 gap line — *"with it, the two pieces become survival-reachable"* — is false: the crystal
alone leaves `iron_casing` and `basic_coil` uncraftable, exactly as the 0.2.4 next-slice's first bullet
had it ("starting with **`black_quartz`**, which gates both"). The chain is blocked on **`black_quartz`**,
and a slice that ships only the crystal would have been dead weight.

### What changed in this dispatch — record and tooling only, no version

- `tools/recipe-blockers.json`: the Crusher's blocker is now **`restonia_crystal_source`** (was
  `restonia_crystal_growth`) and its `why` states the source above; `tools/craft_check.py`'s phase-E
  docstring + PASS line and `tools/e2e.sh`'s header comment follow the new label and drop the growth
  claim.
- `tools/audit_restonia_source.sh` added — the reproducible audit behind every line above.
- **No package, no version bump, no packed file touched.** Nothing artefact-true was left for this
  slice to ship, and a version whose only change is a comment is not a version (ruling 2026-11-21).
  0.2.4's `actuallyadditions.hmod` is byte-identical and still **1/1** under
  `verify-sdk-package.py`, whose `package matches the tree` line proves no packed byte moved.
- Still stale **inside** the delivered 0.2.4 bytes, to fix at the next real build (editing them now
  would desync the tree from the published artifact): `horizon-mod.toml`'s description ("the Crusher's
  still waits on `restonia_crystal`, which upstream grows rather than crafts") and `README.md`'s
  `blocked(restonia_crystal_growth)` label.

### Verification of this dispatch

| Step | Command | Result |
|---|---|---|
| artefact audit | `tools/audit_restonia_source.sh` | 499 lines, exit 0 — `evidence/actuallyadditions/restonia-source-audit.log` |
| recipe keys (the blocker still resolves) | `tools/check_recipe_keys.py` | `blocked actuallyadditions:crusher: restonia_crystal_source — actuallyadditions:restonia_crystal` / `2 recipe(s), 1 craftable, 1 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys-blocker-rename.log` |
| tooling syntax | `python3 -m py_compile tools/craft_check.py`, `bash -n tools/e2e.sh` | both clean |
| delivered package unchanged | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, `110,156 B`, sha256 `f7767eba…dd1d67`, `package matches the tree`, `packed Cargo.lock … 103 entries` |

No ladder and no in-game leg ran: there is no code or content change to build, and `craft_check.py` /
`e2e.sh` only had comments and one printed label changed (their assertions are untouched). That is why
the 0.2.4 logs remain the current ones rather than being regenerated for a version that does not exist.

### The next slice, in artefact order

1. **`black_quartz` (the ore) — the only slice that closes the chain.** It is fully data-defined
   (configured + placed feature + `add_black_quartz` biome modifier, all in the jar), and
   `ARCHITECTURE.md` §8 (2026-11-18) records worldgen as **no longer a gap**: the SDK ships
   `BiomeModifiersRegistrar`/`WorldgenHost`. In-game assertion: enter a loaded chunk, find
   `actuallyadditions:black_quartz_ore`, `ctl break` it from 3.5 blocks and assert the break's own
   `drops` record names `actuallyadditions:black_quartz`; differential: a stone block at the same depth
   drops cobblestone, and the same chunk on the **control** game (no package) has no ore. Then
   `iron_casing` from the two tags + the ore crafts ×1, and the chain continues.
2. **The Atomic Reconstructor + the crystal conversion** (the artefact's real "make a crystal" slice):
   a block entity with a 1000 CF buffer (insert `Mth.ceil(power*0.016666F)` per tick), a lens slot, a
   100-tick cycle, a 10-block beam that converts the first convertible block, and the jar's `laser/*`
   recipes. In-game assertion: place it facing a redstone-dust block, fill 1000 CF, tick 100, assert a
   `restonia_crystal` drop and the dust block gone; differential: the same shot at stone emits nothing
   and spends no CF. **Caveat:** its own recipe needs an `iron_casing`, so it is not survival-reachable
   before (1).
3. **Nothing else in the chain** — every remaining piece (`iron_casing`, `basic_coil`, the Crusher, the
   Atomic Reconstructor) keys on `black_quartz`; the GUI is `blocked(no-single-player-mod-screen)`, and
   the Double Crusher is a second machine, not a chain piece.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 4 (0.2.5, 2026-11-23) — the Black Quartz Ore, the gem it drops, and the two recipes that need it

**Family:** `actuallyadditions:black_quartz_ore` (a block), `actuallyadditions:black_quartz` (the gem
it drops), the ore's loot table, its smelting/blasting/crushing recipes, the convention tags
(`c:ores/black_quartz`, `c:ores`, `c:ores_in_ground/stone`, `c:gems/black_quartz`,
`c:ingots/iron`, `c:rods/wooden`) and the `iron_casing` recipe — the chain piece the 0.2.4 gap line
named and the 0.2.5 investigation proved was gated on this one item.

- **Gap line** (`0.2.4`, "Deviations and gaps this slice adds", item 1): *"A player cannot yet obtain
  an Iron Casing or a Basic Coil in survival. Both are only craftable from `black_quartz` (worldgen)
  and `restonia_crystal` (grown)…"* — the investigation then proved the first half: `black_quartz`
  has exactly two sources, the ore and a structure chest, and nothing crafts it.
- **Why it fits `machines`:** carried content on a machines-tier port (one block, one item, one loot
  table, three recipes, the tags they key on), proven through blocks and the machine the port
  already ships — no GUI, no renderer, no new hook beyond the biome-modifier declaration.
- **Pin:** `0a875da` + mixins `e59da909`.

### Behaviour (from the jar and the source)

| Item | Upstream | This port |
|---|---|---|
| `black_quartz_ore` | `ActuallyBlocks.BLACK_QUARTZ_ORE`, `miscBlockProperties()` = `Blocks.STONE` copied, `strength(1.5f, 10f)` (`ActuallyBlocks.java:218, 275`); `mineable/pickaxe` + `needs_stone_tool` (`BlockTagsGenerator:80, 175`) | `horizon/block/black_quartz_ore.json`: template `minecraft:stone`, hardness 1.5, explosion resistance 10.0, `requires_tool`, `item: true`; the jar's blockstate/model/texture; both vanilla tags declared |
| `black_quartz` | a plain item, stack 64 | `horizon/item/black_quartz.json`: template `minecraft:stick`; the jar's model and texture |
| loot | the jar's table: silk touch → the ore, otherwise one gem with fortune's `ore_drops` and explosion decay | carried byte-identical (the port pack had already upgraded it to 26.3's `condition`/`modifier` shape and `minecraft:tool/can_silk_touch`) |
| smelting / blasting | `SimpleCookingRecipeBuilder` 0.7 xp, 200 / 100 ticks | carried byte-identical (26.3 shape: the ingredient is a plain id string) |
| crushing | `new CrushingBuilder(ore, 2 x black_quartz, 1.0f)` | already carried with the other 48 `crushing/*.json`; it could not run before because its input did not exist |
| `iron_casing` recipe | `WSW / SQS / WSW`, `W`=`#c:ingots/iron`, `S`=`#c:rods/wooden`, `Q`=black quartz | carried; the two conventions tags declared (`minecraft:iron_ingot`, `minecraft:stick` — NeoForge 1.21.x's lists, the same ones `mekanismtools`, `constructionstick` and `bibliocraft` carry) |
| worldgen | `configured_feature/ore_black_quartz` (`minecraft:ore`, size 6, `stone_ore_replaceables` + `deepslate_ore_replaceables`), `placed_feature` (count 8, `in_square`, trapezoid −25…45, `biome`), and `neoforge/biome_modifier/add_black_quartz.json` of type **`actuallyadditions:bool_config_feature_modifier`** | the two features carried byte-identical; the modifier **re-typed** — see below |

`tools/assemble_content.py` carries all of it and rewrites nothing else: the tree went from 93 to 119
files, and the only pre-existing files whose bytes moved are the creative tab (two ids added) and
`minecraft:mineable/pickaxe` (the ore added).

### The trap: the jar's biome-modifier type is inert here, and the supported route is half-implemented

Upstream attaches the placed feature with `BoolConfigFeatureBiomeModifier`
(`mod/gen/modifier/BoolConfigFeatureBiomeModifier.java`), a serializer of its own, gated on
`generateQuartz`. At this pin a data file of that type is skipped with a line
("biome modifier type … skipped: only add_features, remove_features and none are read"), so shipping
the jar's file as-is would have produced a package whose ore never generates and whose log said why —
the exact failure mode the brief named.

Two supported shapes exist, and both were measured:

| Route | Result at `0a875da` |
|---|---|
| **data file**, `"type": "neoforge:add_features"`, `biomes "#minecraft:is_overworld"`, `features "actuallyadditions:ore_black_quartz"`, `step "underground_ores"` | **read**: the content root's `biome-modifiers.json` carries it (`["actuallyadditions", "data/actuallyadditions/neoforge/biome_modifier/add_black_quartz.json", …]`) |
| **code**, `Registrar::declare_biome_modifier("add_black_quartz", BiomeModifier { … AddFeatures { … } })` in `Mod::register` | **accepted, not consumed**: with the data file absent the same file read `"modifiers":[]`; the game has no host for the declaration table at this pin (`grep declare_biome_modifier horizon/crates` finds only the SDK) |

Both are in the package: the data file is what this pin reads, the code declaration is the SDK's
documented route (so a repin that wires it needs no port change). A feature already in a step is not
added twice, so the pair is idempotent. **The `generateQuartz` flag has no equivalent here** — no
config surface exists for a content port at this pin, so the ore always generates once generation
works (recorded below).

### The generation is `blocked(configured-feature-not-registered)` — measured, not assumed

The features do not reach the registry at this pin, exactly as `silentgems` measured on 2026-11-21
(`ports/_shared/evidence/silentgems-e2e/worldgen-gap.md`). Reproduced for this package in a fresh
scratch home (full data in `evidence/actuallyadditions/worldgen-probe-0.2.5.md`):

```text
place feature actuallyadditions:ore_black_quartz 8 30 8
  -> Can't find element 'actuallyadditions:ore_black_quartz' in registry 'minecraft:worldgen/feature'
content root: worldgen/features.json       symlink to vanilla's bundle (no merged copy)
              worldgen/placed_features.json real, 212,432 B, carries actuallyadditions:ore_black_quartz
              biome-modifiers.json          carries the data-file modifier (one entry)
log: Horizon: 1 placed features cannot run and will be skipped
     Horizon:   actuallyadditions:ore_black_quartz: unknown feature reference actuallyadditions:ore_black_quartz
```

So `worldgen_entry()` classifies the placed files and not the configured ones: the content loader
merges `placed_feature/` into its bundle and leaves `configured_feature/` out, and the worldgen
loader then skips the placed feature it cannot resolve. It is the pin, not this package (the same
minimal-probe result is recorded in the silentgems evidence). The e2e therefore **asserts the gap**:
`find-block` answers 0, `place feature` answers "Can't find element", and the loader's warning is
required in the log — the phase fails the day the pin merges the features, which is the signal to
restore the generation assertion (`ctl break` a generated ore and read its `drops`).

### TDD

Two rules, each red first.

1. **The generation declaration** (`src/runtime.rs`, pure): the modifier is a namespaced id, a
   namespaced feature, a vanilla step and a biome id-or-tag. Red
   (`evidence/actuallyadditions/sdk-test-red-generation.log`, `cargo test --offline`, exit 101):

   ```text
   error[E0425]: cannot find value `VANILLA_GENERATION_STEPS` in this scope
   error[E0425]: cannot find function `black_quartz_ore_generation` in this scope
   error[E0425]: cannot find function `is_namespaced` in this scope
   ```

   Green: 34 tests (20 runtime, 14 glue), the three new ones
   `the_black_quartz_ore_generates_in_the_overworlds_underground_ores_step`,
   `the_modifier_names_namespaced_ids_and_a_vanilla_generation_step`,
   `a_name_without_a_namespace_is_refused`.
2. **The carried recipes resolve** (`tools/check_recipe_keys.py`, extended to read a cooking recipe's
   singular `ingredient`, so the two new cooking recipes are checked and not skipped). Red against
   the pre-slice tree plus the three new recipe files
   (`evidence/actuallyadditions/check-recipe-keys-red-0.2.5.log`, exit 1):

   ```text
   FAIL actuallyadditions:black_quartz_ore_blasting: unresolved actuallyadditions:black_quartz_ore
   FAIL actuallyadditions:black_quartz_ore_smelting: unresolved actuallyadditions:black_quartz_ore
   FAIL actuallyadditions:iron_casing: unresolved actuallyadditions:black_quartz, #c:rods/wooden, #c:ingots/iron
   5 recipe(s), 1 craftable, 1 blocked, 3 failure(s)
   ```

   Green (`check-recipe-keys-0.2.5.log`): `5 recipe(s), 4 craftable, 1 blocked, 0 failure(s)` — the
   Crusher stays `blocked(restonia_crystal_source)`.

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.5)

The worldgen gap (asserted):

```text
  find-block around spawn: {"block":"actuallyadditions:black_quartz_ore","count":0}
  place feature: {"chat":["Can't find element 'actuallyadditions:ore_black_quartz' in registry 'minecraft:worldgen/feature'", …]}
  blocked(configured-feature-not-registered): the placed feature is merged and skipped,
```

The data path:

```text
  block(10,100,-4) = actuallyadditions:black_quartz_ore
  at [10.5,100.0,0.0]                       # 3.5 blocks from the block's centre
  break: {"drops":{"actuallyadditions:black_quartz":1},"picked_up":{},"items_left_on_ground":1}
  break: {"drops":{"minecraft:cobblestone":1},"picked_up":{},"items_left_on_ground":1}      # stone, same stance
  held: {… "minecraft:enchantments":{"minecraft:silk_touch":1} …}
  break: {"drops":{"actuallyadditions:black_quartz_ore":1},"picked_up":{},"items_left_on_ground":1}
  furnace after 240 ticks: [null,null,{"count":1,"item":"actuallyadditions:black_quartz"}]
  blast furnace after 240 ticks: [null,null,{"count":1,"item":"actuallyadditions:black_quartz"}]
  fresh crusher: Crusher at 0,100,-1: 4440/60000 FE …
  crusher: Crusher at 0,100,-1: 3280/60000 FE …, out0 actuallyadditions:black_quartz x2, …
```

and the Iron Casing's own recipe, from `tools/craft_check.py` (same run):

```text
  recipe give actuallyadditions:iron_casing -> {"chat": ["Unlocked 1 recipe(s) for Player27983"], "ok": true}
  iron casing (4 iron ingots + 4 sticks + 1 black quartz): result {"count": 1, "item": "actuallyadditions:iron_casing", "slot": 200}
  iron casing …: inventory after the craft {"minecraft:iron_ingot": 2, "minecraft:stick": 2, "actuallyadditions:black_quartz": 2, "actuallyadditions:iron_casing": 1}
  control: gold ingots where #c:ingots/iron goes (not a member): result null
  control: iron ingots where #c:rods/wooden goes (not a member): result null
```

Every assertion can fail and was made to: `SELFTEST=ore` flips the ore's drop assertion
(`FAIL: SELFTEST ore: the ore dropped Black Quartz (the real assertion); …` + `EXIT:1`),
`SELFTEST=1` flips the machine's FE (`FAIL: SELFTEST flipped: the placed machine kept 2520 FE, not 0`),
`NEGATIVE=1` flips the recipe unlock, and the same script on the unmodded game fails at its first
machine (`FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'`). The
control leg inside the run also proves the ore's ids are the package's: without it `setblock` answers
`Unknown block type 'actuallyadditions:black_quartz_ore'`.

### Ladder (0.2.5, slot `W1*/W1121-aa`, `CARGO_INCREMENTAL=0`, `BUILD_LOCAL=1`)

| Step | Result |
|---|---|
| tests | **34 passed** (20 runtime, 14 glue), `Compiling actuallyadditions v0.2.5` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings`, exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check`, exit 0 — `sdk-fmt.log` |
| package ×2 | `cargo horizon-mod build`, twice, **lock kept** — **121,206 B** both, `cmp` identical, sha256 `de43f029…62486`, **130 entries** — `sdk-build.log`, `sdk-build-second.log` |
| check | `actuallyadditions 0.2.5 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, EXIT 0 — `sdk-check.log` |
| fits, the pin | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1** |
| in-game | `tools/e2e.sh` (`--offscreen`, launcher-built `native-0a875da-5b58559626c6`) → `PASS` + `EXIT:0` — `e2e-launcher.log` |
| counterfactual | `SELFTEST=ore` → `FAIL: SELFTEST ore: …` + `EXIT:1` — `e2e-launcher-selftest-ore.log` |
| counterfactual | `SELFTEST=1` → `FAIL: SELFTEST flipped: the placed machine kept 2520 FE, not 0` + `EXIT:1` — `e2e-launcher-selftest.log` |
| counterfactual | `NEGATIVE=1` → `FAIL: NEGATIVE: the Coal Generator's recipe unlocked …` + `EXIT:1` — `e2e-launcher-negative.log` |
| control | `GAME=$CONTROL_GAME` (the same Nightly, no package) → `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` → `logs=5 ok=5` |

Artifact: `actuallyadditions.hmod`, **121,206 B**, sha256
`de43f029a98fa818f59dfb7ce6cbbb777d3436497ab67195ee1bbb1805662486`, **130 entries** (0.2.4: 103;
the 26 new files + the re-typed modifier), `Cargo.lock` **packed** (8,850 B,
`a41aa744…b636fd`, its own version line moved to 0.2.5). The launcher build the leg used is
`native-0a875da-5b58559626c6`, exported to `~/.cache/horizon-e2e/0a875da/actuallyadditions/`.

### Coverage (slice 4)

| Family | State |
|---|---|
| `actuallyadditions:black_quartz_ore` block | **tested** — placed and read back; an unknown id is refused; the control game refuses `setblock` |
| the ore's loot table | **tested** — mined in survival from 3.5 blocks, the break's own `drops` names `actuallyadditions:black_quartz`; stone mined the same way drops cobblestone (differential); silk touch (a pickaxe given with the component) drops the ore and no gem |
| the ore's smelting recipe | **tested** — a furnace turns one ore into one `black_quartz`, the ore slot empties |
| the ore's blasting recipe | **tested** — a blast furnace, same assertion |
| the ore's crushing recipe | **tested** — a crusher with FE yields `black_quartz x2` and consumes the input |
| `c:ores/black_quartz`, `c:ores`, `c:ores_in_ground/stone`, `c:gems/black_quartz` | **declared**; the in-game proof of the tag files themselves is positional (a `c:` tag has no command readout), and `check_recipe_keys.py` refuses an empty tag — the ids are the ones the Crushing recipe and the quark consumers name |
| `c:ingots/iron`, `c:rods/wooden` | **tested** — the `iron_casing` recipe unlocks and crafts from tag members; gold ingots in the iron cells and coal in the rod cells stay empty |
| `actuallyadditions:iron_casing` recipe | **tested** — crafts one casing from 4 ingots + 4 sticks + 1 gem, all nine consumed, grid empty |
| the ore's worldgen (configured + placed feature + biome modifier) | **blocked(configured-feature-not-registered)** — the placed feature is merged and skipped, `place feature` answers "Can't find element … in registry 'minecraft:worldgen/feature'", the data-file modifier is read; asserted in the leg |
| the `generateQuartz` config flag | **not ported** — no config surface for a content port at this pin; the ore is always on |

### Deviations and gaps this slice adds

1. **The ore does not generate at this pin**, `blocked(configured-feature-not-registered)` (the pin,
   not the package; silentgems measured the same on 2026-11-21). The features and the modifier stay
   in the package — they are the mod's data and the modifier is already the shape this loader reads —
   and the e2e asserts the gap so a merge is noticed.
2. **`generateQuartz` has no equivalent.** Upstream's flag lives in its own config; a content port has
   no settings surface here, so the ore always generates.
3. **The jar's `bool_config_feature_modifier` is re-typed** to `neoforge:add_features` (same biomes,
   feature and step). Shipping the jar's type would have been silently inert.
4. **`c:storage_blocks/black_quartz` is not carried**: its only member is the Black Quartz Block,
   which is another slice; a tag naming an id this package does not declare is dropped, and
   `check_recipe_keys.py` refuses a tag with no values.
5. **`c:ingots/iron` = `minecraft:iron_ingot`, `c:rods/wooden` = `minecraft:stick`** — NeoForge
   1.21.x's generated lists, which is what the campaign's other ports carry; a 1.21.1 pack's tags
   would also hold modded metals/rods, and 26.3 has none to name.

### Harness facts measured while getting there

1. **`ctl enchant` does not reach the break's tool on this pin.** The enchantment shows in
   `ctl inventory`'s `held` immediately after the command, but the `held` record inside `ctl break`'s
   reply carries only `minecraft:damage`, and the loot table's silk-touch branch does not fire —
   measured twice, at 3.5 and 2.5 blocks. A pickaxe *given* with the component
   (`give @s minecraft:iron_pickaxe[minecraft:enchantments={"minecraft:silk_touch":1}]`) keeps it
   through the same break and drops the ore block. The silk-touch leg uses the `give` form.
2. **A generator feeding adjacent crushers reads 0 FE.** Its buffer is emptied every tick into its
   neighbours, so "wait for the generator to charge the new crusher" must watch the *crusher*
   (`info 0 100 -1`), not the generator — the first version of the leg failed on `0/60000 FE` while
   the machine was burning normally.
3. **The content root's `biome-modifiers.json` is the readout of which modifier route works**:
   the data file appears there, the `declare_biome_modifier` call does not (0.2.5 measured both).
4. **A content package's configured features are the half that is missing** (`worldgen/features.json`
   stays a symlink while `placed_features.json` is a real merged file). The probe that produced this
   is `evidence/actuallyadditions/worldgen-probe-0.2.5.md`.

### Upstream defects fixed

None found in this slice: the loot table, the three recipes, the tags and the block properties all
match what the mod's own code says.

**Changelog (0.2.5):**

> **0.2.5 — the Black Quartz Ore, the gem it drops, and the chain it unlocks.** Adds the ore block
> (the jar's blockstate, model, texture, `minecraft:stone`-copied properties), the `black_quartz`
> gem, the ore's loot table (silk touch → the ore, otherwise one gem with fortune's `ore_drops`),
> its smelting, blasting and crushing recipes, the `c:ores`/`c:gems` tags, the `c:ingots/iron` and
> `c:rods/wooden` tags and the Iron Casing's own recipe, so a casing now crafts from four iron
> ingots, four sticks and one gem where 0.2.4 could not craft one at all. The worldgen is carried
> (configured + placed feature) with the jar's custom `bool_config_feature_modifier` re-typed to
> the platform's `neoforge:add_features`, and `Mod::register` also declares it through the SDK's
> `declare_biome_modifier`; the ore's *generation* is `blocked(configured-feature-not-registered)`
> at this pin (a content package's configured features do not reach the feature registry — the
> same gap silentgems measured), and the e2e asserts the gap. 130 entries, 121,206 B, sha256
> `de43f029…62486`.

## Slice 5 (0.2.6, 2026-11-23) — the Atomic Reconstructor and its laser conversion

**Family:** the **Atomic Reconstructor** — a facing block entity with a 300,000 CF buffer, a lens
slot, a 100-tick cycle and a ten-block beam that converts the 3×3 plane it hits — plus the jar's
block-reachable `laser/` recipes (`crystalize_restonia_crystal`, `soul_sand`, `nether_wart`), the
`restonia_crystal` item, the `c:dusts/redstone` and `c:sands` tags and the machine's own crafting
recipe. This is the 0.2.5 next-slice, whose precondition (an `iron_casing`, hence `black_quartz`)
0.2.5 met.

- **Gap line** (`Next slice (0.2.6)`): *"the Atomic Reconstructor and its laser conversion — the
  artefact's real 'make a crystal' mechanic — because it is the only remaining route to
  `restonia_crystal`, which the Crusher's recipe and `basic_coil` still wait on"*.
- **Why it fits `machines`:** a block entity, an energy capability, a container and a custom recipe
  type — no GUI (still `blocked(no-single-player-mod-screen)`), no renderer, no new kind of hook.
- **Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, mixins `e59da909`.

### The conversion rules as the artefact states them

The brief's "1,000 CF buffer / charge 1,000 / tick 100" is the **shot**, not the buffer. Read from
`TileEntityAtomicReconstructor`, `MethodHandler.invokeReconstructor` / `invokeConversionLens`,
`LensConversion`, `LaserRecipe` and `CommonConfig` (upstream `cd9d9c6`):

| Rule | Value | Source |
|---|---|---|
| buffer | `new CustomEnergyStorage(power, Mth.ceil(power·0.016666F), 0)`, `RECONSTRUCTOR_POWER` default **300 000**; insert **5 000** a call, extract 0 | `TileEntityAtomicReconstructor.java:50-55`, `CommonConfig.java:54` |
| shot gate | `ENERGY_USE = **1 000**` CF, paid **before** the beam walks | `TileEntityAtomicReconstructor.java:43`, `MethodHandler.java:283-289` |
| conversion cost | the recipe's own `energy` (40 for `#c:dusts/redstone`), paid **again** per converted block | `MethodHandler.java:231` |
| cycle | `currentTime` 0 → 100, one decrement a tick, shot at 0: one attempt per **100** ticks; a starved attempt still waits the 100 | `TileEntityAtomicReconstructor.java:129-138` |
| redstone | `isRedstonePowered` freezes the cycle (no decrement, no shot); `isPulseMode` is the mod's own mode | same |
| lens | slot 0, an `ILensItem`; empty → `lensDefaultConversion` | `getLens` |
| distance | the default conversion lens reaches **10** blocks | `LensConversion.getDistance` |
| beam | `i` in 1..=10: convert the **3×3 plane** around `pos + facing·i` (range 1, zero on the facing axis), then stop if that block is not air (`invoke` returns `!isAir`), else continue | `MethodHandler.java:281-303`, `:177-275` |
| which blocks convert | **every** non-air block of the plane, in `x` → `z` → `y` order, while the remaining CF covers its recipe (the `break` leaves only the innermost loop) | `MethodHandler.java:203-237` |
| which recipe wins | the first recipe of the type whose ingredient matches the **block's item** (`new ItemStack(state.getBlock())`): `CONVERSION_LASER_RECIPES.stream().findFirst()`; the pin lists a type's recipes in file order | `LaserRecipe.java:94` |
| result | a `BlockItem` result is **placed**; any other result is spawned as an item at the block's centre and the block becomes air | `MethodHandler.java:234-240` |
| comparator | `clamp(energy / 20 000, 0, 15)` | `BlockAtomicReconstructor.getAnalogOutputSignal` |
| saved state | `Energy` in the block save; `CurrentTime` is sync-only (a reload restarts the cycle) | `writeSyncableNBT` |

Consequences the leg asserts: a shot at **1 040** CF (1 000 gate + 40 conversion) converts one
redstone wire and leaves 0; at **1 039** it pays the gate (39 left) and converts nothing; at stone
it pays 1 000, converts nothing and leaves 40; at **1 120** it converts *two* wires in the plane
(40 left) and at 1 040 only the first; the beam converts a block **ten** away and not one eleven
away.

### What is carried, and why only three `laser/` files

The jar has 22 `laser/` recipes. Only three can fire through the **block** half of the beam with
this package: `crystalize_restonia_crystal` (`#c:dusts/redstone` → the crystal, 40), `soul_sand`
(`#c:sands` → soul sand, 20 000) and `nether_wart` (`minecraft:red_mushroom` → nether wart,
150 000). The others name items or blocks this package does not ship (the other crystals, the
lenses, the relays, the ethetic blocks) or turn an **item** into an item (`leather ← rotten flesh`,
`prismarine_shard ← quartz`), which is the beam's item-entity half — a next slice, not this one
(the pin *can* enumerate entities, `LevelRef::entities_in`).

Both carried vanilla results are `BlockItem`s, so upstream's block branch **places** them: the sand
becomes soul sand in place, and the red mushroom becomes a `minecraft:nether_wart[age=0]` crop (the
leg gives that cell soul sand below, or the crop would pop and drop).

### TDD

Two reds, each quoted.

1. **The pure rules** (`src/runtime.rs`, tests first):
   `evidence/actuallyadditions/sdk-test-red-laser.log`, `cargo test --offline` exit 101:

   ```text
   error[E0422]: cannot find struct, variant or union type `Reconstructor` in this scope
      --> src/runtime.rs:405:33
   error[E0425]: cannot find value `RECONSTRUCTOR_TICKS` in this scope
      --> src/runtime.rs:439:41
   ```

   Green: **47 tests** (20 runtime, 8 reconstructor, 19 glue), including
   `the_shot_costs_a_thousand_and_the_recipe_its_own`, `the_cycle_is_about_a_hundred_ticks`,
   `redstone_freezes_the_cycle`, `the_comparator_steps_every_twenty_thousand`,
   `the_plane_is_three_by_three_across_the_beam`,
   `a_placed_reconstructor_faces_away_from_the_player`, `a_laser_recipe_is_read_from_the_jars_json`
   and `a_restored_reconstructor_is_clamped_into_its_buffer_and_cycle`.
2. **The carried recipes resolve** (`tools/check_recipe_keys.py`, which now also reads
   `recipe/laser/*.json` and checks each result id): red against the tree with the old blocker still
   in place (`evidence/actuallyadditions/check-recipe-keys-red-0.2.6.log`, exit 1):

   ```text
   FAIL     actuallyadditions:crusher: blocked(restonia_crystal_source) is stale — the recipe resolves now; remove the blocker and prove it in game
   6 recipe(s), 9 craftable, 1 blocked, 1 failure(s)
   exit=1
   ```

   Green (`check-recipe-keys.log`): `6 recipe(s), 9 craftable, 0 blocked, 0 failure(s)`, with the
   three laser recipes `ok … every ingredient and its result resolve (laser)`.

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.6)

```
  placed at 2,100,14 from the north looking south: actuallyadditions:atomic_reconstructor[facing=north]
  Atomic Reconstructor at 2,100,14: 0/300000 CF (comparator 0, facing north, cycle 92/100, lens default, sight nothing, t=4080)
  generator-charged: Atomic Reconstructor at 0,100,16: 540/300000 CF (comparator 0, facing east, … t=4145)
  block(3,100,18) = minecraft:redstone_wire[east=none,north=none,power=0,south=none,west=none]
  charged actuallyadditions:atomic_reconstructor at 2,100,18: 0 -> 1040 CF (inserted 1040)
  charged: Atomic Reconstructor at 2,100,18: 1040/300000 CF (… sight minecraft:redstone_wire -> actuallyadditions:restonia_crystal @ 40 CF, t=4174)
  block(3,100,18) = air
  restonia crystals on the ground: 1
  after the shot: Atomic Reconstructor at 2,100,18: 0/300000 CF (… t=4303)
  stone: Atomic Reconstructor at 6,100,18: 1040/300000 CF (… sight minecraft:stone -> nothing, t=4328)
  block(7,100,18) = minecraft:stone
  after the shot: Atomic Reconstructor at 6,100,18: 40/300000 CF (…)
  1,039 CF after the shot: Atomic Reconstructor at 10,100,18: 39/300000 CF (… sight minecraft:redstone_wire -> … @ 40 CF)
  block(10,100,22) = air
  a block ten away in the beam converted
  block(11,100,23) = minecraft:redstone_wire[…]
  eleven away, after the shot: Atomic Reconstructor at 0,100,23: 40/300000 CF (…)
  block(15,100,13) = air
  block(15,100,15) = air
  both plane blocks converted: 2 crystal(s)
  block(15,100,13) = air
  block(15,100,15) = minecraft:redstone_wire[…]
  cycle without redstone: 93 -> 66
  cycle beside a redstone block: 58 -> 58
  cycle after the redstone was removed: 58 -> 29
  before the break: Atomic Reconstructor at 22,100,14: 5000/300000 CF (…)
  break: {"drops":{"actuallyadditions:atomic_reconstructor":1},"picked_up":{},"items_left_on_ground":1}
  the drop's Item tag: {… "minecraft:block_entity_data": {id: "actuallyadditions:atomic_reconstructor_block_entity", energy: 5000} …}
  payload: 5000 CF
  placed again: Atomic Reconstructor at 20,100,14: 5000/300000 CF (…)
  sand: minecraft:sand -> minecraft:soul_sand @ 20000 CF
  block(3,100,10) = minecraft:soul_sand
  block(7,100,10) = minecraft:red_mushroom
  red mushroom: minecraft:red_mushroom -> minecraft:nether_wart @ 150000 CF
  block(7,100,10) = minecraft:nether_wart[age=0]
```

The crafting leg (`tools/craft_check.py`, same run) records the chain closing:

```
  recipe give actuallyadditions:atomic_reconstructor -> {"chat": ["Unlocked 1 recipe(s) …"], "ok": true}
  give actuallyadditions:restonia_crystal -> {"given": 1, "ok": true}
  atomic reconstructor (4 iron ingots + 4 redstone + 1 iron casing): result {"count": 1, "item": "actuallyadditions:atomic_reconstructor", "slot": 200}
  atomic reconstructor …: inventory after the craft {"minecraft:iron_ingot": 2, "minecraft:redstone": 2, "actuallyadditions:iron_casing": 1, "actuallyadditions:atomic_reconstructor": 1}
  control: gold ingots where #c:ingots/iron goes (not a member): result null
  control: glowstone dust where #c:dusts/redstone goes (not a member): result null
  crusher (2 restonia + 2 flint + 2 cobblestone + 2 coils + 1 casing): result {"count": 1, "item": "actuallyadditions:crusher", "slot": 200}
  crusher …: inventory after the craft {"actuallyadditions:restonia_crystal": 2, "minecraft:flint": 2, "minecraft:cobblestone": 2, "actuallyadditions:basic_coil": 2, "actuallyadditions:iron_casing": 1, "actuallyadditions:crusher": 1}
```

### Ladder (0.2.6, slot `W1121-aa`, `CARGO_INCREMENTAL=0`, `BUILD_LOCAL=1`)

| Step | Result |
|---|---|
| tests | **47 passed** (20 runtime, 8 reconstructor, 19 glue), `Compiling actuallyadditions v0.2.6` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings`, exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check`, exit 0 — `sdk-fmt.log` |
| package ×2 | `cargo horizon-mod build`, twice, **lock kept** — **140,841 B** both, `cmp` identical, sha256 `414c0ab9…d52b`, **150 entries** — `sdk-build.log`, `sdk-build-second.log` |
| check | `actuallyadditions 0.2.6 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, EXIT 0 — `sdk-check.log` |
| fits, the pin | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1** |
| in-game | `tools/e2e.sh` (`--offscreen`, the launcher build of this package) → `PASS` + `EXIT:0` — `e2e-launcher.log` |
| counterfactual | `SELFTEST=laser` → `FAIL: SELFTEST laser: the beam made a crystal (the real assertion); …` + `EXIT:1` — `e2e-launcher-selftest-laser.log` |
| counterfactual | `SELFTEST=1` → `FAIL: SELFTEST flipped: the placed machine kept 2520 FE, not 0` + `EXIT:1` |
| counterfactual | `SELFTEST=ore` → `FAIL: SELFTEST ore: …` + `EXIT:1` |
| counterfactual | `NEGATIVE=1` → `FAIL: NEGATIVE: the Coal Generator's recipe unlocked …` + `EXIT:1` |
| control | `GAME=$CONTROL_GAME` (the same Nightly, no package) → `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` → `logs=6 ok=6` |

Artifact: `actuallyadditions.hmod`, **140,841 B**, sha256
`414c0ab9ad5da8795420261ecd04720d5cc030c76d001832d395d2c34693d52b`, **150 entries** (0.2.5: 130),
`Cargo.lock` **packed** (8,850 B; its own version line moved to 0.2.6). The launcher build is
`native-0a875da-226ec8d9c3ec` (its `native-mods.json` names `actuallyadditions 0.2.6`) and the leg's
first line names the sha above, so the game ran the delivered archive.

### Coverage (slice 5)

| Family | State |
|---|---|
| the reconstructor block (placement, state, drop) | **tested** — `ctl place` from a known yaw gives `facing=north` (upstream's `getNearestLookingDirection().getOpposite()`); `setblock` reads back each facing; a survival break drops the machine itself |
| its 300,000 CF buffer + the energy push | **tested** — a coal generator beside it charges it (`0 → 540 CF` and climbing); the buffer is a real block energy capability (the harness charger fills it through it) |
| the 100-tick cycle and the redstone stop | **tested** — `cycle 92 → 65` unpowered, `59 → 59` beside a redstone block, `59 → 32` after removing it |
| a 1,000 CF shot + the recipe's own energy | **tested** — 1,040 converts and leaves 0; 1,039 leaves 39 and converts nothing; stone leaves 40 |
| the 10-block beam | **tested** — a wire ten away converts, one eleven away stays |
| the 3×3 plane, in order | **tested** — two wires both convert at 1,120 (40 left), only the first at 1,040 |
| the result rule (block placed, item dropped) | **tested** — the crystal is an item drop (`restonia crystals on the ground: 1`); soul sand and nether wart are placed (`soul_sand`, `nether_wart[age=0]`) |
| `laser/crystalize_restonia_crystal` (40) | **tested** — the shot above, plus the readout's `sight … -> …restonia_crystal @ 40 CF` |
| `laser/soul_sand` (20,000) | **tested** — a sand block becomes soul sand, the buffer empties |
| `laser/nether_wart` (150,000) | **tested** — a red mushroom becomes a nether wart crop, the buffer empties |
| the machine's own recipe (`IRI / RCR / IRI`) | **tested** — crafts one from 4 `#c:ingots/iron`, 4 `#c:dusts/redstone` and a casing, all nine consumed; gold ingots and glowstone dust in those cells stay empty |
| `c:dusts/redstone`, `c:sands` | **tested via their consumers** — the reconstructor's recipe and the soul-sand conversion use them; a non-member (glowstone dust) fails the craft |
| `restonia_crystal` item | **tested** — give-able, dropped by the beam, and the Crusher's recipe's last key |
| the Crusher's recipe (chain closed) | **tested** — crafts one machine from 2 crystals + 2 flint + 2 cobblestone + 2 coils + 1 casing, all consumed |
| break keeps the buffer | **tested** — the drop's payload is `{id, energy: 5000}`, placing it again reads 5,000 |
| the lens slot | **not ported** — no item in this package is an `ILensItem` (1.3.26's only lens source is the reconstructor's own four-recipe lens cycle, which needs a lens to start); the slot is declared, nothing can fill it, and the click refuses every item |
| the beam's item-entity half | **closed by slice 6 (0.2.7)** — upstream also converts dropped items in the box between the machine and the hit block; the pin enumerates them (`LevelRef::entities_in`). See "Slice 6" below |
| comparator output | **not ported** — the strength is computed and printed; no `has_analog_output` hook is declared |
| the beam's visual + the block-break level event | **not ported** — no packet, no `levelEvent(2001)`; the conversion is state-only |
| the `reset/` recipe type and pulse mode | **not carried** — AA's own `actuallyadditions:reset` recipe type and the pulse-mode component are another slice (a wrench/redstone-control family) |

### Deviations and gaps this slice adds

1. **The cycle is persisted; upstream's is sync-only.** `currentTime` rides the block entity's saved
   compound, so a reload resumes the cycle where upstream restarts it at 0. A 100-tick timer; the
   item payload still carries the buffer only (upstream's loot copies the energy component).
2. **No pulse mode, no wrench, no side configuration.** A redstone signal freezes the cycle (as
   upstream), but the mod's own pulse mode and its `tryToggleRedstone` click are not ported.
3. **The lens slot is inert** (see coverage): nothing in the package is a lens.
4. **The beam converts blocks only** (the item half is the next slice).
5. **The comparator is printed, not wired** (same gap as the other two machines).
6. **The `c:` tag members are NeoForge 1.21.x's lists**, as for the earlier tags: `c:dusts/redstone`
   = `minecraft:redstone`; `c:sands` = sand, red sand, suspicious sand.
7. **`/actuallyadditions charge <pos> <amount>` is a harness addition** (the same shape as
   `/refinedstorage charge`): it brings a machine's buffer to `amount` through its energy
   capability, because a single-player world has no charger and a generator moves only 80 FE a tick.
   Level 2, like the readout.

### Harness facts measured while getting there

1. **`give` lands on the next tick.** `ctl command "give …"` followed immediately by `ctl select
   <item>` answers `no <item> in the inventory`; four ticks between them fixes it (this cost the
   first 0.2.6 run, at the silk-touch leg).
2. **An assignment from a `grep` that finds nothing is fatal under `set -euo pipefail`.** A helper
   that looks for an earlier chat reply must end `|| true`.
3. **A laser result that is a `BlockItem` is placed, not dropped** — `minecraft:soul_sand` and
   `minecraft:nether_wart` both are, and a nether wart crop needs soul sand below or it pops.
4. **`redstone_wire` is the block whose item is `minecraft:redstone`** — that is what makes
   `#c:dusts/redstone` convertible at all (`new ItemStack(state.getBlock())`).
5. **The `e2e` instance's recorded version had been pruned** (`native-0a875da-8a31482892f4` was gone),
   so `launcher native-build` died at "Installing the build" with `os error 2`. A dedicated instance
   (`HORIZON_E2E_INSTANCE=actuallyadditions-e2e`) builds and installs cleanly.

The two throwaway probes behind facts 1 and 3 are kept as evidence
(`ports/_shared/evidence/actuallyadditions/probe-ctl-exit.sh`, `probe-give-select.sh`): they launch the
package's game on a scratch home and print each `ctl` call's exit code and reply.

### Upstream defects fixed

None found in this slice: the cycle, the gate, the conversion and the plane order are what the code
says they are. The brief's "1,000 CF buffer" was a misreading of `ENERGY_USE`, recorded above.

**Changelog (0.2.6):**

> **0.2.6 — the Atomic Reconstructor and its laser conversion.** Adds the facing machine (the jar's
> blockstate, model, texture, loot table and `IRI/RCR/IRI` recipe), a 300,000 CF buffer (5,000 a
> call in, nothing out), a 100-tick cycle a redstone signal freezes, and a ten-block beam that pays
> 1,000 CF per shot plus the converting recipe's own energy and converts the 3×3 plane it hits,
> placing a block result or dropping an item one. Three of the jar's `laser/` recipes can fire
> through that block half and ship: `#c:dusts/redstone` → Restonia Crystal (40 CF), `#c:sands` → soul
> sand (20,000) and red mushroom → nether wart (150,000), with the `c:dusts/redstone` and `c:sands`
> tags. The crystal closes the chain: the Crusher's own recipe now crafts, and
> `tools/recipe-blockers.json` is empty. A `/actuallyadditions info` line reads the buffer, facing,
> cycle and the block the beam sights; a `/actuallyadditions charge <pos> <amount>` harness command
> brings a buffer to a level through its energy capability. 150 entries, 140,841 B, sha256
> `414c0ab9…d52b`.

## Next slice (0.2.7)

**Family:** the **beam's item-entity half** — the other thing `invokeConversionLens` converts — plus
the two `laser/` recipes that can only work on items (`minecraft:rotten_flesh` → leather 20,000,
`minecraft:quartz` → prismarine shard 30,000).

- **Gap line** (this slice's coverage table): *"the beam's item-entity half — not ported (next
  slice): upstream also converts dropped items in the box between the machine and the hit block; the
  pin can enumerate them (`LevelRef::entities_in`)"*.
- **Shape:** no new block or item; `LevelRef::entities_in` over upstream's AABB (`tile.pos` to
  `hitBlock + 1`, expanded along the facing), `host.item_entity` to read a dropped stack, the same
  `find_laser_recipe`, `item_entity_set_stack` (or a discard + `spawn_item`) to replace it, and
  upstream's `aa_cnv` marker so a converted item is not converted again.
- **In-game assertion that can fail:** drop a redstone *item* (not a wire block) in the beam,
  charge 1,040, tick 100, assert the item entity becomes a `restonia_crystal` and the count is
  conserved; differential: the same item outside the box stays redstone.
- **Out of scope:** the GUI, the Empowerer, the Double Crusher, lens items, the ore's generation
  (`blocked(configured-feature-not-registered)`), pulse mode/wrench.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices


## Slice 6 (0.2.7, 2026-11-23) — the beam's item-entity half

**Family:** the **dropped items the Atomic Reconstructor's beam converts** — the other thing
`MethodHandler.invokeConversionLens` does — plus the two `laser/` recipes whose terms only ever
match an item (`minecraft:rotten_flesh` → `minecraft:leather` at 20,000 CF, `minecraft:quartz` →
`minecraft:prismarine_shard` at 30,000 CF).

- **Gap line** (the slice-5 coverage table, `notes.md:1645`): *"the beam's item-entity half — not
  ported (next slice): upstream also converts dropped items in the box between the machine and the
  hit block; the pin can enumerate them (`LevelRef::entities_in`), but this slice is the block half"*.
  The 0.2.6 plan had recorded it as `blocked(no-entity-box-query)`; `LevelRef::entities_in` is that
  query, so the blocker is gone.
- **Why it fits `machines`:** no new block, item, model, texture or hook — a rule inside the machine
  this port already ships (its beam), proven through it.
- **Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### The item-half rules as the artefact states them (`MethodHandler.invokeConversionLens`)

| Rule | Value | Source |
|---|---|---|
| **order** | the **block loop runs first**, then the **item loop**, both inside one `invoke` call — and `invoke` is called once per beam step, so the item half runs at *every* step with a box that grows as the beam walks | `MethodHandler.java:177-275` (blocks), `:277-314` (items), `:281-303` (the walk) |
| box | `new AABB(tile.x, tile.y, tile.z, hit.x + 1, hit.y + 1, hit.z + 1)`, then `.inflate(0.02, 0.02, 0.02)` and `.expandTowards(dir)` with the facing's normal — from the machine's own block corner to the hit block's far corner, 0.02 of slack, plus **one block further along the beam** | `:277-280` |
| which entities | `getEntitiesOfClass(ItemEntity.class, aabb)` — dropped items only, in the level's entity-list order | `:281` |
| skip | `!item.isAlive() \|\| stack.isEmpty() \|\| item.getPersistentData().getBoolean("aa_cnv")` | `:283` |
| recipe | the same `LaserRecipe.getRecipeForStack(stack)` the block half uses — first match, engine order | `:285`, `LaserRecipe.java:94` |
| how many | `Math.min(tile.getEnergy() / recipe.getEnergy(), stack.getCount())` — the buffer is the one left after the shot's 1,000 CF gate | `:290` |
| the conversion | `item.discard()`; a leftover is re-spawned as a new input entity at the item's own x/y/z; the result is spawned there with `setCount(itemsPossible)` and marked `aa_cnv`; `extractEnergy(recipe.energy × itemsPossible)` | `:291-308` |
| how many entities | `break` after the first entity that converts — **one item entity per `invoke`**, i.e. per beam step (up to 10 a shot) | `:310` |
| result count | `outputCopy.setCount(itemsPossible)` **overwrites** the recipe result's own count (all five carried results declare 1, so nothing observable changes) | `:302` |
| return | `!hitState.isAir()` — the block half's stop condition; the item half is not gated on the beam hitting air | `:314` |

Consequences the leg asserts: at 1,040 CF the buffer pays the gate and leaves 40, which is one 40 CF
conversion — one dropped redstone becomes one Restonia Crystal and the buffer is empty; a stack of
three converts **one** and leaves two; an item outside the box is untouched while the shot still
spends its 1,000 CF gate (40 left).

### The marker: upstream's `aa_cnv` as a vanilla scoreboard tag

Upstream stores a boolean in the entity's NeoForge **persistent data**. The pin has no
entity-persistent-data surface, so the port uses the closest exact analogue: the entity's **vanilla
scoreboard tags** (`Entity.addTag`/`getTags`, API 386 — saved with the entity and readable in game as
`/data get entity … Tags`), under upstream's own key, `aa_cnv`. The marker goes on the **output**
entity only, so a converted item is never converted again by a later beam step (whose box has grown)
or a later shot, while the leftover of a partially converted stack stays convertible — which is what
upstream's flag does too.

### TDD

The three rules were written as failing tests first (functions absent, so the red is the compile
error — the 0.2.5/0.2.6 precedent), `evidence/actuallyadditions/sdk-test-red-item-half.log`:

```text
error[E0425]: cannot find function `item_scan_box` in this scope
error[E0425]: cannot find function `items_possible` in this scope
error[E0425]: cannot find function `may_convert` in this scope
error[E0425]: cannot find value `CONVERTED_MARKER` in this scope
error: could not compile `actuallyadditions` (lib test) due to 19 previous errors
```

Green: **50 passed** (20 runtime, 11 reconstructor — three new: `the_item_box_runs_from_the_machine_to_a_block_past_the_hit_block`,
`a_shot_converts_as_many_items_as_the_recipe_and_the_buffer_allow`,
`a_converted_item_carries_the_marker_and_is_not_converted_again`).

The content half's rule is `tools/check_recipe_keys.py`, which now reads both new `laser/` files:
`6 recipe(s), 11 craftable, 0 blocked, 0 failure(s)` (`check-recipe-keys.log`). It cannot be red for
two vanilla terms — the in-game leg is this family's red (below).

### Upstream defects fixed

**1. The item box is inverted on three of the six facings.** `AABB(x1, y1, z1, x2, y2, z2)` does not
order its corners and vanilla's `Level.getEntitiesOfClass` only matches an entity whose box
`intersects` it — and `AABB.intersects` is false for a box whose minimum is above its maximum.
Upstream passes the machine's position as the **minimum** and `hitBlock + 1` as the **maximum**
(`MethodHandler.java:278`), so on a `north`, `west` or `down` beam (`hit.x + 1 < tile.x`) the box is
inverted and **nothing** matches: those three facings convert no dropped item at all, while `east`,
`south` and `up` do. `expandTowards` moves a *raw* face afterwards and cannot rescue it.

- **Proved from the artefact:** the constructor takes the two corners in that order and `AABB`
  performs no normalisation; `Level.getEntitiesOfClass` filters with `aabb.intersects`.
- **What the port does instead:** `runtime::item_scan_box` orders the two corners and extends the
  face **away from the machine** by one block — byte-for-byte upstream's own numbers for
  `east`/`south`/`up`, and the mirrored, working case for the other three. The pin's `entities_in`
  documents a minimum above its maximum as the same box with the two swapped, so the port also
  passes an ordered box on purpose.
- **What a user notices:** a dropped item in a north-, west- or down-facing beam converts, instead
  of the machine quietly doing nothing to items on three sides.
- Worth an upstream report: yes (a three-line fix in `invokeConversionLens`); not filed — the
  orchestrator decides that.

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.7)

```
package: …/actuallyadditions.hmod, 145399 bytes, sha256 7d35fc805d9e49c05d2cc4e30a1a5f1cc261da0a6d0bf6d3b18b8a5d909bc5e4
== the beam's item half: dropped items convert, one entity per step (0.2.7) ==
  the dropped item settled: [{"item":"minecraft:redstone","count":1,"pos":[2.5,100.0,20.5],"distance":4.0}]
  after the shot: 1 restonia crystal(s), 0 redstone left
  the converted item's tags: {"chat":["Restonia Crystal has the following entity data: [\"aa_cnv\"]"],"ok":true}
  after the item shot: Atomic Reconstructor at 0,100,20: 0/300000 CF (comparator 0, facing east, cycle 55/100, lens default, sight nothing, t=6097)
  the differential's item (two blocks across the beam): [{"item":"minecraft:redstone","count":1,"pos":[8.5,100.0,22.5],"distance":4.47213595499958}]
  the differential after its shot: Atomic Reconstructor at 6,100,20: 40/300000 CF (comparator 0, facing east, cycle 57/100, lens default, sight nothing, t=6248)
  three redstone at 1,040 CF: 1 crystal(s), 2 redstone left
  the leftover input's tags: {"chat":["Found no elements matching Tags"],"ok":true}
  a west-facing beam's dropped item: 1 crystal(s), 0 redstone left
  rotten flesh -> leather at 20,000 CF: 1 leather, 0 rotten flesh left
  quartz -> prismarine shard at 30,000 CF: 1 shard(s), 0 quartz left
```

Every assertion can fail and was made to: `SELFTEST=item` flips the first one ("the beam converts no
dropped item"), which passes only on a machine without the item half —
`FAIL: SELFTEST item: the beam converted the dropped item (the real assertion); the flipped
assertion 'it converts none' fails, so the real one can fail` + `EXIT:1`
(`e2e-launcher-selftest-item.log`). The differential inside the run is the same redstone two blocks
across the beam (untouched, and the shot spends only its gate), and the west leg is the defect fix's
own assertion.

### Ladder (0.2.7, slot `W1121-aa`, `CARGO_INCREMENTAL=0`, `BUILD_LOCAL=1`)

| Step | Result |
|---|---|
| tests | **50 passed**, 0 failed (20 runtime, 11 reconstructor, 19 glue), `Compiling actuallyadditions v0.2.7` from `cargo clean -p actuallyadditions` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings`, exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check`, exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` — `6 recipe(s), 11 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| content carry | re-ran `tools/assemble_content.py` + `tools/stamp_license.py`: the two new `laser/` files are the only bytes that moved (140 files before, 142 after; `sha256sum` diff) |
| package ×2 | `cargo horizon-mod build`, twice, **lock kept** — **145,399 B** both, `cmp` identical, sha256 `7d35fc80…bc5e4`, **152 entries** — `sdk-build.log`, `sdk-build-second.log` |
| check | `actuallyadditions 0.2.7 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 145399 bytes, EXIT 0 — `sdk-check.log` |
| fits, the pin | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1** (packed lock, tree match, runtime hash, skills gate) |
| in-game | `tools/e2e.sh` (`--offscreen`, launcher build `native-0a875da-7ac0c4c42e48`) → `PASS` + `EXIT:0` — `e2e-launcher.log` |
| counterfactual | `SELFTEST=item` → `FAIL: SELFTEST item: …` + `EXIT:1` — `e2e-launcher-selftest-item.log` |
| counterfactual | `SELFTEST=laser` → `FAIL: SELFTEST laser: …` + `EXIT:1` |
| counterfactual | `SELFTEST=1` → `FAIL: SELFTEST flipped: the placed machine kept 2540 FE, not 0` + `EXIT:1` |
| counterfactual | `SELFTEST=ore` → `FAIL: SELFTEST ore: …` + `EXIT:1` |
| counterfactual | `NEGATIVE=1` → `FAIL: NEGATIVE: the Coal Generator's recipe unlocked …` + `EXIT:1` |
| control | `GAME=$CONTROL_GAME` (the same Nightly, no package) → `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` → `logs=7 ok=7` |

Artifact: `actuallyadditions.hmod`, **145,399 B**, sha256
`7d35fc805d9e49c05d2cc4e30a1a5f1cc261da0a6d0bf6d3b18b8a5d909bc5e4`, **152 entries** (0.2.6: 150; the
two new recipes), `Cargo.lock` **packed** (8,850 B, `57fd9355…f998b`, its own version line moved to
0.2.7, and the copy in the archive equals the tree's). `src/runtime.rs` gained the three item-half
rules and `src/support.rs` the conversion; `src/lib.rs` is unchanged.

### Coverage (slice 6)

| Family | State |
|---|---|
| the beam's item half (a dropped item in the box converts) | **tested** — one dropped redstone becomes one Restonia Crystal, count conserved, buffer 1,040 → 0 |
| the marker (`aa_cnv`) | **tested** — the output entity's `Tags` read `["aa_cnv"]`; the leftover of a converted stack has none |
| one entity per beam step, one stack per entity | **tested** — a stack of three at 1,040 CF converts exactly one (40 CF leaves nothing for a second) and two stay |
| the box's extent (the differential) | **tested** — the same item two blocks across the beam stays redstone and the shot spends only its gate |
| all six facings | **tested for `east` and `west`** — a west-facing beam converts its item (upstream's inverted-box defect fixed); `north`/`south`/`up`/`down` are the same code path, unit-tested for the box |
| `laser/leather` (rotten flesh → leather, 20,000 CF) | **tested** — 21,000 CF converts one and leaves an empty buffer |
| `laser/prismarine_shard` (quartz → prismarine shard, 30,000 CF) | **tested** — 31,000 CF converts one and leaves an empty buffer |
| `laser/crystalize_restonia_crystal`, `laser/soul_sand`, `laser/nether_wart` on items | **not asserted** — the same code path as the three above; their block half is the 0.2.6 evidence. A sand item would become a soul-sand *item* (upstream's item branch never places) |
| everything slice 1–5 shipped | unchanged and re-proved in the same run |

### Deviations and gaps this slice adds

1. **The marker is a scoreboard tag, not NeoForge persistent data.** No entity-persistent-data
   surface at this pin; the tag is saved with the entity, readable in game, and uses upstream's key.
2. **A whole-stack conversion rewrites the entity in place** (upstream discards it and spawns a new
   one). Same stack, same position, same pickup delay for the entity that stays; a *partial*
   conversion leaves the remainder on the entity and spawns the result beside it, exactly upstream's
   shape. One entity fewer per conversion, and no rollback hazard: an item removal inside a
   block-entity tick is staged with the snapshot while a spawn is immediate, so discarding an input
   and spawning two entities could duplicate an item if the tick were rejected.
3. **A zero-cost `laser/` recipe converts the whole stack**; upstream divides by zero there. No
   carried recipe has energy 0.
4. **The lens slot stays inert** and the beam's visual/`levelEvent(2001)` stays unported (as in
   0.2.6).

### Harness facts measured while getting here

1. **`ctl entities` names an entity's position `pos`**, not `position` (`game/agent.rs`
   `entities_value`): a `jq` that reads `.position` silently prints `null` and the "settled" line
   reads like a stale reply. `pos` + `distance` is the pair to print.
2. **A summoned item stays where it lands and is never picked up with `PickupDelay:32767s`**: the
   item half only sees entities inside the box, so the leg summons it at `machine + 2.5` (inside the
   step-2 box) and stands four blocks off.
3. **`/data get entity … Tags` answers `Found no elements matching Tags`** for an entity with no
   tags — an absent key, not an empty list, so the "leftover is unmarked" assertion has to accept
   the error reply and just refuse `aa_cnv` in it.
4. **The item half needs no hit block**: `invoke` runs at every beam step, so a dropped item in an
   all-air beam converts at the step whose box first reaches it.

Skills: superpowers/using-superpowers,test-driven-development,verification-before-completion (loaded) + brainstorming (the slice chosen from this file's gap list), writing-plans (`evidence/actuallyadditions/plan-0.2.7.md`), systematic-debugging (the harness facts below); BeautifulRust/rust-best-practices (no rust-port: a clean-room rewrite, not a translation)

**Changelog (0.2.7):**

> **0.2.7 — the beam converts dropped items too.** `MethodHandler.invokeConversionLens` has two
> halves, and 0.2.6 shipped the block one: after converting the 3×3 plane around the block it hits,
> the beam converts the **dropped items** in the box from the machine to that block
> (`new AABB(tile, hit + 1).inflate(0.02).expandTowards(facing)`), as many of a stack as the buffer
> pays for (`min(energy / recipe energy, count)`), one entity per beam step, marking each result
> `aa_cnv` so it is never converted twice — and that is how the jar's two item-only `laser/` recipes
> work: rotten flesh into leather at 20,000 CF and quartz into a prismarine shard at 30,000 CF, both
> now carried. Upstream's box is inverted whenever the beam points north, west or down (an `AABB`
> is not ordered), so those three facings converted no item at all; the port builds the ordered box
> and converts on all six. The marker is a vanilla scoreboard tag (`aa_cnv`) because the pin has no
> entity persistent data. 152 entries, 145,399 B, sha256 `7d35fc80…bc5e4`.

## Next slice (0.2.8)

**Family:** **pulse mode + the wrench** — the last piece of the reconstructor's own interaction
surface that the artefact defines and the port does not ship: `TileEntityAtomicReconstructor`'s
`isPulseMode` / `tryToggleRedstone` (a click with a wrench toggles between "redstone off" and
"one shot per pulse"), which is the mod's `actuallyadditions:reset` component and its wrench item.

- **Gap line** (slice 5, "Deviations and gaps this slice adds", item 2): *"No pulse mode, no wrench,
  no side configuration. A redstone signal freezes the cycle (as upstream), but the mod's own pulse
  mode and its `tryToggleRedstone` click are not ported."*
- **Why it fits `machines`:** a saved-state flag, a click on a block the port already ships and one
  carried item (the wrench), no renderer and no new kind of hook.
- **Blocker to check first:** the wrench is `actuallyadditions:wrench` in the jar, and the pulse flag
  upstream saves in the `pulse_mode` **data component** on the dropped item — decide whether the
  flag rides the existing state allowlist (as `energy`/`cycle` do) or the component, and grep the
  pin's `ItemPart`/component surface before promising either.
- **In-game assertion that can fail:** place a reconstructor, click it with the wrench, and assert
  `/actuallyadditions info` reports `pulse` (a new field); then a redstone block beside it must make
  it fire **once** per pulse instead of freezing — count two shots across two pulses, and the
  differential: the same machine without a pulse keeps freezing.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), lens items, the Empowerer, the
  Double Crusher, the ore's generation (`blocked(configured-feature-not-registered)`).

## Slice 7 (0.2.8, 2026-11-23) — the redstone mode, the click that sets it, and the conversion's order

**Family:** the Atomic Reconstructor's **redstone mode** — upstream's `isPulseMode`, the
`tryToggleRedstone` click and the mode's own item — plus the review finding on the conversion
(`NikitaMGrimm`, `src/support.rs:815-824`: the result was spawned before its source was removed and
the removal's answer was ignored, and the price was charged on a path that may not have converted).

- **Gap line** (`notes.md`, slice 5 "Deviations and gaps this slice adds", item 2): *"No pulse mode, no
  wrench, no side configuration. A redstone signal freezes the cycle (as upstream), but the mod's own
  pulse mode and its `tryToggleRedstone` click are not ported."*
- **Why it fits `machines`:** a saved-state flag, a branch in a click on a block the port already
  ships, and no renderer, no new kind of hook and no new item (see check 1).
- **Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### The two checks the brief asked for, answered from the artefacts

1. **Is there an `ItemPart` route for the wrench?** The route exists (`Registrar::item_part`, used by
   this port's own `MachineItemPart`), but there is **no `actuallyadditions:wrench`** in the jar: the
   mod's wrench is `actuallyadditions:laser_wrench` (`ActuallyItems.java:123`), whose own `useOn`
   links laser relays (`ItemLaserWrench.java:36`) — a family this package does not ship. The redstone
   toggle is `CommonConfig.Other.redstoneConfigureItem`, a **config value** whose default is
   `minecraft:redstone_torch` (`.define("redstoneConfigurator", "minecraft:redstone_torch")`,
   `CommonConfig.java:169`, resolved in `ActuallyAdditions.java:138`). So the slice adds **no item**
   and no ItemPart: the toggle is a branch in the reconstructor's existing `BlockPart::use_item_on`,
   which is exactly where upstream's `tryToggleRedstone` sits (`BlockAtomicReconstructor.java:59`).
   The port has no config surface, so it accepts the default.
2. **Does the flag ride the state allowlist or need the `pulse_mode` component?** The allowlist:
   `RECONSTRUCTOR_STATE_KEYS` is now `["energy", "pulse"]` and the flag travels inside
   `minecraft:block_entity_data`, the carrier this port has used for machine state since 0.2.2 and the
   pin's documented route (ARCHITECTURE.md §3). The component route *does* work at this pin —
   `Hooks::component_types` takes a list of type names and `impl mod_api::Component` gives the typed
   value, as `enderstorage`'s `enderstorage:frequency` proves (`support.rs` there: `Component::id` /
   `decode` / `encode` + `stack.set`/`stack.get`) — but it is **not** needed: upstream uses a
   component only because 1.21.1 removed block-entity data from items, and carrying the same flag in
   two homes (the BE compound *and* an item component) would put the mode's restore on a second path.

### The rules as the artefact states them (`cd9d9c6`)

| Rule | Value | Source |
|---|---|---|
| which machines toggle | `isRedstoneToggle()` is **true for the reconstructor only** (the base returns false) | `TileEntityAtomicReconstructor.java:216`, `TileEntityBase.java:250` |
| the free cycle | `serverTick` runs it only `if (!isRedstonePowered && !isPulseMode)`, so a pulse-mode machine never free-runs | `TileEntityAtomicReconstructor.java:132` |
| a pulse | `respondsToPulses() = isRedstoneToggle() && isPulseMode`; `updateRedstoneState` calls `activateOnPulse()` on the **rising edge** of `getBestNeighborSignal(pos) > 0` (and once at placement, through `onPlace`) | `TileEntityBase.java:258`, `BlockContainerBase.java:105-114`, `:158-172` |
| what a pulse does | `activateOnPulse()` → `invokeReconstructor`, i.e. a whole shot: the 1,000 CF gate plus the beam | `TileEntityAtomicReconstructor.java:224` |
| the toggle | main-hand item `== redstoneConfigureItem` → `isPulseMode = !isPulseMode`, `setChanged()`, `sendUpdate()`, click claimed | `BlockContainerBase.java:98-113` |
| the mode's words | "Redstone Mode", `Pulse`, `Deactivation` | `assets/actuallyadditions/lang/en_us.json:512-515` |
| the flag on the item | `collectImplicitComponents` sets `ActuallyComponents.PULSE_MODE`; `applyImplicitComponents` reads it | `TileEntityAtomicReconstructor.java:231-245` |
| the signal in the save | `isRedstonePowered` is written in `SAVE_TILE` (`"Redstone"`), so an edge is not re-seen after a reload | `TileEntityBase.java:107,121` |

The port's shape: `Reconstructor` gains `pulse: bool` and `signal: Signal` (the level the last tick
saw, `Signal::{Off, On}`); `tick(signal)` computes the rising edge, stores the level, and returns
"fire now" — on the edge in pulse mode, on the cycle's zero otherwise. `signal` is **persisted** (the
port's `redstone` key) because the level the previous tick saw is what makes an edge an edge.

### Upstream defect fixed (the review's finding)

**The conversion spawned its result before removing its source, and ignored the removal's answer.**
Upstream's item branch (`MethodHandler.java:225-231`) is `addFreshEntity(item)` then
`setBlockAndUpdate(pos, AIR)` with the result discarded; 0.2.6 copied that shape, so a host that
refused the removal left **both** the input block and its output in the world, and 0.2.6/0.2.7 charged
the recipe's energy on that path anyway. The reviewer measured the same class in the 0.2.7 item half,
where the input was consumed first and the spawned result could fail.

- **What the port does instead:** `runtime::convert(source, energy, state)` owns the order — the
  source goes first and its answer is checked; the result is emitted only then; a refused emission
  puts the source back (`Conversion::restore_source`); and the energy is charged only when both
  writes happened. Both halves implement `Conversion`: the block half's `remove_source` replaces the
  source with a **block** result in one write (as upstream's `BlockItem` branch already did) and
  otherwise removes it, restoring the block state it read first if the drop fails; the item half's
  `remove_source` writes the stack the entity keeps, and restores the whole stack if the output
  cannot be spawned.
- **What a user notices:** a machine no longer duplicates a block into both a block and an item when
  the world refuses the removal, and a refused spawn no longer eats the stack it was converting.
- Worth an upstream report: yes (a reordering of two calls in `invokeConversionLens`, both halves);
  not filed — the orchestrator decides that.

### TDD

The pulse rules, the restored mode and the transaction rules were written first, with the new
functions at `todo!()` so the red is a named test, not a compile error
(`evidence/actuallyadditions/sdk-test-red-pulse.log`, `cargo test` exit 101):

```text
---- runtime::reconstructor_tests::a_pulse_mode_machine_fires_once_for_each_rising_edge stdout ----
thread '…' panicked at src/runtime.rs:628:9:
not yet implemented: the pulse rule: an edge fires in pulse mode, and pulse mode never runs the cycle

---- runtime::reconstructor_tests::a_refused_removal_leaves_no_result_and_charges_nothing stdout ----
thread '…' panicked at src/runtime.rs:684:5:
not yet implemented: the conversion's order: source, result, then the charge

---- support::tests::the_reconstructor_line_is_the_one_the_e2e_asserts stdout ----
assertion `left == right` failed
  left: "… facing east, cycle 63/100, …"
 right: "… facing east, pulse off, cycle 63/100, …"

test result: FAILED. 44 passed; 12 failed
```

Green: **56 passed**, 0 failed (21 `runtime::tests`, 8 `reconstructor_tests`, 3 conversion rules, 24
`support::tests`).

### Coverage (slice 7)

| Family | State |
|---|---|
| the redstone mode's flip (`isPulseMode`) | **tested** — a fresh machine reads `pulse off`; a stick click leaves it off; a redstone-torch click switches it to `pulse on` and the torch's cell above the machine stays air (the click is claimed) |
| pulse mode does not free-run | **tested** — 60 ticks with no signal leave the cycle and the buffer exactly where they were |
| one shot per rising edge | **tested** — a redstone block beside the machine fires one 1,040 CF shot and converts the wire (buffer 2,080 → 1,040); the falling edge fires nothing; a second rising edge fires again (1,040 → 0, two crystals), and the cycle never moves |
| the differential (no toggle) | **tested** — the same arrangement with `pulse off` keeps its cycle frozen on the same signal, spends nothing and converts nothing |
| a conversion's order (block half) | **unit-tested** — refused removal: no result, no charge; refused result: the source is put back, no charge; success: both writes, one charge |
| a conversion's order (item half) | **unit-tested** through the same rule; the game leg re-proves the success path (the 0.2.7 item-half phases, unchanged) |
| the mode on a broken item | **unit-tested** (`the_reconstructors_drop_carries_its_buffer_and_its_mode_and_not_its_cycle`): the payload carries `energy` and `pulse`, never `cycle` or `redstone` |
| the generator's and the crusher's clicks | unchanged — they are not redstone-toggle machines upstream either |
| side configuration | **not ported** — `isRedstoneToggle` is the whole of AA 1.3.26's redstone control for these machines; there is no per-side setting in the jar for them |

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.8)

```
package: …/actuallyadditions.hmod, 150252 bytes, sha256 5440228fe6a14f9fa35fedd6efe924c1c099a1d5832f466fb6d2438daf123097
== pulse mode and the wrench click (0.2.8) ==
  the machine as placed: … facing east, pulse off, cycle 76/100, lens default, sight minecraft:redstone_wire -> actuallyadditions:restonia_crystal @ 40 CF, t=6497
  after a stick click:   … facing east, pulse off, cycle 23/100, …, t=6550
  after a redstone-torch click: … facing east, pulse on, cycle 97/100, …, t=6603
  the torch's own cell above the machine: minecraft:air
  140 ticks of pulse mode with no signal: … 2080/300000 CF …, pulse on, cycle 97/100, …, t=6765
  after the first rising edge:  … 1040/300000 CF (…, pulse on, cycle 97/100, …, sight nothing, t=6814); 1 crystal(s)
  after the falling edge:       … 1040/300000 CF,…, t=6844
  the wire is back in the beam: … 1040/300000 CF, sight minecraft:redstone_wire -> actuallyadditions:restonia_crystal @ 40 CF, t=6852
  items before the second edge: [{"item":"actuallyadditions:restonia_crystal","count":1,"pos":[1.58,100.0,30.07]}]
  after the second rising edge: … 0/300000 CF (…, pulse on, cycle 97/100, …, t=6901); 2 crystal(s)
  items after the second edge:  [{"item":"actuallyadditions:restonia_crystal","count":2,"pos":[1.01,100.0,29.52]}]
  the same machine without the toggle: … 10,100,30: 2080/300000 CF (…, pulse off, cycle 56/100, … t=7016) -> … 2080/300000 CF (…, cycle 56/100, … t=7163)
```

What the numbers say: the mode starts `off` and a stick leaves it there; the redstone torch switches it to `on`
and is **not** placed (the cell above the machine is air); with pulse mode on and no signal the machine
neither runs its cycle (97 → 97 over 140 ticks, more than a whole 100-tick cycle) nor spends anything; the
first rising edge converts the wire for exactly 1,040 CF (gate 1,000 + dust 40) and the falling edge does
nothing; a second rising edge with a fresh wire converts again, emptying a 2,080 CF buffer to 0, and the
cycle is still 97. The differential — the same machine, no toggle — keeps its cycle at 56 across 147 ticks
of the same signal, keeps 2,080 CF and converts nothing. The two crystals merged into one stack of two
between the reads, which is why `ground` (a count *sum*) is the helper the leg asserts on.

Every assertion can fail. `SELFTEST=pulse` flips the first one ("a rising edge fires nothing"), which
passes only on a machine without the mode — `FAIL: SELFTEST pulse: the rising edge fired a shot (the real
assertion); the flipped assertion 'it fires none' fails, so the real one can fail` + `EXIT:1`
(`e2e-launcher-selftest-pulse.log`). The differential inside the run is the untoggled machine beside it.

### Ladder (0.2.8, slot `W1121-aa`, `CARGO_INCREMENTAL=0`, `BUILD_LOCAL=1`)

| Step | Result |
|---|---|
| tests (red first) | 12 failed / 44 passed, the new rules at `todo!()` — `sdk-test-red-pulse.log` |
| tests | **56 passed**, 0 failed (20 `runtime::tests`, 17 `reconstructor_tests` — 8 rules + 3 pulse + 3 conversion + the restored-mode one, 19 `support::tests`), `Compiling actuallyadditions v0.2.8` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings`, exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check`, exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` — `6 recipe(s), 11 craftable, 0 blocked, 0 failure(s)` — `check-recipe-keys.log` |
| package ×2 | `cargo horizon-mod build`, twice, **lock kept** — **150,252 B** both, `cmp` identical, sha256 `5440228f…3097`, **152 entries** — `sdk-build.log`, `sdk-build-second.log` |
| check | `actuallyadditions 0.2.8 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 150252 bytes, EXIT 0 — `sdk-check.log` |
| fits, the pin | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` (the first attempt died on a network reset, `os error 104`; retried, green) |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1** (packed lock, tree match, runtime hash, skills gate) |
| launcher build | `native-0a875da-f04bebbba937`, `native-mods.json` names `actuallyadditions 0.2.8` |
| in-game | `tools/e2e.sh` (`--offscreen`, the launcher build of this package) → `PASS` + `EXIT:0` — `e2e-launcher.log` |
| counterfactual | `SELFTEST=pulse` → `FAIL: SELFTEST pulse: …` + `EXIT:1` — `e2e-launcher-selftest-pulse.log` |
| counterfactual | `SELFTEST=1` → `FAIL: SELFTEST flipped: the placed machine kept 2520 FE, not 0` + `EXIT:1` |
| counterfactual | `SELFTEST=drops` → `FAIL: SELFTEST drops: the payload carries no Items …` + `EXIT:1` |
| counterfactual | `SELFTEST=ore` → `FAIL: SELFTEST ore: the ore dropped Black Quartz (the real assertion); …` + `EXIT:1` |
| counterfactual | `SELFTEST=laser` → `FAIL: SELFTEST laser: the beam made a crystal (the real assertion); …` + `EXIT:1` |
| counterfactual | `SELFTEST=item` → `FAIL: SELFTEST item: the beam converted the dropped item (the real assertion); …` + `EXIT:1` |
| counterfactual | `NEGATIVE=1` → `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour), …` + `EXIT:1` |
| control | `GAME=$CONTROL_GAME` (the same Nightly, no package) → `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` → `logs=9 ok=9` |

Artifact: `actuallyadditions.hmod`, **150,252 B**, sha256
`5440228fe6a14f9fa35fedd6efe924c1c099a1d5832f466fb6d2438daf123097`, **152 entries**,
`Cargo.lock` **packed** (8,850 B, `13d40f9d…` — its own version line moved to 0.2.8) and byte-equal to
the tree's. `src/lib.rs` is unchanged; `src/runtime.rs` gained `Signal`, the mode and the conversion rule;
`src/support.rs` the toggle, the `pulse`/`redstone` keys and the two `Conversion` implementations. Every
in-game log names the sha above.

### Deviations and gaps this slice adds

1. **The toggle item is the config's default, not a carried wrench.** Upstream reads
   `CommonConfig.Other.redstoneConfigurator` (default `minecraft:redstone_torch`); the port has no config
   surface, so it accepts exactly that default. `actuallyadditions:laser_wrench` is *not* carried: its
   own job is laser-relay linking, which this package does not ship, and a wrench that only toggles would
   be an inert item for a family that is not here. When a config surface is ported, this constant becomes
   the setting's value.
2. **The flag rides `minecraft:block_entity_data`, not a registered component** (check 2 above): one
   carrier for all of a machine's state beats two, and upstream's component exists only because 1.21.1
   dropped block-entity data from items.
3. **The edge is sampled once per tick.** Upstream hears `neighborChanged` and fires inside it, so a
   signal that rises and falls within one tick would fire there and not here. Redstone at this pin
   cannot produce a sub-tick pulse from a block, so nothing observable differs; recorded for honesty.
4. **`redstone` (the last-seen level) is saved but never travels on the dropped item** — it belongs to
   the world the machine stands in, as upstream's `SAVE_TILE`/loot split has it.
5. The rest of the 0.2.6/0.2.7 gap list stands: no GUI (`blocked(no-single-player-mod-screen)`), no lens
   items, no comparator hook, no beam visual, the ore's generation `blocked(configured-feature-not-registered)`.

### Harness facts measured while getting here

1. **A crystal that lands at the beam's block is inside the player's pickup reach** if the player still
   stands where the click left them (two blocks away). One run read `1 crystal(s)` after two shots for
   exactly this reason; the phase now teleports the player eight blocks clear before the pulses.
2. **Two beam drops of the same item can merge into one stack**, so the shot count must be a count *sum*
   (`ground`), never an entity count: the delivered run shows one entity with `count: 2`.
3. **A chat-based read is stale by ~40 ticks**, so a "before" sample taken before a `setblock` describes
   the world from before the write. The differential now places the signal first, waits, and only then
   takes its baseline (the first attempt compared 149-ticks-apart values and failed on 59 → 53).
4. **Three concurrent e2e legs OOM-killed two games on this box** (7 GB available, the wave's own e2e runs
   in flight): every leg prints `cannot connect … is the game running with --control?` and exits 3. Run
   the legs one at a time.
5. **`CONTROL=1` is a command-line argument, not an environment variable** in `run-leg-0.2.8.sh`: passing
   it through `env "$@"` left the script's own `GAME` modded, and the control leg "passed" against the
   modded game until the script read it from `$@`.
6. **The launcher reuses cargo's fingerprint.** Its wording is "Checking 1 mod / Compiling the mods
   against the prebuilt game / Your mods are built", not cargo's `Compiling … (1 of 1)`. The 0.2.8 build
   that compiled took 8 s (`native-0a875da-f04bebbba937`, the export the legs ran); rebuilding after the
   README-only correction took 1 s and `native-0a875da-9166d4121218`, and `native-mods.json` names
   `actuallyadditions 0.2.8` in both — proof that the doc change touched nothing the mod compiles
   (`evidence/actuallyadditions/launcher-build.log`).

**Changelog (0.2.8):**

> **0.2.8 — the reconstructor's redstone mode, and the conversion's order.** A redstone signal freezes
> the Atomic Reconstructor's cycle (0.2.6); a click holding upstream's redstone configurator (the config's
> default, a redstone torch) now switches it to **pulse mode**: one shot per rising edge of the neighbour
> signal, the cycle never running, the click claimed so the torch is not placed. The mode is saved, is in
> `/actuallyadditions info` (`pulse on|off`), and travels on the machine's broken item beside its buffer
> (`minecraft:block_entity_data`), so a picked-up machine comes back in the mode it was in. The
> conversion itself now does its two writes in the order that keeps the world consistent — the source
> first and its answer checked, the result only if it went, the source put back if not, and the recipe's
> energy charged only when the conversion happened — in the block half and the item half; upstream spawns
> the result before removing the source and ignores the removal's answer, which can leave both the input
> and its output in the world (the review's finding on 0.2.6/0.2.7). 56 unit tests, 9 in-game legs,
> 152 entries, 150,252 B, sha256 `5440228f…3097`.

## Slice 8 (0.2.9, 2026-11-23) — the registry's R9: no crate dependency, no lock

**This is a packaging slice, not a family slice.** 0.2.8 was published and then refused by the
registry's automated check, so 0.2.9 ships the same gameplay in a package the checks accept. No
family was added, none was dropped; every coverage row of 0.2.8 stands.

### The red, verbatim

The registry's automated check at `495701cf` refused the 0.2.8 update:

> This native mod update waits for a reviewer: the automatic checks at `495701cf` refused **rules R9**.

Rule R9, from the registry's `tools/native-subset/README.md`:

> `Cargo.toml` has a dependency other than `horizon-mod-api = { path = ".horizon/sdk/api/crates/horizon-mod-api" }`, a build script, a proc-macro or a `lib.path` other than `src/lib.rs`, or a table other than `[package]`, `[dependencies]`, `[lib]` and `[lints]`.

0.2.8 declared `serde_json = "=1.0.151"` and packed the `Cargo.lock` that dependency forces — which
is the same violation twice over: the dependency is refused, and the lock it "requires" is the
evidence of it. **The rule this campaign wrote ("declare a dependency, pack its lock") is dead for
the registry**; it was right for the launcher and is recorded as historical in "The registry
`Cargo.lock` now ships — and 0.2.9 reverses it".

### The choice: the reader moves into `src/`, not into a build-time tool

The brief allowed either a dependency-free reader or a content-generation tool that resolves the
table so `src/` only reads it. **A tool cannot do this one**, because the table is not this
package's own data: `find_recipe` asks the world with
`host.recipes_of_type("actuallyadditions:crushing")`, so a data pack's override, another pack's
added recipe and a `/reload` all change it at run time (the cache is rebuilt every 40 ticks for
exactly that reason). A table frozen at package-build time would ignore all three. So the parse
stays on the recipe path and the crate dependency is replaced by a reader in the pure module:

- `Json` — `Null` / `Bool` / `Number(String)` / `String` / `Array` / `Object(Vec<(String, Json)>)`.
  A number keeps the digits it was written with, so `count: 3` is an integer for `as_i64`, `chance:
  0.5` is `0.5` for `as_f64`, and `1e2` survives the round trip — the same answers `serde_json`'s
  `as_i64`/`as_f64` give.
- `Json::parse` — a byte cursor (JSON's structure is ASCII), strings copied whole including
  `\uD83D\uDE00` surrogate pairs, nesting capped at 128, which is serde_json's own default.
- `impl Display for Json` — the compact document, so `.to_string()` still hands the host the text
  `recipe_ingredient` / `recipe_result` read. The host's own `Value` is only ever *printed* in
  `support.rs`, never named, which is what removes the second parser as well.
- `CrushingRecipe` and `LaserRecipe` now carry the normalised `ingredient: Json` from the same pass,
  so the glue no longer parses each recipe file twice (once for the results, once for the
  ingredient).

Same rules, same refusals: `MissingIngredient`, `MissingResult`, `TooManyResults`, `BadResult`,
`BadChance`, `MissingEnergy` and `BadEnergy` keep their triggers, and the test that pins them
(`a_broken_recipe_is_refused_with_the_reason`) is unchanged.

### TDD

`json_tests` was written first with `Json::parse` at `todo!()`: **12 failed / 47 passed**, every
failure the reader's own `not yet implemented` panic — `sdk-test-red-json.log`. Then the reader,
then **59 passed / 0 failed** (19 `runtime::tests`, 4 `json_tests`, 17 `reconstructor_tests`, 19
`support::tests`). The old `an_upstream_ingredient_becomes_the_pins_json` test became
`a_recipe_ingredient_becomes_the_pins_form` in `json_tests`, now over parsed documents instead of
`serde_json::json!` literals.

### Ladder (0.2.9, slot `W1/aa`, `CARGO_INCREMENTAL=0`, `BUILD_LOCAL=1`)

| Step | Result |
|---|---|
| rules (red) | 12 failed / 47 passed, `Json::parse` at `todo!()` — `sdk-test-red-json.log` |
| tests | **59 passed**, 0 failed (19 runtime, 4 json, 17 reconstructor, 19 glue), `Compiling actuallyadditions v0.2.9` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings`, exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check`, exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` — `6 recipe(s), 11 craftable, 0 blocked, 0 failure(s)` — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice — **151,085 B** both, `cmp` identical, sha256 `964b0a83…9911`, **151 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `actuallyadditions 0.2.9 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 151085 bytes, EXIT 0 — `sdk-check.log` |
| fits, the pin | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, including the R9 checks (`Cargo.toml tables R9 allows`, `SDK-only dependencies (R9)`, `no build script (R9)`, `[lib] is src/lib.rs and no proc-macro (R9)`, `no packed Cargo.lock`) |
| launcher build | `native-0a875da-90007b61b7ec`, `Compiling actuallyadditions (1 of 1)`, `native-mods.json` names `actuallyadditions 0.2.9` — `launcher-build.log` |
| in-game | `tools/e2e.sh` (`--offscreen`, the launcher build of this package) → `PASS` + `EXIT:0` — `e2e-launcher.log` |
| counterfactual | `NEGATIVE=1`, `SELFTEST=1`, `drops`, `ore`, `laser`, `item`, `pulse` → each `FAIL:` + `EXIT:1` |
| control | `CONTROL=1` (the same Nightly, no package) → `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` → `logs=9 ok=9` |

Artifact: `actuallyadditions.hmod`, **151,085 B**, sha256
`964b0a83c110f3eabb00a763b338246dc7860eb241c2727705a94bcf8ccd9911`, **151 entries** (0.2.8's 152
less the lock), no `Cargo.lock`. Every in-game log names that sha.

### Harness facts measured while getting here

1. **`fits` matches a local type by name, so `Reader` false-failed the different build.** A private
   `struct Reader` in `runtime.rs` made `fits --build 0b14f8a` answer
   `does not fit: 1 item changed — the type wire::Reader can no longer be built with a literal, and
   src/runtime.rs:50 builds it`: the analyser resolved the literal against the SDK's own
   `type:wire::Reader`, which this port never names. Renamed `JsonReader` and the same build
   answers `0b14f8a  fits`. This is the `Block`/`Item` trap in another costume: **pick a local type
   name the SDK's surface does not carry** (`python3` over `ports/_shared/sdk/0a875da/surface.json`).
2. **`verify-sdk-package.py` gained explicit R9 rows** (the tables, the dependency set, the build
   script, the `lib.path`, the absent lock), so the gate now answers the registry's rule rather than
   inferring it from whether a lock is packed.

**Changelog (0.2.9):**

> **0.2.9 — the package meets the registry's R9.** The `serde_json` dependency and the `Cargo.lock`
> it forced are gone: the registry refuses any dependency but the SDK path dep (rule R9), and a
> package that declares one cannot be published at all. `src/runtime.rs` reads the
> `actuallyadditions:crushing` and `actuallyadditions:laser` files with its own reader (`Json`), so
> a data pack's recipes, its overrides and a `/reload` are read exactly as before; the glue no
> longer parses each file twice. Same behaviour, same 59 unit tests (4 new for the reader), same 9
> in-game legs, 151 entries, 151,085 B, sha256 `964b0a83…9911`.

## Next slice (0.2.10)

**Family:** the **lens items and the lens slot** — the one part of the reconstructor upstream still has
and this port cannot use. Checked against the jar while writing this, because the 0.2.6 note guessed at a
blocker that is not there:

(0.2.9 took the number this section was written for, with the registry's R9 packaging fix; the proposal
stands unchanged for 0.2.10.)

- `actuallyadditions:lens` **is craftable in a crafting table** (`GGG / GBG / GGG` = eight
  `#c:glass_blocks` + one `black_quartz`, `data/…/recipe/lens.json`), and `black_quartz` ships — so a lens
  *can* be had in survival once the `c:glass_blocks` tag is declared. `lens_of_the_killer`,
  `lens_of_the_miner` and `lens_of_disenchanting` are crafting recipes too.
- the jar's `laser/` folder also holds five **lens → lens** conversions (`lens` → `lens_of_color` →
  … → `lens_of_certain_death` → `lens`, 5,000 CF each). Those are matched by the **item half the port
  already ships**: a *dropped* lens converts today, as soon as the item exists.
- what is genuinely missing is the slot's behaviour: `getLens()` turns the held `ILensItem` into the
  beam's `Lens`, whose `getDistance` and `canInvoke`/`invoke` decide what the beam reaches and what it
  does (the miner's lens breaks blocks, the killer's damages entities, the detonator's explodes).

- **Gap line** (0.2.6 coverage table, "the lens slot"): *"not ported — no item in this package is an
  `ILensItem`; the slot is declared, nothing can fill it, and the click refuses every item"*.
- **Why it fits `machines`:** items, a slot the machine already has and a rule inside it — no new block,
  no renderer, no new hook kind.
- **In-game assertion that can fail:** craft the lens from eight glass and a Black Quartz (all consumed),
  right-click it into the slot (the click accepts it instead of refusing), assert the `info` line's
  `lens actuallyadditions:lens x1`; then a dropped lens in the beam converts to `lens_of_color` for
  5,040 CF (the item half plus the gate); differential: a dropped non-lens stays, and a *second* lens is
  refused by an occupied slot.
- **Out of scope:** the four behaviour lenses' own effects (a following slice; each needs a different
  beam action), the GUI (`blocked(no-single-player-mod-screen)`), the Double Crusher, the ore's
  generation (`blocked(configured-feature-not-registered)`), the beam's visual.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Slice 9 (0.2.10, 2026-11-24) — the lens items and the lens slot

**Family:** the four lens items of the jar's laser ring, the `lens` crafting recipe, the
`c:glass_blocks` tag it keys on, and — the actual missing behaviour — the Atomic Reconstructor's
**lens slot acceptance**: a right click with an `ILensItem` now fills the slot the machine already
has, `info` names it, an occupied slot refuses a second lens, and a *dropped* lens in the beam is
converted by the item half this port already ships.

- **Gap line** (0.2.6 coverage table, `notes.md:1660`): *"the lens slot — not ported — no item in
  this package is an `ILensItem`; the slot is declared, nothing can fill it, and the click refuses
  every item"*.
- **Why it fits `machines`:** items, a slot the machine already declares and the `getLens()` rule
  inside it — no new block, renderer or hook kind. The four behaviour lenses' own beam effects are
  a later slice; their acceptance here is faithful to `getLens`, and the beam uses the default
  conversion rule for them (recorded deviation below).
- **Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### The artefact: the lens recipe and the conversion rows, as read

`data/actuallyadditions/recipe/lens.json` (verbatim):

```json
{
  "category": "misc",
  "key": {"B": "actuallyadditions:black_quartz", "G": "#c:glass_blocks"},
  "pattern": ["GGG", "GBG", "GGG"],
  "result": {"count": 1, "id": "actuallyadditions:lens"},
  "type": "minecraft:crafting_shaped"
}
```

The jar's `recipe/laser/lens*.json` holds **four** conversions, each `"energy": 5000`, a ring —
`lens → lens_of_color → lens_of_detonation → lens_of_certain_death → lens`:

| file | ingredient | result | CF |
|---|---|---|---:|
| `laser/lens_of_color.json` | `actuallyadditions:lens` | `actuallyadditions:lens_of_color` | 5,000 |
| `laser/lens_of_detonation.json` | `actuallyadditions:lens_of_color` | `actuallyadditions:lens_of_detonation` | 5,000 |
| `laser/lens_of_certain_death.json` | `actuallyadditions:lens_of_detonation` | `actuallyadditions:lens_of_certain_death` | 5,000 |
| `laser/lens.json` | `actuallyadditions:lens_of_certain_death` | `actuallyadditions:lens` | 5,000 |

The brief said "five"; the jar has four (counted from `unzip -Z1 … | grep recipe/laser/`). The
artefact wins. All four are carried; the four *behaviour* lenses' own crafting recipes
(`lens_of_disenchanting`, `lens_of_the_killer`, `lens_of_the_miner`) key on empowered crystals and
an enchanted book this package does not carry, so they stay out of scope. `c:glass_blocks` is
declared with glass, tinted glass and the 16 stained glass blocks (panes belong to
`c:glass_panes`), all present in 26.3.

### TDD — the red, verbatim

`runtime::lens_slot_accepts` was written at `todo!()` first; `evidence/actuallyadditions/sdk-test-red-lens.log`
(`cargo test --offline`, exit 101):

```text
---- runtime::reconstructor_tests::a_lens_fills_the_empty_slot_and_a_second_lens_is_refused stdout ----

thread 'runtime::reconstructor_tests::a_lens_fills_the_empty_slot_and_a_second_lens_is_refused' (27499) panicked at src/runtime.rs:1086:5:
not yet implemented: the lens slot's acceptance rule

test result: FAILED. 59 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

Green: **60 passed**, 0 failed (19 `runtime::tests`, 4 `json_tests`, 18 `reconstructor_tests`,
19 `support::tests`); `Compiling actuallyadditions v0.2.10` in `sdk-test.log`.

### Glue

`support::reconstructor_click` now runs `lens_slot_accepts(slot, item)` (pure, in `runtime.rs`)
before claiming the click: `insert_lens` takes one from the hand through `HostTransaction` and then
writes slot 0, so a refused write cannot leave a free lens; an occupied slot refuses a second lens
and a non-lens is refused. The `info` line already rendered the slot (`lens <id> x<count>`), so no
new readout code was needed. The container still declares no `inputs`: the pin's input list cannot
say "only a lens", so a hopper must not put an arbitrary item in a slot upstream protects.

### Ladder — the remote job

Every cargo step was forwarded (no `BUILD_LOCAL=1`):

```text
build-slot: forwarding test for ports/actuallyadditions to the remote runner
REMOTE_HOST=AdLf-PC
```

| Step | Result |
|---|---|
| tests (red first) | 59 passed / 1 failed, `todo!()` — `sdk-test-red-lens.log` |
| tests | **60 passed**, 0 failed, `Compiling actuallyadditions v0.2.10` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings`, exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check`, exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` — `7 recipe(s), 16 craftable, 0 blocked, 0 failure(s)` — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice — **162,102 B** both, `cmp` identical, sha256 `63f263561061eede2b60fcd2886917004a998cc0321c302b32bfc02e6ca7b54b`, **174 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `actuallyadditions 0.2.10 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 162102 bytes, EXIT 0 — `sdk-check.log` |
| fits, the pin | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1** (`package matches the tree`, R9 rows) |
| launcher build | `native-0a875da-b7cae93da59c`, `Compiling actuallyadditions (1 of 1)` — `launcher-build.log` |

The dependency-free `Json` reader from 0.2.9 is unchanged; R9 still passes (`SDK-only dependencies`,
`no packed Cargo.lock`). No local type collided with the SDK surface this time, so both `fits`
runs were green on the first attempt.

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.10)

```text
  recipe give actuallyadditions:lens -> {"chat": ["Unlocked 1 recipe(s) for Player52181"], "ok": true}
  lens (8 glass + 1 black quartz): result {"count": 1, "item": "actuallyadditions:lens", "slot": 200}
  lens (8 glass + 1 black quartz): inventory after the craft {"minecraft:glass": 0, "actuallyadditions:black_quartz": 0, "actuallyadditions:lens": 1}
  the machine as placed: Atomic Reconstructor at 0,100,40: … lens default, … t=3286
  after the lens click: Atomic Reconstructor at 0,100,40: … lens actuallyadditions:lens x1, … t=3334
  after a stick click: Atomic Reconstructor at 0,100,40: … lens actuallyadditions:lens x1, … t=3382
  after a second lens click: Atomic Reconstructor at 0,100,40: … lens actuallyadditions:lens x1, … t=3440
  the refused lens is still in hand: actuallyadditions:lens
  a dropped lens in the beam: 1 lens_of_color, 0 lens left; Atomic Reconstructor at 0,100,40: 40/300000 CF (… t=3595)
  the differential after its shot: Atomic Reconstructor at 8,100,40: 40/300000 CF (… lens default, … t=3743)
```

6,040 CF pays the 1,000 CF gate (5,040 left) and the 5,000 CF lens conversion, leaving 40 — the
item half already shipped, now with a recipe whose input exists. `check-e2e-logs.py
actuallyadditions-e2e --strict` → `logs=10 ok=10`; the default leg is `PASS` + `EXIT:0` and each of
`SELFTEST={lens,1,drops,ore,laser,item,pulse}`, `NEGATIVE=1` and the unmodded control is `FAIL` +
`EXIT:1`. `SELFTEST=lens` flips the first assertion to "the slot stays empty", which is false on
this package:
`FAIL: SELFTEST lens: the slot accepted the lens (the real assertion); the flipped assertion 'it stays empty' fails, so the real one can fail` + `EXIT:1`.
A dropped non-lens stays a stick and its shot spends only the gate.

### Coverage (slice 9)

| Family | State |
|---|---|
| `actuallyadditions:lens` recipe (`GGG/GBG/GGG`) | **tested** — `recipe give` unlocks one; the grid crafts one lens from eight glass and one black quartz, all nine consumed; stone in the glass cells stays empty |
| `c:glass_blocks` | **tested** through its consumer; the tool refuses an empty tag |
| the four lens items and their models/textures | **tested** — `lens` is crafted, `lens_of_color` is produced by the beam, all four are give-able declarations with `max_stack_size: 1` |
| the lens slot's acceptance | **tested** — the crafted lens fills it (`info` reads `lens actuallyadditions:lens x1`); a stick and a second lens are refused, the second still in hand |
| the four `laser/lens*` conversions (5,000 CF each) | **tested for `laser/lens_of_color`** — a dropped lens in the beam converts for gate + 5,000; the other three are the same code path, unit-tested and checked by `check_recipe_keys.py` |
| the four behaviour lenses' own beam effects | **out of scope** — each needs a different beam action (break/damage/explode/disenchant); they are accepted as lenses but use the default conversion rule |
| the GUI, ore generation, comparator, beam visual | unchanged: `blocked(no-single-player-mod-screen)`, `blocked(configured-feature-not-registered)`, printed-not-wired, no packet |

### Deviations and gaps this slice adds

1. **The three non-plain ring items are accepted but use the default beam rule.** Upstream's
   `lens_of_color`/`lens_of_detonation`/`lens_of_certain_death` each change what the beam does; the
   port only implements `getLens`'s *acceptance* (an `ILensItem` fills the slot) and the default
   conversion effect. Their own effects are the next family.
2. **The automation input list is still empty.** A hopper cannot insert a lens; upstream's handler
   accepts only an `ILensItem`, which the pin's container input list cannot express, so the right
   click is the supported route.
3. **The craft of the ring's other three lenses is not carried** — their recipes name crystals
   this package does not ship; the items exist because the beam makes them.

### Harness facts measured while getting here

1. **The e2e's dropped-item helper clears all item entities first**, so an earlier conversion's
   output is gone by the time a differential shot runs; assert the differential's own count (0),
   not the earlier one's.
2. **Restore the player's stance after a phase at positive z.** The later block-break legs aim at
   negative-z blocks from the arena centre; leaving the player 46 blocks away makes `ctl break`
   answer "out of reach (4.5)" even though `ctl tp` was issued. A console `tp @s 0.5 100 3.5` at
   the phase's end fixes it.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Changelog (0.2.10):**

> **0.2.10 — the lens items and the lens slot.** The four items of the jar's 5,000 CF lens ring,
> their models/textures, the `lens` crafting recipe (`GGG/GBG/GGG`, eight `#c:glass_blocks` members
> and one Black Quartz) and the four `laser/lens*` conversions ship, and the reconstructor's lens
> slot is no longer inert: a right click with a lens fills it (the `info` line reads
> `lens actuallyadditions:lens x1`), a non-lens and a second lens are refused, and a dropped lens in
> the beam becomes `lens_of_color` for the 1,000 CF gate plus 5,000 CF. The behaviour lenses' own
> beam effects remain out of scope. 60 unit tests, 174 entries, 162,102 B, sha256 `63f26356…7b54b`.

## Next slice (0.2.11)

**Family:** the **behaviour lenses' own beam effects** — the four lens items whose `Lens` action
differs from the default conversion: the miner lens breaks the blocks it sights, the killer lens
damages entities in the beam, the detonator explodes at the hit block, and the disenchanting lens
strips enchantments from items.

- **Gap line** (this slice's deviations, item 1): *"The three non-plain ring items are accepted but
  use the default beam rule … their own effects are the next family."*
- **Why it fits `machines`:** a branch in the beam the port already ships, driven by the lens id in
  the slot it now accepts — no new block, renderer or hook kind. The behaviour lenses' *items* are
  not carried yet (their crafting recipes key on crystals this package lacks); the next slice must
  either carry those items with a reachable recipe or add the effect to the ring items already here.
- **In-game assertion that can fail:** with a lens that changes the beam installed, aim at a
  `minecraft:stone` block (not convertible by any carried `laser/` recipe) and tick a 1,040 CF shot:
  the miner variant must break it while the default lens leaves it; the differential is the same
  block with the plain lens in the slot.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), the Double Crusher, the ore's
  generation (`blocked(configured-feature-not-registered)`), the beam's visual.

## Slice 10 (0.2.11, 2026-11-24) — the miner lens's own beam effect

**Family:** the first of the behaviour lenses' own effects: `LensMining.invoke`, which swaps the
block the beam sights for a weighted-random ore from the jar's `actuallyadditions:mining_lens`
recipe table, paying the lens's own 60,000 CF on top of the shot's 1,000 CF gate. The three other
behaviour lenses are distinct `invoke` rule paths and stay out of scope here (see gaps).

- **Gap line** (0.2.10's deviations, item 1 at `notes.md:2491`): *"The three non-plain ring items
  are accepted but use the default beam rule … their own effects are the next family."*
- **Why it fits `machines`:** a branch in the beam the port already ships, driven by the lens id in
  the slot it now accepts — no new block, renderer or hook kind. The data (20 recipes, three tags,
  one item) is a carry; the rule is pure `runtime.rs` plus one glue step.
- **Pin:** Horizon `0a875da91dbb0fdcb7ba8c42c11341aa229af51a`, mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### The lens rules as read (`cd9d9c6`, not invented)

| Rule | Value | Source |
|---|---|---|
| the dispatch | `invokeReconstructor` pays the 1,000 CF gate, then calls the installed lens's own `invoke`; only `LensConversion` calls `invokeConversionLens` (the port's plane + item halves) | `MethodHandler.java:281-304` |
| the miner's action | a **recipe-driven block swap**, not a plain break: for a non-air sighted block whose item matches an `actuallyadditions:mining_lens` recipe, pick a weighted random recipe and place its `BlockItem` result's default state at `hitPos` | `LensMining.java:31-67` |
| the miner's energy | `CommonConfig.Machines.MINER_LENS_ENERGY` = **60,000 CF**, spent only when a result is placed | `CommonConfig.java:56` |
| reach and stop | `getDistance = 10`; air returns false (the beam continues), any non-air block returns true (the beam stops), even when nothing matched or the buffer could not pay | `LensMining.java:70-76`, `:44-65` |
| the recipe table | 20 top-level `recipe/mininglens/*.json`: 9 keyed on `actuallyadditions:stone_ore_replaceables` (stone, granite, diorite, andesite), 8 on `deepslate_ore_replaceables`, 3 on the NeoForge `c:ore_bearing_ground/netherrack`; weights 30…5,000 | jar + `MiningLensGenerator.java` |
| the weighted pick | `WeightedRandom.getRandomItem` uses `random.nextInt(totalWeight)` and walks the matching recipes in order | `LensMining.java:53-60` |

**The brief's energy number is wrong and the artefact wins.** It asked for a **1,040 CF** shot;
the miner lens spends **60,000 CF**, so a shot needs 1,000 + 60,000 = **61,000 CF**. The in-game
rig charges 61,000 CF and the log says so. A 1,040 CF shot is unit-tested as *unable* to fire the
miner (`the_mining_lens_costs_sixty_thousand_cf_and_reaches_ten_blocks`).

### What is carried

`actuallyadditions:lens_of_the_miner` (the jar's item model, texture and a `horizon/item`
declaration with `max_stack_size: 1`), the 20 top-level `mining_lens` recipe files (the carry's
subfolders name other mods' ores and are **not** carried), the two `actuallyadditions:*_ore_replaceables`
item tags and the `c:ore_bearing_ground/netherrack` convention tag (`minecraft:netherrack`).
`check_recipe_keys.py` now checks the new custom table's ingredients, weights and results:
`7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)`.

**The miner lens is given by the harness, not crafted.** Its own crafting recipe names empowered
crystals this package does not carry. The e2e prints that fact and asserts the give; no command
give is dressed up as a craft. `lens_slot_accepts` accepts it because it is an `ILensItem` in the
jar, which is faithful to `getLens`.

### TDD — the red, verbatim

Four rules were written first with `todo!()` bodies (`evidence/actuallyadditions/sdk-test-red-lens-effect.log`,
`cargo test --offline`, exit 101):

```text
---- runtime::reconstructor_tests::a_miner_lens_is_accepted_by_the_slot_and_selects_the_mining_effect stdout ----
thread '…' panicked at src/runtime.rs:1894:9:
the miner lens is an ILensItem, so the empty slot accepts it

---- runtime::reconstructor_tests::a_mining_lens_recipe_is_read_from_the_jars_json stdout ----
thread '…' panicked at src/runtime.rs:1342:9:
not yet implemented: parse the jar's mining_lens recipe JSON

---- runtime::reconstructor_tests::a_weighted_pick_walks_the_recipes_in_order_with_the_roll stdout ----
thread '…' panicked at src/runtime.rs:1355:5:
not yet implemented: pick the recipe whose weight slice contains the roll

---- runtime::reconstructor_tests::the_mining_lens_costs_sixty_thousand_cf_and_reaches_ten_blocks stdout ----
thread '…' panicked at src/runtime.rs:1134:9:
not yet implemented: the lens's own beam distance

test result: FAILED. 60 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out
```

Green: **64 passed**, 0 failed (45 `runtime::` incl. 4 json and the miner rules, 19 `support::`).

### The glue trap found in game (and fixed here)

The first in-game run fired the lens's gate three times (61,000 → 58,000 CF) and never swapped the
stone. The cause is a **platform seam, not upstream**: during a block entity's own tick it is out of
the world's map, so re-reading the lens in `fire_beam` via `host.block_entity(level, pos)` answered
`None` and every installed lens silently read as the default conversion. The tick's own
`event.entity.items[0]` is the authoritative slot; `ReconstructorPart::block_entity_tick` now reads
the lens id there and passes it through `tick_reconstructor` → `fire_beam`. The `/info` line always
read the persistent slot, which is why it reported `lens actuallyadditions:lens_of_the_miner x1`
while the beam was using the default rule. The e2e's "stone became an ore" assertion caught it.

### Ladder (0.2.11, slot `G10-actuallyadditions`, `CARGO_INCREMENTAL=0`, no `BUILD_LOCAL=1`)

Every cargo step was forwarded (`build-slot: forwarding … to the remote runner`, `REMOTE_HOST=AdLf-PC`).

| Step | Result |
|---|---|
| tests (red first) | 60 passed / 4 failed, the new rules at `todo!()` — `sdk-test-red-lens-effect.log` |
| tests | **64 passed**, 0 failed, `Compiling actuallyadditions v0.2.11` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings`, exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check`, exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` — `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)` — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice — **174,980 B** both, `cmp` identical, sha256 `b360583de142d0bea5e0036396e4d9149efb9977b0216f1c95d1039c3a069838`, **201 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `actuallyadditions 0.2.11 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 174,980 bytes, EXIT 0 — `check-run-0.2.11.log` |
| fits, the pin | `Actually Additions:` / `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, `package matches the tree`, R9 rows green — `verify-gate-0.2.11.log` |
| launcher build | stale `native-0a875da-e321921d7f83` removed, `native-0a875da-f6e610072fc5`, `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.11.log` |

The dependency-free `Json` reader from 0.2.9 is unchanged (the miner parser uses its `get`/`as_i64`),
so R9 still passes (`SDK-only dependencies`, `no packed Cargo.lock`). No local type collided with the
SDK surface, so both `fits` runs were green on the first attempt.

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.11)

```text
== the miner lens's own beam effect (0.2.11) ==
  the miner lens is harness-given (its craft needs crystals this package lacks): "actuallyadditions:lens_of_the_miner"
  after the miner-lens click: Atomic Reconstructor at 0,100,52: 0/300000 CF (…, lens actuallyadditions:lens_of_the_miner x1, sight minecraft:stone -> mining actuallyadditions:black_quartz_ore @ 60000 CF, t=…)
  after the miner shot: Atomic Reconstructor at 0,100,52: 0/300000 CF (…, sight minecraft:iron_ore -> nothing, t=…)
  the sighted block after the miner shot: minecraft:iron_ore
  the stone became one of the nine stone-tag mining-lens ores
  the plain lens's sighted block: minecraft:stone
  the plain lens's shot: Atomic Reconstructor at 8,100,52: 60000/300000 CF (…, lens default, sight minecraft:stone -> nothing, t=…)
```

Every assertion can fail and was made to: `SELFTEST=lens-effect` flips the break assertion to "the
stone stays", which is false on this package — `FAIL: SELFTEST lens-effect: the stone was replaced
(the real assertion); the flipped assertion 'the stone stays' fails, so the real one can fail` +
`EXIT:1` (`e2e-launcher-selftest-lens-effect.log`). The differential machine with the plain lens
keeps its stone and spends exactly the 1,000 CF gate (60,000 CF left). The 10 earlier legs are
unchanged and re-proved in the same run; `check-e2e-logs.py actuallyadditions-e2e --strict` →
`logs=11 ok=11 missing-exit=0 bad-exit=0`.

### Coverage (slice 10)

| Family | State |
|---|---|
| `LensMining`'s block swap | **tested** — a harness-given miner lens in the slot makes a 61,000 CF shot replace `minecraft:stone` with one of the nine stone-tag ores, read back with `ctl block`; 61,000 CF → 0 |
| the miner's 60,000 CF price | **tested** — a 1,040 CF shot cannot fire it (unit test), and the differential's plain lens spends only the 1,000 CF gate |
| the installed-lens dispatch in the tick | **tested** — the first run fired gates with the default rule and failed the ore assertion; fixed by passing `event.entity.items[0]` into the beam |
| the 20 `mining_lens` recipes and three tags | **tested through their consumer + the content rule** — the sight names a matching recipe, `check_recipe_keys.py` resolves every ingredient, weight and result; the weighted draw is unit-tested deterministically |
| the miner lens's own craft | **not carried** — it keys on empowered crystals this package does not have; the in-game rig gives the item and says so |
| the killer, detonator and disenchanting lens effects | **not ported (next slice; distinct rule paths)** — damage (`EntityRef::hurt`), explosion (`LevelRef::explode`) and item-enchantment edits (`ItemEnchantments`) are separate `Lens.invoke` implementations with their own energies and boxes; their surfaces were read from the pin's `surface.json`, none was guessed here |
| the GUI, ore generation, comparator, beam visual | unchanged: `blocked(no-single-player-mod-screen)`, `blocked(configured-feature-not-registered)`, printed-not-wired, no packet (`levelEvent(2001)` for the swap is still absent) |

### Upstream defects fixed

None found in this slice: the recipe table, the weights, the 60,000 CF price, the stop-on-non-air
rule and the item's `ILensItem` status all match the artefact. The tick-snapshot seam is a pin quirk
recorded above, not an upstream defect.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Changelog (0.2.11):**

> **0.2.11 — the miner lens changes the beam.** The jar's `actuallyadditions:mining_lens` table (20
> vanilla-ore recipes), its two `*_ore_replaceables` tags, the `c:ore_bearing_ground/netherrack`
> convention tag and the `lens_of_the_miner` item ship. With that lens installed, the 1,000 CF
> shot's beam swaps the block it sights for a weighted-random ore and pays the lens's own 60,000
> CF, while the plain lens keeps the default conversion; the brief's 1,040 CF cannot fire it. The
> lens is harness-given because its craft needs crystals this package lacks. The tick now reads the
> lens from its own block-entity snapshot (a block entity is out of the world during its tick).
> 64 unit tests, 11 in-game legs, 201 entries, 174,980 B, sha256 `b360583d…069838`.

## Next slice (0.2.12)

**Family:** the next **behaviour lens with a fail-capable in-game assertion and a shared rule path**.
The detonator lens is the cheapest of the three remaining: `LensDetonation.invoke` explodes at the
hit block for 250,000 CF with radius 10 and `ExplosionInteraction.NONE` (`LensDetonation.java:33-38`),
and the pin's `LevelRef::explode(host, source, centre, radius, fire, interaction, settings)` is a
measured surface. It does **not** share the miner's recipe/weighted rule path, so it is its own `invoke`
branch selected by the new `LensEffect` enum's next variant; carry its item the same way (give in
game, record that its craft is unreachable).

- **Gap line** (this slice's coverage table): *"the killer, detonator and disenchanting lens effects
  — not ported (next slice; distinct rule paths) — damage (`EntityRef::hurt`), explosion
  (`LevelRef::explode`) and item-enchantment edits (`ItemEnchantments`) …"*.
- **In-game assertion that can fail:** install the detonator lens, charge 251,000 CF (1,000 gate +
  250,000), aim at a stone block, tick one shot, and assert with `ctl block` that the stone is gone
  and a blast-shaped crater exists around it; the differential is a fresh default-lens machine at
  the same block with the same charge, whose stone stays and whose buffer keeps 250,000 CF.
- **Out of scope:** the miner (shipped), the GUI (`blocked(no-single-player-mod-screen)`), the ore's
  generation (`blocked(configured-feature-not-registered)`), the beam's visual.


## Slice 11 (0.2.12, 2026-11-24) — the detonator lens's own beam effect

**Family:** `LensDetonation.invoke` — the second behaviour lens's own rule path: a sourceless
radius-10 blast at the sighted block, paid for with the lens's own 250,000 CF on top of the shot's
1,000 CF gate. The lens item (`actuallyadditions:lens_of_detonation`) already ships as part of the
jar's lens ring (0.2.10), and the lens slot accepts it (0.2.10's `is_lens`); this slice adds the
`LensEffect::Detonation` branch, the blast and its readout.

- **Gap line** (0.2.11 coverage table): *"the killer, detonator and disenchanting lens effects —
  not ported (next slice; distinct rule paths) — damage (`EntityRef::hurt`), explosion
  (`LevelRef::explode`) and item-enchantment edits (`ItemEnchantments`) are separate `Lens.invoke`
  implementations with their own energies and boxes"*.
- **Why it fits `machines`:** one more branch in the beam the port already ships, driven by the
  lens id in the slot it already accepts — no new block, renderer or hook kind; the pin's
  `LevelRef::explode` is a measured surface, so nothing is `blocked(...)`.

### The artefact, not the brief (`cd9d9c63`, `LensDetonation.java:20-49`)

| Rule | Value | Source |
|---|---|---|
| own energy | `ENERGY_USE = 250000` CF, after the shot's 1,000 CF gate → **251,000 CF** total | `:22`, `:29` |
| blast | `explode(null, hit+0.5, 10F, true, Level.ExplosionInteraction.NONE)` | `:28` |
| source | `null` → pin `Option<EntityRef> = None`, expressible; no blocker | `surface.json`, `handle:LevelRef::explode` |
| interaction | **`NONE`** — pin: *"Blocks stay; entities are hurt and pushed (`NONE`)"* (`native_explosions.rs::NativeBlast::Keep`, `world/types.rs::ExplosionInteraction`) | `:28`, pin docs |
| fire | `true` — the engine still lights air over solid blocks among the blast's rays under `Keep` | `explosion.rs` |
| reach / stop | `getDistance() = 30` (3× the default lens); `invoke` returns `true` at any non-air sight (even if it cannot pay), `false` for air | `:31-34`, `:43-48` |
| gate | `canInvoke`: `energy - energyUsePerShot >= 250000` | `:47-49` |

**The brief's in-game assertion was not artefact-true.** It asked for the stone and its neighbours
to be gone (a crater) at the artefact's radius. The artefact passes
`ExplosionInteraction.NONE`, which **keeps blocks** at this pin — exactly as the port's own 0.2.12
next-slice note recorded. The campaign rule "when a brief and the artefact disagree, the artefact
wins" applies here just as it did to the miner's 61,000 CF: the port uses the real `explode` with
the artefact's own `NONE`, and the e2e proves the blast by the 250,000 CF it spends and the fire it
lights, while asserting the sighted stone stays. A plain `set_block` break would have been the
wrong substitute; no `blocked(<symbol>)` is needed because the pin expresses the real explosion.

### TDD — the red, verbatim

Three rules were written first (constants, `LensEffect::Detonation`, `detonation_stop` absent),
`evidence/actuallyadditions/sdk-test-red-detonation.log`, `cargo test --offline` exit 101:

```text
error[E0425]: cannot find value `LENS_OF_DETONATION` in this scope
error[E0425]: cannot find value `DETONATION_LENS_ENERGY` in this scope
error[E0599]: no variant or associated item named `Detonation` found for enum `runtime::LensEffect` in the current scope
error[E0425]: cannot find function `detonation_stop` in this scope
exit=101
```

Green: **67 passed**, 0 failed (48 `runtime::` incl. 4 json and 3 detonator rules, 19 `support::`);
`Compiling actuallyadditions v0.2.12` in `sdk-test.log`.

### Glue

`support::detonation_step` builds the centre from the sighted block (`hit + 0.5` on each axis),
calls `level.explode(host, None, centre, 10.0, true, ExplosionInteraction::None,
ExplosionSettings::default())`, and spends the lens's 250,000 CF only when the blast returned
`Ok(())` — a refused blast (a parked level or unloaded chunk) must not silently eat the buffer.
`fire_beam` dispatches `LensEffect::Detonation` to it; the beam's reach becomes the lens's own 30.
`/actuallyadditions info` names the price (`sight minecraft:stone -> detonation @ 250000 CF`), and
its sight loop now walks the lens's distance too, so a detonator can name a block ten-plus away.
The dependency-free `Json` reader is untouched; R9 still passes (`SDK-only dependencies`, `no
packed Cargo.lock`). No local type collided with the SDK surface, so both `fits` runs were green on
the first attempt.

### Ladder (0.2.12, cargo steps forwarded to `AdLf-PC`; launcher build local)

The launcher's `native-build` had to run in a **local** build slot: the far box lacks
`libxkbcommon-x11.so.0`, so a forwarded launcher install dies before compiling. The Rust ladder
had no such problem and stayed forwarded (no `BUILD_LOCAL=1` for cargo).

| Step | Result |
|---|---|
| tests (red first) | 10 compile errors naming the absent detonator rules — `sdk-test-red-detonation.log` |
| tests | **67 passed**, 0 failed, `Compiling actuallyadditions v0.2.12` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings`, exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check`, exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` — `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)` — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice — **177,060 B** both, `cmp` identical, sha256 `abafd007…6249a57`, **201 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `actuallyadditions 0.2.12 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 177,060 bytes, EXIT 0 — `sdk-check.log` |
| fits, the pin | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, `package matches the tree` — `verify-gate-0.2.12.log` |
| launcher build | `native-0a875da-301e07058952`, `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.12.log` |

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.12)

```text
== the detonator lens's own beam effect (0.2.12) ==
  the detonator lens is harness-given (its craft needs crystals this package lacks): "actuallyadditions:lens_of_detonation"
  after the detonator-lens click: Atomic Reconstructor at 0,100,60: … lens actuallyadditions:lens_of_detonation x1, sight minecraft:stone -> detonation @ 250000 CF, t=8381
  after the detonation shot: Atomic Reconstructor at 0,100,60: 0/300000 CF (… sight minecraft:fire -> detonation @ 250000 CF, t=8434)
  the sighted block after the shot: minecraft:stone
  fire in the blast box before and after: 0 -> 53
  the sighted stone stayed (the artefact's ExplosionInteraction.NONE keeps blocks)
  the plain lens's shot: Atomic Reconstructor at 14,100,60: 250000/300000 CF (… lens default, sight minecraft:stone -> nothing, t=8582)
  the plain lens's fire before and after: 53 -> 53
  the plain lens's sighted block: minecraft:stone
```

Every assertion can fail and was made to: `SELFTEST=detonation` flips it to "nothing spent, no
fire", which this package makes false — `FAIL: SELFTEST detonation: the shot spent 250000 CF and
lit 50 fire block(s) (the real assertion); the flipped assertion 'nothing happened' fails, so the
real one can fail` + `EXIT:1` (`e2e-launcher-selftest-detonation.log`). The differential machine
with the default lens keeps its 250,000 CF, lights no fire and keeps its stone. The 11 earlier legs
are unchanged and re-proved in the same run.

### Coverage (slice 11)

| Family | State |
|---|---|
| `LensDetonation.invoke`'s blast | **tested** — a harness-given detonator lens in the slot makes a 251,000 CF shot set off the pin's real sourceless radius-10 blast: 250,000 CF spent (buffer 0), 53 fire blocks lit in the arena, sighted stone stays because the artefact passes `NONE` |
| the 250,000 CF price and the 251,000 CF charge | **tested** — exact price unit-tested (one CF short cannot fire); the differential's default lens keeps 250,000 CF after the same charge |
| the 30-block reach | **tested in code + readout** — `LensEffect::Detonation.distance() == 30` and the info sight loop walks the lens's distance; an in-game 20+-block sight is not separately staged (the arena is 30 wide) |
| stop on a non-air sight | **unit-tested** — `detonation_stop(false)` is true; the in-game sight reads `minecraft:fire -> detonation …` after the shot, so the beam stopped at the first solid |
| fire / entity effects of `NONE` | **tested for fire** — `ctl blocks` counts the blast's fire (0 → 53); entity damage is the same engine call and is not separately staged |
| the lens's own craft | **not carried** — it keys on crystals this package does not have; the in-game rig gives the item and says so |
| the killer and disenchanting lens effects | **not ported (next slice; distinct rule paths)** — `EntityRef::hurt` and item-enchantment edits, each with its own energy and box; both surfaces exist at this pin |
| the GUI, ore generation, comparator, beam visual | unchanged: `blocked(no-single-player-mod-screen)`, `blocked(configured-feature-not-registered)`, printed-not-wired, no packet |

### Deviations and gaps this slice adds

1. **Upstream's blast keeps blocks.** `ExplosionInteraction.NONE` is what the artefact passes; at
   this pin it means no block breaks. The booklet's "fiery explosion around the block the laser
   hits" is consistent with the fire the blast lights. A crater would need `Block`, which the
   artefact does not ask for and which would be a different mod. The upstream line even has a
   `// TODO: [port][test] make sure this is the right explosion mode` comment — if a later
   upstream fix changes `NONE` to `BLOCK`, the e2e's "stone stays" assertion is the signal to
   update both.
2. **The blast's `Result` is honoured.** Upstream ignores `explode`'s return; the port charges the
   250,000 CF only when the engine confirms a blast, so a refused one (unloaded chunk) is not paid
   for. No observable difference in a loaded world.
3. The lens's own craft stays unreachable (harness-given), as for the miner (0.2.11).

### Harness facts measured while getting there

1. **The forwarded launcher build cannot run on the far box** (`libxkbcommon-x11.so.0` missing);
   the Rust ladder still forwards. Use a local slot only for `launcher-game.sh build`.
2. **`ctl blocks X1 Y1 Z1 X2 Y2 Z2` returns `counts` per block id** (max 32,768 cells); it is the
   right readout for a blast's scattered fire — `ctl block` probes one cell and would miss it.
3. **A radius-10 `NONE` blast lit 50–53 fire blocks in the stone-floored arena** (two runs), so a
   count > 0 is a robust assertion; count the same box before and after for the differential.

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Changelog (0.2.12):**

> **0.2.12 — the detonator lens changes the beam.** The jar's detonator lens (already carried) now
> selects its own `LensDetonation.invoke` rule: after the 1,000 CF shot gate, a 251,000 CF shot's
> beam sets off a sourceless radius-10, `fire=true`, `ExplosionInteraction.NONE` blast at the block
> it sights and spends the lens's 250,000 CF, reaching thirty blocks instead of ten. `NONE` keeps
> blocks at this pin — the brief's crater was not artefact-true — so the in-game leg proves the
> blast by its fire (0 → 53 cells) and its energy spend, and asserts the stone stays; the
> default-lens differential keeps its 250,000 CF and lights no fire. 67 unit tests, 12 in-game
> legs, 201 entries, 177,060 B, sha256 `abafd007…6249a57`.

## Next slice (0.2.13)

**Family:** the **killer lens's own beam effect** — `LensKiller extends LensDeath`, the remaining
behaviour lens whose rule the port can prove with a mob in a beam box. Artefact facts read from
`cd9d9c63` (`LensKiller.java`, `LensDeath.java`): **2,500 CF per entity** (`getUsePerEntity`), damage
**20** through `playerAttack(FakePlayer…)`, a box of exactly the hit block's cell
(`AABB(hit.x, hit.y, hit.z, hit.x+1, hit.y+1, hit.z+1)`), `getDistance() = 15`, and stop on a
non-air sight (`return !hitState.isAir()`). Charge **3,500 CF** (1,000 gate + 2,500).

- **Gap line** (this slice's coverage table): *"the killer and disenchanting lens effects — not
  ported (next slice; distinct rule paths) — `EntityRef::hurt` and item-enchantment edits, each
  with its own energy and box; both surfaces exist at this pin"*.
- **Why it fits `machines`:** one more `LensEffect` branch driven by the lens id in the slot the
  port already accepts; no new block, renderer or hook kind. The pin's `EntityRef::hurt` is a
  measured surface — grep the SDK before promising the fake-player damage source; if only a plain
  damage type is expressible, state the difference instead of guessing.
- **In-game assertion that can fail:** summon a passive mob (e.g. a cow) standing in the block the
  beam sights, install the harness-given killer lens, charge 3,500 CF, fire one shot, and assert
  with `ctl entities <radius> cow` that the cow is gone (20 damage kills it) while the buffer
  reads 0; the differential is a fresh default-lens machine at the same block with the same charge,
  whose cow survives and whose buffer keeps 2,500 CF. `SELFTEST=killer` inverts it to `EXIT:1`.
- **Check first:** the killer lens's own craft needs crystals this package lacks, so give the item
  as for the miner and detonator. Out of scope: the disenchanting lens (its book + enchanted-item
  box is a separate rule at 250,000 CF), the GUI, the Double Crusher, the ore's generation.

## Slice 12 (0.2.13, 2026-11-24) — the killer lens's own beam effect

**Family:** `LensKiller extends LensDeath` — the third behaviour lens's own rule path: hurt the
living entities in each sighted cell for 20 damage from a fake player's `playerAttack`, at 2,500 CF
a head, on top of the shot's 1,000 CF gate. The lens item, the slot and the lens ring ship already;
this slice adds the `LensEffect::Killer` branch and carries the one missing lens item.

- **Gap line** (0.2.12 coverage table): *"the killer and disenchanting lens effects — not ported
  (next slice; distinct rule paths) — `EntityRef::hurt` and item-enchantment edits, each with its
  own energy and box; both surfaces exist at this pin"*.
- **Why it fits `machines`:** one more branch in the beam the port already ships, driven by the
  lens id in the slot it already accepts — no new block, renderer or hook kind.
- **Pin:** `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### The artefact, not the brief (`cd9d9c63`, `LensKiller.java:20-30`, `LensDeath.java:28-60`)

| Rule | Value | Source |
|---|---|---|
| lens item | **`actuallyadditions:lens_of_the_killer`** — the brief's `lens_of_certain_death` is *plain* `LensDeath` (350 CF, its own damage type) | `ActuallyItems.java:119-120` → `ActuallyAdditionsAPI.java:91-92` |
| own energy | `getUsePerEntity() = 2,500` CF **per entity**, after the 1,000 CF gate → charge 3,500 | `LensKiller.java:28-30` |
| damage | `entity.hurt(entity.damageSources().playerAttack(FakePlayerFactory.getMinecraft(level)), 20)` | `LensKiller.java:21-25` |
| box | the hit cell `AABB(x,y,z,x+1,y+1,z+1)`; entities are queried **before** the air check | `LensDeath.java:30-38` |
| stop | `return !hitState.isAir()` — air lets the beam walk on | `LensDeath.java:40` |
| reach | `getDistance() = 15`, inherited from `LensDeath` | `LensDeath.java:58-60` |

**First gate (passed, before any code):** `EntityRef::hurt` exists at this pin
(`fn hurt(self, &mut dyn ServerHost, &str damage_type, f32 amount, Option<EntityRef> direct,
Option<EntityRef> causing) -> Option<bool>`, `surface.json:handle:EntityRef::hurt`), as does the
fake player (`PlayersServerHost::fake_player(LevelRef, u128, &str) -> Option<PlayerRef>`,
`PlayerRef::entity`, `PlayerRef::remove_fake`; proved in `ports/industrialforegoing`). The
**damage-source difference:** there is no NeoForge `DamageSource` object in the SDK, so upstream's
`playerAttack(fake)` is expressed as the string `minecraft:player_attack` with a connectionless
fake player as the `causing` entity and `direct = None` (vanilla `playerAttack` names no direct
attacker). No `blocked(...)`: every surface is real.

### TDD — the red, verbatim

Three rules were written first (`LENS_OF_THE_KILLER`, `KILLER_LENS_ENERGY`, `KILLER_DAMAGE`,
`killer_stop`, `LensEffect::Killer` absent), `evidence/actuallyadditions/sdk-test-red-killer.log`,
`cargo test --offline` exit 101:

```text
error[E0425]: cannot find value `LENS_OF_THE_KILLER` in this scope
error[E0425]: cannot find value `KILLER_LENS_ENERGY` in this scope
error[E0425]: cannot find value `KILLER_DAMAGE` in this scope
error[E0599]: no variant or associated item named `Killer` found for enum `runtime::LensEffect` in the current scope
error[E0425]: cannot find function `killer_stop` in this scope
error: could not compile `actuallyadditions` (lib test) due to 12 previous errors
exit=101
```

Green after the rules and the glue: **70 passed**, 0 failed (51 `runtime::` incl. 4 json and 28
reconstructor, 19 `support::`); `Compiling actuallyadditions v0.2.13` in `sdk-test.log`.

### Glue and content

`support::killer_step` reads the hit block's id, asks `LevelRef::entities_in` for the cell box
**regardless of air**, filters to `host.living(...)` (upstream `getEntitiesOfClass(LivingEntity)`),
borrows one fake player keyed by the hit cell, and for each affordable entity spends 2,500 CF and
calls `EntityRef::hurt(host, "minecraft:player_attack", 20.0, None, Some(attacker))`, removing the
fake at the end. `fire_beam` dispatches `LensEffect::Killer` with its own 15-block reach;
`reconstructor_sight` names `killer @ 2500 CF`. The dependency-free `Json` reader is untouched (R9
still passes); no local type or variant collides with the SDK surface (`fits` green on both builds).
`lens_of_the_killer` is carried as the miner was — its `items/` entry, model, texture, a
`horizon/item` declaration with `max_stack_size: 1` and a creative-tab row. Its **craft is not
carried** (a diamond sword, a `lens_of_certain_death` and an enchanted book with a
`neoforge:components` ingredient the 26.3 recipe table cannot express) and the jar has no
`laser/` conversion for it; the in-game rig gives the item.

### Ladder (cargo steps forwarded to AdLf-PC, no `BUILD_LOCAL=1`; launcher build local)

| Step | Result |
|---|---|
| tests (red first) | 12 compile errors naming the absent killer rules — `sdk-test-red-killer.log` |
| tests | **70 passed**, 0 failed, `Compiling actuallyadditions v0.2.13` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings`, exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check`, exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` — `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)` — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice — **181,126 B** both, `cmp` identical, sha256 `5812fce939c1a12b45975812e134c459f42d6cc19c76f43fd8d306af68f2c39c`, **205 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `actuallyadditions 0.2.13 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 181,126 bytes, EXIT 0 — `sdk-check.log` |
| fits, the pin | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, `package matches the tree` — `verify-gate-0.2.13.log` |
| launcher build | stale 0.2.13 tags moved aside, `native-0a875da-ebec6a089275`, `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.13.log` |

The two `cargo horizon-mod build` outputs were compared at `target/horizon-mod/actuallyadditions.hmod`
and the winner copied to the port root; the earlier 0.2.12 root file was stale and is replaced.

### Coverage (slice 12)

| Family | State |
|---|---|
| `LensKiller`'s cell-box damage | **tested in game** — the harness-given `lens_of_the_killer` in the slot makes a 3,500 CF shot hurt a NoAI cow in the sighted air cell (20 damage → health 0), the buffer reads 0, and the default-lens differential keeps its cow at health 10 with only the 1,000 CF gate spent |
| the 2,500 CF price and 3,500 CF charge | **tested** — exact price unit-tested (one CF short cannot fire); the differential keeps 2,500 CF after the same charge |
| the fake-player `player_attack` source | **tested in game** — damage lands (`landed=Some(true)`, health 0, `alive=false` in the probe that found the assertion bug); the pin's type string and causing handle stand in for the artefact's fake-player `DamageSource` |
| the 15-block reach and stop-on-non-air | **tested in code + readout** — `LensEffect::Killer.distance() == 15`, `killer_stop(false)` true; the `info` sight loop walks the lens's reach and names `killer @ 2500 CF` at a solid sight |
| damage entities in air cells | **tested** — the cow stood in an air cell; the cell box was queried before the air check, so the beam still killed it and then walked on |
| the lens's own craft | **not carried** — its enchanted-book ingredient has a `neoforge:components` predicate 26.3 cannot express; the in-game rig gives the item, as for the miner and detonator |
| the disenchanting lens effect | **not ported (next slice; distinct rule path)** — a book + enchanted-item box at 250,000 CF; the pin's `ItemEnchantments` surface exists but no branch is carried |
| the GUI, ore generation, comparator, beam visual | unchanged: `blocked(no-single-player-mod-screen)`, `blocked(configured-feature-not-registered)`, printed-not-wired, no packet |

### Deviations and gaps this slice adds

1. **A dead cow remains in `ctl entities` for a while** (health `0.0`, `alive=false` in the engine),
   so "the cow is gone" is asserted as *no cow with parsed health > 0*, with the full entity JSON
   printed as evidence. The first run failed at the naive list-count assertion; the code was proved
   correct by a temporary probe (`landed=Some(true)`, `health=Some(0.0)`, `alive=Some(false)`), the
   probe was removed, and the assertion was fixed — not the behaviour.
2. **No NeoForge `DamageSource` object.** The fake is a connectionless `PlayerRef` and the source is
   the `minecraft:player_attack` type string with the fake as `causing`, `direct = None`; the fake is
   removed after the step, so a later shot borrows a fresh one.
3. **The killer lens's craft stays unreachable** (harness-given), as for the miner and detonator.

### Harness facts measured while getting there

1. `ctl entities 12 cow` prints `health` per entity; a killed cow stays listed with `health: 0.0`,
   so parse the health rather than counting the list.
2. `ctl logs --lines 80` (the `fail()` dump) shows the game's chat only; a native `eprintln!` is not
   captured there, so the root-cause probe wrote to a scratch file instead.
3. A `native-0a875da-*` tag with the same manifest is **reused** by the launcher, so a fresh build
   needs the old 0.2.13 tags moved out of `versions/` first; `Compiling actuallyadditions (1 of 1)`
   is the signal that the final package was really compiled into the game.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Changelog (0.2.13):**

> **0.2.13 — the killer lens changes the beam.** The carried `lens_of_the_killer` (not
> `lens_of_certain_death`, which is plain `LensDeath`) selects its own `LensKiller.invoke` rule:
> after the 1,000 CF gate, each 3,500 CF shot's beam hurts the living entities in the cells it
> sights for 20 damage from a fake player's `player_attack` at 2,500 CF a head, reaching fifteen
> blocks and stopping at any non-air sight; the default lens keeps its conversion. The pin has no
> NeoForge `DamageSource`, so the connectionless fake player is the `causing` handle of the
> `minecraft:player_attack` type string — the artefact's source, expressed with the pin's surface.
> The dead cow's health is asserted through parsed `ctl entities`, since a dead cow remains listed
> at this pin. 70 unit tests, 13 in-game legs, 205 entries, 181,126 B, sha256 `5812fce9…f255`.

## Next slice (0.2.14)

**Family:** the **disenchanting lens's own beam effect** — the last distinct `Lens.invoke` rule path
in the gap list. Its artefact shape must be read before promising it: `LensDisenchanting` spends its
own energy (likely 250,000 CF) on a book + enchanted-item box and edits `ItemEnchantments`, which
the pin exposes (`surface.json` has `ItemEnchantments`), but the lens item and the enchanted-book
ingredient are not carried and its craft may need a components predicate 26.3 cannot express.

- **Gap line** (this slice's coverage table): *"the disenchanting lens effect — not ported (next
  slice; distinct rule path) — a book + enchanted-item box at 250,000 CF; the pin's
  `ItemEnchantments` surface exists but no branch is carried"*.
- **In-game assertion that can fail:** carry/give the lens, install it, charge the artefact's total,
  place an enchanted item (and a plain book) in the sighted cell, fire, and assert with parsed
  `ctl entities`/`data get` that the enchantments moved onto the book while a default-lens
  differential leaves both unchanged and spends only the 1,000 CF gate; `SELFTEST=disenchant`
  inverts it to `EXIT:1`.
- **Check first:** grep the pin for the exact `ItemEnchantments` handle and for an enchanted-book
  component write; if either is absent, stop with `blocked(<symbol>)` rather than substituting a
  plain item swap. Out of scope: the GUI, the Double Crusher, the ore's generation.

## Slice 13 (0.2.14, 2026-11-24) — the disenchanting lens's own beam effect

**Family:** `LensDisenchanting.invoke`, the last distinct `Lens.invoke` rule path in the gap list:
a book + enchanted-item pair in the hit cell, one enchantment moved from the item onto the book for
the lens's own 250,000 CF. The lens item, the slot and the lens ring ship already; this slice adds
the `LensEffect::Disenchanting` branch and carries the one missing lens item.

- **Gap line** (0.2.13 coverage table): *"the disenchanting lens effect — not ported (next slice;
  distinct rule path) — a book + enchanted-item box at 250,000 CF; the pin's `ItemEnchantments`
  surface exists but no branch is carried"*.
- **Why it fits `machines`:** one more branch in the beam the port already ships, driven by the lens
  id in the slot it already accepts — no new block, renderer or hook kind, as for the miner,
  detonator and killer slices.
- **Pin:** `0a875da91dbb0fdcb7ba8c42c11341aa229af51a` + mixins
  `e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### The component gate (passed, before any edit)

- The exact `ItemEnchantments` handle exists: `surface.json:81763-81845` (`MAX_LEVEL`, `is_empty`,
  `iter`, `len`, `level`, `retain`, `set`, `upgrade`) and
  `crates/horizon-mod-vocab/src/item/types.rs:472`.
- An enchanted-book component **write** exists: `ItemResource::with_component(&dyn Host,
  &ComponentId, Tag)` (`surface.json:82385`, `content/resource.rs:351`) writing
  `minecraft:stored_enchantments` (listed in `horizon-mod-api/src/parts/items.rs:2038`); the read
  side is `ItemResource::value` (`surface.json:82372`); a dropped stack is read/written whole with
  `ItemEntityRef::stack`/`set_stack` (`surface.json:81961`/`81937`); `ComponentId::new` validates
  the id (`content/resource.rs:22`). No `blocked(...)`: every surface is real.

### The artefact, not the brief (`cd9d9c63`, `LensDisenchanting.java`; `MethodHandler.java:281-303`)

| Rule | Value | Source |
|---|---|---|
| lens item | **`actuallyadditions:lens_of_disenchanting`** (`ActuallyItems.java:121` → `ActuallyAdditionsAPI.lensDisenchanting`); the brief named no other id here | `ActuallyItems.java:121` |
| own energy | `ENERGY_USE = 250_000` CF, after the 1,000 CF gate → charge 251,000; `canInvoke` asks `energy - 1000 >= 250000` | `LensDisenchanting.java:20, :78-80` |
| box | the **hit cell** `AABB(x,y,z,x+1,y+1,z+1)` — no inflation, no `expandTowards` | `LensDisenchanting.java:31` |
| which entities | one book (`minecraft:book` or `minecraft:enchanted_book`, count 1) and one non-book with non-empty `getTagEnchantments()` (count 1); a second of either is a no-op | `LensDisenchanting.java:32-51` |
| what moves | `enchants.keySet().iterator().next()` — the **first** enchantment and its level; `ItemUtil.removeEnchantment` removes just that key | `LensDisenchanting.java:55-58`, `ItemUtil.java:63-70` |
| outcome | the plain book becomes an enchanted book carrying that stored enchantment; the item loses it; both originals are discarded and two new item entities spawned in their place; 250,000 CF spent | `LensDisenchanting.java:59-74` |
| reach / stop | `getDistance() = 5`; `invoke` returns true **only** on a successful disenchant (false for an empty or unaffordable cell, even a solid sight, so the beam walks on) | `LensDisenchanting.java:63-65, :76`, `MethodHandler.java:292` |

### TDD — the red, verbatim

Four rules were written first (`LENS_OF_DISENCHANTING`, `DISENCHANTING_LENS_ENERGY`, distance,
`disenchanting_stop`, `disenchant_split`, `LensEffect::Disenchanting` absent),
`evidence/actuallyadditions/sdk-test-red-disenchant.log`, `cargo test --offline` exit 101:

```text
error[E0425]: cannot find value `LENS_OF_DISENCHANTING` in this scope
error[E0425]: cannot find value `DISENCHANTING_LENS_ENERGY` in this scope
error[E0599]: no variant or associated item named `Disenchanting` found for enum `runtime::LensEffect` in the current scope
error[E0425]: cannot find function `disenchanting_stop` in this scope
error[E0425]: cannot find function `disenchant_split` in this scope
error: could not compile `actuallyadditions` (lib test) due to 13 previous errors
exit=101
```

Green after the rules and the glue: **74 passed**, 0 failed (55 `runtime::`, 19 `support::`);
`Compiling actuallyadditions v0.2.14` in `sdk-test.log`. A clippy `type_complexity` finding on the
split rule's return type was fixed with a named `SplitEnchantments` alias, not a suppression.

### Glue and content

`support::disenchanting_step` queries the hit cell's `entities_in`, narrows to item entities,
checks count 1, finds one book and one enchanted item, orders the enchantments for the pure
`disenchant_split` rule, copies the moved level tag verbatim (so its NBT width is unchanged) into
the book's `minecraft:stored_enchantments`, removes that key from the item's `minecraft:enchantments`,
and commits both stack writes through the transactional `Conversion` pattern (`remove_source` →
`emit_result` → price), which charges 250,000 CF only when both writes succeeded. `fire_beam`
dispatches `LensEffect::Disenchanting` with its own 5-block reach; `reconstructor_sight` names
`disenchanting @ 250000 CF`. The dependency-free `Json` reader is untouched (R9 still passes); no
local type or variant collides with the SDK surface (`fits` green on both builds).
`lens_of_disenchanting` is carried as the killer was — its `items/` entry, model, texture and
`.mcmeta`, a `horizon/item` declaration with `max_stack_size: 1` and a creative-tab row. Its craft
(eight empowered Diamatine Crystals) is not carried and the jar has no `laser/` conversion for it;
the in-game rig gives the item.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Ladder (cargo steps forwarded to `AdLf-PC`, no `BUILD_LOCAL=1`; launcher build local)

| Step | Result |
|---|---|
| tests (red first) | 13 compile errors naming the absent disenchant rules — `sdk-test-red-disenchant.log` |
| tests | **74 passed**, 0 failed, `Compiling actuallyadditions v0.2.14` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings`, exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check`, exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` — `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)` — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice — **186,835 B** both, `cmp` identical, sha256 `a27b5aec081b974255f36bd06ffaebcae74ea9db054f648aa6a72a364f94bca5`, **210 entries, no `Cargo.lock`** — `sdk-build-combined-0.2.14.log` |
| check | `actuallyadditions 0.2.14 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 186,835 bytes, EXIT 0 — `sdk-check.log` |
| fits, the pin | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, `package matches the tree` — `verify-gate-0.2.14.log` |
| launcher build | fresh `native-0a875da-39c995531ce8`, `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.14.log` |

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.14)

```
  after the disenchanting-lens click: Atomic Reconstructor at 0,100,82: 0/300000 CF (... lens actuallyadditions:lens_of_disenchanting x1, sight minecraft:stone -> disenchanting @ 250000 CF, ...)
  the book before the shot: {count: 1, id: "minecraft:book"}
  the enchanted sword before the shot: {components: {"minecraft:enchantments": {"minecraft:sharpness": 1}}, count: 1, id: "minecraft:diamond_sword"}
  after the disenchant shot: Atomic Reconstructor at 4,100,82: 0/300000 CF (... lens actuallyadditions:lens_of_disenchanting x1, ...)
  the book after the shot: {components: {"minecraft:stored_enchantments": {"minecraft:sharpness": 1}}, count: 1, id: "minecraft:book"}
  the sword after the shot: {count: 1, id: "minecraft:diamond_sword"}
  the plain lens's shot: Atomic Reconstructor at 10,100,82: 250000/300000 CF (... lens default, ...)
  the plain lens's book: {count: 1, id: "minecraft:book"}
  the plain lens's sword: {components: {"minecraft:enchantments": {"minecraft:sharpness": 1}}, count: 1, id: "minecraft:diamond_sword"}
PASS: ... + EXIT:0
```

Every assertion can fail and was made to: `SELFTEST=disenchant` flips it to "both unchanged, only
the gate spent" —
`FAIL: SELFTEST disenchant: the book gained stored_enchantments and the buffer read 0 (the real assertion); the flipped assertion 'both unchanged, only the gate spent' fails, so the real one can fail`
+ `EXIT:1` (`e2e-launcher-selftest-disenchant.log`). The plain-lens differential is inside the same
run: its book stays plain, its sword keeps sharpness and it spends only the 1,000 CF gate. The 13
older legs re-proved green under `--strict` (`logs=14 ok=14`).

### Coverage (slice 13)

| Family | State |
|---|---|
| `LensDisenchanting`'s cell-box move | **tested in game** — a 251,000 CF shot moves sharpness from a dropped diamond sword onto a dropped book in the sighted air cell; the book's `minecraft:stored_enchantments` names it, the sword loses it, the buffer reads 0 |
| the 250,000 CF price and 251,000 CF charge | **tested** — exact price unit-tested (one CF short cannot fire); the default-lens differential keeps 250,000 CF after the same charge |
| the 5-block reach and stop-on-disenchant | **tested in code + readout** — `LensEffect::Disenchanting.distance() == 5`, `disenchanting_stop(true)`; the `info` sight loop names `disenchanting @ 250000 CF` at a solid sight |
| first-enchantment-only, the rest stay | **unit-tested** (`disenchant_split`); the in-game rig uses one enchantment, so a multi-enchantment split is not staged in game |
| the lens's own craft | **not carried** — its eight empowered Diamatine Crystals are worldgen/machine items this package lacks; the rig gives the item, as for the miner/detonator/killer |
| the GUI, ore generation, comparator, beam visual | unchanged: `blocked(no-single-player-mod-screen)`, `blocked(configured-feature-not-registered)`, printed-not-wired, no packet |

### Upstream defects fixed

**The already-enchanted book lost the moved enchantment.** `LensDisenchanting.java:66-70` makes a
plain book with `EnchantedBookItem.createForEnchantment(enchant, level)` but, for a book that is
already `ENCHANTED_BOOK`, only `bookStack.copy()` — the item still loses the enchantment, so it
vanishes. The port instead adds/overwrites that key in the book's `stored_enchantments` component
whether or not the book was already enchanted, so the mod's stated mechanic (move the enchantment
onto the book) holds in both cases. The in-game proof uses a plain book (artefact-true path); the
merge is a pure component write with no new surface. Worth an upstream report: yes (a two-line fix
in `LensDisenchanting.invoke`); not filed — the orchestrator decides.

### Deviations and gaps this slice adds

1. **Both item entities are rewritten in place**, not discarded and re-spawned as upstream does. A
   stack write during a block-entity tick is staged with the tick snapshot (a spawn is immediate),
   so in-place rewrites cannot duplicate an item if the tick is rejected; the stacks, positions and
   pickup delays of the two entities are unchanged.
2. **`ItemEnchantments` is edited through its component tags**, not its handle methods. The pin
   exposes both the handle and the components, but a mod can only reach a dropped stack's
   enchantments through `ItemResource::value`/`with_component`; the level tag is copied verbatim so
   this is byte-equivalent to upstream's `Mutable.removeIf`/`setEnchantments`.
3. **The lens stays harness-given** (its craft needs crystals this package does not carry), as for
   the miner, detonator and killer lenses.

### Harness facts measured while getting there

1. `data get entity @e[type=minecraft:item,nbt={Item:{id:"…"}},limit=1,sort=nearest] Item` shows
   the stack's components (`minecraft:stored_enchantments`, `minecraft:enchantments`) directly;
   `ctl entities`' `encode_components` omits them, so the component assertions use `data get`.
2. `ctl select actuallyadditions:lens_of_disenchanting` after a `give` (and four ticks) makes the
   "harness-given" readout name the right held item; a bare `give` leaves the previously selected
   killer lens in hand and makes that line misleading.
3. A backtick-quoted component id in the final `echo "PASS: …"` is executed by bash as a command
   substitution; the PASS line uses plain text for component ids.

**Changelog (0.2.14):**

> **0.2.14 — the disenchanting lens changes the beam.** The carried `lens_of_disenchanting` selects
> its own `LensDisenchanting.invoke` rule: after the 1,000 CF gate, a 251,000 CF shot scans the hit
> cell's item entities for one book and one enchanted item and moves the first enchantment onto the
> book (`minecraft:stored_enchantments`) while removing it from the item
> (`minecraft:enchantments`), spending the lens's own 250,000 CF only when both stack writes
> succeed. It reaches five blocks and stops only when a disenchant happened; the default lens keeps
> its conversion. An already-enchanted book now receives the moved enchantment instead of losing it
> (upstream's `copy()`-only branch). 74 unit tests, 14 in-game legs, 210 entries, 186,835 B, sha256
> `a27b5aec…4bca5`.

## Next slice (0.2.15)

**Family:** wire the **comparator output** of the three machines — upstream's
`BlockCoalGenerator.getAnalogOutputSignal` (`floor(energy / 60000 * 15)`),
`BlockCrusher` (the same) and `BlockAtomicReconstructor.getAnalogOutputSignal`
(`clamp(energy / 20000, 0, 15)`), all currently printed by `/actuallyadditions info` but not exposed
to a vanilla comparator.

- **Gap line** (slice 12/13 coverage tables): *"the GUI, ore generation, comparator, beam visual —
  unchanged: … printed-not-wired, no packet"*; the earlier `Deviations and gaps` item 7 says
  *"no comparator output — `comparator_strength` is computed (and printed), but no
  `has_analog_output` hook is declared"*.
- **Why it fits `machines`:** two typed `BlockPart` methods (`has_analog_output`, `analog_output`)
  on the blocks the port already ships, with the artefact's own formulas already computed in
  `runtime.rs` — no new block, renderer or recipe.
- **Surface to check first:** `hook:has_analog_output` / `hook:analog_output` and
  `BlockPart::{has_analog_output,analog_output}` exist at the pin (`surface.json:519, 19169,
  52601, 52993`); confirm the event fields and the update-neighbour contract before promising the
  hook, and stop with `blocked(<symbol>)` if a write is refused.
- **In-game assertion that can fail:** charge a generator to `info`-readable FE, place a vanilla
  comparator reading it, and assert the comparator's parsed signal equals the artefact's
  `floor(FE / 60000 * 15)`; a fresh uncharged machine reads 0, and a comparator reading a plain
  stone block beside it reads 0 (differential). `SELFTEST=comparator` flips the expected value to
  `EXIT:1`.

## Slice 14 (0.2.15, 2026-11-24) — the three machines drive vanilla comparators

**Family:** the comparator output of the Coal Generator, the Crusher and the Atomic Reconstructor.
The three strengths were already computed and printed by `/actuallyadditions info`, but no
`has_analog_output`/`analog_output` hook was declared, so a vanilla comparator read nothing.

- **Gap line** (slice 12/13 coverage tables): *"the GUI, ore generation, comparator, beam visual —
  unchanged: printed-not-wired, no packet"*; slice 1 deviation 7: *"no comparator output —
  `comparator_strength` is computed (and printed), but no `has_analog_output` hook is declared"*.
- **Why it fits `machines`:** two typed `BlockPart` methods on each existing machine's block, with
  the artefact's formulas already in `runtime.rs` — no new block, block entity, renderer or recipe.

### The artefact's formulas (read, not invented)

| Block | Signal | Source (`cd9d9c63`) |
|---|---|---|
| Coal Generator | `floor(energy / 60000 * 15)`, clamped 0..15 | `BlockCoalGenerator.getAnalogOutputSignal` (recorded in slice 1's behaviour table) |
| Crusher | the same 60,000-capacity formula | `BlockCrusher.getAnalogOutputSignal` (slice 1) |
| Atomic Reconstructor | `clamp(energy / 20000, 0, 15)` | `BlockAtomicReconstructor.getAnalogOutputSignal` (slice 5's behaviour table) |

The pin confirms both hooks are stamped: `hook:has_analog_output` / `hook:analog_output`
(`surface.json:519, 19169`) and `BlockPart::{has_analog_output,analog_output}`
(`surface.json:52601, 52993`). `HasAnalogOutputEvent` carries `state` + `output: bool` (answer from
the state alone); `AnalogOutputEvent` carries `dimension`, `pos`, `state`, `face` and
`output: i32` (vanilla's answer, replace it). A changed answer without a state change is published
with `LevelRef::update_neighbors(host, pos, state, NeighbourUpdate::OutputSignal)`.

**The pin constraint that shapes the glue:** `analog_output` is handed `&dyn LevelHost`, which can
read a `BlockEntityRef` but cannot make one from a position — `BlockEntityRef` has private fields and
only `Host::block_entity(level, pos)` constructs it. The hook therefore cannot read the machine's
FE out of its block entity directly. The machine's own tick (which owns the saved compound) mirrors
the artefact's strength into a per-world, per-position table; the Part reads that mirror. A block
entity ticks every game tick, so the value is at most one tick old, and an `OutputSignal` neighbour
update on each change is what makes a vanilla comparator beside the machine re-read it. This is a
platform seam, not an upstream deviation (the formula and the signal are the artefact's).

### TDD — the red, verbatim

`ComparatorMachine` + `analog_strength` were added with the dispatcher at `todo!()` first;
`evidence/actuallyadditions/sdk-test-red-comparator.log` (`cargo test --offline`, exit 101):

```text
---- runtime::tests::each_machine_reports_its_own_comparator_formula stdout ----
thread '…' panicked at src/runtime.rs:481:5:
not yet implemented: the per-machine comparator formula
test result: FAILED. 74 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out
exit=101
```

The test pins all three formulas at values that distinguish them: a 30,000-FE generator/crusher
reads 7, the reconstructor reads 1 at 30,000 CF; 60,000 FE reads 15, 40,000 CF reads 2;
over-capacity and negative buffers clamp. Green: **75 passed**, 0 failed.

### Glue

`support::publish_analog` reads the saved buffer through the existing `read_generator` /
`read_crusher` / `read_reconstructor`, calls `runtime::analog_strength(ComparatorMachine, energy)`
and stores it in `ANALOG: LazyLock<Mutex<HashMap<(level, pos), i32>>>`, keyed by
`level.dimension().id(host)` (the same string the event's `dimension.key().id()` gives). Each of the
three Parts declares `has_analog_output` (true only for its own block id, resolved from `state`)
and `analog_output` (the mirrored strength, clamped to 0..15). Each machine's `block_entity_tick`
publishes after computing its saved compound; `world_lifecycle` clears the table. The dependency-free
`Json` reader and R9 are untouched; no local type/variant collides with the SDK surface, so both
`fits` runs were green on the first attempt.

### Ladder (cargo steps forwarded to `AdLf-PC`, no `BUILD_LOCAL=1`; launcher build local)

| Step | Result |
|---|---|
| rules (red) | 74 passed / 1 failed, `todo!()` — `sdk-test-red-comparator.log` |
| tests (final tree, after the build) | **75 passed**, 0 failed, `Compiling actuallyadditions v0.2.15` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings`, exit 0, **0 warnings** — `sdk-clippy.log` |
| format | `cargo fmt --check`, exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` — `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)` — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice — **189,592 B** both, `cmp` identical, sha256 `752e6132578ddf75c472c6de5570d0cc1b05f0d681dc0ed93c15e5f9c58429aa`, **210 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `actuallyadditions 0.2.15 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 189,592 bytes, EXIT 0 — `sdk-check.log` |
| fits, the pin | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits, a different build | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, `package matches the tree`, R9 rows green |
| launcher build | fresh `native-0a875da-261b1a8eb68d`, `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.15.log` |

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.15)

```text
== the three machines drive a vanilla comparator (0.2.15) ==
  generator: Coal Generator at 0,100,-5: 32000/60000 FE (comparator 8, burning 0/1600 ticks, …)
  crusher: Crusher at 4,100,-5: 30000/60000 FE (comparator 7, …)
  reconstructor: Atomic Reconstructor at 8,100,-5: 40000/300000 CF (comparator 2, facing north, …)
  wire states: gen=minecraft:redstone_wire[…,power=8,…] crush=…power=7 recon=…power=2 stone=…power=0 fresh=…power=0
  parsed signals: generator=8 crusher=7 reconstructor=2 stone=0 uncharged=0
  the three machines' buffers drive their comparators; stone and an uncharged machine read zero
PASS: … + EXIT:0
```

The generator's buffer takes no inserts, so it is charged with one coal (1,600 × 20 FE = a stable
32,000 FE); the crusher's 100-FE-per-call buffer needs eight `/charge` calls to reach 30,000; the
reconstructor's 5,000-a-call buffer reaches 40,000 in one, with a redstone block freezing its cycle
so the buffer cannot drift. A comparator's own block state only carries `powered` at this pin, so
the asserted readout is the `power` of a redstone wire placed in front of it.

Every assertion can fail and was made to: `SELFTEST=comparator` flips the generator's signal to
"reads 0", which the wired 32,000 FE machine makes false —
`FAIL: SELFTEST comparator: the generator's comparator read 8 (the real assertion); …` + `EXIT:1`
(`e2e-launcher-selftest-comparator.log`). The stone and fresh-machine differentials are inside the
same run; the 14 earlier legs re-proved green under `--strict`.

### Coverage (slice 14)

| Family | State |
|---|---|
| generator comparator `floor(energy/60000*15)` | **tested** — 32,000 FE → wire power 8 (unit-tested at 0/30,000/60,000/90,000 too) |
| crusher comparator (same formula) | **tested** — 30,000 FE → wire power 7 |
| reconstructor comparator `clamp(energy/20000,0,15)` | **tested** — 40,000 CF → wire power 2, cycle frozen |
| `has_analog_output` claims only our three blocks | **tested in game** — the five comparators read our buffers, plain stone reads 0; a non-machine state is left to vanilla |
| the buffered mirror and its neighbour update | **tested** — the wire's power follows each buffer crossing a step, without a block-state change |
| differentials | **tested** — a fresh uncharged generator and a plain stone block both read 0 |
| the formula choice | **unit-tested** — a 30,000 generator/crusher reads 7 while a 30,000 reconstructor reads 1 |

### Deviations and gaps this slice adds

1. **The strength is a tick-maintained mirror, not a direct NBT read.** The pin's analog hook cannot
   resolve a block entity from a position, so the machine's tick publishes the value; a charge made
   outside a tick is visible on the next one. The formula, the clamp and the signal are the
   artefact's; only the route differs.
2. **The generator is charged with fuel, the crusher with eight `/charge` calls.** Neither is a
   gameplay change: the generator's buffer takes no inserts upstream either, and the crusher's
   insert is 100 FE per call.
3. The pin's comparator state has `powered` but no `power` property; the in-game readout is the
   redstone wire's `power`, not `data get block` (a comparator has no block entity).
4. The rest of the earlier gap list stands: the GUI (`blocked(no-single-player-mod-screen)`), the
   Double Crusher and the other machines, energy relays, the Empowerer, the booklet, `lit` and
   particles, and the ore's generation (`blocked(configured-feature-not-registered)`).

### Harness facts measured while getting there

1. `ctl look-at-block` fails when the player stands at `z = row - 2.5` if that lands off the arena
   floor (`z < -8`); the comparator row is at `z=-5` so the fuel feed stands at `-7.5`, still over
   stone.
2. This engine reads the block in a comparator's `facing` direction, so a comparator one cell east
   of the machine must face **west**; facing east made it read the wire instead and every signal
   was 0.
3. A `minecraft:redstone_block` placed to freeze the reconstructor must not be adjacent to a signal
   wire — one cell away made the crusher's wire read 15 regardless of the comparator.
4. A backtick-quoted id in the final `echo "PASS: …"` is executed by bash; the PASS line spells
   "power" plainly (the 0.2.14 `stored_enchantments` trap in another costume).
5. Three counterfactual legs (`pulse`, twice `negative`) exited **3** mid-run with no `FAIL:` line
   while other ports' games shared the box: the game process vanished (`cannot connect … is the
   game running with --control?`, or a bare `EXIT:3` at launch). Each passed on a plain re-run in a
   free slot; a fail-capable leg whose log lacks its own `FAIL:`/`EXIT:1` is not evidence, so such
   a run must be repeated rather than accepted.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

**Changelog (0.2.15):**

> **0.2.15 — the three machines drive vanilla comparators.** Each machine's block now declares
> `has_analog_output` and `analog_output`, reporting the artefact's own formula from a tick-fresh
> mirror of its saved buffer (`floor(FE/60000*15)` for the generator and the crusher,
> `clamp(CF/20000,0,15)` for the reconstructor) and waking the comparators beside it on each step.
> The pin's analog hook cannot resolve a block entity from a position, so the strength is published
> from the machine's own tick rather than read from NBT in the hook. In game a 32,000 FE generator
> reads 8, a 30,000 FE crusher 7, a 40,000 CF reconstructor 2, while stone and an uncharged machine
> read 0; `SELFTEST=comparator` inverts it to `EXIT:1`. 75 unit tests, 210 entries, 189,592 B,
> sha256 `752e6132…58429`.

## Next slice (0.2.16)

**Family:** the **Double Crusher** — the next `machines`-tier machine in the jar that is not yet
carried. Read its block, block entity, container and recipe from the artefact before promising any
numbers; record the families you find rather than inferring them from the name.

- **Gap line** (`Deviations and gaps (slice 1)`, item 12): *"No Double Crusher, auto-split,
  redstone gating, config, JEI/booklet, worldgen, or any of the other machines listed in
  `FINDINGS.md`."*
- **Why it fits `machines`:** a second crusher-like block entity with a container and an energy
  buffer, proved through the same `/actuallyadditions info` + `crushing` recipe path this port
  already ships — no GUI, renderer or new hook kind.
- **In-game assertion that can fail:** place the Double Crusher, feed its two inputs, tick to
  completion, assert two outputs and the FE spend through the parsed `info` line; differential: a
  single crusher with one input produces one output. `SELFTEST=double` inverts it to `EXIT:1`.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), the ore's generation
  (`blocked(configured-feature-not-registered)`), relays, the Empowerer and the booklet.

## Slice 15 (0.2.16, 2026-11-24) — the Double Crusher

**Family:** the **Double Crusher** (`actuallyadditions:crusher_double`), the next `machines`-tier
machine in the jar that was not carried. This is a full slice: artefact analysis, red-first rules,
glue and content, the ladder, two identical builds, the registry gate and a fail-capable in-game leg.

- **Gap line** (`Deviations and gaps (slice 1)`, item 12): *"No Double Crusher, auto-split,
  redstone gating, config, JEI/booklet, worldgen, or any of the other machines listed in
  `FINDINGS.md`."*
- **Why it fits `machines`:** a second crusher-like block entity with a six-slot container and a
  shared energy buffer, proved through the existing `actuallyadditions:crushing` recipe table and
  `/actuallyadditions info` — no GUI, renderer or new hook kind.

### The artefact's numbers (read from `cd9d9c63`, not inferred)

`TileEntityCrusherDouble extends TileEntityCrusher` calls `super(type, pos, state, 6)` and sets
`isDouble = true` (`TileEntityCrusherDouble.java:22-25`). Slots 0/1/2 are input 1, outputs 1.1/1.2;
slots 3/4/5 are input 2, outputs 2.1/2.2 (`TileEntityCrusher.java:49-54`). One
`CustomEnergyStorage(60000, 100, 0)` is shared by both tracks; each spends `ENERGY_USE = 40` FE per
tick while it can crush and finishes after `getMaxCrushTime() = 150` ticks (`...:55, 223-227`).
Both `canCrushOn` answers are computed before either track runs, then track 1 ticks before track 2
against the same buffer (`...:117-161`). The button toggles `isAutoSplit`; when on,
`TileEntityPoweredFurnace.autoSplit(inv, 0, 3)` (`...:69-95`) combines an input stack held by one
side (or two stackable piles differing by more than one) and splits it with slot 0 keeping
`ceil(total/2)` and slot 3 `floor(total/2)`. The full table is in `FINDINGS.md` → "Double Crusher".

Deviations from the artefact, each deliberate:
1. **The auto-split flag is saved in the block entity's compound.** Upstream writes `IsAutoSplit`
   only to the sync tag (`NBTType != SAVE_BLOCK`), so it does not survive a save/reload. The port
   stores it under `auto_split` so the harness toggle is durable; the redistribution rule itself is
   byte-for-byte the artefact's (halving, ±1 gate, room gate, same-item gate).
2. **The GUI button is a harness command.** `/actuallyadditions autosplit <pos>` flips the flag;
   upstream's button 0 is unreachable here (`blocked(no-single-player-mod-screen)`).
3. **The own crafting recipe is not carried.** It keys on `actuallyadditions:advanced_coil` (an
   Empowerer-chain item this package does not ship); `check_recipe_keys.py` would refuse the key and
   a recipe that can never craft is dead data. The in-game rig gives the block, as for the lenses.
4. The comparator, click, break-state and light/LIT gaps from earlier slices still stand for this
   machine as they do for the single crusher; only the container, buffer, tick and readout are new.

### TDD — the red, verbatim

The 150-tick/shared-buffer, auto-split and restored-state rules were added at `todo!()` first;
`evidence/actuallyadditions/sdk-test-red-double.log` (`cargo test --offline`, exit 101):

```text
---- runtime::tests::a_restored_double_crusher_clamps_both_timers_and_the_buffer stdout ----
thread '…' panicked at src/runtime.rs:769:5:
not yet implemented: clamp a restored double crusher's buffer and both timers
---- runtime::tests::the_auto_split_rule_carries_the_artefacts_halving_and_room_gate stdout ----
thread '…' panicked at src/runtime.rs:738:5:
not yet implemented: the double crusher's auto-split redistribution
---- runtime::tests::the_double_crusher_starves_the_second_track_after_the_first_spends stdout ----
thread '…' panicked at src/runtime.rs:759:9:
not yet implemented: both double-crusher tracks spend from the one buffer
---- runtime::tests::the_double_crusher_uses_the_artefact_hundred_and_fifty_tick_duration stdout ----
thread '…' panicked at src/runtime.rs:759:9:
not yet implemented: both double-crusher tracks spend from the one buffer
test result: FAILED. 75 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out
exit=101
```

Green afterwards: **81 passed, 0 failed** (4 new runtime rules + 2 new glue tests).

### Ladder and artifact

`test` / `clippy --all-targets -D warnings` / `fmt --check` / `check_recipe_keys.py` all exit 0;
cargo steps were forwarded to `AdLf-PC` (no `BUILD_LOCAL=1`), the launcher build ran in a local slot.
`actuallyadditions.hmod` is **199,105 B**, sha256
`a2a371a6e19980870696bff0106b9d335948a90de153548f78160b9f40de94d3`, **217 entries, no
`Cargo.lock`**; two builds from the final tree are `cmp`-identical. `check` exits 0, `fits` reads
`0a875da  made for` and `0b14f8a  fits` (the tool wants the full 40-hex build id), the gate is
**1/1** with `package matches the tree`, and the launcher built a fresh
`native-0a875da-7a7d24a62911` with `Compiling actuallyadditions (1 of 1)`.

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.16)

```text
  charged double crusher: Double Crusher at 0,100,-4: 12000/60000 FE (comparator 3, first 0/150, second 0/150, in0 empty, out0 empty, out0b empty, in1 empty, out1 empty, out1b empty, autosplit off, t=11103)
  fed double crusher: ... 4200/60000 FE (... first 121/150, second 74/150, in0 minecraft:coal_ore x1, ..., in1 minecraft:coal_ore x1, ...)
  finished double crusher: ... 0/60000 FE (... in0 empty, out0 minecraft:coal x3, out0b empty, in1 empty, out1 minecraft:coal x3, out1b empty, ...)
  finished single crusher: Crusher at 5,100,-4: 0/60000 FE (... input empty, out0 minecraft:coal x3, out1 empty, ...)
  parsed: d_out0=minecraft:coal x3 d_out1=minecraft:coal x3 d_in0=empty d_in1=empty d_fe=0 d_first=0 d_second=0 s_out0=minecraft:coal x3 s_out1=empty s_fe=0
  both tracks made 3 coal and spent 12,000 FE; one single-crusher input made one output
  auto-split rig before the button: ... in0 minecraft:coal_ore x8, ..., in1 empty, ...
  button: auto-split on the Double Crusher at 10,100,-4: on
  auto-split rig after the button: ... in0 minecraft:coal_ore x4, ..., in1 minecraft:coal_ore x4, ..., autosplit on, ...
  the button halved the input stack between the two tracks
PASS: ... + EXIT:0
```

`SELFTEST=double` flips the second output to "stays empty" and fails (`EXIT:1`); the single-crusher
differential proves one input yields one output. `check-e2e-logs.py actuallyadditions-e2e --strict`
reads **logs=16 ok=16 missing-exit=0 bad-exit=0**. Three defects found by the leg were fixed in
this version (see `VALIDATION.md` → "Harness facts and defects fixed while getting there"): the
adjacent generator's FE push, the auto-split toggle wiping the container, and a flaky pre-existing
fire-count differential.

### Glue and content

`src/runtime.rs` gained `DOUBLE_CRUSHER_TICKS = 150`, `DoubleCrusher` (two timers over one shared
buffer), `auto_split` and `restored_double_crusher`. `src/support.rs` gained the block entity type,
the six-slot container (inputs 0/3, outputs 1/2/4/5, all faces), the shared 60,000/100/0 buffer,
`tick_double_crusher` (auto-split → both tracks → two chance rolls), the `Double Crusher` info line,
two right-click input routing, `/actuallyadditions autosplit`, the drop/restore allowlist and the
`DoubleCrusherPart`. `tools/assemble_content.py` carries the blockstate, both models, the front
texture, the loot table (modifier removed) and the furnace-typed declaration, and adds the id to the
pickaxe tag and the creative tab. The subcommand and the in-game toggle are harness additions, not
upstream gameplay, like `/actuallyadditions info` and `charge`.

### Coverage (slice 15)

| Family | State |
|---|---|
| two inputs → two outputs in one 150-tick operation | **tested in game** — see the transcript in `VALIDATION.md`; two right clicks feed slots 0 and 3, both output slots fill, FE spend asserted |
| 40 FE/tick per track from one shared 60,000 buffer | **unit-tested** (12,000 FE for two full operations; a 40-FE tick starves track 2) and asserted in game through the `info` line's FE |
| six slots / automation inputs 0,3 / outputs 1,2,4,5 | **unit-tested** (container declaration) and read back through `info` |
| auto-split halving, room and ±1 gates | **unit-tested** (8 cases) and **tested in game** (a stack in slot 0 is halved into slots 3 after the harness toggle) |
| restored double crusher clamps both timers | **unit-tested**; the single-crusher break/payload leg stays green |
| own crafting recipe (needs `advanced_coil`) | **not carried** — dead data, recorded above |

### Deviations and gaps this slice adds

1. The Double Crusher has no GUI, `lit`/particles, redstone gating, comparator-aware state beyond
   the shared mirror, or own craft — all recorded above or in the earlier gap lists.
2. The other machines (Powered Furnace, Canola Press, …), relays, the Empowerer, the booklet and the
   ore's generation remain out of scope.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice (0.2.17)

**Family:** the **Powered Furnace** (`actuallyadditions:powered_furnace`) — the next `machines`-tier
machine whose `TileEntityPoweredFurnace` is already half-read (its `autoSplit` helper powers this
slice). Read its block, block entity, container and recipes from `cd9d9c63` before promising any
numbers; the artefact wins over this proposal.

- **Gap line** (`Slice 15`, deviations item 2 and the standing slice-1 item 12): *"the other machines
  (Powered Furnace, Canola Press, …)"*.
- **Why it fits `machines`:** a crusher-shaped block entity (four slots, shared FE buffer, two
  smelt tracks and the same auto-split helper), proved through the `info` + recipe path.
- **Surface to check first:** the furnace's own recipe type and energy numbers in the jar; if the
  pin's custom-recipe table cannot declare it, stop with `blocked(<symbol>)` rather than inventing.
- **In-game assertion that can fail:** feed two smeltable inputs, charge the buffer, tick to
  completion, assert two outputs and the FE spend; a single-crusher/one-input differential stays
  the control; `SELFTEST=furnace` inverts one output count to `EXIT:1`.

## Slice 16 (0.2.17, 2026-11-25) — the Powered Furnace

**Family:** the **Powered Furnace** (`actuallyadditions:powered_furnace`), the fourth machine in the
jar that was not carried. Full slice: artefact analysis, red-first rules, glue and content, the
ladder, two identical builds, the registry gate and a fail-capable in-game leg.

- **Gap line** (`Slice 15`, deviations item 2 and the standing slice-1 item 12): *"the other
  machines (Powered Furnace, Canola Press, …)"*.
- **Why it fits `machines`:** a crusher-shaped block entity with four slots, one shared FE buffer,
  two smelt tracks and the same `autoSplit` helper, proved through the existing `/actuallyadditions
  info` line — no GUI, renderer or new hook kind. **Licence** MIT, rank 0; this is an **Update** to
  the entry this campaign already owns (0.2.16 was verified but unpublished upstream, so this
  slice does not call the registry/PR API).

### The artefact's numbers (read from `cd9d9c63`, not inferred from the name)

`TileEntityPoweredFurnace.java` calls `super(type, pos, state, 4)` (`:65-67`) with slots 0 input 1,
1 output 1, 2 input 2, 3 output 2 (`:49-52`). One `CustomEnergyStorage(30000, 150, 0)` (`:55`) is
shared by both tracks; each spends `ENERGY_USE = 25` FE per tick while it can smelt and finishes
after a fixed `SMELT_TIME = 80` ticks (`:53-54`, `:134-165`), so two full operations cost 4,000 FE.
Both `canSmeltOn` answers are read before either track runs, then track 1 before track 2 against
the same buffer (`:136-165`). **The recipe type is vanilla `RecipeType.SMELTING`**, queried through
`SingleRecipeInput` (`:198-204`) — there is no `actuallyadditions:furnace` type and no custom
serializer, so the pin's `LevelRef::recipe_for` matches it directly. This is the surface check the
brief asked for; **no `blocked(...)`**. The button toggles `isAutoSplit`, which runs the *same*
`autoSplit(inv, 0, 2)` helper the Double Crusher uses with `(inv, 0, 3)` (`:69-95`, `:129-131`).
`canSmeltOn` requires the output slot to be empty or to hold the same item with room (`:216-224`);
`finishBurning` adds the result and shrinks the input by one (`:226-235`). The full table is in
`FINDINGS.md` → "Powered Furnace".

Deviations from the artefact, each deliberate:

1. **The auto-split flag is saved in the block entity's compound** (upstream's `IsAutoSplit` is
   sync-only, so it is lost on reload); this port keeps it under `auto_split` so the harness toggle
   is durable, as for the Double Crusher. `restored_powered_furnace` preserves the flag rather
   than resetting it, which is the same choice made explicit.
2. **The GUI button is a harness command** (`/actuallyadditions autosplit <pos>`), shared with the
   Double Crusher; upstream's button 0 is unreachable (`blocked(no-single-player-mod-screen)`).
3. **No LIT state, light or smoke.** Upstream flips `LIT` while smelting and emits smoke on random
   ticks (`BlockPoweredFurnace.java:65-72`); this port writes no block state, as for the other
   machines. No comparator claim either (this Block declares no analogue formula upstream).
4. **Its own crafting recipe is not carried.** It keys on `actuallyadditions:enori_crystal` (an
   Empowerer-chain item this package does not ship); `recipe/reset/powered_furnace.json` uses the
   mod's unported `reset` type. Both would be dead data; the in-game rig gives the block.
5. The generator→machine FE push now includes this machine, as upstream's relays would; the e2e
   clears the adjacent generator row before asserting the furnace's own FE spend.

### TDD — the red, verbatim

The 80-tick/two-track, shared-buffer and restored-clamp rules were added at `todo!()` first;
`evidence/actuallyadditions/sdk-test-red-furnace.log` (`cargo test --offline`, exit 101):

```text
---- runtime::tests::a_restored_powered_furnace_clamps_its_buffer_and_both_timers stdout ----
thread '…' (1925507) panicked at src/runtime.rs:858:5:
not yet implemented: clamp a restored powered furnace's buffer and both timers
---- runtime::tests::the_powered_furnace_shares_one_twenty_five_fe_buffer stdout ----
thread '…' (1925523) panicked at src/runtime.rs:845:9:
not yet implemented: both powered-furnace smelt tracks share one 25 FE/tick buffer
---- runtime::tests::the_powered_furnace_uses_eighty_ticks_and_two_tracks stdout ----
thread '…' (1925524) panicked at src/runtime.rs:845:9:
not yet implemented: both powered-furnace smelt tracks share one 25 FE/tick buffer
test result: FAILED. 81 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out
exit=101
```

Green afterwards: **86 passed, 0 failed** (3 new runtime rules + 2 new glue tests).

### Ladder and artifact

Cargo steps were forwarded to `AdLf-PC` (`no BUILD_LOCAL=1`); the launcher build ran in a local
slot (the far box lacks `libxkbcommon-x11.so.0`). `test`/`clippy --all-targets -D warnings`/
`fmt --check`/`check_recipe_keys.py` all exit 0 (7 recipes, 36 craftable, 0 blocked, 0 failures).
`actuallyadditions.hmod` is **208,877 B**, sha256
`2745c7bfcfa45d2e2c0930e5b9b9036c6850a1b292165138698d692b28253703`, **228 entries, no
`Cargo.lock`**; two builds from the final tree are `cmp`-identical. `check` reads
`actuallyadditions 0.2.17 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, `fits`
reads `0a875da  made for` and `0b14f8a  fits` (full 40-hex build ids; a 7-char prefix 404s), and
`verify-sdk-package.py` is **1/1** with `package matches the tree` and R9 rows green. The launcher
built a fresh `native-0a875da-dfcb0b729a43` with `Compiling actuallyadditions (1 of 1)`; its
`native-mods.json` names `actuallyadditions 0.2.17`.

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.17)

```text
  charged furnace: Powered Furnace at 0,100,-4: 4000/30000 FE (first 0/80, second 0/80, …)
  fed furnace: … 150/30000 FE (first 0/80, second 74/80, in0 empty, out0 iron_ingot x1, in1 raw_iron x1, out1 empty, …)
  finished furnace: … 0/30000 FE (first 0/80, second 0/80, in0 empty, out0 iron_ingot x1, in1 empty, out1 iron_ingot x1, …)
  finished one-input furnace: … 2000/30000 FE (… out0 iron_ingot x1, out1 empty, …)
  parsed: p_out0=iron_ingot x1 p_out1=iron_ingot x1 p_fe=0 s_fe=2000
  both tracks made one ingot and spent 4,000 FE; one input made one ingot and spent 2,000
  auto-split rig after the button: … in0 raw_iron x4, in1 raw_iron x4, autosplit on, …
  PASS: … + EXIT:0
```

`SELFTEST=furnace` flips the second output to "stays empty" and fails with
`FAIL: SELFTEST furnace: the second smelt track filled its output (the real assertion); …` +
`EXIT:1` (`e2e-launcher-selftest-furnace.log`). The one-input furnace is the differential.
`check-e2e-logs.py actuallyadditions-e2e --strict` reads **logs=17 ok=17 missing-exit=0 bad-exit=0**
(the 16 earlier legs unchanged and green, plus the new furnace selftest). Every `ctl messages`
window (20/12/6/4) is unchanged; no `ctl messages 8` call exists in this port's harness.

### Harness facts measured while getting there

1. Two right clicks plus an `info` poll cost ~160 ticks, so the first smelt can finish before the
   "fed" line is read: the first assertion accepts the input *or* its product, not the transient
   pre-smelt state. The final-state assertion (two outputs, empty inputs, 0 FE) is the proof.
2. The SDK writes `target/horizon-mod/actuallyadditions.hmod`; the delivered copy must be
   `cp`-ed to the port root, and `check`/`fits` must read the root copy. Comparing the stale root
   copy produced a false "0.2.16, 199,105 B" result until this was fixed.
3. `cargo fmt --check` had to be re-run after the glue edits; the four diffs were import ordering
   and two `if` conditions that rustfmt collapses to one line.

### Coverage (slice 16)

| Family | State |
|---|---|
| two inputs → two outputs, one shared 30,000 FE buffer | **tested in game** — two 80-tick tracks make two ingots and spend all 4,000 FE |
| 25 FE/tick per track, 80-tick duration | **unit-tested** and asserted in game through the parsed `info` FE |
| four slots / automation inputs 0,2 / outputs 1,3 | **unit-tested** (container declaration) and read back through `info` |
| vanilla `RecipeType.SMELTING` lookup | **tested in game** — raw iron → iron ingot with no custom serializer declared |
| auto-split between slots 0 and 2 | **unit-tested** and **tested in game** (harness button halves 8 → 4/4) |
| restored clamp (buffer, both timers, flag) | **unit-tested**; the break/place allowlist carries the four values |
| LIT / smoke / comparator / own craft | **not ported** — recorded above, no artefact formula for a comparator |
| `RecipeType.SMELTING` declared as a custom type | **not applicable** — the artefact reads the vanilla table |

### Deviations and gaps this slice adds

1. The Powered Furnace has no GUI, LIT particles/light, comparator, redstone gating, or own craft —
   all recorded above or in the earlier gap lists.
2. The remaining machines (Canola Press, Fermenting Barrel, …), relays, the Empowerer, the booklet
   and the ore's generation stay out of scope.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice (0.2.18)

**Family:** the **Canola Press** (`actuallyadditions:canola_press`) or the **Fermenting Barrel** —
the next `machines`-tier machine in the jar not yet carried. Read their block, block entity,
container and recipe types from `cd9d9c63` before promising any numbers; the artefact wins over
this proposal.

- **Gap line** (`Slice 16`, deviations item 2 and the standing slice-1 item 12): *"the remaining
  machines (Canola Press, Fermenting Barrel, …)"*.
- **Why it fits `machines`:** a further block entity with a container and an energy/fluid buffer,
  proved through the `/actuallyadditions info` + charge path this port already ships — no GUI,
  renderer or new hook kind, provided the pin declares its recipe/fluid surface.
- **Surface to check first:** whether the pin can name the machine's recipe type and its fluid
  capability; if not, stop with `blocked(<symbol>)` and the grep evidence.
- **In-game assertion that can fail:** feed its input, charge/tick to completion, assert the
  product and the FE spend through the parsed `info` line; a one-input/uncharged differential stays
  the control; `SELFTEST=<family>` inverts one output count to `EXIT:1`.

## Slice 17 (0.2.18, 2026-11-25) — the Canola Press

**Family:** the **Canola Press** (`actuallyadditions:canola_press`), chosen over the Fermenting
Barrel from the same gap line. Full slice: artefact inventory, surface gate, red-first rules, glue
and content, ladder, two identical builds, the registry gate, and a fail-capable in-game leg.

- **Gap line** (`Next slice (0.2.18)` above, from `Slice 16` deviations item 2 and standing slice-1
  item 12): *"the remaining machines (Canola Press, Fermenting Barrel, …)"*.
- **Why this one, and why it fits `machines`:** the artefact gives the press a **drain-only** fluid
  tank (item → fluid), the shape `industrialforegoing/src/fluidbase.rs` already proved at this pin.
  The Fermenting Barrel instead needs a **mod fluid as an input**; the pin's `native_fluid_insert`
  takes water and lava only, so its fill surface would have to be faked. A one-slot block entity,
  an FE buffer, a custom recipe type and an output-only tank are squarely `machines` tier — no GUI,
  renderer or new hook kind. **Licence** MIT, rank 0; this is an **Update** to the entry this
  campaign already owns (0.2.17 was verified but unpublished upstream, so this slice makes no
  registry/PR API calls).

### The gate, before any code (grep evidence)

| Surface | Evidence | Result |
|---|---|---|
| block-fluid capability | `surface.json:55350` `method:DefaultCapabilitiesRegistrar::block_fluids` (`fn block_fluids(&mut self, &BlockKey, ModFluidTanks)`); `type:ModFluidTanks` at `:140381` with `tanks`/`faces`/`inputs`/`outputs` and contents in the saved `fluids` list; `capability:horizon:fluids` | **present** |
| custom recipe type | `handle:Registrar::register_raw_recipe_serializer` and `method:RecipeSerializersRegistrar::register_recipe_type` in `surface.json`, used by this port's `crushing` and by `industrialforegoing`'s fluid recipes | **present** |
| tank-only fluid key | `method:FluidsRegistrar::declare_fluid` (`fn declare_fluid(&mut self, &str) -> FluidKey`, `surface.json:56619`) | **present** |

No `blocked(...)`. The one trap found while building: `Host::recipe_ingredient` takes **recipe-file
JSON text**, so a plain item key must be quoted (`Json::String(id).to_string()`), as the crusher's
parser already does. The first run passed a bare `actuallyadditions:canola`, which is invalid JSON:
the table decoded zero rules and every click was refused (`actionbar: "… has no pressing recipe"`).
Fixed by quoting the key; the differential's own refusal line is the evidence.

### The artefact (`cd9d9c63`), not inferred from the name

`TileEntityCanolaPress.java`, `BlockCanolaPress.java`, `ContainerCanolaPress.java`,
`PressingRecipe.java`, `recipe/pressing/canola.json`:

| Item | Upstream | This port |
|---|---|---|
| block | `BlockCanolaPress` via `ActuallyBlocks.defaultPickProps()` — metal sound, strength 1.5/10, random ticks | furnace template with those numbers; the jar's blockstate, both models, `canola_press.png` and `canola_top.png`, loot table (modifier removed) |
| block entity | `super(..., 1)`: one slot (0, input only; `getRemover` manual only) | one slot, every face reaches it, automation feeds it, no output slots |
| energy | `CustomEnergyStorage(40000, 100, 0)` | `block_energy`: 40,000 FE, 100 in per call, none out |
| tank | `OutputOnlyFluidTank(2 * BUCKET_VOLUME)`, shared to all six faces | `block_fluids`: one 2,000 mB drain-only tank, all faces; contents in the saved `fluids` list, read through `FLUIDS` |
| cost/duration | `ENERGY_USE = 35` FE/tick, `TIME = 30` → 1,050 FE per operation | the same, in `runtime::CanolaPress::tick` |
| recipe | `actuallyadditions:pressing`, `{ingredient.item, fluid.{id,amount}}`; the one carried file is `canola` → 80 mB of `canola_oil` | raw recipe serializer + typed table, decoded once per table identity; `canola` item carried so the ingredient resolves |
| finish | shrink the input by one, then fill the tank with the recipe's fluid, only if the tank has room and holds the same fluid | the same; a starved tick holds its timer, no recipe resets it |
| comparator | none declared upstream | none (no analogue claim) |
| own craft | needs `advanced_coil` + `enori_crystal` (Empowerer chain) | **not carried** — dead data; the rig gives the block |

`src/press.rs` is a self-contained module for this machine; `src/lib.rs` calls its `declare` and
`reset_recipes`, and `support::status_line`/`charge_block` add its id to the readout and charger.

### TDD — the red, verbatim

`evidence/actuallyadditions/sdk-test-red-press.log` (`cargo test --offline`, exit 101), with the
three new rules at `todo!()`:

```text
not yet implemented: press a tick against the one FE buffer and the 30-tick timer
not yet implemented: clamp a restored press's buffer, timer and tank
not yet implemented: press a tick against the one FE buffer and the 30-tick timer
test result: FAILED. 86 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out
exit=101
```

Green afterwards: **91 passed, 0 failed** (3 new runtime + 2 new glue tests).

### Ladder and artifact

Cargo steps were forwarded to `AdLf-PC` (no `BUILD_LOCAL=1`); the launcher build ran in a local
slot (the far box lacks `libxkbcommon-x11.so.0`). `test` / `clippy --all-targets -D warnings` /
`fmt --check` / `check_recipe_keys.py` all exit 0. `actuallyadditions.hmod` is **223,497 B**,
sha256 `afb28907d7146ad326c6cb57fa3840f4e9cddd4717d948a4b6ad529cb0c7e585`, **242 entries, no
`Cargo.lock`**; two builds from the final tree are `cmp`-identical. `check` reads
`actuallyadditions 0.2.18 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, `fits`
reads `0a875da  made for` and `0b14f8a  fits` (full 40-hex build ids), and the gate is **1/1** with
`package matches the tree`. The launcher built a fresh `native-0a875da-89c8883e2912` with
`Compiling actuallyadditions (1 of 1)`; its `native-mods.json` names `actuallyadditions 0.2.18`.

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.18)

```text
  charged press: Canola Press at 0,100,-3: 2100/40000 FE (progress 0/30, input empty, tank empty, t=11665)
  finished press: Canola Press at 0,100,-3: 0/40000 FE (progress 0/30, input empty, tank actuallyadditions:canola_oil x160mB, t=11978)
  finished one-input press: Canola Press at 5,100,-3: 1050/40000 FE (progress 0/30, input empty, tank actuallyadditions:canola_oil x80mB, t=11984)
  uncharged press: Canola Press at 10,100,-3: 0/40000 FE (progress 0/30, input actuallyadditions:canola x1, tank empty, t=11991)
  parsed: p_tank=actuallyadditions:canola_oil x160 p_fe=0 p_in=empty s_tank=actuallyadditions:canola_oil x80 s_fe=1050 n_tank=empty n_fe=0
  two inputs made 160 mB of canola oil and spent 2,100 FE; one made 80 mB and spent 1,050; an uncharged press made nothing
PASS: … + EXIT:0
```

`SELFTEST=press` flips the tank assertion to "stays empty" and fails
(`FAIL: SELFTEST press: the press filled its tank (the real assertion); …` + `EXIT:1`). The
one-input and uncharged machines are the differentials. `check-e2e-logs.py actuallyadditions-e2e
--strict` reads **logs=18 ok=18 missing-exit=0 bad-exit=0**: the 16 earlier counterfactual legs
remain green, the default leg re-proved every earlier phase, and this slice adds one new selftest
plus the correctly-failing unmodded control. Every `ctl messages` window is unchanged.

### Coverage (slice 17)

| Family | State |
|---|---|
| item → fluid, 35 FE/tick × 30 ticks, 80 mB per operation | **tested in game** — two inputs make 160 mB and spend 2,100 FE; one input makes 80 mB and spends 1,050 |
| 40,000 FE / 100 FE-per-call buffer | **unit-tested** and read through the parsed `info` FE figure |
| drain-only 2,000 mB tank through `horizon:fluids` | **tested in game** — the parsed tank field reads the capability's own `fluids` compound |
| one input slot, automation feeds it | **unit-tested** (container declaration) and fed by the player's right click |
| restored clamp (buffer, timer, tank) | **unit-tested**; not reachable through `ctl` in this slot (no break-state carry for this machine) |
| comparator / LIT / particles / own craft | **not ported** — no artefact comparator formula; the own craft needs Empowerer-chain items |
| the Fermenting Barrel | **not ported this slice** — its fluid *input* cannot be filled through the pin's water/lava-only insert |

### Deviations and gaps this slice adds

1. No GUI (right-click insert + `/actuallyadditions info` stand in, as for every earlier machine).
2. No break-state carry for the press: `support::on_block_drops` keeps its allowlist to the earlier
   machines, so a broken press loses FE and oil. The restored clamp exists and is unit-tested, ready
   for a slice that extends the allowlist.
3. Not added to the generator's adjacency push (the list stays the machines earlier slices proved);
   the harness charges it through its real energy capability.
4. The canola crop block and its worldgen are not carried; only the `actuallyadditions:canola` item
   the recipe names is. Press's own craft is dead data and stays out.
5. `README.md`'s machine list is one slice behind — it is a packed byte, left unchanged so the
   delivered sha and the in-game log header stay the same; the manifest description carries 0.2.18.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice (0.2.19)

**Family:** the **Fermenting Barrel** (`actuallyadditions:fermenting_barrel`) — the other machine
named in the same gap line, and the next `machines`-tier block entity not carried. Its artefact is
`TileEntityFermentingBarrel.java`: two 2,000 mB fluid tanks (input and output), an
`actuallyadditions:fermenting` recipe (fluid → fluid, `time` from the file, 100 ticks for the one
carried recipe), no energy buffer, and `getComparatorStrength` = `floor(output / capacity * 15)`.

- **Gap line** (`Slice 17`, deviations item 7 / standing slice-1 item 12): *"the remaining machines
  (… Fermenting Barrel …)"*; slice 17 explicitly deferred it for the fluid-input reason.
- **Surface to check first:** whether a mod fluid can be placed into the entity's saved `fluids`
  list by this port (the press proves the list is writable and drainable; a fill-only input tank is
  declared by `block_fluids`). If the pin's capability cannot accept a mod fluid from a bucket or a
  neighbour, stop with `blocked(<symbol>)` and the grep evidence rather than faking an insert.
- **In-game assertion that can fail:** declare the barrel's recipe type, decode
  `recipe/fermenting/refined_canola.json`, seed the input tank through the port's own harness route,
  tick 100, and assert the parsed `info` line reads 80 mB of `refined_canola_oil` with the input
  spent; an unseeded barrel and a wrong-fluid differential stay empty; `SELFTEST=ferment` flips the
  output to "empty" to `EXIT:1`.

## Gate (2026-11-25) — the Fermenting Barrel is `blocked(fluid-insert-water-lava-only)`

The 0.2.19 dispatch's **first** instruction was a surface gate: can a mod fluid
(`actuallyadditions:canola_oil`) be placed into the barrel's saved `fluids` list through a
**declared fill-only tank**, from a bucket or a neighbour? If not, stop — do not fake the insert
with a direct NBT write. The gate **fails**. No version was spent (the tree stays 0.2.18,
`src/*.rs` byte-identical), no package, no ladder and no in-game leg were run: there is no
behaviour to ship.

### Grep evidence (all verbatim, pin `0a875da`)

The working tree `horizon/` is the pin provider; the SDK copy is
`ports/_shared/sdk/0a875da/`.

1. **The one insert implementation refuses every non-vanilla fluid.**
   `horizon/crates/horizon-client/src/game/machines/native_fluids.rs:193-208`:
   ```rust
   /// `native_fluid_insert`: up to `amount` millibuckets of `fluid`
   /// (`minecraft:water`, `minecraft:lava`) into the block at `pos`, through
   /// ... API 54.
   pub(in crate::game) fn native_fluid_insert(...) -> i32 {
       if fluid != "minecraft:water" && fluid != "minecraft:lava" {
           return amount;
       }
   ```
   A canola-oil offer is returned **untouched** (`return amount` = nothing inserted).

2. **The mod-facing capability/host route is the same helper.**
   `horizon/crates/horizon-client/src/mod_api/generated_host.rs:637-643` documents
   `fn fluid_insert(&mut self, pos, face, fluid, amount) -> i32` as
   *"(`minecraft:water`, `minecraft:lava`) ... API 54"*, and the game implements it at
   `horizon/crates/horizon-client/src/game/mod_api_host_generated.rs:432-433`:
   ```rust
   fn fluid_insert(&mut self, pos: [i32; 3], face: Direction, fluid: &str, amount: i32) -> i32 {
       self.native_fluid_insert(pos, face, fluid, amount)
   }
   ```
   `grep -rn "native_fluid_insert(" horizon/crates/` finds **only** three call sites: its own
   definition, `native_move_fluids`, and this `Host::fluid_insert`. There is no other insert path
   for a mod block's `ModFluidTanks` (the `FLUIDS` capability's `ResourceHandler::insert` and a
   bucket empty both land here).

3. **The neighbour route is the same wall.** `native_fluids.rs:452-486`:
   `native_move_fluids` drains with `fluid_take` (which has **no** fluid-name restriction — this
   is why the Canola Press's oil can be *read* out) but fills with
   `let left = self.native_fluid_insert(to, to_face, &fluid, taken);` (`:469`). A mod fluid
   therefore drains but cannot be put into the barrel; `taken - left = 0`, and the oil is
   returned to the source.

4. **The pin docs say it plainly.** `horizon/docs/native-mods.md:623-625`, API 54:
   *"Water and lava (`minecraft:water`, `minecraft:lava`) are the fluids; a tank holds one at a
   time."* The `mod_fluids` hook fragment that allowed mod fluids at older pins
   (`ports/_shared/pins/horizon-41f822b/tools/native-hook-fragments/mod_fluids.json`) is **absent**
   at this pin: `grep -rn "mod_fluids\|create:chocolate" horizon/native-hooks.json surface.json`
   finds nothing.

So neither an empty `canola_oil` bucket (there is no such item in the package) nor a neighbouring
tank (a Canola Press) can seed the input. The only remaining route would be a bespoke command
that writes the saved `fluids` compound directly — exactly the "faking an insert" the brief
forbids. The barrel's fluid→fluid recipe is therefore unreachable at this pin.

**Re-check trigger:** a repin where `native_fluid_insert` accepts namespaced mod fluids (the old
`mod_fluids` surface returning) unblocks this slice immediately; the runtime rule, the
`recipe/fermenting/refined_canola.json` decode, the two-tank glue and the `SELFTEST=ferment`
in-game assertion are all still to be written from scratch then.

Skills: superpowers/using-superpowers,brainstorming,writing-plans,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

## Next slice (0.2.19, after the blocked gate)

**Family:** the **Coffee Machine** (`actuallyadditions:coffee_machine`) — the next `machines`-tier
block entity in the `FINDINGS.md` list that does **not** depend on the blocked mod-fluid insert.
Its fill input is **`minecraft:water`**, which the pin's `native_fluid_insert` *does* accept, so
the fill-only tank can be seeded with a water bucket/`bucket_empty` through the declared surface
(the route the barrel lacks). **Gate first, as always:** read `TileEntityCoffeeMachine.java` /
`BlockCoffeeMachine.java` / the jar's `recipe/` folder at `cd9d9c63` and confirm the tank is water
and the recipe is item+fluid→item before writing any rule — do not infer the mechanic from the
name.

- **Gap line** (`FINDINGS.md`, "The rest of the mod", the Processing and Fluid lists):
  *"Processing: Crusher (this slice), Double Crusher, Powered Furnace, Canola Press, Fermenting
  Barrel, Coffee Machine, Atomic Reconstructor, Empowerer, Lava Factory Controller, XPSolidifier"*
  and *"Fluid: Canola Press, Fermenting Barrel, Oil Generator, Fluid Collector / Placer, …"*.
  The Fermenting Barrel is now `blocked(fluid-insert-water-lava-only)`, so the Coffee Machine is
  the next fluid machine whose input the pin can actually fill.
- **Why it fits `machines`:** a block entity with a water tank (fill input), an FE buffer, a slot
  and a custom recipe type — no GUI (still `blocked(no-single-player-mod-screen)`), no renderer,
  no new kind of hook. Water is a vanilla fluid, so the insert surface exists.
- **In-game assertion that can fail:** seed the machine's water tank with a water bucket (or
  `native_fluid_insert` through the harness), feed the jar's coffee ingredient, tick to completion,
  and assert the parsed `/actuallyadditions info` reads the output item (e.g. `coffee`) with the
  water spent; an unfilled machine and a wrong-fluid differential stay empty;
  `SELFTEST=coffee` flips the output to empty for `EXIT:1`.
- **Fallback if the artefact turns out to need a mod fluid after all:** the **Empowerer** (item +
  FE, no fluid) is the next candidate; its own craft needs the Empowerer-chain items, so the
  recipe stays dead data and the rig gives the block, as for the Canola Press.

## Slice 18 (0.2.19, 2026-11-25) — the Coffee Machine

**Gate passed before any code.** Read the artefact at `cd9d9c63`
(`TileEntityCoffeeMachine.java`, `BlockCoffeeMachine.java`, `ContainerCoffeeMachine.java`,
`recipe/coffee_ingredient/*.json`, `recipe/coffee_machine.json`), not inferred from the name:

| Item | Upstream | This port |
|---|---|---|
| block | `BlockCoffeeMachine extends DirectionalBlock.Container`, `defaultPickProps().sound(METAL)` (1.5/10) | furnace template with those numbers, the jar's own blockstate/model/texture/loot |
| block entity | `TileEntityInventoryBase(..., 11)` — 11 slots | 11 slots: automation inputs 0/1/3-10, output 2 |
| slot 0 / 1 / 2 | coffee beans / empty cup / coffee cup | same ids carried; `coffee_beans → cache`, `empty_cup → output` |
| slots 3-10 | `coffee_ingredient` additive slots | kept for slot parity; the effect family is not ported (gap below) |
| energy | `CustomEnergyStorage(300000, 250, 0)` | the same buffer, all faces insert, none extract |
| tank | `AATank(4 * BUCKET_VOLUME)` = 4,000 mB, `drain()` always EMPTY, `isFluidValid` is **`Fluids.WATER`** | fill-only `block_fluids` tank, `inputs=[0]`, `outputs=[]`; the pin's water-only `native_fluid_insert` can seed it |
| cache | `storeCoffee`: 1 bean → +2, cap 300 | same (`COFFEE_PER_BEAN`/`COFFEE_CACHE_MAX`) |
| `brew()` | empty cup + empty output + cache ≥ 35 + water = WATER ≥ 500 + FE ≥ 150; 500 ticks, 150 FE/t, then cup + shrink cup + cache −35 + 500 mB water | same (`CoffeeMachine::{can_brew,store,tick,finish}`) |
| breaker rule | no FE/work resets `brewTime` to 0; with work but no FE the timer holds | same (`Step::Idle`/`Starved`) |
| own craft | `recipe/coffee_machine.json` needs `void_crystal` (not carried) | dead data, not carried; the rig gives the block |

- **Gap line** (`notes.md` "Next slice (0.2.19, after the blocked gate)" and `FINDINGS.md`
  "The rest of the mod", Processing + Fluid lists): *"… Processing: … Canola Press, Fermenting
  Barrel, Coffee Machine, Atomic Reconstructor, Empowerer …"*. The Fermenting Barrel is
  `blocked(fluid-insert-water-lava-only)`; the Coffee Machine is the next fluid machine whose
  input the pin can actually fill.
- **Why it fits `machines`:** a block entity with a water tank, an FE buffer, a slot and a
  custom item→item rule — no GUI (still `blocked(no-single-player-mod-screen)`), no renderer,
  no new kind of hook. Water is a vanilla fluid, so the insert surface exists.

**TDD — red first.** The four rules were written with `todo!()` bodies before the glue:

```
---- runtime::tests::a_coffee_cup_costs_500_ticks_150_fe_and_500_mb_of_water stdout ----
not yet implemented: a cup needs a cup, an empty output, 35 cache points, 500 mB of water and FE
---- runtime::tests::a_restored_coffee_machine_clamps_its_buffer_cache_water_and_timer stdout ----
not yet implemented: clamp a restored coffee machine's buffer, cache, water and timer
---- runtime::tests::coffee_beans_only_feed_the_cache_while_there_is_room stdout ----
not yet implemented: a coffee bean adds two cache points while the cache has room
test result: FAILED. 91 passed; 4 failed; 0 ignored; 0 measured; 0 filtered out
```

(`evidence/actuallyadditions/sdk-test-red-coffee.log`.) Green afterwards: **97 passed, 0 failed**
(91 + 4 pure rules + 2 glue declaration/readback tests).

### Ladder (slot `W1-actuallyadditions`, `CARGO_INCREMENTAL=0`; cargo steps forwarded to AdLf-PC)

| Step | Command | Result |
|---|---|---|
| rules (red) | `cargo test --offline`, the four rules at `todo!()` | **91 passed / 4 failed**, four `not yet implemented` lines — `sdk-test-red-coffee.log` |
| tests (final tree) | `cargo test --offline` | **97 passed / 0 failed**, `Compiling actuallyadditions v0.2.19` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **241,245 B** both, `cmp` identical, `sha256 a835942854bde4d5da82861316e5fe8f688fa74afb4ed5915097a1c6fafd5148`, **262 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.19 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 241,245 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` (full 40-hex ids) |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, `package matches the tree`, R9 rows green, `tests 97 passed` |
| launcher build | fresh `native-0a875da-b6a68e687cc0` (local slot: far box lacks libxkbcommon-x11) | `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.19.log` |

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher.log`, 0.2.19)

```
  filled actuallyadditions:coffee_machine at 0,100,-4: 1000 mB of minecraft:water; Coffee Machine at 0,100,-4: 75000/300000 FE (cache 0/300, ... water minecraft:water x1000mB)
  brewed: Coffee Machine at 0,100,-4: 0/300000 FE (cache 1/300, brew 0/500, beans empty, cup empty, output actuallyadditions:coffee_cup x1, water minecraft:water x500mB, t=13049)
  no water: Coffee Machine at 5,100,-4: 75000/300000 FE (cache 36/300, cup actuallyadditions:empty_cup x1, output empty, water empty, t=13055)
  lava (wrong fluid): Coffee Machine at 10,100,-4: 75000/300000 FE (cache 36/300, output empty, water minecraft:lava x1000mB, t=13061)
  fresh (no beans/cup/FE): Coffee Machine at 15,100,-4: 0/300000 FE (cache 0/300, output empty, water empty, t=13067)
  parsed: output=actuallyadditions:coffee_cup x1 water=minecraft:water x500 fe=0 | none=empty | lava=empty | fresh=empty
  one cup was brewed from beans, 1,000 mB of water and 75,000 FE; 500 mB and all FE were spent; no-water, lava-filled and fresh machines stayed empty
PASS: … (all 17 earlier phases re-proved) …
EXIT:0
```

All 19 legs (17 earlier + coffee + control/negative) name the delivered sha; the 18 counterfactual
logs each end `EXIT:1` and the main leg `EXIT:0`.
`python3 ports/tools/check-e2e-logs.py actuallyadditions-e2e --strict` →
`logs=19 ok=19 missing-exit=0 bad-exit=0`, exit 0.

The tank is seeded through the **real** `horizon:fluids` capability (`/actuallyadditions fill`,
the route a water bucket or a neighbour uses), not a bespoke NBT write. The wrong-fluid control
is lava, which the pin also inserts, but `brew()` refuses it; the no-water control keeps all its
FE. `SELFEST=coffee` flips the cup assertion to "the output stays empty", which the brewed cup
makes false, so it ends `EXIT:1`.

### Coverage (slice 18)

| Family | State |
|---|---|
| Coffee Machine block + item, 3 carried items, loot, model/texture, creative tab | **tested** — `expect_block` reads the block back; the three items are given and read through the machine's `info` line |
| water fill through `block_fluids` (the gate) | **tested** — `fill` inserts 1,000 mB of `minecraft:water`; the parsed line reads it back |
| beans → cache, empty cup + water + 150 FE/t × 500 t → coffee cup | **tested** — one cup, 500 mB and all 75,000 FE spent; cache 36 → 1 |
| wrong fluid (lava), no water, fresh machine | **tested** — all stay empty and spend nothing (differentials) |
| `coffee_ingredient` recipes (item → potion effect on the cup) | **not ported** — secondary effect family: needs effect-component writes on the output item; the core brew is the product. Slots 3-10 are kept for parity |
| own craft (`void_crystal` key) | **not carried** — dead data; the rig gives the block, as for the press/furnace |
| GUI / screen | **blocked(no-single-player-mod-screen)** — unchanged |

### Harness facts

1. Brigadier's `word` argument cannot carry a `:`; the fill command's fluid argument is
   `<fluid:id>` (`namespace:path`), which the SDK documents for free identifiers.
2. `/actuallyadditions charge` inserts at most `64 × max_insert` FE per call, so the Coffee
   Machine's 75,000 FE target took five calls (250 FE each) — the target is a cap, not an add.
3. `feed` now takes an optional count argument (`${5:-1}`); feeding 18 beans at once is what
   builds the 36 cache points one cup needs (one bean = 2 points).

Skills: superpowers/using-superpowers,brainstorming,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.19)

> **0.2.19 — the Coffee Machine.** Supersedes 0.2.18 (held; the Fermenting Barrel was
> `blocked(fluid-insert-water-lava-only)`). The artefact's fill-only 4,000 mB tank accepts only
> `minecraft:water`, so the pin's water-only insert can seed it. Eleven slots, a 300,000 FE
> buffer, two cache points per bean, and 150 FE/tick for 500 ticks turn 500 mB of water and an
> empty cup into one coffee cup. The `coffee_ingredient` effect family and the `void_crystal`
> craft are not carried. Package: 262 entries, **241,245 B**, sha256
> `a835942854bde4d5da82861316e5fe8f688fa74afb4ed5915097a1c6fafd5148`; check and both fits
> exit 0, two builds hash identically, gate 1/1.

## Slice 19 (0.2.21, 2026-12-11) — re-cut at pin 11cd443, Coffee Machine start gate

**Pin:** Horizon **`11cd4438f756aa5ed1fb90802dfde0cf7a9e38be`** + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`api = "0.2"`, `package_format` 6, game 26.3).
This is the campaign pin; every earlier section above is at its own pin and stays as its record.

**Gate reading (jar first, upstream `cd9d9c63`, re-read this slice):**
`TileEntityCoffeeMachine.java:64-79` — `AATank(4 * BUCKET_VOLUME)` (4,000 mB), `drain` always
EMPTY, `isFluidValid` accepts only `Fluids.WATER`; `:187-215` — an empty cup, an empty output,
cache ≥ 35, water ≥ 500 mB and 150 FE/tick for 500 ticks make one `coffee_cup`, cache −35,
water −500 mB, cup consumed; `:171-179` — 1 bean = +2 cache, cap 300. **Deviation found by this
reading:** upstream `serverTick` (`:148`) calls `brew()` only when `brewTime > 0 ||
isRedstonePowered`; slice 18 brewed whenever inputs were present. Fixed:
`CoffeeMachine::tick(can_brew, powered)` — an idle unpowered machine neither starts, spends FE
nor touches its timer; a running brew continues without a signal; the neighbour signal is read
in `coffee.rs` through `in_place_level` + `has_neighbor_signal` (the generator's route).

**TDD — red first.** `a_coffee_machine_starts_only_when_powered_and_then_brews_on` failed
against the un-gated tick (`left: Working, right: Idle` —
`evidence/actuallyadditions/repin-11cd443/sdk-test-red-coffee-powered.log`), then passed.
Green: **110 passed, 0 failed** (includes the new stand-energy key test below).

### Defects found by the in-game leg at this pin, fixed here

The full e2e had never completed at `11cd443`; three defects surfaced, in order:

1. **Harness pattern (Empowerer starved check):** the loose pattern
   `*empowered_restonia_crystal*` matched the readout's `recipe actuallyadditions:empowered_restonia_crystal`
   field, failing an unpowered machine that had produced nothing. Tightened to the output
   field (`: actuallyadditions:empowered_restonia_crystal x1`) in both places.
2. **Stand FE key:** stands were read/drained under upstream Java's `Energy` key, but a stand
   here is our own block whose FE is the declared `horizon:energy` capability — its amount is
   the saved compound's int `energy`. Charged stands therefore read 0 in the tick and no
   empowering recipe ever progressed. `STAND_ENERGY` is now `"energy"`, pinned by
   `a_charged_stands_fe_reads_back_under_the_capability_key`.
3. **Output item not carried + consumption order:** `empowered_restonia_crystal` had no
   registered item, so a finished recipe consumed all four stand modifiers and wrote no
   output. The item is now carried (`horizon/item/empowered_restonia_crystal.json`, item
   model and texture from the jar, MIT), and `tick_empowerer` creates the output stack first
   and refuses to finish (draining/consuming nothing) when it cannot be created.

### Ladder (pin `11cd443`; compiles forwarded remotely, `BUILD_LOCAL` unset)

Scoped local steps, and why: `fits` (`tools/fits-local-0.2.21.sh` — the remote runner has no
signed `11cd443` SDK channel; the local `HORIZON_SDK_BASE` channel does), the launcher game
build (the far box lacks `libxkbcommon-x11`; game legs stay local), and the e2e legs
(`--offscreen`). Everything else ran on the remote runner.

| Step | Result |
|---|---|
| `cargo test --offline` | **110 passed, 0 failed** — `repin-11cd443/sdk-test.log` |
| `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| `tools/check_recipe_keys.py` | 7 recipe(s), 36 craftable, 0 blocked, 0 failures — `check-recipe-keys.log` |
| package ×2 (`cargo horizon-mod build`) | **261,428 B**, 276 entries, byte-identical, sha256 `e327f691afe089c6d7dec0f5ce97333ae371d5aca475517749f130538d49bee2` — `sdk-build.log`, `sdk-build-second.log`, `sdk-sha256.txt` |
| `cargo horizon-mod check` | `actuallyadditions 0.2.21 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check.log` |
| `cargo horizon-mod fits … --build 11cd443…` (local channel) | `11cd443  made for`, exit 0 — `sdk-fits.log` |
| `verify-sdk-package.py actuallyadditions` | **1/1**, exit 0 |

### In-game transcript (`evidence/actuallyadditions/repin-11cd443/e2e-launcher.log`, 0.2.21)

```
  brewed: Coffee Machine at 0,100,-4: 0/300000 FE (cache 1/300, brew 0/500, beans empty, cup empty, output actuallyadditions:coffee_cup x1, water minecraft:water x500mB, t=13495)
  no water: Coffee Machine at 5,100,-4: 75000/300000 FE (cache 36/300, brew 0/500, beans empty, cup actuallyadditions:empty_cup x1, output empty, water empty, t=13472)
  lava (wrong fluid): Coffee Machine at 10,100,-4: 75000/300000 FE (cache 36/300, brew 0/500, beans empty, cup actuallyadditions:empty_cup x1, output empty, water minecraft:lava x1000mB, t=13479)
  fresh (no beans/cup/FE): Coffee Machine at 15,100,-4: 0/300000 FE (cache 0/300, brew 0/500, beans empty, cup empty, output empty, water empty, t=13485)
  unpowered (fed, water, FE, no signal): Coffee Machine at 20,100,-4: 75000/300000 FE (cache 36/300, brew 0/500, beans empty, cup actuallyadditions:empty_cup x1, output empty, water minecraft:water x1000mB, t=13520)
  parsed: output=actuallyadditions:coffee_cup x1 water=minecraft:water x500 fe=0 | none=empty | lava=empty | fresh=empty | off=empty
  empowerer finished: Empowerer at 0,100,-8: actuallyadditions:empowered_restonia_crystal x1, progress 0/0, recipe none, stands [empty, empty, empty, empty], share 0 FE, t=14486
PASS: … (all phases, coffee under a neighbour signal + unpowered control; empowerer output x1, stands drained) …
EXIT:0
```

`SELFTEST=coffee` inverts the brewed-cup assertion and ends `FAIL: SELFTEST coffee: the machine
brewed a cup …` + `EXIT:1` (`e2e-launcher-selftest-coffee.log`). The launcher game was rebuilt
from the final tree (`native-11cd443-60d158a43258` lineage; final build in the run logs) and
both legs ran on the delivered bytes. One earlier default run failed transiently at the
Atomic Reconstructor break-drop assertion under full slot load (5/5 e2e slots busy); the phase
passed in the runs before and after, and the delivered PASS log is the clean re-run.

### Coverage additions (slice 19)

| Family | State |
|---|---|
| Coffee Machine start gate (neighbour signal or running brew) | **tested** — powered machine brews (cup x1, water 1000→500, FE 75000→0); fully-fed unpowered machine stays empty spending nothing |
| Empowerer stand FE through the declared energy capability | **tested** — charged stands pay 100 FE/tick/stand; output `empowered_restonia_crystal x1`; stands drained and consumed |
| `empowered_restonia_crystal` item (registration, model, texture) | **tested** — produced by the Empowerer and read back in the `info` line |
| `coffee_ingredient` effect family | **not ported** — unchanged from slice 18 |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.21)

> **0.2.21 — re-cut at pin `11cd443`, Coffee Machine start gate.** The manifest pin moves to
> Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` (mixins `e59da909…`, `api = "0.2"`). Upstream
> starts a coffee brew only on a neighbour redstone signal (or an already-running brew); the
> port now does the same, proved by a fully-fed unpowered control that spends nothing. The
> in-game leg at this pin also fixed the Empowerer's stand-energy key (`energy`, the capability
> amount), carried the missing `empowered_restonia_crystal` item, and stopped a finish from
> consuming stands when its output cannot be created. Package: 276 entries, **261,428 B**,
> sha256 `e327f691afe089c6d7dec0f5ce97333ae371d5aca475517749f130538d49bee2`; check and fits
> (`11cd443  made for`) exit 0, two builds byte-identical, gate 1/1, e2e `PASS`/`EXIT:0` with
> `SELFTEST=coffee` `FAIL`/`EXIT:1`.

## Next slice (0.2.21)

**Family:** the **Fermenting Barrel** (`actuallyadditions:fermenting_barrel`) — re-verification
at pin `11cd443` of the `blocked(fluid-insert-water-lava-only)` gate recorded above.

- **Gap line** (the blocked gate section): *"a repin where `native_fluid_insert` accepts
  namespaced mod fluids … unblocks this slice immediately"*; `FINDINGS.md` Processing list names
  the barrel next after the Coffee Machine.
- **Gate first:** grep the pin's `native_fluid_insert` and the `horizon:fluids` capability for
  mod-fluid acceptance at `11cd443`; stop `blocked(fluid-insert-water-lava-only)` with the grep
  evidence if it still refuses `actuallyadditions:canola_oil`.
- **In-game assertion that can fail:** seed two barrels' input tanks through the declared
  surface, tick 100, assert the parsed `info` line reads 80 mB of `refined_canola_oil` with the
  input spent; unseeded and wrong-fluid differentials stay empty; `SELFTEST=ferment` flips the
  output to empty for `EXIT:1`. Fallback if the gate still fails: the `coffee_ingredient`
  effect family (item → effect component on the cup), gated on a stamped effect-write surface.

## Slice 20 (0.2.22, 2026-12-11) — the Fermenting Barrel: the fluid gate is OPEN at 11cd443

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`api = "0.2"`, `package_format` 6, game 26.3).

### The gate, re-measured at 11cd443 (OPEN)

The 0.2.19 gate section above recorded `blocked(fluid-insert-water-lava-only)` at the old pin:
`native_fluid_insert` returned every non-water/lava offer untouched. At `11cd443` that helper
no longer exists by that name, and the `horizon:fluids` handler takes mod fluids into a mod
block's tanks:

| Surface | Evidence at `11cd443` | Verdict |
|---|---|---|
| tank fill predicate | `crates/horizon-client/src/game/blocks/machines/native_fluids.rs:89-98` (`game_holds`): "A mod block's saved tanks keep an id and an amount, so they take vanilla's fluids and a mod's own, without components" (`FluidAt::Mod` arm: no components, id != `minecraft:empty`) | **open** |
| tank insert | same file `:350-394` (`fluid_tank_insert`): a fillable tank, empty or holding that fluid, takes up to capacity and writes `fluid_identity_name` into the saved `fluids` list | **open** |
| mod-fluid round-trip in the pin's own test | same file `:1092` "The default takes a mod's fluid"; `:1137-1152` moves 300 mB of `othermod:fluid` between mod tanks; `:1177-1180` reads it back after a save/load round-trip | **open** |
| SDK-facing insert doc | `ports/_shared/sdk/11cd443/crates/horizon-mod-vocab/src/host/fluids_energy.rs:56-60` (`fluid_tank_insert`: "a mod block's fillable tank, empty or holding that fluid, up to its capacity") | **open** |
| old name | `grep -rn native_fluid_insert pins/horizon-11cd443/crates` finds nothing (renamed/restructured); `horizon:fluids` is `crates/horizon-mod-vocab/src/block/fluid_capability.rs:237` | restructured |

So `actuallyadditions:canola_oil` seeds the barrel's input tank through the real
`horizon:fluids` capability (the `/actuallyadditions fill` harness command, exactly as a
bucket empty or a neighbour would). No direct NBT write is used for seeding.

### The fallback gate (recorded either way): `coffee_ingredient` effect-write — OPEN in principle

Not needed this slice (the ferment gate is open), recorded for the next slice that wants it:

| Surface | Evidence at `11cd443` | Verdict |
|---|---|---|
| give an effect to a living entity | `crates/horizon-mod-vocab/src/host/living.rs:348-357` (`living_add_effect`: "`LivingEntity.addEffect(instance)`: gives the living entity the effect by the game's own path"), generated as `LivingRef::add_effect` | **open** |
| effect value type | `crates/horizon-mod-vocab/src/entity/types.rs:266-295` (`ActiveEffect`: id/duration/amplifier/ambient/visible/show_icon, `ActiveEffect::new`) | **open** |
| inside-write form | `crates/horizon-mod-vocab/src/world/inside_write.rs:81-90` (`AddEffect { effect, duration, amplifier }`) | **open** |

The remaining half for that family is storing the effects on the cup stack (upstream
`MethodHandler.addEffectToStack` / `getEffectsFromStack`) and applying them on drink
(`ItemCoffee.java:52-55`); that storage route is the next slice's gate to measure, not
assumed here.

### The artefact's numbers (re-derived from the jar this slice)

`data/actuallyadditions/recipe/fermenting/refined_canola.json`:
`{ingredient: {id: actuallyadditions:canola_oil, amount: 80}, result: {id:
actuallyadditions:refined_canola_oil, amount: 80}, time: 100}` — the recorded 80 mB / 100
tick pointer is exact. `TileEntityFermentingBarrel.java` at `cd9d9c63`: two tanks of
`FluidType.BUCKET_VOLUME * 2` = 2,000 mB (`:207-209`); tank 0 fills only with a recipe's
input fluid (`validInput`, `:196-202`, `:228-230`), tank 1 drains only (`:286-308`); the
recipe is re-selected every 20 ticks when none is current (`:86-89`); a run needs input
fluid + amount, output empty-or-same with room (`:92-95`), spends the input amount and
adds the output amount at `time` (`:98-103`), and resets the timer otherwise (`:104-107`).
No energy buffer, no item slots. `BlockFermentingBarrel.java:46`: wood, strength 0.5/5.0,
BASS instrument, no facing property.

### TDD — the red, verbatim

Three rules were written first (struct/constants absent), `cargo test --offline` exit 101 —
`evidence/actuallyadditions/repin-11cd443/sdk-test-red-ferment.log`:

```text
error[E0422]: cannot find struct, variant or union type `FermentingBarrel` in this scope
error[E0425]: cannot find value `FERMENTING_BARREL_TANK_CAPACITY_MB` in this scope
error[E0425]: cannot find function `restored_fermenting_barrel` in this scope
error: could not compile `actuallyadditions` (lib test) due to 16 previous errors
exit=101
```

Green afterwards: **115 passed**, 0 failed (110 + 3 pure barrel rules + 2 glue declaration/
round-trip tests in `src/barrel.rs`).

### What shipped

- `src/barrel.rs` (new): the `actuallyadditions:fermenting` recipe type + raw serializer,
  `refined_canola_oil` declared tank-only, the block entity type, two 2,000 mB tanks
  (`inputs=[0]`, `outputs=[1]`, faces `[0,1]`), the tick (recipe match → timer → finish),
  the saved-state round-trip, the `/actuallyadditions info` line, the item restore clamp,
  and the `/actuallyadditions fill` seeding route for a barrel.
- `src/runtime.rs`: `FERMENTING_BARREL_TANK_CAPACITY_MB`, `FermentingBarrel`
  (`tick(can_work, time)`, `finish`, `can_work`), `restored_fermenting_barrel`.
- Content (`tools/assemble_content.py`, 8 new files + the creative tab): the barrel's
  blockstate/item/models/texture, its loot table (the `copy_components` modifiers removed,
  as for the press/coffee), a stateless `minecraft:oak_planks` template at 0.5/5.0 wood,
  and `recipe/fermenting/refined_canola.json` byte for byte. The barrel's own craft keys on
  `enori_crystal` + `wood_casing` (not carried), so it is not shipped; the rig gives the block.
- `tools/check_recipe_keys.py` now checks the fermenting table's fluid ids, amounts and time.
- Deviations: (1) no GUI (right-click empty hand reads the status; `/info` is the readout);
  (2) the pin's default handler accepts any fluid into tank 0 — upstream's `validInput`
  restriction is enforced by the tick's recipe match instead (the wrong-fluid barrel proves
  it stays inert); (3) no break-state carry for the tanks (the allowlist in
  `support::on_block_drops` still covers only the earlier machines, as for press/coffee);
  (4) no comparator hook (upstream's `floor(output/capacity*15)` is not wired); (5) the
  barrel-hotbar shape is the template's full cube, not upstream's `BARREL_SHAPE`.
  `src/coffee.rs`'s header still says the barrel is blocked (a packed byte from 0.2.19);
  left unchanged so the package in this slice is the delivered one — noted here instead.

### Ladder (pin `11cd443`; cargo steps forwarded, `BUILD_LOCAL` unset except the scoped local steps below)

| Step | Result |
|---|---|
| rules (red) | 16 compile errors naming the absent barrel rules, exit 101 — `sdk-test-red-ferment.log` |
| `cargo test --offline` | **115 passed, 0 failed** — `sdk-test-0.2.22.log` |
| `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy-0.2.22.log` |
| `cargo fmt --check` | exit 0 (after one `rustfmt` pass on the touched files) |
| `tools/check_recipe_keys.py` | `7 recipe(s), 37 craftable, 0 blocked, 0 failure(s)`, incl. `fermenting/refined_canola` — `check-recipe-keys-0.2.22.log` |
| package ×2 (`cargo horizon-mod build`) | **273,814 B**, 285 entries, byte-identical (remote and local builds agree), sha256 `40549eafd7ba38ca18d9b0ddba5e0994ce1132b4c895b30176c0b83b7cdd2202` — `sdk-check-fits-0.2.22.log` |
| `cargo horizon-mod check` | `actuallyadditions 0.2.22 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 |
| `cargo horizon-mod fits … --build 11cd443…` (local channel) | `11cd443  made for`, exit 0. The other-build fits is not run: the local 11cd443 channel carries no signed SDK for other builds (exit 2, `SHA256SUMS` absent) |
| `verify-sdk-package.py actuallyadditions` | **1/1**, exit 0 — `verify-gate-0.2.22.log` |
| launcher build (local slot) | `native-11cd443-d201022a1b5a`, `Compiling actuallyadditions (1 of 1)`, `native-mods.json` names 0.2.22 — `launcher-build-0.2.22.log` |

Scoped local steps (`BUILD_LOCAL=1`), and why: the package build (the delivered `.hmod`
must land in this tree; the forwarded build's `/tmp` copy does not return), `check`/`fits`
(the local signed `11cd443` channel; the remote runner has none), the launcher game build
(the far box lacks `libxkbcommon-x11.so.0`), and the e2e legs (`--offscreen`). Everything
else ran on the remote runner.

### In-game transcript (`evidence/actuallyadditions/repin-11cd443/e2e-launcher-0.2.22.log`, 0.2.22)

```text
  block(0,100,-12) = actuallyadditions:fermenting_barrel
filled actuallyadditions:fermenting_barrel at 0,100,-12: 80 mB of actuallyadditions:canola_oil; Fermenting Barrel at 0,100,-12: progress 0/100, input actuallyadditions:canola_oil x80mB, output empty, t=14492
  seeded: Fermenting Barrel at 0,100,-12: progress 12/100, input actuallyadditions:canola_oil x80mB, output empty, t=14504
  fermented: Fermenting Barrel at 0,100,-12: progress 0/100, input empty, output actuallyadditions:refined_canola_oil x80mB, t=14730
  unseeded: Fermenting Barrel at 5,100,-12: progress 0/100, input empty, output empty, t=14742
  wrong fluid: Fermenting Barrel at 10,100,-12: progress 0/100, input minecraft:water x80mB, output empty, t=14754
  parsed: out=actuallyadditions:refined_canola_oil x80 in=empty | none_out=empty none_in=empty | wrong_out=empty wrong_in=minecraft:water x80
PASS: … (all earlier phases incl. coffee under a neighbour signal, empowerer, press) …
EXIT:0
```

`SELFTEST=ferment` flips the output assertion to "stays empty", which the fermented barrel
makes false — `FAIL: SELFTEST ferment: the barrel produced refined oil (the real assertion);
…` + `EXIT:1` (`e2e-launcher-selftest-ferment-0.2.22.log`). Both logs are copied to
`ports/_shared/evidence/actuallyadditions-e2e/` under the same names.

Evidence hygiene note: `repin-11cd443/e2e-launcher.log` was a 406-line killed run from
2026-12-09 with no `EXIT:` line (pre-existing). It is preserved renamed as
`truncated-e2e-launcher-0.2.21.log` so the strict log gate measures real exits; the
0.2.22 default leg above is the current PASS evidence. Both gates, after the rename:
`check-e2e-logs.py actuallyadditions --strict` → `logs=9 ok=9`, exit 0;
`check-e2e-logs.py actuallyadditions-e2e --strict` → `logs=27 ok=27`, exit 0;
`check-slice.py actuallyadditions --strict` → exit 0.

### Coverage (slice 20)

| Family | State |
|---|---|
| barrel block + item, loot, model/texture, creative tab | **tested** — `expect_block` reads the block back at three positions; the id is give-able through the package |
| mod-fluid input through `horizon:fluids` (the gate) | **tested** — `fill` inserts 80 mB of `actuallyadditions:canola_oil`; the parsed line reads it back, progress advances |
| 80 mB canola oil → 80 mB refined canola oil in 100 ticks, input spent | **tested** — parsed output `refined_canola_oil x80mB`, input `empty` |
| unseeded barrel | **tested** — output and input stay empty |
| wrong fluid (water in tank 0) | **tested** — output empty, water unspent (the tick's recipe match is the restriction) |
| restored clamp (timer, both tanks) | **unit-tested**; no break-state carry in game (deviation above) |
| comparator `floor(output/2000*15)` | **not ported** — no analogue claim declared |
| GUI / screen | **blocked(no-single-player-mod-screen)** — unchanged |
| own craft (`enori_crystal` + `wood_casing`) | **not carried** — dead data; the rig gives the block |
| everything 0.2.21 shipped (coffee start gate, empowerer, press, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.22)

> **0.2.22 — the Fermenting Barrel, and the fluid gate opens.** At pin `11cd443` the game's
> `horizon:fluids` handler takes mod fluids into a mod block's tanks (`game_holds`,
> `native_fluids.rs:89-98`), where the old pin's insert refused everything but water and
> lava — so the barrel this port had recorded `blocked(fluid-insert-water-lava-only)` now
> ferments: two 2,000 mB tanks, no slots, no FE, and the jar's one recipe (80 mB of canola
> oil → 80 mB of refined canola oil in 100 ticks), seeded through the real capability and
> proved by the parsed readout with unseeded and wrong-fluid differentials inert.
> Package: 285 entries, **273,814 B**, sha256 `40549eafd7ba38ca18d9b0ddba5e0994ce1132b4c895b30176c0b83b7cdd2202`;
> check and fits exit 0, two builds byte-identical, gate 1/1, e2e `PASS`/`EXIT:0` with
> `SELFTEST=ferment` `FAIL`/`EXIT:1`. The `coffee_ingredient` fallback gate is also open
> (`LivingRef::add_effect` + `ActiveEffect` at this pin) and is the next slice's to take.

## Next slice (0.2.23)

**Family:** the **`coffee_ingredient` effect family** — the recorded fallback from this
slice's gate (above): a `coffee_ingredient` item in slots 3–10 adds its effects to the
brewed cup, and drinking the cup applies them. Jar surface: one carried recipe
(`recipe/coffee_ingredient/fermented_spider_eye.json`: fermented spider eye →
invisibility, amplifier 0, duration 25, `max_amplifier` 2); upstream applies effects via
`MethodHandler.addEffectToStack(stack)` / `getEffectsFromStack(stack)`
(`ItemCoffee.java:52-55,80,121`) and `player.addEffect(...)` on drink.

- **Gap line** (slice 18/19 coverage): *"`coffee_ingredient` recipes (item → potion effect
  on the cup) — not ported — secondary effect family: needs effect-component writes on the
  output item"*; this slice's fallback gate verdict above measures the apply side open.
- **Gate first:** measure the storage side before writing any rule — how a cup stack carries
  effects at this pin (a registered component type via `Hooks::component_types`, or the
  vanilla consumable-effects component), and the drink hook that would apply them
  (`LivingEntityUseItemFinish` / item `use` finish). Stop with `blocked(<symbol>)` if the
  storage route is absent rather than substituting a plain item swap.
- **In-game assertion that can fail:** brew a cup with a fermented spider eye in an
  ingredient slot, assert the output cup carries invisibility (parsed from the slot/stack
  readout), drink it through `ctl`, and assert the parsed player effect (invisibility,
  25 × 20 ticks) is active; differentials: a cup brewed with no ingredient carries nothing
  and applies nothing; `SELFTEST=coffee-ingredient` flips the carried-effect assertion to
  `EXIT:1`. Coffee's own core legs (start gate, water, cache) stay green in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), the barrel comparator,
  break-state carries for press/coffee/barrel, the remaining machines (Oil Generator,
  Fluid Collector/Placer, Lava Factory Controller, XP Solidifier).

## Slice 21 (0.2.23, 2026-12-11) — the `coffee_ingredient` effect family

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`api = "0.2"`, `package_format` 6, game 26.3).

- **Family / gap line** (slice 20's `## Next slice (0.2.23)` above): *"a `coffee_ingredient`
  item in slots 3–10 adds its effects to the brewed cup, and drinking the cup applies them"*.
- **Why it fits `machines`:** a rule inside the Coffee Machine this port already ships (its
  ingredient slots, output stack, and the cup item's own use) — no GUI, no renderer.

### The gates, measured at this pin before coding (both OPEN)

The ferment slice measured the apply surface open in principle and left cup storage unmeasured.
Both halves, re-measured at `11cd443`:

| Half | Surface | Evidence | Verdict |
|---|---|---|---|
| (a) cup-stack storage | component write + read-back on `ItemStack` | `ports/_shared/sdk/11cd443/crates/horizon-mod-vocab/src/item/item_stack.rs:341` `apply_components` (merge a patch; a malformed patch leaves the stack unchanged); `:334` `components()`, `:31` `Components::as_nbt`; `:280-297` `set_component_value` accepts any namespaced id (only `minecraft:damage` is special-cased), so `"minecraft:custom_data"` writes through | **open** |
| (b) drink application | use-finish hook + `add_effect` | hook `living_entity_use_item_finish` (`crates/horizon-mod-vocab/generated/mod_api_generated.rs:933`), event `:12092-12100` (`stack`, `entity: Option<i32>`, `hand`, `duration`, `result: &mut Option<ItemStack>`); player dispatch passes `entity: None` (`crates/horizon-client/src/game/items/item_use.rs:221-225`); `living_add_effect` (`crates/horizon-mod-vocab/src/host/living.rs:357`, generated as `LivingRef::add_effect`); `ActiveEffect` (`crates/horizon-mod-vocab/src/entity/types.rs:277-303`, `duration` in **ticks**) | **open** |

No `blocked(<symbol>)` was needed on either half; the slice therefore ships behaviour, not a
fallback record.

### Jar derivations (re-derived from the artefact at `cd9d9c63` + the pack jar this slice)

- **Recipes:** `data/actuallyadditions/recipe/coffee_ingredient/*.json` in
  `actuallyadditions-1.3.26+mc1.21.1.jar` — nine files. Eight are item-keyed and are carried as
  the pure table `COFFEE_INGREDIENTS` in `src/runtime.rs` (byte-derived, verified against the jar):
  blaze powder → strength 15 s (cap 4), **fermented spider eye → invisibility 25 s, amplifier 0,
  `max_amplifier` 2**, ghast tear → regeneration 5 s (cap 3), golden carrot → night vision 30 s
  (cap 2), magma cream → fire resistance 20 s (cap 2), milk bucket → no effects (cap 0),
  pufferfish → water breathing 10 s (cap 2), sugar → speed 30 s (cap 4). The ninth,
  `milk_tagged`, keys on the NeoForge `c:milk` tag; this package declares no `c:milk` tag, and the
  `milk_bucket` row covers the bucket (recorded deviation below).
- **Slots:** `TileEntityCoffeeMachine.brew()` loops `for (int i = 3; i < inv.getSlots(); i++)` over
  the eleven slots — slots **3–10** are the ingredient slots. The container acceptor likewise
  opens slots `>= 3` to a recognised ingredient.
- **Merge (`MethodHandler.addRecipeEffectToStack`, `MethodHandler.java:74-94`):** a new effect is
  appended as-is; an effect already on the cup merges only while its amplifier is below
  `max_amplifier - 1`, gaining the recipe effect's amplifier (or 1 when that is 0) and **keeping
  its duration** (`addEffectProperties(stack, effect, false, true)`, `:110-117`). The ingredient
  is spent only when the merge worked (`recipeHolder.value().effect(output)`, then
  `StackUtil.shrinkForContainer`).
- **Storage (`MethodHandler.addEffectToStack`, `:141-154`):** the effects ride the stack's
  `DataComponents.CUSTOM_DATA` as `{Counter: n, "1": {ID, Duration, Amplifier}, …}` (duration in
  seconds); `getEffectsFromStack` (`:158-177`) reads counter-first, descending. The port writes
  and reads exactly that shape in `minecraft:custom_data`.
- **Drink (`ItemCoffee.java:51-55, 61-71`):** `finishUsingItem` copies the stack, applies each
  stored effect as `duration × 20` ticks with its amplifier, then damages the cup by 1; at the
  third drink (`durability(3)`, `:38`) the hand gets an empty cup. The food is nutrition 8,
  `alwaysEdible` (`:35`); the use is 32 ticks with the drink animation.

### TDD — red first, then green

Four pure rules were written against absent symbols (`evidence/actuallyadditions/repin-11cd443/sdk-test-red-coffee-ingredient.log`, 18 errors, exit 101):

```text
error[E0422]: cannot find struct, variant or union type `CoffeeEffect` in this scope
error[E0425]: cannot find function `coffee_ingredient_recipe` in this scope
error[E0425]: cannot find function `add_coffee_effects` in this scope
error[E0425]: cannot find function `drink_effects` in this scope
error: could not compile `actuallyadditions` (lib test) due to 18 previous errors
```

Green afterwards: **119 passed, 0 failed** (115 prior + `a_fermented_spider_eye_is_a_coffee_ingredient_giving_invisibility`,
`ingredient_effects_merge_by_amplifier_and_stop_at_the_recipe_cap`,
`a_cup_with_no_ingredient_carries_nothing_and_drinking_multiplies_seconds_by_twenty`,
`milk_is_consumed_by_the_brew_but_adds_no_effect`) — `sdk-test-0.2.23.log`.

### What shipped

- `src/runtime.rs`: `CoffeeEffect` / `CoffeeIngredientRecipe` / `COFFEE_INGREDIENTS` (the jar
  table), `coffee_ingredient_recipe`, `StoredCoffeeEffect`, `add_coffee_effects` (the merge rule
  above), `drink_effects` (seconds × 20).
- `src/coffee.rs`: the brew finish now walks slots 3–10, merges each recognised ingredient into
  the output cup's stored list and spends it only on a worked merge (a milk bucket leaves its
  bucket, `StackUtil.shrinkForContainer`'s remainder); the click accepts a recognised ingredient
  into slots 3–10; `cup_with_effects` writes the `minecraft:custom_data` shape above (a cup with
  no effects stays plain — no component) and `stored_effects_of` reads it back; `CoffeeCupPart`
  declares the 32-tick drink use; `on_use_finish` applies the stored effects through
  `LivingRef::add_effect` and damages the cup (third drink → empty cup); `take_block` is the
  harness readout that moves a machine slot into the player's inventory, components intact.
- `src/lib.rs`: `living_entity_use_item_finish` → `coffee::on_use_finish`; `can_eat` answers true
  for the cup (`alwaysEdible`).

### Upstream defects fixed

1. **Milk is spent by the brew.** On the recipe path upstream, a milk recipe's `effect()` returns
   false (`MethodHandler.java:74-94`: an empty effects list never sets `worked`), so the bucket is
   neither spent nor effective — wholly inert. The mod's own older API path says the opposite:
   `ItemCoffee.MilkIngredient.effect()` (`ItemCoffee.java:102-126`) returns `true`, i.e. milk *is*
   consumed. The port follows the intended behaviour: milk is consumed (leaving a bucket) and
   adds no effect. Pinned by `milk_is_consumed_by_the_brew_but_adds_no_effect`.
2. None found in the eye path: slots, merge, storage shape, ×20 and the three-drink cup all match
   the code above.

### Deviations

1. **Nutrition is not applied.** Upstream's food (nutrition 8, saturation 5) rides
   `super.finishUsingItem`; this cup is a plain content item with no food component, so drinking
   applies the stored effects and the damage but does not feed. `can_eat` still answers true, so a
   full player may drink, as `alwaysEdible` intends.
2. **`milk_tagged` (`c:milk`) is not carried** — no `c:milk` tag is declared; the `milk_bucket`
   item recipe covers the bucket itself.
3. **A malformed stored entry is skipped**, where upstream defaults a missing/unknown effect id to
   speed (`MethodHandler.java:165-170`). The port only ever writes well-formed entries; a
   hand-edited stack invents no effect.
4. **`/actuallyadditions take <pos> <slot>` is a harness addition** (the GUI's output slot, which
   `blocked(no-single-player-mod-screen)` keeps closed): it moves the stack with its components
   intact and names the effects it carries, which is the parsed readout the leg asserts.

### Ladder (pin `11cd443`; compiles forwarded, `BUILD_LOCAL` unset except the scoped local steps below)

Scoped local steps (`BUILD_LOCAL=1`), and why: one `cargo fmt` write-back pass (the forwarded
runner's copy cannot format this tree), the package build + `check`/`fits` (delivered bytes must
land in-tree; the local signed `11cd443` channel), the launcher game build (the far box lacks
`libxkbcommon-x11`), and the e2e legs (`--offscreen`). Everything else ran on the remote runner.

| Step | Result |
|---|---|
| rules (red) | 18 compile errors naming the absent coffee rules, exit 101 — `sdk-test-red-coffee-ingredient.log` |
| `cargo test --offline` | **119 passed, 0 failed** — `sdk-test-0.2.23.log` |
| `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy-0.2.23.log` |
| `cargo fmt --check` | exit 0 — `sdk-fmt-0.2.23.log` |
| `tools/check_recipe_keys.py` | `7 recipe(s), 37 craftable, 0 blocked, 0 failure(s)` — `check-recipe-keys-0.2.23.log` |
| package ×2 (`cargo horizon-mod build`) | **280,750 B**, 285 entries, byte-identical, sha256 `35866d1f58a5785f9ae8da015cb70dc8ccb0e7439991ff806e28e5c080489e0a` — `sdk-build-0.2.23.log`, `sdk-build-second-0.2.23.log`, `sdk-sha256-0.2.23.txt` |
| `cargo horizon-mod check` | `actuallyadditions 0.2.23 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.23.log` |
| `cargo horizon-mod fits … --build 11cd443…` (local channel) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.23.log` |
| `verify-sdk-package.py actuallyadditions` | **1/1**, exit 0 |
| launcher build (local slot) | `native-11cd443-275105cf88f2`, `Compiling actuallyadditions (1 of 1)`, 0.2.23 |

### In-game transcript (`evidence/actuallyadditions/repin-11cd443/e2e-launcher-0.2.23.log`, 0.2.23)

```text
  ingredient slot after brewing: slot 3 at 0,100,-20 is empty
  took: took actuallyadditions:coffee_cup x1 (effects minecraft:invisibility 25s amp0) from actuallyadditions:coffee_machine at 0,100,-20 slot 2 into player slot 0
  effects after drinking the eye cup: {"effects":{"active":[{"amplifier":0,"duration":477,"id":"invisibility"}],"thrown":[]},"health":20.0}
  drank the eye cup in survival: invisibility 477 ticks amp 0 (25 s x 20)
  took: took actuallyadditions:coffee_cup x1 (effects none) from actuallyadditions:coffee_machine at 5,100,-20 slot 2 into player slot 0
  effects after drinking the plain cup: {"effects":{"active":[],"thrown":[]},"health":20.0}
PASS: … (all earlier phases incl. coffee core/ferment under a neighbour signal; …) …
EXIT:0
```

477 ticks is the 500-tick (25 × 20) effect less the ticks between the drink finishing and the
`ctl effects` read; the leg asserts `(400, 500]` with amplifier 0. The cup's storage is asserted
by parsed readouts at both ends: the take line names the carried effect on the stack, and
`ctl effects` names the applied one on the player. The first default run failed before either
drink assertion: the player was still aiming at the machine, so the right click was the block's
`useItemOn` and the cup's long use never started (the pin starts a mod item's use only on an air
click, `use_hand.rs:485`); the leg now aims at the sky before drinking, and failed `use-item`
replies abort the leg (`ports/bhc/tools/e2e.sh`'s `use_held` pattern). `SELFTEST=coffee-ingredient`
flips the carried-effect assertion — `FAIL: SELFTEST coffee-ingredient: the cup carries
invisibility (the real assertion); …` + `EXIT:1` (`e2e-launcher-selftest-coffee-ingredient-0.2.23.log`).
Both logs are copied to `ports/_shared/evidence/actuallyadditions-e2e/` under the same names.
Coffee core (start gate, water, cache, lava/fresh/unpowered differentials) and ferment legs are
green in the same default run. Evidence hygiene: `repin-11cd443/e2e-launcher.log` had reappeared
as a byte-identical duplicate (same sha256 `918ff03e…`, 406 lines, no `EXIT:`) of the preserved
`truncated-e2e-launcher-0.2.21.log`; the duplicate was removed so the strict log gate measures
real exits (`logs=11 ok=11`), as in slice 20.

### Coverage (slice 21)

| Family | State |
|---|---|
| fermented spider eye in slots 3–10 → cup carries invisibility (parsed `custom_data` via the take readout) | **tested** — `(effects minecraft:invisibility 25s amp0)`, eye slot empty after brewing |
| drinking the eye cup (survival, 32-tick use) applies invisibility 25 × 20 ticks | **tested** — `ctl effects` active invisibility, 477 ticks amp 0 at read-back |
| no-ingredient cup carries nothing and drinking it applies nothing | **tested** — `(effects none)`, `ctl effects` active empty |
| ingredient recognition (stone/beans are not ingredients; eye/milk are) | **unit-tested**; in game the eye is accepted by the click into slot 3 |
| merge arithmetic + recipe cap (2 eyes → amp 1; a third is not spent) | **unit-tested** (`ingredient_effects_merge_by_amplifier_and_stop_at_the_recipe_cap`); one eye brewed in game |
| milk consumed, bucket remainder, no effect | **unit-tested** (defect fix above); not brewed in game |
| the other six item recipes (strength/regen/night-vision/fire-resistance/water-breathing/speed) | **unit-tested** as table rows; the eye is the in-game representative (same code path) |
| `milk_tagged` (`c:milk`) | **not carried** — no `c:milk` tag declared; `milk_bucket` covers the bucket |
| cup nutrition/saturation (food 8/5.0) | **not ported** — deviation above; effects + damage are ported |
| cup durability (3 drinks → empty cup), tooltip effect lines | damage write is in `on_use_finish`; the third-drink swap is **unit-adjacent code, not asserted in game** (one drink per cup in the leg); tooltips not ported |
| GUI / screen | **blocked(no-single-player-mod-screen)** — unchanged; `/actuallyadditions take` stands in |
| everything 0.2.22 shipped (coffee core, ferment, empowerer, press, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-review

### Changelog (0.2.23)

> **0.2.23 — the `coffee_ingredient` effect family.** An ingredient in the Coffee Machine's slots
> 3–10 now rides the brewed cup: all eight of the jar's item-keyed recipes (a fermented spider
> eye gives invisibility 25 s, its amplifier rising toward the recipe's cap as more eyes merge),
> stored on the cup's `minecraft:custom_data` in upstream's own shape and applied on drink at
> twenty ticks a second (32-tick use, three drinks to an empty cup); a cup brewed with no
> ingredient carries nothing and applies nothing. Both halves of the gate measured open at pin
> `11cd443` (component write/read-back on the stack; `living_entity_use_item_finish` +
> `LivingRef::add_effect`). Milk is consumed leaving its bucket (upstream's recipe path leaves it
> wholly inert; its older API path consumes it — the port consumes it). Package: 285 entries,
> **280,750 B**, sha256 `35866d1f58a5785f9ae8da015cb70dc8ccb0e7439991ff806e28e5c080489e0a`;
> check and fits exit 0, two builds byte-identical, gate 1/1, e2e `PASS`/`EXIT:0` with
> `SELFTEST=coffee-ingredient` `FAIL`/`EXIT:1`.

## Next slice (0.2.24)

**Family:** the **Oil Generator** — the next machine in this port's recorded remainder
(slice 20's out-of-scope list: *"the remaining machines (Oil Generator, Fluid Collector/Placer,
Lava Factory Controller, XP Solidifier)"*).

- **Gap line** (slice 20, "Out of scope"): *"the remaining machines (Oil Generator, Fluid
  Collector/Placer, Lava Factory Controller, XP Solidifier)"*; slice 21 coverage closes the
  coffee fallback (`coffee_ingredient` now **tested**), so the next fluid machine is the queue head.
- **Gate first:** read `TileEntityOilGenerator` / its block + the jar's oil recipes at `cd9d9c63`
  and confirm the pin's fluid surface for its tank (the ferment slice proved mod fluids insert
  into a mod block's tanks at `11cd443`: `native_fluids.rs:89-98` `game_holds`); stop
  `blocked(<symbol>)` with file:line evidence if its fluid path is closed.
- **In-game assertion that can fail:** place the generator, seed its tank through
  `/actuallyadditions fill` with the jar's fuel fluid, tick, and assert the parsed `/actuallyadditions info`
  line's FE rises by the jar's per-tick rate with the fuel spent; differentials: the same machine
  unseeded and seeded with water stay at their initial FE and spend nothing;
  `SELFTEST=oil-generator` flips the FE-rise assertion to `EXIT:1`. Coffee/ferment legs stay green
  in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), the barrel comparator,
  break-state carries for press/coffee/barrel, Fluid Collector/Placer, Lava Factory Controller,
  XP Solidifier.

## Slice 22 (0.2.24, 2026-12-11) — the Oil Generator

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`api = "0.2"`, `package_format` 6, game 26.3).

- **Family / gap line** (slice 21's `## Next slice (0.2.24)` above): *"the remaining machines
  (Oil Generator, Fluid Collector/Placer, Lava Factory Controller, XP Solidifier)"*.
- **Why it fits `machines`:** a block entity with a fill-only fluid tank, an FE buffer and a
  custom recipe type — the Coal Generator's shape with the Fermenting Barrel's tank. No GUI
  (`blocked(no-single-player-mod-screen)`), no renderer.

### The gate, re-measured at 11cd443 (OPEN — every part)

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| mod-BE tank fill | `game_holds` Mod arm + `fluid_tank_insert` | `pins/horizon-11cd443/crates/horizon-client/src/game/blocks/machines/native_fluids.rs:89-98` (mod tanks "take vanilla's fluids and a mod's own"), `:350-394`; SDK doc `ports/_shared/sdk/11cd443/crates/horizon-mod-vocab/src/host/fluids_energy.rs:56-60` | **open** (ferment proved it in game at 0.2.22) |
| bucket click + declared handler | declared `block_fluids` fill-only tank; bucket empties through the same capability | `src/oil.rs` (`fluids()`, `fill_block`); upstream `BlockOilGenerator.useItemOn` tries `tryUseItemOnTank` first | **open**; the harness drives `/actuallyadditions fill` (the same capability insert) — no oil bucket items are carried, as for the press's oil |
| `/actuallyadditions fill` | existing command + dispatch | `src/support.rs` `run_command` fill arm | **open** (oil arm added) |
| BE tick + redstone gate | `BlockEntityPart` ticks + neighbour signal | coffee/coal-generator routes (`in_place_level` + `has_neighbor_signal`) | **open** |
| energy buffer | `Registrar::block_energy` | press/coffee declarations | **open** |
| parsed info readout | `status_line` dispatch | `src/support.rs` | **open** (oil arm added) |
| comparator | `has_analog_output`/`analog_output` + tick mirror | 0.2.15 precedent | **open** |

No `blocked(<symbol>)` on any part. One upstream restriction the pin cannot express in the
tank declaration: upstream's fill predicate accepts only recipe fluids
(`TileEntityOilGenerator.java:38`, `fluid -> getRecipeForFluid(fluid) != null`), while the
pin's handler accepts any component-less fluid into a fillable tank. The port enforces the
predicate in the tick's recipe match instead (the barrel's `validInput` pattern): a
water-filled generator holds its water and makes nothing.

### Jar derivations (re-derived from the artefact at `cd9d9c63` + the pack jar this slice)

- **Buffer:** `CustomEnergyStorage(50000, 0, OIL_GENERATOR_TRANSFER.get())`
  (`TileEntityOilGenerator.java:37`); the config default is **500** FE a call
  (`CommonConfig.java:55`, range 100..MAX).
- **Tank:** `FluidTank(2 * BUCKET_VOLUME)` = 2,000 mB, fill-only (`drain` always EMPTY).
- **Tick (`serverTick:118-142`):** a burning charge (`currentBurnTime > 0 &&
  currentEnergyProduce > 0`) ticks down and pays `produce` FE (clamped to the buffer) —
  *even under a redstone signal*; otherwise, when not redstone-powered, a recipe matching the
  tank's fluid with `energy < max` and `tank >= fuel.amount` spends the charge amount up
  front and sets `produce = total_energy / burn_time`; otherwise produce/burn/burn_max zero.
  A powered, idle machine is left exactly as it is.
- **Fuels** (`recipe/liquid_fuel/*.json`, 50 mB a charge): canola oil 4,000 FE / 100 ticks =
  **40 FE/t**; refined canola oil 9,600 / 120 = **80 FE/t**; crystallized oil 28,000 / 280 =
  **100 FE/t**; empowered oil 48,000 / 400 = **120 FE/t**.
- **Comparator:** `(int)(energy / max * 15)` (`getComparatorStrength:144-147`) — the Coal
  Generator's formula at this buffer's 50,000.
- **Block:** `defaultPickProps().sound(METAL).randomTicks()`, FACING only; own craft
  `CIC/CAC/CIC` (six `#c:cobblestones`, two iron casings, one canola) — every key this package
  already ships, so the recipe is carried and crafted.
- **Break:** upstream's item keeps the energy and the fluid (its two components); burn and
  produce are sync-only (excluded from `SAVE_BLOCK`).

### TDD — red first, then green

Five pure rules were written against absent behaviour (`evidence/actuallyadditions/repin-11cd443/sdk-test-red-oil.log`, exit 101):

```text
not yet implemented: the liquid-fuel rate: total_energy over burn_time
not yet implemented: clamp a restored oil generator's buffer, burn and tank
not yet implemented: the oil generator tick: burn, load a charge, or zero
test result: FAILED. 119 passed; 5 failed; 0 ignored; 0 measured; 0 filtered out
```

Green afterwards: **126 passed, 0 failed** (119 prior + the four jar rates, the exact-charge
burn, the inert differentials incl. powered-idle vs powered-burning, the buffer clamp, the
restored clamp/comparator, and two glue declaration/readback tests in `src/oil.rs`) —
`sdk-test-0.2.24.log`, `Compiling actuallyadditions v0.2.24`.

### What shipped

- `src/runtime.rs`: `OIL_GENERATOR_CAPACITY`/`MAX_EXTRACT`/`TANK_CAPACITY_MB`, `LiquidFuel`
  (`per_tick`), `OilGenerator` (`tick(powered, recipe)` with upstream's exact branch order),
  `restored_oil_generator`, and the `ComparatorMachine::OilGenerator` variant
  (`floor(energy/50000*15)`).
- `src/oil.rs` (new): the `actuallyadditions:liquid_fuel` recipe type + raw serializer, the
  `crystallized_oil`/`empowered_oil` tank-only fluid keys (canola oil is the press's, refined
  canola oil the barrel's), the block entity type, the fill-only 2,000 mB tank
  (`inputs=[0]`, no drains), the 50,000/0/500 buffer, the decoded fuel table, the tick, the
  saved-state round-trip, the info line, the `/actuallyadditions fill` seeding route, the
  comparator publish, and the item restore clamp.
- `src/lib.rs`/`src/support.rs`: registration, recipe reset, the `status_line` and `fill`
  arms, and the oil arm of the comparator mirror.
- Content (`tools/assemble_content.py`, 15 new files + the pickaxe tag and creative tab): the
  blockstate (furnace template, both `lit` values bound), both models, the two animated
  textures, the loot table (copy_components modifiers removed), the four `liquid_fuel`
  recipes byte for byte, and the Oil Generator's own craft. Re-running assemble changed no
  other carried byte (272 files before, 287 after; the tab and the pickaxe tag are the only
  modified files besides the new ones).
- `tools/check_recipe_keys.py` now checks the liquid_fuel table's fluid ids, charge amounts,
  burn times and total energies (`8 recipe(s), 42 craftable, 0 blocked, 0 failure(s)`).

### Deviations

1. **The fill predicate lives in the tick, not the tank declaration** (gate note above): the
   pin's handler accepts any fluid, so water can sit in the tank — inert, exactly there.
2. **No GUI** (right-click empty hand reads the status; `/info` is the readout; a held bucket
   is left to the engine's capability route, as upstream's `tryUseItemOnTank` is).
3. **No break-state carry:** upstream's broken generator keeps its FE and fuel; this port's
   allowlist still covers only the earlier machines (the press/coffee/barrel precedent). The
   item Part still clamps a restored state if one is ever carried.
4. **No adjacency push:** FE leaves through the real 500-FE extract capability; the coal
   generator's `level_tick_post` push stays coal-only (the press precedent).
5. **No oil bucket items** and no fluid blockstates: the four fuels are declared tank-only
   keys (the press's canola oil precedent); seeding is the fill command / a neighbour.
6. **`lit` is never set** and the smoke random-tick particles are not ported, as for every
   earlier machine (the furnace template's `lit` light would apply if it were).

### Ladder (pin `11cd443`; compiles forwarded, `BUILD_LOCAL` unset except the scoped local steps below)

Scoped local steps (`BUILD_LOCAL=1`), and why: one `cargo fmt` write-back pass (the forwarded
runner's copy cannot format this tree), the package build + `check`/`fits` (delivered bytes
must land in-tree; the local signed `11cd443` channel), the launcher game build (the far box
lacks `libxkbcommon-x11`), and the e2e legs (`--offscreen`). Everything else ran on the
remote runner.

| Step | Result |
|---|---|
| rules (red) | 5 named oil failures, exit 101 — `sdk-test-red-oil.log` |
| `cargo test --offline` | **126 passed, 0 failed** — `sdk-test-0.2.24.log` |
| `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy-0.2.24.log` |
| `cargo fmt --check` | exit 0 — `sdk-fmt-0.2.24.log` |
| `tools/check_recipe_keys.py` | `8 recipe(s), 42 craftable, 0 blocked, 0 failure(s)` — `check-recipe-keys-0.2.24.log` |
| package ×2 (`cargo horizon-mod build`) | **298,406 B**, 301 entries, byte-identical, sha256 `5a6d425a9506b512c79a56dbeef6422610879b5699f7acde41b21ad3fbc905e2` — `sdk-build-0.2.24.log`, `sdk-build-second-0.2.24.log`, `sdk-sha256-0.2.24.txt` |
| `cargo horizon-mod check` | `actuallyadditions 0.2.24 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.24.log` |
| `cargo horizon-mod fits … --build 11cd443…` (local channel) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.24.log` |
| `verify-sdk-package.py actuallyadditions` | **1/1**, exit 0 |
| launcher build (local slot) | `native-11cd443-478d34afb924` (`Compiling actuallyadditions (1 of 1)`, 0.2.24) — `launcher-build-0.2.24.log` |

### In-game transcript (`evidence/actuallyadditions/repin-11cd443/e2e-launcher-0.2.24.log`, 0.2.24)

```text
  mid-burn canola: Oil Generator at 0,100,-24: 3240/50000 FE (comparator 0, burning 19/100 ticks, produce 40 FE/t, tank empty, t=16700)
  mid-burn refined: Oil Generator at 5,100,-24: 6480/50000 FE (comparator 1, burning 39/120 ticks, produce 80 FE/t, tank empty, t=16712)
  parsed produce: canola=40 refined=80
  finished canola: Oil Generator at 0,100,-24: 4000/50000 FE (comparator 1, burning 0/0 ticks, produce 0 FE/t, tank empty, t=17028)
  finished refined: Oil Generator at 5,100,-24: 9600/50000 FE (comparator 2, burning 0/0 ticks, produce 0 FE/t, tank empty, t=17040)
  unseeded: Oil Generator at 10,100,-24: 0/50000 FE (comparator 0, burning 0/0 ticks, produce 0 FE/t, tank empty, t=17052)
  wrong fluid: Oil Generator at 15,100,-24: 0/50000 FE (comparator 0, burning 0/0 ticks, produce 0 FE/t, tank minecraft:water x50mB, t=17064)
  short charge: Oil Generator at 20,100,-24: 0/50000 FE (comparator 0, burning 0/0 ticks, produce 0 FE/t, tank actuallyadditions:canola_oil x49mB, t=17076)
  powered: Oil Generator at 25,100,-24: 0/50000 FE (comparator 0, burning 0/0 ticks, produce 0 FE/t, tank actuallyadditions:canola_oil x50mB, t=17088)
  parsed: canola_fe=4000 canola_tank=empty refined_fe=9600 refined_tank=empty | none_fe=0 none_tank=empty | wrong_fe=0 wrong_tank=minecraft:water x50 | short_fe=0 short_tank=actuallyadditions:canola_oil x49 | powered_fe=0 powered_tank=actuallyadditions:canola_oil x50
```
```text
PASS: … (all earlier phases incl. coffee-ingredient and ferment) …
EXIT:0
```

`SELFTEST=oil-generator` flips the canola FE assertion to "the buffer stays at 0", which the
burned charge makes false — `FAIL: SELFTEST oil-generator: one 50 mB canola charge made
4000 FE (the real assertion); the flipped assertion 'the buffer stays at 0' fails, so the real
one can fail` + `EXIT:1` (`e2e-launcher-selftest-oil-generator-0.2.24.log`). Both logs are
copied to `ports/_shared/evidence/actuallyadditions-e2e/` under the same names.
Coffee/ferment legs are green in the same default run. Two earlier attempts at the default
leg failed before this clean one: the first at this slice's own craft control (coal in the
centre is the Coal Generator's pattern, so it crafted — the control now uses a stick), the
second at the pre-existing reconstructor break-drop assertion under full slot load (the
0.2.21 transient); the delivered logs are the clean re-runs on the same bytes.

### Coverage (slice 22)

| Family | State |
|---|---|
| oil generator block + item, loot, models/textures, creative tab, pickaxe tag | **tested** — `expect_block` reads the block back at six positions; the id is give-able through the package |
| mod-fluid fill through `horizon:fluids` (the gate) | **tested** — `fill` inserts canola and refined canola oil; the mid-burn lines read `produce 40/80 FE/t` |
| 50 mB canola oil → exactly 4,000 FE (40 FE/t × 100 t), fuel spent | **tested** — parsed final FE 4000, tank empty |
| 50 mB refined canola oil → exactly 9,600 FE (80 FE/t × 120 t), fuel spent | **tested** — parsed final FE 9600, tank empty |
| unseeded generator | **tested** — FE 0, tank empty |
| wrong fluid (water in the tank) | **tested** — FE 0, water x50 unspent |
| insufficient fuel (49 mB < one charge) | **tested** — FE 0, canola x49 unspent |
| redstone-powered, idle (seeded) | **tested** — FE 0, canola x50 unspent (upstream starts no charge) |
| a burning charge under redstone | **unit-tested** — keeps paying FE while powered, as upstream's first branch has it |
| crystallized (100 FE/t) / empowered (120 FE/t) oils | **unit-tested** (the rate table); the two in-game charges prove the same code path at two more rates |
| full-buffer clamp + no load into a full buffer, restored clamp | **unit-tested**; no break-state carry in game (deviation above) |
| comparator `floor(energy/50000*15)` | **unit-tested**; the mirror is the 0.2.15 route, not re-staged in game this slice |
| own craft (`CIC/CAC/CIC`) | **tested** — phase L of `tools/craft_check.py`: unlocks, crafts one machine (all nine consumed), a stick centre stays empty |
| GUI / screen | **blocked(no-single-player-mod-screen)** — unchanged |
| `lit` / smoke particles | **not ported** — as for every earlier machine |
| everything 0.2.23 shipped (coffee_ingredient, ferment, coffee core, empowerer, press, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Changelog (0.2.24)

> **0.2.24 — the Oil Generator.** A fill-only 2,000 mB tank and a 50,000 FE buffer that takes
> no inserts and gives 500 FE a call, declared through the pin's fluid and energy capabilities
> (the ferment slice's gate: mod fluids insert into a mod block's tanks at `11cd443`). The
> jar's four `liquid_fuel` recipes are carried and decoded at runtime: a 50 mB charge is spent
> up front and pays its rate a tick — canola oil 40 FE/t for 100 ticks (4,000 FE), refined
> canola oil 80 FE/t for 120 (9,600), crystallized oil 100 FE/t for 280, empowered oil
> 120 FE/t for 400; while redstone-powered it starts no new charge, and a charge already
> burning runs on. Its own craft crafts in a vanilla crafting table, and its comparator reads
> `floor(FE/50000*15)`. Package: 301 entries, **298,406 B**, sha256 `5a6d425a9506b512c79a56dbeef6422610879b5699f7acde41b21ad3fbc905e2`;
> check and fits exit 0, two builds byte-identical, gate 1/1, e2e `PASS`/`EXIT:0` with
> `SELFTEST=oil-generator` `FAIL`/`EXIT:1`.

## Next slice (0.2.25)

**Family:** the **Fluid Collector / Fluid Placer** pair — the next machines in slice 20's
recorded remainder (*"the remaining machines (Oil Generator, Fluid Collector/Placer, Lava
Factory Controller, XP Solidifier)"*, with the Oil Generator now shipped at 0.2.24).

- **Gap line** (slice 20, "Out of scope"): *"the remaining machines (Oil Generator, Fluid
  Collector/Placer, Lava Factory Controller, XP Solidifier)"*.
- **Gate first:** read `TileEntityFluidCollector` / `TileEntityFluidPlacer` and their blocks
  at `cd9d9c63` and confirm the pin's surfaces they need (world fluid read/write around the
  block; the collector's energy buffer and tank, the placer's fluid-to-world placement) at
  `11cd443`; stop `blocked(<symbol>)` with file:line evidence for any absent part rather than
  faking a fluid source/sink.
- **In-game assertion that can fail:** place a collector beside a water source (or the placer
  over an empty cell), seed/charge it through `/actuallyadditions fill`/`charge`, tick, and
  assert the parsed `/actuallyadditions info` line's tank/FE accounting moves by the jar's
  rate with the world fluid spent (resp. placed — read back with `ctl block`); differentials:
  the same machine with no source fluid / an empty tank stays inert;
  `SELFTEST=fluid-collector` (resp. `-placer`) flips the accounting assertion to `EXIT:1`.
  Oil-generator/coffee/ferment legs stay green in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), break-state carries for
  press/coffee/barrel/oil, Lava Factory Controller, XP Solidifier.

## Slice 23 (0.2.25, 2026-12-11) — the Fluid Collector and the Fluid Placer

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (`api = "0.2"`, `package_format` 6, game 26.3).

- **Family / gap line** (slice 22's `## Next slice (0.2.25)` above): *"Fluid Collector / Fluid
  Placer (0.2.25) — gate their world-fluid read/write surfaces at `11cd443` first
  (`blocked(<symbol>)` per absent part), then prove tank/FE accounting through
  `/actuallyadditions info` with an inert differential and `SELFTEST=fluid-collector`."*
- **Why it fits `machines`:** one shared tile class with a fluid tank, a tick and a redstone
  toggle — the Fermenting Barrel's tank shape with a world-fluid write. No GUI
  (`blocked(no-single-player-mod-screen)`), no renderer, no recipe type.
- **The brief's FE premise is not in the artefact.** The pair has no energy buffer and spends
  no FE: `TileEntityFluidCollector extends TileEntityBase` (`TileEntityFluidCollector.java:46`),
  implements no `ISharingEnergyProvider`, and `TileEntityBase.getEnergyStorage` answers null
  (`TileEntityBase.java:241-243`). FE spent per firing is therefore exactly **none**, and no
  `block_energy` is declared. The tank accounting (below) is the whole economy.

### The gate, measured at 11cd443 (OPEN — every part, both machines)

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| world fluid read (source query) | `LevelRef::fluid_state` → `FluidState{source, fluid}` | `crates/horizon-mod-vocab/src/host/levels.rs:694` (`level_fluid_state`), `world/types.rs:145-176` (`source`, `is_source`) | **open** — collector and placer branches both read the faced cell this way |
| world fluid write (remove source / place source) | `LevelRef::set_block` from a block-entity tick | `world/types.rs:1662`; in-tick writes proved by the reconstructor (`support.rs` mining conversion) and `industrialforegoing`'s fluid collector (`fluidcollectornet.rs:210`, air via `host.block_state_id`) | **open** |
| mod-BE tank insert/drain | `Registrar::block_fluids` declaration | press drain-only / oil fill-only precedents proved in game at this pin (`native_fluids.rs` `game_holds`) | **open** (collector outputs-only, placer inputs-only) |
| bucket-click fill/drain | the declared capability itself; the Part claims only the redstone-configurator click | upstream `BlockFluidCollector.useItemOn:63-68` (toggle first, then `FluidUtil.interactWithFluidHandler`); oil precedent | **open**; the harness drives `/actuallyadditions fill` (the same capability insert) |
| redstone gate + pulse | `has_neighbor_signal` + saved previous signal; torch click toggles | reconstructor precedent (`support.rs` `toggle_pulse`, `runtime::Signal`) | **open** |
| parsed info readout | `status_line` dispatch + `fill` dispatch | `src/support.rs` | **open** (both fluid arms added) |
| comparator | `has_analog_output`/`analog_output` + tick mirror | 0.2.15/oil precedent; formula `TileEntityFluidCollector.java:163-167` | **open** |
| replaceable test | `host.block_states().replaceable(state)` | `block/block_states.rs:120-123` (`BlockState.canBeReplaced`) | **open** |
| ultra-warm evaporation | `LevelDimensionType.water_evaporates` + `fluid_in_tag("minecraft:water")` | `world/dimension.rs` (`water_evaporates` field) | **open** (pure-tested; the overworld leg proves the placed branch) |

No `blocked(<symbol>)` on any part. Two pin spellings differ from upstream's calls and are
recorded as deviations below: the placer's world form is found by block id (the pin's
`fluid_legacy_block` answers a numeric `BlockStateId` no writable `BlockState` can be built
from), and the replaceable test reads the faced cell's live state where upstream reads the
block's default state.

### Jar derivations (re-derived from the artefact at `cd9d9c63` + the pack jar this slice)

- **Ids:** `actuallyadditions:fluid_collector` / `actuallyadditions:fluid_placer`
  (`ActuallyBlocks.java:87-90`), one block class (`BlockFluidCollector`, `isPlacer` selecting
  the tile), `FullyDirectionalBlock` (six `facing` values). `defaultPickProps()` =
  stone-copied, strength 1.5/10, stone sound (`ActuallyBlocks.java:283-286`).
- **Tank:** `AATank(8 * FluidType.BUCKET_VOLUME)` = **8,000 mB**, one tank shared to all
  faces (`TileEntityFluidCollector.java:49,170-172`). External rules by variant: the
  collector's `fill` answers 0 and the placer's `drain` answers EMPTY (`:50-75`);
  `fillInternal`/`drainInternal` (`AATank.java:18-25`) bypass both inside `doWork`.
- **Cycle:** `serverTick:205-216` — unpowered and not pulse-mode, `currentTime` reloads to
  **15** and counts down; the firing lands on the 16th tick. Powered: frozen. Pulse mode:
  only `activateOnPulse` on a rising edge (`:94-97`, `isRedstoneToggle() = true` at `:89-92`).
- **Work (`doWork:100-161`),** against `pos.relative(facing)` (`WorldUtil.java:238-240` —
  the facing itself):
  - a **full cauldron** first, either machine: water (`Blocks.WATER_CAULDRON` full) or lava,
    1,000 mB into the tank by `fillInternal`, cauldron emptied — the branch runs before the
    placer split, so a placer drains a cauldron too (kept as written, see Deviations);
  - **collector:** remaining capacity ≥ 1,000 mB and the faced block a `LiquidBlock` whose
    fluid state `isSource()` → 1,000 mB of that fluid in, the cell becomes air (`:129-135`).
    Flowing fluid is never taken; the source block is destroyed, so no infinite-water
    duplication at the cell beyond what neighbouring flow later refills;
  - **placer:** tank ≥ 1,000 mB, faced block replaceable by its default state and its fluid
    state not a source → drain 1,000 mB and place the fluid's source block; in an ultra-warm
    dimension water hisses away instead, still spent (`:136-160`).
- **Comparator:** `(int)(tank / capacity * 15)` = `floor(mb / 8000 * 15)` (`:163-167`).
- **Own crafts:** `BFB` / `BPB` over `actuallyadditions:breaker` / `actuallyadditions:placer`
  (jar `recipe/fluid_collector.json`, `recipe/fluid_placer.json`) — the Auto-Breaker /
  Auto-Placer blocks this package does not ship, so both crafts are **not carried** (the
  Double Crusher/Powered Furnace precedent); loot tables copy `actuallyadditions:fluid` +
  `pulse_mode` components, stripped like every earlier machine's.
- **Sharing:** the collector implements `ISharingFluidHandler` (`doesShareFluid = !isPlacer`,
  all sides, tank/6 a tick, `:230-242`); the placer does not share. Recorded below.

### TDD — red first, then green

Six pure rules were written against absent behaviour (`todo!()` bodies;
`evidence/actuallyadditions/repin-11cd443/sdk-test-red-fluid.log`, exit 101):

```text
not yet implemented: the collector takes a source bucket
not yet implemented: the fluid machine tick: cycle, freeze and pulse edge
not yet implemented: the placer spends a bucket into the world
not yet implemented: clamp a restored fluid machine
not yet implemented: either machine takes a full cauldron
test result: FAILED. 126 passed; 6 failed; 0 ignored; 0 measured; 0 filtered out
```

Green afterwards: **134 passed, 0 failed** (126 prior + six pure fluid rules + two glue
declaration/readback tests in `src/fluid.rs`) — `sdk-test-0.2.25.log`,
`Compiling actuallyadditions v0.2.25`.

### What shipped

- `src/runtime.rs`: `FLUID_TANK_CAPACITY_MB` (8,000) / `FLUID_WORK_MB` (1,000) /
  `FLUID_CYCLE_TICKS` (15), `FluidMachine` (`tick` with upstream's exact cycle/freeze/pulse
  order, `tank_accepts`, `collect_source`, `collect_cauldron`, `place_outcome`/`place`),
  `FluidPlace`, `restored_fluid_machine`, and the `ComparatorMachine::FluidCollector` /
  `FluidPlacer` variants (`floor(mb/8000*15)`).
- `src/fluid.rs` (new): both block entity types and Parts, the collector's drain-only and
  the placer's fill-only 8,000 mB tanks (no inputs/outputs crossed, **no energy buffer**),
  the faced-cell `doWork` (cauldron → source collect → place/evaporate), the saved-state
  round-trip (`cycle`/`pulse`/`redstone` ints + the `fluids` list), the info line, the
  `/actuallyadditions fill` seeding route, the torch toggle, the comparator mirror, and the
  item restore clamps.
- `src/lib.rs`/`src/support.rs`: registration, the `status_line` and `fill` arms, and the
  fluid arms of the comparator mirror.
- Content (`tools/assemble_content.py`, 14 new files + the pickaxe tag and creative tab):
  both blockstates (jar facing models, carried byte for byte), both block/item models, the
  front/side textures, the loot tables (copy_components stripped), and `end_rod`-template
  declarations with upstream's pick props and full-cube shapes. Re-running assemble changed
  no other carried byte (287 files before, 301 after; the tab and the pickaxe tag are the
  only modified files besides the new ones). Own crafts not carried (above).

### Deviations

1. **No FE, by the artefact.** The brief's "FE spent exact" has no referent: upstream
   declares no energy storage on either machine, so none is declared here and the info line
   carries no FE field. FE spent per firing is exactly none, proved by the absence of a
   buffer in the declaration the game accepted.
2. **The placer's world form is the fluid id as a block id.** `minecraft:water` and
   `minecraft:lava` are their own source blocks, so the common case is exact; a tank-only
   fluid (this package's oils) or a foreign fluid whose world block carries another id
   places nothing and keeps its fluid, where upstream asks `createLegacyBlock`. The pin's
   `legacy_block` answers a numeric state id with no conversion to a writable `BlockState`.
3. **Replaceable reads the live state**, where upstream reads the faced block's default
   state (`blockToBreak.defaultBlockState().canBeReplaced()`). The two differ only for
   blocks whose replaceability varies by state (e.g. a tall plant's upper half).
4. **The collector's liquid-block test is the `level` property.** Upstream requires a
   `LiquidBlock`; the pin's spelling used here is a source fluid state on a block carrying
   `level` — a waterlogged block's source is refused, as upstream's block test refuses it,
   and a mod fluid block with a `level` property is collected the same way.
5. **The cauldron branch runs for the placer too**, as written upstream (`fillInternal`
   bypasses the placer's drain-only-outside rule): a placer facing a full cauldron fills
   instead of placing. Kept faithful; recorded because it reads like a defect.
6. **No cauldron/place/evaporation sounds or particles** (upstream's bucket sounds and smoke
   are cosmetic writes this port does not make, as for earlier machines).
7. **No GUI** (right-click torch toggles, an empty hand reads the status, a held bucket is
   left to the engine's capability route; `/info` is the readout).
8. **No break-state carry:** upstream's broken machine keeps its fluid and pulse mode on its
   components; this port's allowlist still covers only the earlier machines (the
   press/coffee/barrel/oil precedent). The item Parts still clamp a restored state.
9. **No neighbour fluid sharing:** upstream's collector shares tank/6 a tick to fluid
   neighbours (`ISharingFluidHandler`); here a neighbour drains through the declared
   capability at its own pace (the press precedent). The placer never shared upstream either.
10. **Own crafts not carried** (`blocked(breaker_block_not_shipped)` /
    `blocked(placer_block_not_shipped)` in substance): `actuallyadditions:breaker` and
    `actuallyadditions:placer` are blocks this package does not declare, so both recipes
    would be registered-but-uncraftable dead data.

### Ladder (pin `11cd443`; compiles forwarded, `BUILD_LOCAL` unset except the scoped local steps below)

Scoped local steps (`BUILD_LOCAL=1`), and why: one `cargo fmt` write-back pass (the forwarded
runner's copy cannot format this tree), `tools/assemble_content.py` + `stamp_license.py`
(content writes land in-tree), the package build + `check`/`fits` (delivered bytes must land
in-tree; the local signed `11cd443` channel), the launcher game build (the far box lacks
`libxkbcommon-x11`), and the e2e legs (`--offscreen`). Everything else ran on the remote runner.

| Step | Result |
|---|---|
| rules (red) | 6 named fluid failures, exit 101 — `sdk-test-red-fluid.log` |
| `cargo test --offline` | **134 passed, 0 failed** — `sdk-test-0.2.25.log` |
| `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy-0.2.25.log` |
| `cargo fmt --check` | exit 0 — `sdk-fmt-0.2.25.log` |
| `tools/check_recipe_keys.py` | exit 0 — `check-recipe-keys-0.2.25.log` |
| package ×2 (`cargo horizon-mod build`) | **318,644 B**, 318 entries, byte-identical, sha256 `ab6294226939cf058fc911041b1af929a26fb5e0f7fd253cc8e75143fbbab87e` — `sdk-build-0.2.25.log`, `sdk-build-second-0.2.25.log`, `sdk-sha256-0.2.25.txt` (the first build at 318,548 B preceded the tick fix below; the delivered bytes are this rebuild) |
| `cargo horizon-mod check` | `actuallyadditions 0.2.25 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.25.log` |
| `cargo horizon-mod fits … --build 11cd443…` (local channel) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.25.log` |
| `verify-sdk-package.py actuallyadditions` | **1/1**, exit 0 (134-test log refreshed into `evidence/actuallyadditions/sdk-test.log`, which the gate prefers over the versioned name) |
| gates | `check-slice.py actuallyadditions --strict` exit 0; `check-e2e-logs.py actuallyadditions --strict` exit 0 (15 logs; the stale 406-line no-EXIT duplicate `repin-11cd443/e2e-launcher.log`, sha256 `918ff03e…` identical to the preserved `truncated-e2e-launcher-0.2.21.log`, was removed as in slices 20–22); `check-e2e-logs.py actuallyadditions-e2e --strict` exit 0 (33 logs) |

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.25.log`, 0.2.25)

```text
  placer fill: filled actuallyadditions:fluid_placer at 25,100,-25: 1000 mB of minecraft:water; Fluid Placer at 25,100,-25: tank minecraft:water x1000mB/8000mB (comparator 1, cycle 10/15, mode Deactivation, t=16870)
  collector fill (drain-only tank): filled actuallyadditions:fluid_collector at 0,100,-25: 0 mB of minecraft:water; Fluid Collector at 0,100,-25: tank minecraft:water x1000mB/8000mB (comparator 1, cycle 4/15, mode Deactivation, t=16882)
  collector over a source: Fluid Collector at 0,100,-25: tank minecraft:water x1000mB/8000mB (comparator 1, cycle 6/15, mode Deactivation, t=16976)
  collector over air: Fluid Collector at 5,100,-25: tank empty/8000mB (comparator 0, cycle 12/15, mode Deactivation, t=16988)
  collector over flowing water: Fluid Collector at 10,100,-25: tank empty/8000mB (comparator 0, cycle 5/15, mode Deactivation, t=17013)
  powered collector: Fluid Collector at 15,100,-25: tank empty/8000mB (comparator 0, cycle 0/15, mode Deactivation, t=17025)
  collector over a cauldron: Fluid Collector at 20,100,-25: tank minecraft:water x1000mB/8000mB (comparator 1, cycle 1/15, mode Deactivation, t=17037)
  seeded placer: Fluid Placer at 25,100,-25: tank empty/8000mB (comparator 0, cycle 7/15, mode Deactivation, t=17049)
  empty placer: Fluid Placer at 30,100,-25: tank empty/8000mB (comparator 0, cycle 13/15, mode Deactivation, t=17061)
  parsed: source_tank=minecraft:water x1000 source_cell=minecraft:air | dry_tank=empty | flow_tank=empty flow_cell=minecraft:water[level=1] | powered_tank=empty powered_cell=minecraft:water[level=0] | cauldron_tank=minecraft:water x1000 cauldron_cell=minecraft:cauldron | placer_tank=empty placer_cell=minecraft:water[level=0] empty_tank=empty empty_cell=minecraft:air
```

Exact accounting: one source block → exactly one 1,000 mB bucket in the tank and air in the
cell; one full cauldron → exactly one bucket, the cauldron standing empty; one seeded
bucket spent placing a `minecraft:water[level=0]` source. Both machines declare no FE
buffer (the gate table above), so FE spent is exactly none at every firing. The collector's
drain-only tank refused the harness fill with `0 mB` inserted; the placer's fill-only tank
took the seeded 1,000 mB through the same capability a bucket empty uses.

`SELFTEST=fluid-collector` flips the collector tank assertion to "the tank stays empty",
which the collected bucket makes false — `FAIL: SELFTEST fluid-collector: the collector took
one 1000 mB bucket from the source (the real assertion); …` + `EXIT:1`
(`e2e-launcher-selftest-fluid-collector-0.2.25.log`). Both logs are in
`ports/_shared/evidence/actuallyadditions-e2e/`. Oil/coffee/ferment and all earlier legs are
green in the same default run.

### Harness and tick findings measured while getting there

1. **A quiet tick must still persist the countdown.** The first build answered
   `BlockEntityTickReply::Unchanged` on every non-firing tick (only the firing tick reported
   a change), so each tick re-read `cycle 0` and the machine never fired — every readout
   showed `cycle 0/15`. `tick_fluid` now reports `state != before`, which is true whenever
   the cycle or the remembered signal moved. The first e2e attempt proved the shape
   (`tank empty` + `cycle 0/15` at t≈17166 after 80+ ticks); the rebuild fired on schedule.
2. **Setblock commands take longer than a 16-tick cycle.** The rig's placement-time reads
   found source and cauldron cells already collected, and a redstone block placed after its
   collector had already fired once. The redstone block now lands before the machines, and
   placement-time cell reads are logged diagnostics; the end-state assertions are the proof.
3. **Unsupported flowing water dries.** `water[level=3]` set into a sealed cell read as air
   within ticks (its fluid tick recomputes it from neighbours and finds no feed); the
   differential cell is now fed by a source behind it and reads `minecraft:water[level=1]`
   at the end, tank still empty.

### Coverage (slice 23)

| Family | State |
|---|---|
| fluid collector/placer blocks + items, loot, models/textures, creative tab, pickaxe tag | **tested** — `expect_block` reads both blocks back at seven positions with `facing=east`; the ids are give-able through the package |
| collector takes a source block whole for exactly 1,000 mB, cell becomes air | **tested** — parsed tank `minecraft:water x1000`, source cell `minecraft:air` |
| collector drains a full water cauldron for 1,000 mB, cauldron stands empty | **tested** — parsed tank `minecraft:water x1000`, cell `minecraft:cauldron` |
| placer spends 1,000 mB placing a water source in the faced cell | **tested** — parsed tank empty, `ctl block` reads `minecraft:water[level=0]` at the target |
| placer seeds through `horizon:fluids` (the gate) | **tested** — the fill reply inserts exactly 1,000 mB; the collector's drain-only tank refuses the same fill with 0 mB |
| inert differentials: facing air, facing flowing water, empty placer tank, redstone-powered collector (cycle frozen, source untouched) | **tested** |
| FE accounting | **tested by absence** — neither machine declares an energy buffer (upstream declares none); FE spent per firing is exactly none |
| lava source collect / lava place, cauldron wrong-fluid and full-tank refusals, placer at a source cell or a solid cell, evaporation branch, pulse firing in game | **unit-tested** (pure rules); the in-game legs prove the same code paths at water |
| pulse toggle (torch click) in game | **not staged in game** — pure-tested; the toggle is the reconstructor's proven click route (`support::toggle_pulse` shape) |
| own crafts (`BFB` / `BPB`) | **not carried** — `blocked(breaker/placer blocks not shipped)`; the recipes would be dead data |
| break-state carry (fluid + pulse mode on the item) | **not ported** — deviation 8 above; the item Parts clamp a restored state (unit-tested via `restored_fluid_machine`) |
| neighbour fluid sharing (collector) | **not ported** — deviation 9; neighbours drain through the capability |
| GUI / screen | **blocked(no-single-player-mod-screen)** — unchanged |
| comparator `floor(mb/8000*15)` | **unit-tested**; the mirror is the 0.2.15/oil route, not re-staged in game this slice |
| everything 0.2.24 shipped (oil, coffee, ferment, empowerer, press, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Changelog (0.2.25)

> **0.2.25 — the Fluid Collector and the Fluid Placer.** One shared tile class: a single
> 8,000 mB tank (drain-only on the collector, fill-only on the placer, declared through the
> pin's fluid capability) and a 15-tick cycle that fires against the faced cell — the
> collector takes a source block whole for 1,000 mB (the cell becomes air) or drains a full
> cauldron either machine faces, the placer spends 1,000 mB placing a source block back; a
> neighbour signal freezes the cycle, pulse mode fires once per rising edge, and the
> comparator reads `floor(tank/8000*15)`. Neither machine declares an FE buffer upstream, so
> none is declared here. Their own crafts wait on the Auto-Breaker/Auto-Placer blocks this
> package does not ship, so they are not carried. Package: 318 entries, **318,644 B**,
> sha256 `ab6294226939cf058fc911041b1af929a26fb5e0f7fd253cc8e75143fbbab87e`; check and fits
> exit 0, two builds byte-identical, gate 1/1, e2e `PASS`/`EXIT:0` with
> `SELFTEST=fluid-collector` `FAIL`/`EXIT:1`.

## Next slice (0.2.26)

**Family:** the **Lava Factory Controller** — the next machine in slice 20's recorded
remainder (*"the remaining machines (Oil Generator, Fluid Collector/Placer, Lava Factory
Controller, XP Solidifier)"*, with the Oil Generator at 0.2.24 and the fluid pair at 0.2.25).

- **Gap line** (slice 20, "Out of scope"): *"the remaining machines (Oil Generator, Fluid
  Collector/Placer, Lava Factory Controller, XP Solidifier)"*.
- **Gate first:** read `TileEntityLavaFactoryController` and its block at `cd9d9c63` and
  confirm the pin's surfaces it needs at `11cd443` (its tank/FE/cycle shape, any world-fluid
  or item-entity surface beyond this port's proven tank+capability routes); stop
  `blocked(<symbol>)` with file:line evidence for any absent part rather than faking it.
  The fluid machines this slice shipped proved the world-fluid read/write route
  (`level.fluid_state` + `LevelRef::set_block` from a tick) if the factory manipulates
  placed fluids.
- **In-game assertion that can fail:** place the controller, seed its tank/FE through
  `/actuallyadditions fill`/`charge` with the jar's inputs, tick, and assert the parsed
  `/actuallyadditions info` line's tank/FE accounting moves by the jar's rates; differentials:
  the same machine unseeded / wrong-fluid / redstone-gated stays inert;
  `SELFTEST=lava-factory` flips the accounting assertion to `EXIT:1`. Fluid-pair/oil/coffee/
  ferment legs stay green in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), break-state carries for
  press/coffee/barrel/oil/fluid pair, XP Solidifier, the Auto-Breaker/Auto-Placer blocks
  (which would unblock the fluid pair's own crafts).

## Slice 24 (0.2.26, 2026-12-12) — the Lava Factory Controller

**Family / gap line** (slice 23's `## Next slice (0.2.26)` above): the Lava Factory Controller,
gating its tank/FE/cycle surfaces at `11cd443` first. The artefact answers the brief's premise
directly: **there is no tank** — the controller is FE-only (`TileEntityLavaFactoryController` at
`cd9d9c63` has one `CustomEnergyStorage(300000, 2000, 0)`, no slots; re-derived this slice from
the upstream clone at `ports/_shared/upstream/actuallyadditions/.../TileEntityLavaFactoryController.java:31-32,63-78,86-102`).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Report:
`var/migration/slice-actuallyadditions-lavafactory.md`.

### Gate verdicts (pin 11cd443) — every part OPEN, no blocked(symbol)

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| FE buffer insert | `Registrar::block_energy` (`horizon-mod-vocab/src/parts/default_capabilities.rs:40`) | oil/reconstructor precedents at this pin | **open** |
| block-read shape scan | `LevelRef::block` (fluid machines) | `src/fluid.rs` precedents | **open** |
| lava write from a tick | `LevelRef::set_block` + `host.block_state_id` (`host/block_states.rs:25`) | fluid placer precedent | **open** |
| BE tick | `BlockEntityPart::block_entity_tick` | every machine here | **open** |
| parsed info readout | `status_line` arm + `lavafactory::line` | `src/support.rs`, `src/lavafactory.rs` | **open** |
| tank | — | upstream declares none (`:32` is the only storage) | **open as absent-by-design** |
| redstone gate | — | `TileEntityLavaFactoryController` overrides neither `isRedstoneToggle` nor `getComparatorStrength`; `TileEntityBase.java:139,249` defaults (false / 0) | **open as absent-by-design**: no gate declared, comparator reads 0 |
| `charge` harness seeding | `charge_block` allowlist arm | `src/support.rs` | **open** |

### Behaviour (from the artefact)

| Item | Upstream | This port |
|---|---|---|
| buffer | `CustomEnergyStorage(300000, 2000, 0)` (`:32`) | `block_energy` 300,000 capacity, 2,000/call insert, 0 extract, all faces (`src/lavafactory.rs::battery`) |
| shape | four `lava_factory_casing` at `(±1,+1,0)`, `(0,+1,±1)`; cell above lava → `HAS_LAVA`, empty → `HAS_AIR`, else `NOT_MULTI` (`:86-102`) | `runtime::factory_shape` + `lavafactory::shape_at` (air ids `minecraft:air`/`cave_air`/`void_air` = empty) |
| cycle | while `energy >= 150000` (`ENERGY_USE`, `:31`) and shape is `HAS_AIR`, `currentWorkTime++`; at 200 (`:71`) set lava above, extract 150,000; anything else zeroes the counter (`:69-78`) | `runtime::LavaFactory::tick` (spend-then-place order swapped, unobservable) |
| tank / slots / redstone / comparator | none / none / base-false / base 0 | none declared; `info` line prints `comparator 0` and the shape word |
| saved state | FE saved (`writeSyncableNBT`); `WorkTime` is sync-only, **not** in the save (`:44-53`) | **deviation**: `work` rides the saved compound too (like the reconstructor's persisted cycle), so a reload resumes the counter |
| break carry | no loot component copy in the jar's table | **not ported** (as press/coffee/barrel/oil/fluid): the drop allowlist in `support::on_block_drops` does not cover the controller; the item Part still clamps a restored state (unit-tested) |
| own crafts | controller + casing key on crystals/coils this package does not ship | **not carried** (dead data), recorded here |

### TDD

- RED: `sdk-test-red-lavafactory.log`, exit 101, **134 passed / 4 failed** — named `todo!()`
  failures for the shape, the tick (×2) and the restored clamp.
- GREEN: **140 passed, 0 failed** (134 + 4 `runtime::` lava rules + 2 `src/lavafactory.rs`
  glue tests), `Compiling actuallyadditions v0.2.26` — `sdk-test-0.2.26.log`.
  Clippy `-D warnings` exit 0; `cargo fmt --check` exit 0; recipe-keys exit 0
  (`8 recipe(s), 42 craftable, 0 blocked, 0 failure(s)`).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.26.log`, 0.2.26)

```
  charged: Lava Factory Controller at 0,100,-26: 150000/300000 FE (comparator 0, work 48/200, shape HasAir, t=19642)
  after cycle 1: Lava Factory Controller at 0,100,-26: 0/300000 FE (comparator 0, work 0/200, shape HasLava, t=20072)
  cell above: minecraft:lava[level=0]
  after cycle 2: Lava Factory Controller at 0,100,-26: 0/300000 FE (comparator 0, work 0/200, shape HasLava, t=20702)
  incomplete rig: Lava Factory Controller at 6,100,-26: 150000/300000 FE (comparator 0, work 0/200, shape Incomplete, t=20910)
  underpowered rig: Lava Factory Controller at 12,100,-26: 149000/300000 FE (comparator 0, work 0/200, shape HasAir, t=21114)
  lava-capped rig: Lava Factory Controller at 18,100,-26: 150000/300000 FE (comparator 0, work 0/200, shape HasLava, t=21318)
  parsed: cycle_fe=0 cycle_cell=minecraft:lava[level=0] | inc_fe=150000 inc_work=0 inc_shape=Incomplete inc_cell=minecraft:air | low_fe=149000 low_work=0 low_shape=HasAir low_cell=minecraft:air | full_fe=150000 full_work=0 full_shape=HasLava full_cell=minecraft:lava[level=0]
```

Exact accounting: two cycles each spent **exactly 150,000 FE** for one lava block
(`150000 → 0`, cell `minecraft:lava[level=0]`, work reset to 0). Banking without spending is
proven by the charged snapshot itself (`work 48/200`, FE still 150,000; the dedicated
mid-cycle poll missed its window under load and skipped with a printed note — see harness
facts). Inert differentials kept every FE, banked no work and made no lava: three-casing rig
(`Incomplete`), 149,000 FE rig (`HasAir`, work 0), lava-capped rig (`HasLava`). Counterfactual
`SELFTEST=lava-factory`: `FAIL` + `EXIT:1`
(`e2e-launcher-selftest-lava-factory-0.2.26.log`). Fluid-pair/oil/coffee/ferment legs green in
the same default run; the unmodded control still refuses the ids.

### Harness facts measured while getting there

1. **A fixed mid-cycle wait races the 200-tick firing under load.** First attempt: charged
   snapshot showed `work 48` at t=19632; the fixed `wait 100` read landed at t=19938 with the
   machine legitimately fired (FE 0, `HasLava`) — the leg reported a false "fired early". The
   machine was right; the read was late. The mid-cycle check is now game-time sound: poll for a
   banked snapshot (parsed from the single newest chat line via `lava_line_of`), read the cell,
   snapshot again, and assert only when `work1 + (t2 − t1) < 200` with a fresh `t2 > t1`.
2. **`info` NO-INFO blobs poison greedy line parsers.** Under load the poll budget expires and
   `info` returns `NO-INFO {chat:[…]}` with several replies newest-first; greedy `sed` over the
   blob picks stale matches (measured twice: a false pass and a false fail). `lava_line_of X Z`
   extracts the newest line for one position (strips the `NO-INFO ` prefix before `jq`, falls
   back to an unanchored extraction) and every lava-leg read now goes through it.
3. **The guard's idle deadline fires during output-suppressed polls under campaign load.** One
   attempt was killed at 900 s idle inside the coffee leg's `charge` polls (output redirected,
   ~1,000 game ticks between two quick `ctl` calls under concurrent e2e legs). This slice's
   legs ran with `E2E_IDLE_TIMEOUT=3600 E2E_LEG_TIMEOUT=14400` for those invocations only.
4. **A forwarded e2e cannot resolve the locally exported launcher game.** `build-slot.sh e2e`
   forwards, but `run-leg-0.2.26.sh` resolves `GAME` through `launcher-game.sh env` (a local
   `~/.cache/horizon-e2e` export the remote runner does not have — measured: `no exported game
   for actuallyadditions`). Scoped-local steps this slice: assemble/stamp (python, verified
   byte-identical), package+check+fits (signed local SDK channel), launcher build, e2e legs.
   The unit/clippy/fmt ladder ran forwarded (`BUILD_LOCAL` unset).

### Ladder (0.2.26, slot `W24-actuallyadditions`, `CARGO_INCREMENTAL=0`)

| Step | Result |
|---|---|
| tests (forwarded) | **140 passed, 0 failed** — `sdk-test-0.2.26.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.26.log` |
| format (forwarded) | `cargo fmt --check` exit 0 — `sdk-fmt-0.2.26.log` |
| recipe keys | exit 0, `8 recipe(s), 42 craftable, 0 blocked` — `check-recipe-keys-0.2.26.log` |
| package ×2 (scoped local) | **332,306 B**, 333 entries, byte-identical — `sdk-build{,-second}-0.2.26.log` |
| check (scoped local) | `actuallyadditions 0.2.26 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.26.log` |
| fits (scoped local) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.26.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game `native-11cd443-81f17124aed2`) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.26.log` |
| counterfactual | `SELFTEST=lava-factory` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-lava-factory-0.2.26.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 (17 logs; the stale
  `repin-11cd443/e2e-launcher.log` duplicate, sha256 `918ff03e…` identical to the preserved
  truncated copy, removed again) and `actuallyadditions-e2e --strict` exit 0 (35 logs) |

Artifact: `actuallyadditions.hmod`, **332,306 B**, sha256
`48cf9d6fb379e9901c4801d949ec348877a53c26af91a1246fad160dfca93a9e`, **333 entries** (0.2.25:
318), no `Cargo.lock` packed (R9).

### Coverage (slice 24)

| Family | State |
|---|---|
| controller + casing blocks/items, loot, models/textures, creative tab, pickaxe tag | **tested** — `expect_block` reads both blocks back at six positions; ids refused on the unmodded control |
| 300,000 FE buffer (2,000/call in, 0 out) through the real energy capability | **tested** — `charge` brings it to exactly 150,000; the declaration is unit-tested (`battery()`) |
| 200-tick cycle spends exactly 150,000 FE, sets `minecraft:lava[level=0]` above, resets work | **tested** — two full cycles in game (parsed `info` lines above); exact tick-by-tick rule unit-tested |
| banking without spending | **tested** — charged snapshot `work 48/200` at full FE; dedicated mid-cycle poll skipped under load with a printed note (harness fact 1) |
| incomplete shape (3 casings) inert | **tested** — FE kept, work 0, shape `Incomplete`, cell air |
| underpowered (149,000 FE) inert | **tested** — FE kept, work 0, shape `HasAir`, cell air |
| lava already above inert | **tested** — FE kept, work 0, shape `HasLava`, preset lava unchanged |
| cell above neither air nor lava (solid/water) | **unit-tested** (`FactoryAbove::Other` → `Incomplete`); not staged in game |
| tank | **absent upstream** — none declared, none ported (gate table) |
| redstone gate / comparator | **absent upstream** (base defaults false/0) — `info` prints `comparator 0`; no analog hook declared |
| own crafts (controller, casing) | **not carried** — key on crystals/coils this package does not ship |
| break-state carry | **not ported** — deviation recorded; restored-clamp unit-tested |
| work counter across relaunch | **deviation** — persisted here, sync-only upstream (recorded above) |
| GUI / screen | **blocked(no-single-player-mod-screen)** — unchanged |
| everything 0.2.25 shipped (fluid pair, oil, coffee, ferment, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Changelog (0.2.26)

> **0.2.26 — the Lava Factory Controller.** A 300,000 FE buffer (2,000 FE a call in, none out)
> and no tank: with four Lava Factory Casings around the cell above it and that cell empty,
> 200 ticks in which the buffer holds at least 150,000 FE spend exactly 150,000 FE and set one
> lava block above the controller; a missing casing, lava already above or a smaller buffer
> zeroes its work counter and spends nothing. Upstream has no redstone mode and the base
> comparator 0 here, so neither is declared (the `/actuallyadditions info` line reads FE, work
> and the shape verdict). Its own craft and the casing's craft need crystals and coils this
> package does not ship, so they are not carried. Package: 333 entries, **332,306 B**, sha256
> `48cf9d6f…a9e`; check and fits exit 0, two builds byte-identical, gate 1/1, e2e `PASS`/`EXIT:0`
> with `SELFTEST=lava-factory` `FAIL`/`EXIT:1`.

## Next slice (0.2.27)

**Family:** the **XP Solidifier** (`actuallyadditions:xp_solidifier`) — the last machine in
slice 20's recorded remainder (*"the remaining machines (Oil Generator, Fluid Collector/Placer,
Lava Factory Controller, XP Solidifier)"*, with the first three now shipped at 0.2.24–0.2.26).

- **Gap line** (slice 20, "Out of scope"): *"the remaining machines (… XP Solidifier)"*.
- **Why it fits `machines`:** one block entity with two slots (solidified-XP output, melt input),
  no recipe type of its own; upstream `TileEntityXPSolidifier.serverTick` (`:137-190`) absorbs
  experience orbs in a ±5 AABB while not redstone-powered, banks them (`singlePointAmount`)
  into whole `solidified_experience` items at `ItemSolidifiedExperience.SOLID_XP_AMOUNT` per
  item, and melts slot-1 items back (`IButtonReactor` — gate its button surface first). No FE
  storage on the tile itself (`TileEntityInventoryBase`); confirm energy absence in the gate.
- **Gate first:** read `TileEntityXPSolidifier` + `ItemSolidifiedExperience` at `cd9d9c63`;
  surfaces to confirm at the pin: entity enumeration in a box (`LevelRef::entities_in`, proven
  by the reconstructor's item half) including **experience orbs** (`ctl entities` kind/filter
  and the host's orb read/discard route — `blocked(<symbol>)` if orbs are not enumerable or
  removable), `has_neighbor_signal` for the powered stop, and the xp-item count/component shape.
- **In-game assertion that can fail:** place the solidifier, summon an experience orb worth at
  least one `SOLID_XP_AMOUNT` inside the ±5 box (and a differential orb outside it),
  tick, and assert through `/actuallyadditions info` + `take` that the orb is gone, one
  `solidified_experience` is banked/output and the outside orb survives; powered differential:
  a redstone block beside the machine keeps both orbs; melt leg: feed one solidified item in
  slot 1 and assert the banked amount rises. `SELFTEST=xp-solidifier` flips the absorption
  assertion to `EXIT:1`. Lava-factory/fluid/oil/coffee/ferment legs stay green in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), the Auto-Breaker/
  Auto-Placer blocks (which would unblock the fluid pair's own crafts), break-state carries.

## Slice 25 (0.2.27, 2026-12-12) — the XP Solidifier

**Family / gap line** (slice 24's `## Next slice (0.2.27)` above): the XP Solidifier,
gating its orb-enumeration/removal and slot surfaces at `11cd443` first. The jar
inventory (15 entries: blockstate, block/item models, side/top textures, GUI texture,
item texture, loot table, craft, five classes) and the upstream sources at `cd9d9c63`
(`TileEntityXPSolidifier.java:137-190`, `ItemSolidifiedExperience.java:26,33-58`,
`BlockXPSolidifier.java:29`) were read before any code; the gate log is
`evidence/actuallyadditions/repin-11cd443/gate-xpsolidifier-0.2.27.log`.

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Report:
`var/migration/slice-actuallyadditions-xpsolidifier.md`.

### Gate verdicts (pin 11cd443) — every core part OPEN, no blocked(symbol)

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| orb enumeration in the ±5 box | `LevelRef::entities_in(host, min, max)` | SDK generated host `:1855`; reconstructor precedents `src/support.rs:1446` | **open** |
| orb type filter | `EntityRef::kind(host)` → `EntityTypeKey::id(host)` | generated `:578`, `:1534` | **open** (`minecraft:experience_orb`) |
| orb value | entity NBT `Value` via `EntityRef::nbt` — no typed orb read exists (grep: no orb-value fn) | generated `:1116`; pin `orb_data_tests.rs:35` writes `Value:3s` | **open** (Short/Int/Byte/Long spellings read) |
| orb removal | `EntityRef::discard(host)` | generated `:1343` ("Removes the entity with no death and no loot") | **open** |
| redstone-powered stop | `LevelRef::has_neighbor_signal` | generated `:2012`; oil precedent | **open** |
| BE tick + slot read/write | `BlockEntityPart::block_entity_tick`, `event.entity.items` | press precedent | **open** |
| container (2 slots) | `Registrar::block_container` | press/coffee precedents | **open** |
| info/take readout | `status_line` arm + `xp::take_block` (coffee's route) | `src/support.rs`, `src/coffee.rs:403` | **open** |
| item use → points | `PlayerRef::give_experience_points`, `EntityRef::is_shift_key_down`, `PlayerRef::is_creative` | generated `:4968`, `:948`, `:4451` | **open** |
| comparator | `BlockPart::has_analog_output`/`analog_output` mirror (oil/fluid pattern) | `TileEntityInventoryBase.java:73` (inventory fill) | **open** |
| FE buffer | — | upstream declares none (`TileEntityInventoryBase`, no `CustomEnergyStorage` in the tile) | **open as absent-by-design** |
| `FromSolidified` orb exclusion | — | the item grants points directly at the default config (`solidXPOrbs` false, `CommonConfig.java:123`), so no orb this port spawns carries the flag | **absent-by-design** (config deviation below) |
| GUI button (player XP → banked) | — | no single-player mod screen (slice 2 measurement) | **blocked(no-single-player-mod-screen)** — recorded, not faked |

### Behaviour (from the artefact)

| Item | Upstream | This port |
|---|---|---|
| slots | 0 output, 1 melt input; automation accepts only slot 1 (`getAcceptor:194`) | `block_container` 2 slots, inputs `[1]`, outputs `[0]`, faces `[1]` (`src/xp.rs::container`) |
| bank → slot 0 | amount stacks into slot 0 up to 64 (`:141-155`) | `runtime::XpSolidifier::bank_to_output`; only a solidified stack grows (defect fix below) |
| orb pickup | while `!isRedstonePowered`, orbs in `pos-5 .. pos+1+5` discard into `singlePointAmount`; at ≥ 8 they bank whole items and the remainder resets (`:157-174`) | `absorb_orbs(powered, values)`; values read from each orb's NBT `Value`, discard first, absorb only on a successful discard |
| melt | slot-1 solidified items melt into `amount` within `Integer.MAX_VALUE` headroom (`:176-184`) | `runtime::XpSolidifier::melt` |
| item use | 8 points a use, whole stack when sneaking, creative keeps the stack; default config grants points, no orb (`ItemSolidifiedExperience.java:33-58`) | `solidified_use` + `SolidifiedPart::use_item` (`give_experience_points`); sneak whole-stack is unit-tested, the plain use is proven in game |
| comparator | inventory fill signal (`TileEntityInventoryBase:73`) | `runtime::inventory_signal` over the two slots; info line + analog mirror publish |
| saved state | `Amount`/`SinglePointAmount` in the syncable NBT (`:118-122`) | `amount`/`points` ints in the BE compound |
| block props | `defaultPickProps(2.5, 10)` — stone copy, stone sound (`BlockXPSolidifier.java:29`) | furnace template (the Canola Press's route: its jar blockstate is the same single `""` variant), hardness 2.5, resistance 10, stone sounds; pickaxe tag member (`BlockTagsGenerator.java:98`) |
| own craft | keys on `advanced_coil` + `empowered_diamatine_crystal_block` | **not carried** — ids this package does not ship (dead data, as slices 23/24) |

### Upstream defects fixed

- **Slot 0 growth mints count onto foreign stacks.** `serverTick:148-154` grows *whatever*
  stack stands in slot 0 (`stack.grow(toAdd)`) without checking it is Solidified
  Experience, so a foreign stack a player leaves in the output slot gains free count
  while the bank drains. The port grows only a solidified stack (`bank_to_output` takes
  `slot0: Option<(is_solidified, count)>` and moves 0 for a foreign stack) and records
  the deviation here rather than reproducing the mint. Pinned by
  `the_xp_solidifier_banks_into_the_output_and_never_grows_a_foreign_stack` and the
  in-game stick refusal (a stick click leaves `in empty` and nothing banked).

### TDD

- RED: `sdk-test-red-xpsolidifier.log`, exit 101, **140 passed / 7 failed** — named
  `todo!()` failures for absorb, powered absorb, bank-to-output, melt, restored clamp,
  item use and the comparator signal.
- GREEN: **150 passed, 0 failed** (140 + 7 `runtime::` XP rules + 3 `src/xp.rs` glue
  tests), `Compiling actuallyadditions v0.2.27` — `sdk-test-0.2.27.log`.
  Clippy `-D warnings` exit 0; `cargo fmt --check` exit 0; recipe-keys exit 0
  (`8 recipe(s), 42 craftable, 0 blocked, 0 failure(s)`).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.27.log`, 0.2.27)

```
  after the 3-point orb: Experience Solidifier at 0,100,-30: banked 0 (comparator 0, points 3, out empty, in empty, powered off, t=21670) (orbs=0)
  after the crossing orb: Experience Solidifier at 0,100,-30: banked 0 (comparator 1, points 0, out actuallyadditions:solidified_experience x2, in empty, powered off, t=21688) (orbs=0)
  take: took actuallyadditions:solidified_experience x2 from actuallyadditions:xp_solidifier at 0,100,-30 slot 0 into player slot 0
  after the take: Experience Solidifier at 0,100,-30: banked 0 (comparator 0, points 0, out empty, in empty, powered off, t=21716)
  points before use: level=0 points=0 (held: {"item":"actuallyadditions:solidified_experience","count":2})
  after one use: level=1 points=1 (held: {"item":"actuallyadditions:solidified_experience","count":2})
  outside orb after 30 ticks: orbs=1
  powered rig: Experience Solidifier at 10,100,-30: banked 0 (comparator 0, points 0, out empty, in empty, powered on, t=21920)
  orbs while powered: 2 (the outside one and this one)
  after unpowering: Experience Solidifier at 10,100,-30: banked 0 (comparator 1, points 0, out actuallyadditions:solidified_experience x2, in empty, powered off, t=21984) (orbs=1)
  after the stick click: Experience Solidifier at 0,100,-30: banked 0 (comparator 0, points 0, out empty, in empty, powered off, t=22086)
  after melting three: Experience Solidifier at 0,100,-30: banked 0 (comparator 1, points 0, out actuallyadditions:solidified_experience x3, in empty, powered off, t=22109) (orbs=1)
```

Exact accounting: 3 points banked as points only (no item, orb gone); +13 crosses to
exactly two items (`points 0`, comparator 1, taken x2 → comparator 0); one item use from
level 0/0 grants exactly 8 (level 1, 1 progress point, creative stack kept at x2); the
outside orb survives every leg (`orbs=1` throughout); the powered machine absorbs nothing
(`orbs=2`) and banks the waiting orb as x2 once unpowered; a stick is refused; three fed
items melt into three outputs (taken x3). Counterfactual `SELFTEST=xp-solidifier`:
`FAIL` + `EXIT:1` (`e2e-launcher-selftest-xp-solidifier-0.2.27.log`). Lava-factory/fluid/
oil/coffee/ferment legs green in the same default run; the unmodded control still
refuses the ids.

### Harness facts measured while getting there

1. **`xp query @s points` answers points into the current level, not the total**
   (`(progress * needed(level)) as i32`, pin `commands/mod.rs` `cmd_experience`). The
   first two runs read 3 -> 4 and 1 -> 2 for one solidified use, which looks like +1 and
   is exactly +8 total (`needed(0) = 7`: 3+8=11 is level 1 + 4; 1+8=9 is level 1 + 2).
   The leg now sets a known baseline (`xp set @s 0 points`) and reads level 1 + 1 point.
   A Mending-first grant (the pin's `player_give_experience_points` follows
   `ExperienceOrb.playerTouch`) was the first hypothesis and is refuted as the cause:
   the inventory was scanned (0 mending hits) and cleared, and +1 persisted identically.
2. **The feed stand needs its own floor.** `feed` teleports to `z-2` of the machine; this
   leg's row is z=-30, so the stand at z=-32.5 fell to terrain and `look-at-block` failed
   silently under `set -e` (no FAIL line, output suppressed). Floor patch added.
3. **The e2e guard's idle limit is read from the slot process's environment**, not from
   run-leg arguments: `E2E_IDLE_TIMEOUT=3600 E2E_LEG_TIMEOUT=14400` must be exported to
   `build-slot.sh e2e` itself (the first attempt died at the 900 s default mid-suite,
   output redirected into the evidence log).
4. **`cargo fmt` forwarded does not sync sources back.** The remote fmt run formatted its
   copy only; the fix landed with a scoped-local (`BUILD_LOCAL=1`) fmt-fix lease, after
   which the forwarded ladder's `cargo fmt --check` reads exit 0.

### Ladder (0.2.27, slot `W25-actuallyadditions`, `CARGO_INCREMENTAL=0`)

| Step | Result |
|---|---|
| tests (forwarded) | **150 passed, 0 failed** — `sdk-test-0.2.27.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.27.log` |
| format (forwarded check; fix scoped local) | exit 0 — `sdk-fmt-0.2.27.log` |
| recipe keys | exit 0, `8 recipe(s), 42 craftable, 0 blocked` — `check-recipe-keys-0.2.27.log` |
| package ×2 (scoped local) | **348,086 B**, 346 entries, byte-identical — `sdk-build{,-second}-0.2.27.log` |
| check (scoped local) | `actuallyadditions 0.2.27 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.27.log` |
| fits (scoped local) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.27.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game `native-11cd443-7fd4a2a3874a`) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.27.log` |
| counterfactual | `SELFTEST=xp-solidifier` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-xp-solidifier-0.2.27.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 (19 logs; the stale truncated `repin-11cd443/e2e-launcher.log` duplicate, sha256 `918ff03e…`, removed again as in slices 20–24) and `actuallyadditions-e2e --strict` exit 0 (37 logs) |

Artifact: `actuallyadditions.hmod`, **348,086 B**, sha256
`c238035948cda4ce0c36a9de6fbba9849e32136261ef32db741ebd245e251064`, **346 entries** (0.2.26:
333; +12 content files, +1 source file), no `Cargo.lock` packed (R9). Content carry
reproducible: assemble + stamp rerun byte-identical (329 files).

### Coverage (slice 25)

| Family | State |
|---|---|
| xp_solidifier block + item, solidified_experience item, loot, models/textures, creative tab, pickaxe tag | **tested** — `expect_block` reads both blocks; ids refused on the unmodded control |
| orb absorption in ±5 box, sub-threshold banking, crossing conversion (remainder reset) | **tested** — 3-point and 13-point orbs in game (parsed `info` lines above); exact remainder rule unit-tested |
| outside-box orb untouched | **tested** — `orbs=1` after every leg segment, machine unchanged |
| redstone-powered stop, resume on unpower | **tested** — `powered on` reads, `orbs=2` while powered, x2 banked after unpower |
| slot-0 output banking + `take` | **tested** — taken x2 / x2 / x3 through the harness slot |
| melt slot 1 (slot-1 fed items become outputs) | **tested** — three fed items → `out x3`, `in empty`; foreign stick refused (`in empty`) |
| slot-0 foreign-stack growth | **fixed defect** (see above) — unit-tested, never grows a foreign stack |
| solidified item use (plain, creative-kept) | **tested** — level 0/0 → level 1 + 1 point for exactly 8 |
| solidified item use (sneak whole-stack, survival spend) | **unit-tested** (`solidified_use`); no sneak-air leg in game |
| comparator (inventory fill) | **tested** — info reads 1 at x2/x3 in slot 0, 0 empty; analog hook + mirror declared (wire read precedent: oil/fluid legs) |
| GUI button (player XP → banked) | **blocked(no-single-player-mod-screen)** |
| `solidXPOrbs` config (orb-spawning use) | **not ported** — no config surface at this pin for this port; the shipped default (grant points) is upstream's default (false) |
| own craft (solidifier) | **not carried** — keys on `advanced_coil` / `empowered_diamatine_crystal_block`, not shipped |
| break-state carry | **not ported** — deviation recorded; restored clamp unit-tested |
| everything 0.2.26 shipped (lava factory, fluid pair, oil, coffee, ferment, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.27)

> **0.2.27 — the XP Solidifier.** Two slots and no FE: while unpowered it absorbs every
> experience orb in a ±5 box, banking points into whole Solidified Experience items at
> 8 points each, and slot-1 items melt back into the bank; a redstone-powered machine
> absorbs nothing and an outside orb is untouched. Using a solidified item grants its
> 8 points (the whole stack when sneaking), computed from the comparator's inventory
> fill. Package: 346 entries, **348,086 B**, sha256 `c2380359…064`; check and fits
> exit 0, two builds byte-identical, gate 1/1, e2e `PASS`/`EXIT:0` with
> `SELFTEST=xp-solidifier` `FAIL`/`EXIT:1`.

## Next slice (0.2.28)

**Family:** the **Auto-Breaker and Auto-Placer** blocks (`actuallyadditions:breaker` /
`actuallyadditions:placer`) — the pair every recent slice names as out of scope because
their crafts would unblock the fluid pair's own recipes (slice 23's `## Next slice`
line, carried through slices 24/25 "Out of scope").

- **Gap line** (slice 20, "Out of scope", via slices 23–25): *"the Auto-Breaker/Auto-Placer
  blocks (which would unblock the fluid pair's own crafts)"*. Slice 25 closes slice 20's
  machine remainder (Oil 0.2.24, fluid pair 0.2.25, Lava Factory 0.2.26, XP Solidifier
  0.2.27); the Breaker/Placer are the next machine-shaped blocks in the jar.
- **Gate first:** read `TileEntityBreaker`/`TileEntityPlacer` (shared `BlockBreaker`
  class) and `ActuallyBlocks.BREAKER/PLACER` at `cd9d9c63`; surfaces to confirm at
  `11cd443` first, each `blocked(<symbol>)` if absent: breaking the faced block with
  drops from a tick (players-only destroy routes at this pin are the known risk —
  `blocked(destroy_block...)` if no non-player break surface exists), placing the held
  block item, item-entity/drop handling, redstone pulse/level rules, facing state.
- **In-game assertion that can fail:** place a breaker facing a stone block, pulse it,
  assert the stone is gone and its drop entity exists (parsed via `ctl block` +
  `ctl entities`); differential: the same breaker unpowered/leveled wrong keeps the
  stone; placer: feed one block item, pulse, assert the faced cell holds that block and
  the slot emptied. `SELFTEST=breaker-placer` flips an assertion to `EXIT:1`.
  Lava/XP/fluid/oil/coffee/ferment legs stay green in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), the fluid pair's
  own crafts if the breaker/placer pieces still key on unshipped ids, break-state carries.

## Slice 26 (0.2.28, 2026-12-12) — the Auto-Breaker and the Auto-Placer

**Family / gap line** (slice 25's `## Next slice (0.2.28)` above): the Auto-Breaker and
Auto-Placer blocks, gating their break/place surfaces at `11cd443` first. The jar
inventory (per block: blockstate with six `facing` variants, block/item models, front/side
textures, loot table, shaped craft; five classes) and the upstream sources at `cd9d9c63`
(`TileEntityBreaker.java:42-167`, `TileEntityPlacer.java:21-44`, `BlockBreaker.java:32-60`,
`WorldUtil.java:166-206,238-278`, `TileEntityInventoryBase.java:47-61`) were read before any
code; the gate logs are `evidence/actuallyadditions/repin-11cd443/gate-breakerplacer-0.2.28.log`
and `gate-breakerplacer-0.2.28-surface.log`. This slice also closes slice 23's recorded
remainder: the Fluid Collector's and Fluid Placer's own crafts key on these two blocks and
now resolve, are carried, and are crafted in game (`tools/craft_check.py` phase M).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Report:
`var/migration/slice-actuallyadditions-breakerplacer.md`.

### Gate verdicts (pin 11cd443) — the known-risk part is OPEN

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| BE tick | `BlockEntityPart::block_entity_tick` | in-port machines at this pin | **open** |
| powered read | `LevelRef::has_neighbor_signal` | generated host `:2012` | **open** |
| facing read | `LevelRef::block_property(host,pos,"facing")` + `runtime::Facing` | fluid precedent in-port | **open** |
| placement facing | `BlockPart::state_for_placement` + `runtime::facing_for_placement` | reconstructor/fluid precedents in-port | **open** |
| non-player break with drops | `LevelRef::destroy_block(host,pos,drop,tool,collect)` | generated host `:2344`; surface doc: Level.destroyBlock, collect returns the stacks without spawning, "the one level drop path runs loot, block-drop hooks and experience once" | **open** |
| drop preview for the room check | `LevelRef::block_drops(host,pos,tool,entity)` | generated host `:2480` | **open** |
| unbreakable gate | `BlockStates::destroy_speed` (-1 = unbreakable) | surface handle `BlockStates::destroy_speed` | **open** |
| replaceable / air reads | `LevelRef::block`/`block_state` + `BlockStates::replaceable` | fluid placer precedent | **open** |
| placer placement | `LevelRef::set_block` + `prelude::BlockStatesHost::item_block`/`block_state_default` | surface `method:prelude::BlockStatesHost::item_block`; `host/block_states.rs:39,56` | **open** as a default-state subset (below) |
| fake-player placement | `PlayerRef::perform_action` exists but acts through an existing player's hand/reach; the 68-function surface has no fake-player creation (only `is_fake`/`remove_fake` queries) | surface functions grepped | **blocked(no-fake-player-creation)** — recorded, not faked |
| slots / container | `event.entity.items`; `Registrar::block_container` | xp/fluid precedents | **open** |
| pulse toggle click | `BlockPart::use_item_on` with a held `minecraft:redstone_torch` | fluid pair + reconstructor, proven in game | **open** |
| comparator | `has_analog_output`/`analog_output` + `support::publish_analog_value` | upstream `TileEntityInventoryBase:74` inventory fill | **open** |
| FE buffer | — | upstream declares none on the shared tile | **open as absent-by-design** |
| GUI screen | — | no single-player mod screen (slice 2 measurement) | **blocked(no-single-player-mod-screen)** |

### Behaviour (from the artefact)

| Item | Upstream | This port |
|---|---|---|
| slots | 9, max stack 64 (`TileEntityBreaker:52`, `TileEntityInventoryBase.getMaxStackSize`) | `block_container` 9 slots; breaker inputs `[]` (manual-only acceptor), outputs all 9; placer inputs/outputs all 9 (`src/breakerplacer.rs::breaker_container`/`placer_container`) |
| cycle | `serverTick:87-96`: while `!isRedstonePowered && !isPulseMode`, `currentTime` 15 -> 0 fires `doWork` (16-tick period); powered freezes it | `runtime::BreakerPlacer::tick` (the fluid pair's rule, re-derived for this tile); powered freeze proven in game |
| pulse | `respondsToPulses` + rising-edge `activateOnPulse` on neighbour change (`BlockContainerBase:155-161`); the toggle is a `redstone_torch` click (`BlockBreaker:54-60`, config default) | rising edge sampled once per tick (the fluid pair's route); torch click toggles via `use_item_on`, never places the torch (proven in game) |
| breaker `doWork` | faced cell; breakable (`destroySpeed >= 0`) and not air; drops computed, harvest chance from the fake player's netherite AIOT; break only when the inventory holds all drops, drops go into the inventory | `destroy_block(.., tool = netherite pickaxe, collect = true)` after a `block_drops` preview passes `runtime::breaker_can_add`; unbreakable cells stay standing; collected stacks merge into the slots, any remainder (second-roll components) spawns at the cell |
| placer `doWork` | first filled slot; `WorldUtil.useItemAtSide`: fake-player `useItemOn` at the faced cell (redstone dust on a replaceable cell becomes wire first) | default state of the slot item's block (`item_block` + `block_state_default`) written by `set_block` into a replaceable cell, one item spent; non-block items and occupied cells keep the slot (deviation below) |
| facing | `FACING` six-direction, default north, placement = nearest looking direction opposite | end_rod template (the fluid pair's route) + `state_for_placement` with `facing_for_placement` |
| comparator | inventory fill (`calcRedstoneFromInventory`) | `runtime::inventory_fill_signal` over the nine slots; info line + analog mirror publish |
| saved state | `CurrentTime` (sync only), `IsPulseMode` (saved when on), `Redstone` | `cycle`/`pulse`/`redstone` ints in the BE compound |
| block props | `defaultPickProps()` — stone copy, strength 1.5/10, stone sound | end_rod declaration, hardness 1.5, resistance 10, stone sounds; pickaxe tag member |
| own crafts | breaker `CCC/CXV/CCC` keys `void_crystal`; placer `CCC/CXP/CCC` keys `palis_crystal` | **not carried** — crystal ids this package does not ship (dead data, as slices 23-25) |
| fluid pair crafts | `BFB` / `BPB` (bucket, breaker/placer, bucket) | **carried now** — the keys resolve; crafted in game (phase M) |

### Upstream defects fixed

- **The breaker's drops are computed with no tool.** `TileEntityBreaker:111` calls
  `Block.getDrops(state, level, pos, blockEntity)`, which passes no tool: every
  tool-gated loot table (stone -> cobblestone, ores) rolls empty. But `:112` gates the
  break itself on `WorldUtil.fireFakeHarvestEventsForDropChance`, which puts a NETHERITE
  AIOT in the fake player's hand and asks whether that tool harvests the block — so the
  machine vaporizes stone and ore with no drop although its own harvest gate promises
  the AIOT's drops. The port passes the netherite pickaxe (the AIOT's mining half) as
  the tool to the pin's `destroy_block`/`block_drops`, so the drop collected is the drop
  the harvest check promised. Pinned by `the_breaker_only_breaks_what_its_slots_can_hold`
  (room rule) and the in-game stone -> `minecraft:cobblestone x1@0` collection below.

### Deviations

- **Placer placement is the default state, not a fake-player click.** Upstream's
  `WorldUtil.useItemAtSide` runs a `FakePlayer`'s `useItemOn` at the faced cell, which
  orients stateful blocks against the click face and returns crafting remainders. The pin
  has `PlayerRef::perform_action` but no fake-player creation surface
  (`blocked(no-fake-player-creation)`), so the port places the item's block at its default
  state into a replaceable cell and spends one item. Stateless blocks (the proven stone)
  are exact; a furnace or stair would arrive at its default state here and oriented
  upstream. The redstone-dust special case (wire on a replaceable cell) is covered by the
  same route when `item_block` answers `redstone_wire`; it is not separately legged.
- **Liquids are left standing.** Upstream's destroy-speed gate admits a liquid block
  (speed 0) and its empty drop list would clear the cell; the port refuses water/lava/
  bubble-column targets rather than draining a faced source.
- **No GUI** (`blocked(no-single-player-mod-screen)`): a right click inserts (the
  breaker's manual acceptor, the placer's feed), a torch toggles, an empty hand reads the
  status, and `/actuallyadditions take` is the harness slot route.
- **Break-state carry:** the loot tables' `pulse_mode` copy is stripped (the component
  type is not registered in this package, as for the fluid pair); the restored clamp is
  unit-tested (`restored_breakerplacer`) and ready.

### TDD

- RED: `sdk-test-red-breakerplacer.log`, exit 101, **150 passed / 5 failed** — named
  `todo!()` failures for the cycle, the pulse edge, the restored clamp, the room check
  and the fill signal.
- GREEN: **157 passed, 0 failed** (150 + 5 `runtime::` breaker rules + 2
  `src/breakerplacer.rs` glue tests), `Compiling actuallyadditions v0.2.28` —
  `sdk-test-0.2.28.log`. Clippy `-D warnings` exit 0; `cargo fmt --check` exit 0;
  recipe-keys exit 0 (`10 recipe(s), 44 craftable, 0 blocked, 0 failure(s)`).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.28.log`, 0.2.28)

```
  after the level-mode break: Auto-Breaker at 0,100,-40: inv minecraft:cobblestone x1@0 (comparator 1, cycle 10/15, mode Deactivation, powered off, t=22356) | cell=minecraft:air
  take: took minecraft:cobblestone x1 from actuallyadditions:breaker at 0,100,-40 slot 0 into player slot 0
  after the take: Auto-Breaker at 0,100,-40: inv empty (comparator 0, cycle 14/15, mode Deactivation, powered off, t=22384)
  powered breaker: Auto-Breaker at 12,100,-40: inv empty (comparator 0, cycle 0/15, mode Deactivation, powered on, t=22438) | cell=minecraft:stone
  west-facing breaker: Auto-Breaker at 20,100,-40: inv empty (comparator 0, cycle 4/15, mode Deactivation, powered off, t=22450) | cell=minecraft:stone
  after the torch click: Auto-Breaker at 0,100,-40: inv empty (comparator 0, cycle 10/15, mode Pulse, powered off, t=22532)
  pulse mode, no signal: Auto-Breaker at 0,100,-40: inv empty (comparator 0, cycle 10/15, mode Pulse, powered off, t=22590) | cell=minecraft:stone
  after the first rising edge: Auto-Breaker at 0,100,-40: inv minecraft:cobblestone x1@0 (comparator 1, cycle 10/15, mode Pulse, powered on, t=22608) | cell=minecraft:air
  after the second rising edge: Auto-Breaker at 0,100,-40: inv minecraft:cobblestone x2@0 (comparator 1, cycle 10/15, mode Pulse, powered on, t=22674) | cell=minecraft:air
  placer after feeding: Auto-Placer at 25,100,-40: inv empty (comparator 0, cycle 8/15, mode Deactivation, powered off, t=22754) | cell=minecraft:stone
  occupied placer: Auto-Placer at 30,100,-40: inv minecraft:dirt x1@0 (comparator 1, cycle 2/15, mode Deactivation, powered off, t=22874) | cell=minecraft:stone
```

Exact accounting: the unpowered breaker removes its faced stone within one 16-tick
cycle and holds exactly `minecraft:cobblestone x1@0` (comparator 1, taken x1 ->
comparator 0), cell read back air; the powered breaker and the west-facing breaker keep
their stones with empty inventories well past a cycle; in pulse mode the stone survives
40 ticks unsignalled, each rising edge breaks exactly one stone (x1, then merged x2@0,
cell air both times); the placer sets its one fed stone in the faced cell and empties
the slot, while the occupied placer keeps its fed dirt in slot 0 and its stone stands.
Counterfactual `SELFTEST=breaker-placer`: `FAIL` + `EXIT:1`
(`e2e-launcher-selftest-breaker-placer-0.2.28.log`). The fluid pair's crafts crafted in
the same default run (phase M: `fluid_collector`/`fluid_placer` from two buckets and the
breaker/placer, all consumed; stick controls empty). Lava/XP/fluid/oil/coffee/ferment
legs and the unmodded control green in the same default run.

### Harness facts measured while getting there

1. **The pulse leg raced the level-mode cycle.** The first default run failed at
   "a pulse-mode breaker free-ran its cycle": the re-placed stone was broken in level
   mode during `click_with`'s waits (the click stands the player, waits, looks — several
   game-seconds, many 16-tick cycles) before the toggle landed; the torch-click line
   already read `inv minecraft:cobblestone x1@0, mode Pulse`. The frozen `cycle 2/15` in
   both reads proved pulse mode itself held. Fix (harness only): toggle first with the
   faced cell air, then place the stone.
2. **`cargo fmt` forwarded does not sync sources back.** The remote fmt run formatted
   its copy only; the fix landed with a scoped-local (`BUILD_LOCAL=1`) fmt-fix lease,
   after which the forwarded ladder's `cargo fmt --check` reads exit 0.
3. **The e2e guard's idle limit is read from the slot process's environment**, not from
   run-leg arguments: `E2E_IDLE_TIMEOUT=3600 E2E_LEG_TIMEOUT=14400` must be exported to
   `build-slot.sh e2e` itself (the XP slice's measurement, reused).
4. **The carry upgrades loot `functions` to pool `modifier`.** The assemble strip for
   the new loot tables removes `copy_components` from both shapes; the fluid pair's
   shipped tables keep their (dead) entry-level strip as-is.

### Ladder (0.2.28, slot `W26-actuallyadditions`, `CARGO_INCREMENTAL=0`)

| Step | Result |
|---|---|
| tests (forwarded) | **157 passed, 0 failed** — `sdk-test-0.2.28.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.28.log` |
| format (forwarded check; fix scoped local) | exit 0 — `sdk-fmt-0.2.28.log` |
| recipe keys | exit 0, `10 recipe(s), 44 craftable, 0 blocked` — `check-recipe-keys-0.2.28.log` |
| package ×2 (scoped local) | **368,053 B**, 365 entries, byte-identical — `sdk-build{,-second}-0.2.28.log` |
| check (scoped local) | `actuallyadditions 0.2.28 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.28.log` |
| fits (scoped local) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.28.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game `native-11cd443-8eb7e744b548`) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.28.log` |
| counterfactual | `SELFTEST=breaker-placer` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-breaker-placer-0.2.28.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 (21 logs including this slice's two copied into `repin-11cd443/`; the stale truncated `repin-11cd443/e2e-launcher.log` duplicate, sha256 `918ff03e…`, removed again as in slices 20–25) and `actuallyadditions-e2e --strict` exit 0 (39 logs) |

Artifact: `actuallyadditions.hmod`, **368,053 B**, sha256
`eb477a50f0d36e2f35075af3f26eb5b33fc87699b112651a524a662f0dac673a`, **365 entries**
(0.2.27: 346; +18 content files — two blocks' blockstates/items/models/textures/loot/
declarations plus the two fluid crafts — +1 source file), no `Cargo.lock` packed (R9).
Content carry reproducible: assemble + stamp rerun byte-identical (347 files).

### Coverage (slice 26)

| Family | State |
|---|---|
| breaker/placer blocks + items, loot, models/textures, creative tab, pickaxe tag | **tested** — `expect_block` reads both blocks; ids refused on the unmodded control |
| level-mode cycle break with drop collected into slot 0 | **tested** — stone removed (cell air), `cobblestone x1@0`, taken x1, comparator 1 -> 0 |
| powered freeze | **tested** — `powered on`, stone stands, inv empty after 40+ ticks |
| wrong-facing (west breaker, east stone) inert | **tested** — stone stands, inv empty |
| pulse toggle (torch click never placed) | **tested** — `mode Pulse` at once, torch cell above stays air |
| pulse free-run absence + two rising edges, merge to x2 | **tested** — stone survives 40 unsignalled ticks; edges break x1 then x2@0 |
| room gate (`canAddAll` — a full inventory leaves the block standing) | **unit-tested** (`breaker_can_add`); no full-inventory leg in game |
| placer sets fed block, spends one, empties slot | **tested** — fed stone read back in the faced cell, inv empty |
| placer occupied-cell refusal | **tested** — fed dirt kept in slot 0, standing stone unchanged |
| placer non-block items / stateful-block orientation | **not ported** — `blocked(no-fake-player-creation)`; default-state subset above |
| comparator (inventory fill) | **tested** — 1 at x1/x2/dirt-in-slot, 0 empty (info line); analog hook + mirror declared |
| fluid pair crafts (slice 23 remainder) | **tested** — both unlock and craft from two buckets + breaker/placer, all consumed, stick controls empty (craft_check phase M) |
| breaker/placer own crafts | **not carried** — key on `void_crystal`/`palis_crystal`, not shipped |
| break-state carry (pulse_mode on the item) | **not ported** — loot strip recorded; restored clamp unit-tested |
| GUI | **blocked(no-single-player-mod-screen)** |
| everything 0.2.27 shipped (XP, lava factory, fluid pair, oil, coffee, ferment, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.28)

> **0.2.28 — the Auto-Breaker and the Auto-Placer.** One shared nine-slot tile with no FE
> buffer: in level mode it fires every 16 ticks against the faced cell (a neighbour
> signal freezes the cycle), and a click with a redstone torch switches it to pulse
> mode, one firing per rising edge. The breaker removes its faced block when its slots
> hold the drops and collects them into its inventory — its in-game proof is a faced
> stone collected as exactly one cobblestone, a powered and a wrong-facing breaker
> staying inert, and two pulse edges merging to x2. The placer spends one fed block item
> placing its block in the faced cell and keeps the item when the cell is occupied. The
> comparator reads the inventory fill. The Fluid Collector's and Fluid Placer's own
> crafts, keyed on these two blocks, now resolve and craft. Package: 365 entries,
> **368,053 B**, sha256 `eb477a50…673a`; check and fits exit 0, two builds
> byte-identical, gate 1/1, e2e `PASS`/`EXIT:0` with `SELFTEST=breaker-placer`
> `FAIL`/`EXIT:1`.

## Slice 27 (0.2.29, 2026-12-12) — the Long-Range Breaker

**Family / gap line** (slice 26's `## Next slice (0.2.29)` above): the Long-Range Breaker
(`actuallyadditions:long_range_breaker`), gating its range-walk stopping rules and per-block
FE surface at `11cd443` first. Jar inventory per block: blockstate with six `facing`
variants, block/item models, `items` entry, `block_breaker_front_extended` /
`block_breaker_side_extended` textures, plain self-drop loot table, shaped craft
(`AAA` breaker over `void_crystal`). Upstream sources at `cd9d9c63` read before any code
(`TileEntityLongRangeBreaker.java:39-157`, `BlockLongRangeBreaker.java:27-52`,
`ContainerDirectionalBreaker.java`, booklet `longRangeBreaker.text.1`); gate log
`evidence/actuallyadditions/repin-11cd443/gate-longbreaker-0.2.29.log`.

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Report:
`var/migration/slice-actuallyadditions-longbreaker.md`.

### Gate verdicts (pin 11cd443) — every core part OPEN

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| BE tick | `BlockEntityPart::block_entity_tick` | in-port machines at this pin | **open** |
| powered read | `LevelRef::has_neighbor_signal` | generated host `:2012` | **open** |
| facing read / placement | `LevelRef::block_property(..,"facing")`; `BlockPart::state_for_placement` | slice-26 breaker precedents in-port | **open** |
| non-player break with drops, per walked cell | `LevelRef::destroy_block(host,pos,drop,tool,collect)` | generated host `:2344`; slice 26 proven in game | **open** |
| drop preview for the room gate | `LevelRef::block_drops(host,pos,tool,entity)` | generated host `:2480` | **open** |
| unbreakable gate | `BlockStates::destroy_speed` (-1 = unbreakable) | slice-26 usage | **open** |
| FE buffer | `Registrar::block_energy` (`ModEnergyBuffer`) | vocab `containers.rs:241`; in-port crusher precedent | **open** |
| FE charging (harness) | `/actuallyadditions charge` through the capability | in-port harness command, allowlisted for this block | **open** |
| slots / container | `event.entity.items`; `Registrar::block_container` | slice-26 `breaker_container()` reused | **open** |
| pulse toggle click | `BlockPart::use_item_on` with held `minecraft:redstone_torch` | slice-26 breaker, proven in game | **open** |
| comparator | `has_analog_output`/`analog_output` + `support::publish_analog_value` | inventory fill (base tile, no override) | **open** |
| GUI screen | — | no single-player mod screen (slice 2 measurement) | **blocked(no-single-player-mod-screen)** |

### Behaviour (from the artefact)

`TileEntityLongRangeBreaker.doWork` (`cd9d9c63:96-121`) is **not** "break the first N blocks
and stop": the whole firing is gated on `storage >= ENERGY_USE * RANGE` (40 FE) first, then
cells 1..=8 ahead (`getDirectionByPistonRotation` is the block's `FACING`) are visited in
order. A cell breaks when it is non-empty, its destroy speed is > -1, the fake-AIOT harvest
chance passes and `StackUtil.canAddAll` holds its drops — and only then is 5 FE charged, for
that block alone. Air, unbreakable and refused cells are stepped over with no charge, so a
firing can break a block behind a bedrock or an air gap, and a 39 FE buffer (enough for
seven blocks at 5 FE) fires nothing at all. The booklet's line matches: "Per block broken,
it uses <rf> CF".

| Item | Upstream | This port |
|---|---|---|
| slots | 9, max stack 64, manual-only acceptor (`TileEntityLongRangeBreaker:48,124-126`) | slice 26's `breaker_container()`; player click inserts, automation cannot (`src/longbreaker.rs::declare`) |
| buffer | `CustomEnergyStorage(10000, 20, 0)` (`:43`) | `block_energy` 10,000 / 20 in / 0 out, all faces; tick spends the saved `energy` int |
| firing gate | `stored >= 5 * 8` before the walk (`:97`) | `runtime::LONG_RANGE_FIRE_ENERGY`; 39 FE proven inert, 40 FE proven at the edge |
| walk | cells 1..8 in order, skip empty/unbreakable/refused, 5 FE per break (`:101-119`) | `runtime::long_range_walk` over surveyed cells; survey previews drops with the AIOT tool, execution breaks in order |
| cycle / pulse | 15-tick countdown while unpowered in level mode; `activateOnPulse → doWork` (`:79-88,137-140`) | slice 26's `BreakerPlacer::tick` reused; torch click toggles (proven) |
| levels/facing | `FullyDirectionalBlock`, six facings, placement opposite the look (`BlockLongRangeBreaker`) | end_rod template + `state_for_placement` |
| comparator | inventory fill (`TileEntityInventoryBase.getComparatorStrength`, no override here) | `inventory_fill_signal` over the nine slots |
| saved state | `Energy` to the block save; `CurrentTime` sync-only | `energy` + `cycle`/`pulse`/`redstone` ints in the BE compound, clamped on read/restore |
| block props | `defaultPickProps()` — stone copy, strength 1.5/10, stone sound | end_rod declaration, hardness 1.5, resistance 10, stone sounds; pickaxe tag member |
| own craft | `AAA` breaker over `void_crystal` | **not carried** — `void_crystal` is not shipped (dead data, as slices 23–26) |
| break carry | loot is a plain self-drop, no component copy | nothing added to the break allowlist: a broken breaker loses its FE, upstream's own behaviour; the restored clamp is unit-tested and ready |

### Upstream defects fixed

- **Each walked cell's drops are computed with no tool.** `TileEntityLongRangeBreaker:106`
  calls `Block.getDrops(state, level, pos, be)` — no tool — so tool-gated drops (stone ->
  cobblestone, ores) roll empty, while `:107` gates each break on the fake player's
  netherite AIOT passing the harvest check. The port passes the netherite pickaxe as the
  tool to the pin's `destroy_block`/`block_drops` preview, so the promised drop is the
  collected one — slice 26's fix, now at range. Pinned by
  `the_long_range_walk_applies_the_room_gate_as_it_goes` and the in-game x5 collection below.
- **Kept, not fixed:** the 40 FE whole-range gate. It is upstream's stated rule (the walk
  simply does not run below it), so the port reproduces it exactly and the e2e proves both
  sides of the boundary (39 FE inert, 40 FE firing on the edge) rather than "improving" it
  into a per-block affordability check.

### Deviations

- **Survey-then-break.** Upstream previews each cell's drops just before breaking it; the
  port surveys all eight cells (classification + drop preview) before the pure walk plans,
  then executes the breaks in order. For the stone wall proven in game the previews and the
  collected rolls agree; a cell whose drops would change because an earlier break in the
  same firing moved it (falling blocks) is not re-previewed within the firing.
- **Liquids are left standing** (slice 26's deviation, kept): a water/lava/bubble cell is a
  standing cell — stepped over, no charge — rather than drained.
- **No GUI** (`blocked(no-single-player-mod-screen)`): a right click inserts, a torch
  toggles, an empty hand reads the status, `/actuallyadditions charge` fills the buffer
  through its capability and `/actuallyadditions take` is the harness slot route.
- **Break-state carry:** upstream's loot copies nothing, so the port strips nothing and
  carries nothing; the restored clamp (`restored_long_range_energy`,
  `restored_breakerplacer`) is unit-tested.

### TDD

- RED: `sdk-test-red-longbreaker.log`, exit 101, **158 passed / 4 failed** — named `todo!()`
  failures for the 40 FE gate, the step-over rule, the eight-cell cap and the evolving
  room gate.
- GREEN: **164 passed, 0 failed** (157 + 5 `runtime::` walk/clamp tests + 2
  `src/longbreaker.rs` glue tests), `Compiling actuallyadditions v0.2.29` —
  `sdk-test-0.2.29.log`. Clippy `-D warnings` exit 0; `cargo fmt --check` exit 0;
  recipe-keys exit 0 (`10 recipe(s), 44 craftable, 0 blocked, 0 failure(s)`).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.29.log`, 0.2.29)

```
  charged walk: Long-Range Breaker at 40,100,-40: inv minecraft:cobblestone x5@0 (comparator 1, cycle 6/15, mode Deactivation, powered off, energy 75/10000 FE, t=23033) | cells 41=minecraft:air 42=minecraft:air 43=minecraft:air 44=minecraft:bedrock 45=minecraft:air 47=minecraft:air
  after the torch click: Long-Range Breaker at 52,100,-40: inv empty (comparator 0, cycle 14/15, mode Pulse, powered off, energy 0/10000 FE, t=23135)
  undercharged at 39 FE: Long-Range Breaker at 52,100,-40: inv empty (comparator 0, cycle 14/15, mode Pulse, powered off, energy 39/10000 FE, t=23215) | cell=minecraft:stone
  at the 40 FE gate, pulse mode waiting: Long-Range Breaker at 52,100,-40: inv empty (comparator 0, cycle 14/15, mode Pulse, powered off, energy 40/10000 FE, t=23293) | cell=minecraft:stone
  after the rising edge at the gate: Long-Range Breaker at 52,100,-40: inv minecraft:cobblestone x3@0 (comparator 1, cycle 14/15, mode Pulse, powered on, energy 25/10000 FE, t=23309) | cells 53=minecraft:air 54=minecraft:air 55=minecraft:air
  range boundary: Long-Range Breaker at 64,100,-40: inv minecraft:cobblestone x1@0 (comparator 1, cycle 10/15, mode Deactivation, powered off, energy 95/10000 FE, t=23365) | cell8=minecraft:air cell9=minecraft:stone
```

Exact accounting: charged to 100 FE, one level-mode firing breaks the stones at cells
1, 2, 3, the stone behind the bedrock at cell 4 and the stone behind the air gap at cell 6
— exactly `cobblestone x5@0` (comparator 1), every broken cell read back air, the bedrock
standing, and the buffer at exactly 75 (5 blocks × 5 FE). The pulse rig at 39 FE stands
inert through 48 ticks (stone standing, energy 39), waits at exactly 40 FE with no edge,
then one rising edge breaks its three stones for exactly 15 FE (40 -> 25, cells air).
The range rig breaks cell 8 and leaves cell 9 standing (100 -> 95, x1@0). Counterfactual
`SELFTEST=long-range-breaker`: `FAIL: SELFTEST long-range-breaker: the charged walk
collected its five cobblestone drops (the real assertion); the flipped assertion 'the
inventory stays empty' fails, so the real one can fail` + `EXIT:1`
(`e2e-launcher-selftest-long-range-breaker-0.2.29.log`). Breaker/placer/XP/
lava/fluid/oil/coffee/ferment legs and the unmodded control green in the same default run.

### Harness facts measured while getting there

1. **`cargo fmt` forwarded does not sync sources back** (slice 26's measurement, again):
   the fix landed with a scoped-local (`BUILD_LOCAL=1`) fmt-fix lease using
   `--manifest-path` (the slot runner's local cwd is the campaign root), after which the
   forwarded `cargo fmt --check` reads exit 0.
2. **The e2e guard's idle limit is read from the slot process's environment**:
   `E2E_IDLE_TIMEOUT=3600 E2E_LEG_TIMEOUT=14400` exported to `build-slot.sh e2e` itself.
3. **A full 64-stack has no merge room** — the walk's room-gate test first expected a
   65th cobblestone to merge into a full stack; the simulation (and upstream's
   `canAddAll`) refuse it. The test now fills 63 then merges 1 to 64.

### Ladder (0.2.29, slot `W27-actuallyadditions`, `CARGO_INCREMENTAL=0`)

| Step | Result |
|---|---|
| tests (forwarded) | **164 passed, 0 failed** — `sdk-test-0.2.29.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.29.log` |
| format (forwarded check; fix scoped local) | exit 0 — `sdk-fmt-0.2.29.log` |
| recipe keys | exit 0, `10 recipe(s), 44 craftable, 0 blocked` — `check-recipe-keys-0.2.29.log` |
| package ×2 (scoped local) | **381,807 B**, 374 entries, byte-identical — `sdk-build{,-second}-0.2.29.log` |
| check (scoped local) | `actuallyadditions 0.2.29 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.29.log` |
| fits (scoped local) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.29.log` |
| launcher build (scoped local) | `native-11cd443-510c0bb4513f built and selected`, exit 0 — `launcher-build-0.2.29.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.29.log` |
| counterfactual | `SELFTEST=long-range-breaker` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-long-range-breaker-0.2.29.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 (23 logs including this slice's two copied into `repin-11cd443/`; the stale truncated `repin-11cd443/e2e-launcher.log` duplicate, sha256 `918ff03e…`, removed again as in slices 20–26) and `actuallyadditions-e2e --strict` exit 0 (41 logs) |

Artifact: `actuallyadditions.hmod`, **381,807 B**, sha256
`039e091a6b626b0cd163da5680e0eb1a5014f169f33671f0394bf3056f041d7a`, **374 entries**
(0.2.28: 365; +8 content files — blockstate/items/models/textures/loot/declaration — +1
source file), no `Cargo.lock` packed (R9). Content carry reproducible: assemble + stamp
rerun byte-identical (tree hash before/after equal).

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Coverage (slice 27)

| Family | State |
|---|---|
| long-range breaker block + item, loot, models/textures, creative tab, pickaxe tag | **tested** — `expect_block` reads the block at all three rigs; id refused on the unmodded control |
| charged walk in order, past bedrock and air gap, exact FE | **tested** — cells 41/42/43/45/47 air, 44 bedrock standing, `cobblestone x5@0`, energy 100 -> 75 |
| 40 FE firing gate (39 inert, 40 at the edge) | **tested** — 39 FE: stone stands, energy 39; pulse edge at 40: three stones, 40 -> 25 |
| pulse toggle + rising edge (`activateOnPulse`) | **tested** — torch click -> `mode Pulse`, no free-run, edge fires once |
| range boundary (cell 8 in, cell 9 out) | **tested** — cell 8 air, cell 9 stone, energy 100 -> 95 |
| room gate across a firing (later cells judged on evolved slots) | **unit-tested** (`long_range_walk`); no full-inventory leg in game |
| comparator (inventory fill) | **tested** — 1 at x5/x3/x1, 0 empty (info line); analog hook + mirror declared |
| own craft (`breaker` + `void_crystal`) | **not carried** — `void_crystal` not shipped |
| break-state carry (FE kept on the item) | **not ported** — upstream loot copies nothing; restored clamp unit-tested |
| GUI | **blocked(no-single-player-mod-screen)** |
| everything 0.2.28 shipped (breaker/placer, XP, lava, fluid, oil, coffee, ferment, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.29)

> **0.2.29 — the Long-Range Breaker.** The breaker's nine slots and redstone toggle,
> extended by a range walk and an FE buffer (10,000 FE, 20 a call in): a firing needs at
> least 40 FE stored, then breaks every breakable cell among the eight ahead — stepping
> over air and unbreakable cells without charge, so a charged breaker breaks stones
> behind a bedrock and a gap — at 5 FE per block broken. Its in-game proof is a wall of
> five stones collected as exactly x5 cobblestone for exactly 25 FE, a 39 FE rig firing
> nothing, its pulse edge at exactly 40 FE breaking three stones for 15 FE, and cell 8
> breaking while cell 9 stands. Package: 374 entries, **381,807 B**, sha256
> `039e091a…41d7a`; check, fits and the launcher build exit 0, two builds byte-identical,
> gate 1/1, e2e `PASS`/`EXIT:0` with `SELFTEST=long-range-breaker` `FAIL`/`EXIT:1`.

## Next slice (0.2.30)

**Family:** the **Ranged Collector** (`actuallyadditions:ranged_collector`,
`TileEntityRangedCollector` at `cd9d9c63:40-110`): six slots, `RANGE = 6` — every tick in
level mode (not a 15-tick cycle: `serverTick` calls `activateOnPulse` whenever unpowered
and not in pulse mode) it collects the alive, no-pickup-delay item entities in the ±6 cube
its filter accepts and its slots hold (`getEntitiesOfClass(ItemEntity, AABB ±RANGE)`,
`filter.check`, `canAddAll`, then `discard`), no FE buffer, the shared redstone toggle.
The filter is `FilterSettings(12, true, false, false, false)` — twelve filter slots whose
default mode the gate must read before promising any filtering behaviour.

- **Gap line** (jar automation list, `FINDINGS.md` "Automation/transport"): *"Ranged
  Collector"* beside the shipped Long-Range Breaker; slice 27's gate measured every
  break/buffer surface this family does not need, and the XP Solidifier (slice 25) already
  reads entities in a box at this pin.
- **Why it fits `machines`:** one block entity sharing the inventory-tile shape, extended
  by an entity-box collection rule instead of a block walk; the pin's entity listing
  (XP Solidifier precedent) is proven, and no FE surface is involved.
- **Gate first:** read `TileEntityRangedCollector` + its block/container + `FilterSettings`
  at `cd9d9c63` and the jar's blockstate/models/loot/craft; surfaces to confirm at
  `11cd443`: item entities in a box (ids, counts, pickup delay), removing a collected item
  entity (`discard` — or `blocked(<symbol>)` for that part alone), the filter's default
  accept rule, and whether pickup-delay is readable at all. Each absent part is
  `blocked(<symbol>)` per part.
- **In-game assertion that can fail:** a dropped cobblestone inside the ±6 box is collected
  (entity gone via `ctl entities`, slot reads `minecraft:cobblestone x1@0`) while the same
  drop one block outside the box survives untouched; a powered rig collects nothing in
  level mode and a pulse rig waits for its rising edge; `SELFTEST=ranged-collector` flips
  the collection assertion to `EXIT:1`. The 0.2.29 long-range breaker, breaker/placer, XP,
  lava, fluid, oil, coffee and ferment legs stay green in the same run.
- **Out of scope:** the GUI and the filter screen (`blocked(no-single-player-mod-screen)`),
  the Vertical Digger and Dropper if the collector's entity surface proves closed,
  break-state carries, the craft if its keys still name unshipped ids.

## Slice 28 (0.2.30, 2026-12-12) — the Ranged Collector

**Family / gap line** (slice 27's `## Next slice (0.2.30)` above): the Ranged Collector
(`actuallyadditions:ranged_collector`), gating its item-entity box surface at `11cd443` first.
The jar inventory (one `""` blockstate variant, block/item models, items entry,
`ranged_collector_glow` animated texture, plain self-drop loot table with no
`copy_components`, shaped craft ` V /EHE/ C ` keying `iron_casing`, `c:ender_pearls`, a
hopper and `void_crystal`) and the upstream sources at `cd9d9c63` read before any code
(`TileEntityRangedCollector.java:42-112`, `FilterSettings.java:196-207`,
`ContainerRangedCollector.java:36-46`, `BlockContainerBase.java`, booklet
`rangedCollector.text.1`: "It has a filter that can be set to white- or blocklist"); gate log
`evidence/actuallyadditions/repin-11cd443/gate-rangedcollector-0.2.30.log`.

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Report:
`var/migration/slice-actuallyadditions-rangedcollector.md`.

### Gate verdicts (pin 11cd443) — every core part OPEN, filter screen blocked

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| entity listing in the ±6 box | `LevelRef::entities_in(host,min,max)` | generated host `:1855`; XP Solidifier precedent (slice 25) | **open** |
| narrowing to dropped items | `Host::item_entity(entity)` | vocab `host/item_entities.rs:11`; reconstructor precedent `src/support.rs:1545` | **open** |
| item stack read | `ItemEntityRef::stack` | generated host `:1559` | **open** |
| pickup-delay readability | `ItemEntityRef::pickup_delay` | generated host `:1563` (signed; vanilla `hasPickUpDelay` is delay > 0) | **open** |
| item-entity discard | `EntityRef::discard` | generated host `:1343` ("Removes the entity with no death and no loot"); XP precedent | **open** |
| powered read | `LevelRef::has_neighbor_signal` | in-port machines at this pin | **open** |
| inventory insert (all-or-nothing) | `breakerplacer::add_drops` trial on a clone + `runtime::breaker_can_add`'s room rule | slice 26/27 precedents | **open** |
| FE buffer | — | upstream declares none (`TileEntityInventoryBase`, no `CustomEnergyStorage` on the tile) | **open as absent-by-design** |
| slots | `event.entity.items`; `Registrar::block_container` | slice 26 `breaker_container()` shape, six slots | **open** |
| pulse toggle click | `BlockPart::use_item_on` with held `minecraft:redstone_torch` | slice 26/27 breaker, proven in game | **open** |
| comparator | `has_analog_output`/`analog_output` + `support::publish_analog_value` | inventory fill (base tile, no override) | **open** |
| filter screen (12 `SlotFilter` slots + 4 buttons) | — | no single-player mod screen (slice 2 measurement) | **blocked(no-single-player-mod-screen)** — rule stored on the BE, set via the harness `filter` command |
| GUI screen | — | same | **blocked(no-single-player-mod-screen)** |

### Behaviour (from the artefact)

`TileEntityRangedCollector.activateOnPulse` (`cd9d9c63:69-87`) has **no cycle counter and no
FE cost**: `serverTick` calls it every tick while unpowered in level mode (`:99-101`), and a
pulse-mode collector sweeps once per rising edge (`BlockContainerBase.updateRedstoneState`).
The sweep takes `AABB(pos-6, pos+6)` on every axis (`RANGE = 6`, `:42,70` — the max is
`pos + 6`, not `pos + 1 + 6`) and, for each alive item entity with no pickup delay, checks
`filter.check`, then `StackUtil.canAddAll` — only a stack whose whole fits is added
(`addAll`) and its entity discarded (`:72-82`). The filter is
`FilterSettings(12, true, false, false, false)` (`:43`): twelve slots, whitelist by default,
no mod/damage/NBT matching. Its `check` (`FilterSettings:196-207`) makes a **fresh collector
accept nothing** (`needsCheck` is true under a whitelist, and no match answers
`!whitelist = false`); only an empty *blacklist* accepts everything. The booklet says the
same thing from the player's side: collectors need their filter set.

| Item | Upstream | This port |
|---|---|---|
| slots | 6, manual-only acceptor (`super(..., 6)` `:46`; `getAcceptor: !automation` `:110-112`) | `block_container` 6 slots, inputs `[]`, outputs all 6 (`src/collector.rs::collector_container`) |
| sweep | every tick unpowered in level mode, else once per rising edge (`:99-101`, `BlockContainerBase:155-161`) | `runtime::RangedCollector::tick` (the slice-26 edge sample, no cycle); every-tick, powered-freeze and pulse-edge rules unit-tested and proven in game |
| box | `AABB(pos-6, pos+6)` every axis (`:70`) | `runtime::ranged_collector_box`; the in-box (x=2.5) drop is collected and the x=8.5 drop (box ends at 6) stands in game |
| pickup delay | only `!hasPickUpDelay()` entities are taken (`:73`) | `ItemEntityRef::pickup_delay` == 0 or less (vanilla's predicate); a 32767-delay stack stands until its delay is cleared, then lands whole (proven in game) |
| filter | 12 slots, whitelist default, item-only matching at the default flags (`FilterSettings:43,196-207`) | `runtime::RangedCollector::accepts` (a match answers the whitelist flag); stored on the BE, set through `/actuallyadditions filter` (harness stand-in for the blocked filter screen) |
| collection | `canAddAll` then `addAll` then `discard` (`:78-82`) | all-or-nothing trial add on a clone (`add_drops`, components included), discard only on a full landing, slots restored if the discard is refused |
| comparator | inventory fill (`TileEntityInventoryBase.getComparatorStrength`, no override here) | `inventory_fill_signal` over the six slots |
| saved state | `Filter` compound (syncable), `Redstone`, `IsPulseMode` | `pulse`/`redstone`/`filter_blacklist`/`filter_count`/`filter_N` in the BE compound, clamped on read/restore |
| block props | `defaultPickProps()` — stone copy, strength 1.5/10, stone sound (`BlockRangedCollector:30`) | furnace template (the XP Solidifier's route: its jar blockstate is the same single `""` variant), hardness 1.5, resistance 10, stone sounds; pickaxe tag member |
| own craft | ` V /EHE/ C ` keys `iron_casing`, `c:ender_pearls`, hopper, `void_crystal` | **not carried** — `void_crystal` is not shipped (dead data, as slices 23–27) |
| break carry | loot is a plain self-drop, no component copy | nothing added to the break allowlist: a broken collector loses its filter/mode, upstream's own behaviour; the restored clamp is unit-tested and ready |

### Upstream defects fixed

None found in the collection rule itself: the trial-add discards an entity only when its
whole stack landed, exactly upstream's `canAddAll` + `addAll` + `discard` order, and the
empty-whitelist default is upstream's stated filter design (the booklet's white/blocklist),
reproduced faithfully rather than "fixed" into collect-all — the e2e proves the fresh
collector standing inert before its filter is set.

### Deviations

- **The filter is set by a harness command.** The twelve filter slots and four mode buttons
  live in the collector's GUI (`ContainerRangedCollector`), which this pin cannot show in
  single player (`blocked(no-single-player-mod-screen)`). The filter rule itself is stored
  on the block entity and set through `/actuallyadditions filter <pos> <item>` (whitelist
  exactly that item), the auto-split command's precedent for a GUI control this port cannot
  show. The mod/damage/NBT matching buttons stay at upstream's defaults (false), so matching
  is on the item id alone.
- **No collection particles.** Upstream sends five `CLOUD` particles at a collected item
  (`:80`); the port discards the entity without them (no particle surface is claimed).
- **No GUI** (`blocked(no-single-player-mod-screen)`): a right click inserts, a torch
  toggles, an empty hand reads the status, `/actuallyadditions filter` sets the filter and
  `/actuallyadditions take` is the harness slot route.
- **Break-state carry:** upstream's loot copies nothing, so the port strips nothing and
  carries nothing; the restored clamp (`restored_ranged_collector`) is unit-tested.

### TDD

- RED: `sdk-test-red-rangedcollector.log`, exit 101, **164 passed / 7 failed** — named
  `todo!()` failures for the tick rule (level/pulse), the filter accept rule, the harness
  filter setter, the box, the delay predicate and the restored clamp.
- GREEN: **173 passed, 0 failed** (164 + 7 `runtime::` collector rules + 2
  `src/collector.rs` glue tests), `Compiling actuallyadditions v0.2.30` —
  `sdk-test-0.2.30.log`. Clippy `-D warnings` exit 0; `cargo fmt --check` exit 0 (fix scoped
  local); recipe-keys exit 0 (`10 recipe(s), 44 craftable, 0 blocked, 0 failure(s)`).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.30.log`, 0.2.30)

```
  before the filter is set: Ranged Collector at 0,100,-50: inv empty (comparator 0, mode Deactivation, powered off, filter whitelist none, t=23285) (cobble in box=1)
  filter: filter actuallyadditions:ranged_collector at 0,100,-50: whitelist minecraft:cobblestone
  after the filter: Ranged Collector at 0,100,-50: inv minecraft:cobblestone x1@0 (comparator 1, mode Deactivation, powered off, filter whitelist minecraft:cobblestone, t=23313) (cobble in box=0)
  take: took minecraft:cobblestone x1 from actuallyadditions:ranged_collector at 0,100,-50 slot 0 into player slot 0
  after the take: Ranged Collector at 0,100,-50: inv empty (comparator 0, mode Deactivation, powered off, filter whitelist minecraft:cobblestone, t=23341)
  dirt in the box, unwhitelisted: Ranged Collector at 0,100,-50: inv empty (comparator 0, mode Deactivation, powered off, filter whitelist minecraft:cobblestone, t=23397) (dirt in box=1)
  outside drop after 30 ticks: Ranged Collector at 0,100,-50: inv empty (comparator 0, mode Deactivation, powered off, filter whitelist minecraft:cobblestone, t=23447) (cobble at 8.5=1)
  delayed cobblestone x2 in the box: Ranged Collector at 0,100,-50: inv empty (comparator 0, mode Deactivation, powered off, filter whitelist minecraft:cobblestone, t=23507) (cobble in box=1)
  after the delay cleared: Ranged Collector at 0,100,-50: inv minecraft:cobblestone x2@0 (comparator 1, mode Deactivation, powered off, filter whitelist minecraft:cobblestone, t=23525) (cobble in box=0, dirt in box=1)
  powered rig: Ranged Collector at 18,100,-50: inv empty (comparator 0, mode Deactivation, powered on, filter whitelist minecraft:cobblestone, t=23557)
  powered, drop waiting: Ranged Collector at 18,100,-50: inv empty (comparator 0, mode Deactivation, powered on, filter whitelist minecraft:cobblestone, t=23615) (cobble in its box=1)
  after unpowering: Ranged Collector at 18,100,-50: inv minecraft:cobblestone x1@0 (comparator 1, mode Deactivation, powered off, filter whitelist minecraft:cobblestone, t=23633) (cobble in its box=0)
  after the torch click: Ranged Collector at 36,100,-50: inv empty (comparator 0, mode Pulse, powered off, filter whitelist minecraft:cobblestone, t=23721)
  pulse mode, no signal: Ranged Collector at 36,100,-50: inv empty (comparator 0, mode Pulse, powered off, filter whitelist minecraft:cobblestone, t=23779) (cobble in its box=1)
  after the rising edge: Ranged Collector at 36,100,-50: inv minecraft:cobblestone x1@0 (comparator 1, mode Pulse, powered on, filter whitelist minecraft:cobblestone, t=23797) (cobble in its box=0)
```

Exact accounting: a fresh collector (empty whitelist) leaves its clear-delay in-box drop
standing (`cobble in box=1`, inv empty, `filter whitelist none`); the harness filter
whitelists cobblestone and the sweep collects exactly `minecraft:cobblestone x1@0`
(comparator 1, entity gone from the parsed `ctl entities` box count, taken x1 -> comparator
0). Unwhitelisted dirt in the same box and a cobblestone at x=8.5 (box ends at 6) both stand
untouched; a whitelisted x2 stack with delay 32767 stands until `data modify … PickupDelay`
clears it, then lands whole as `x2@0` with the dirt still standing. The powered rig sweeps
nothing while `powered on` and collects once unpowered; the pulse rig waits through 40
unsignalled ticks and sweeps once on the rising edge. Counterfactual
`SELFTEST=ranged-collector`: `FAIL: SELFTEST ranged-collector: the whitelisted drop was
collected to slot 0 (the real assertion); the flipped assertion 'the inventory stays empty'
fails, so the real one can fail` + `EXIT:1`
(`e2e-launcher-selftest-ranged-collector-0.2.30.log`). Long-range breaker/breaker/placer/XP/
lava/fluid/oil/coffee/ferment legs and the unmodded control green in the same default run.
No screenshot: the run is `--headless` ctl only, so no visual check is claimed.

### Harness facts measured while getting there

1. **`data modify entity … PickupDelay set value 0s` works at this pin** (`{"ok":true}`,
   "Modified entity data of Cobblestone") — the delay differential clears the delay through
   the game's own data command instead of a bespoke write, and the next sweep collects the
   same entity.
2. **`ctl entities` positions are the `pos` field** (`.pos[0..2]`), and the type filter
   `item` returns dropped-item entities with `.item.item` / `.item.count`; the collector
   leg counts entities inside the ±6 box from those (`rc_items`), so "entity gone" is a
   parsed count, not an absence of errors.
3. **`cargo fmt` forwarded does not sync sources back** (slice 26/27's measurement): the
   fix landed with a scoped-local (`BUILD_LOCAL=1`) fmt-fix lease, after which the forwarded
   `cargo fmt --check` reads exit 0.
4. **The e2e guard's idle limit is read from the slot process's environment**:
   `E2E_IDLE_TIMEOUT=3600 E2E_LEG_TIMEOUT=14400` exported to `build-slot.sh e2e` itself.

### Ladder (0.2.30, slot `W28-actuallyadditions`, `CARGO_INCREMENTAL=0`)

| Step | Result |
|---|---|
| tests (forwarded) | **173 passed, 0 failed** — `sdk-test-0.2.30.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.30.log` |
| format (forwarded check; fix scoped local) | exit 0 — `sdk-fmt-0.2.30.log` |
| recipe keys | exit 0, `10 recipe(s), 44 craftable, 0 blocked` — `check-recipe-keys-0.2.30.log` |
| package ×2 (scoped local) | **395,574 B**, 383 entries, byte-identical — `sdk-build{,-second}-0.2.30.log` |
| check (scoped local) | `actuallyadditions 0.2.30 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.30.log` |
| fits (scoped local) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.30.log` |
| launcher build (scoped local) | `native-11cd443-7808e3310ded built and selected`, exit 0 — `launcher-build-0.2.30.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.30.log` |
| counterfactual | `SELFTEST=ranged-collector` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-ranged-collector-0.2.30.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 (25 logs including this slice's two copied into `repin-11cd443/`; the stale truncated `repin-11cd443/e2e-launcher.log` duplicate, sha256 `918ff03e…` identical to slices 20–27's removed copies, removed again) and `actuallyadditions-e2e --strict` exit 0 (43 logs) |

Artifact: `actuallyadditions.hmod`, **395,574 B**, sha256
`bd73a9d6d19b9ad84978c4c2f14c305b016c391b03e98fc2ac4cabb71c46ed6b`, **383 entries**
(0.2.29: 374; +8 content files — blockstate/items/models/texture+mcmeta/loot/declaration —
+1 source file), no `Cargo.lock` packed (R9). Content carry reproducible: assemble + stamp
rerun byte-identical (363 files).

### Coverage (slice 28)

| Family | State |
|---|---|
| ranged collector block + item, loot, models/textures, creative tab, pickaxe tag | **tested** — `expect_block` reads the block at all three rigs; id refused on the unmodded control |
| fresh empty-whitelist default (inert until filtered) | **tested** — clear-delay drop standing (`filter whitelist none`, cobble in box=1) before the harness filter |
| in-box whitelisted drop collected whole to slot 0, entity gone | **tested** — `cobblestone x1@0`, box count 1 -> 0, taken x1, comparator 1 -> 0 |
| unwhitelisted in-box drop untouched | **tested** — dirt entity standing, inv empty, through the delayed-stack leg |
| outside-box control untouched | **tested** — cobblestone at x=8.5 standing, inv empty |
| pickup-delay gate (32767 waits, cleared delay collects) | **tested** — x2 stack standing, then `x2@0` after `data modify … PickupDelay` |
| powered freeze + resume | **tested** — `powered on` with drop waiting (inv empty, entity present), collected x1 on unpower |
| pulse toggle + rising edge | **tested** — torch click -> `mode Pulse` (torch never placed), 40 unsignalled ticks inert, edge collects x1 |
| room gate (a stack that fits nowhere leaves its entity standing) | **unit-tested** via the `breaker_can_add` rule the trial add shares; no full-inventory leg in game |
| every-tick level sweep (no 15-tick cycle) | **unit-tested** (`RangedCollector::tick`); in game the first sweep lands within the 30-tick wait |
| comparator (inventory fill) | **tested** — 1 at x1/x2, 0 empty (info line); analog hook + mirror declared |
| filter screen (12 slots + mode buttons) | **blocked(no-single-player-mod-screen)** — harness `filter` command stands in (one-item whitelist) |
| mod/damage/NBT filter matching | **not ported** — upstream defaults are false; the GUI buttons that flip them are the blocked screen above |
| own craft (`iron_casing` + ender pearl tag + hopper + `void_crystal`) | **not carried** — `void_crystal` not shipped |
| break-state carry (filter/mode on the item) | **not ported** — upstream loot copies nothing; restored clamp unit-tested |
| collection particles (`CLOUD`) | **not ported** — cosmetic, no surface claimed |
| GUI | **blocked(no-single-player-mod-screen)** |
| everything 0.2.29 shipped (long-range breaker, breaker/placer, XP, lava, fluid, oil, coffee, ferment, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.30)

> **0.2.30 — the Ranged Collector.** Six slots and no FE buffer: every tick while unpowered
> (or once per redstone rising edge in pulse mode) it sweeps the ±6 box for dropped items
> carrying no pickup delay, adding each whole stack its filter accepts and discarding its
> entity; a fresh collector's empty whitelist accepts nothing until the filter is set (here
> through the harness `/actuallyadditions filter` command, the filter screen being
> `blocked(no-single-player-mod-screen)`). Its in-game proof is a whitelisted cobblestone
> collected whole to slot 0 with the entity gone, unwhitelisted dirt and an outside-box drop
> standing untouched, a pickup-delayed x2 stack waiting until its delay clears, a powered
> rig sweeping nothing until unpowered, and a pulse rig sweeping once on its edge. Package:
> 383 entries, **395,574 B**, sha256 `bd73a9d6…ed6b`; check, fits and the launcher build
> exit 0, two builds byte-identical, gate 1/1, e2e `PASS`/`EXIT:0` with
> `SELFTEST=ranged-collector` `FAIL`/`EXIT:1`.

## Slice 29 (0.2.31, 2026-12-12) — the Vertical Digger

**Family / gap line** (slice 28's `## Next slice (0.2.31)` below): the Vertical Digger
(`actuallyadditions:vertical_digger`), gating its column-break/FE surfaces at `11cd443` first.
The jar inventory (one blockstate with four horizontal `facing` variants, block/item models,
`vertical_digger_front` / `vertical_digger_side_a` / `vertical_digger_top_animation` textures,
plain self-drop loot table, shaped craft `IRI/RCR/IDI` keying `empowered_void_crystal`, the
`actuallyadditions:drills` tag, `iron_casing` and `c:storage_blocks/redstone`) and the upstream
sources at `cd9d9c63` read before any code (`TileEntityVerticalDigger.java:48-266`,
`BlockVerticalDigger.java:30-52`, `TileEntityPhantomface.upgradeRange:43-55`,
`CommonConfig` miner lists, booklet `miner.text.1`: "Its default radius is <range>, but much
like Phantomfaces, the Digger's range can be upgraded by placing 3 or less Phantom Boosters
above it"); gate log `evidence/actuallyadditions/repin-11cd443/gate-verticaldigger-0.2.31.log`
(fresh pin greps, re-derived, not assumed from slices 26/27).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Report:
`var/migration/slice-actuallyadditions-verticaldigger.md`.

### Gate verdicts (pin 11cd443) — every core part OPEN; no pulse mode exists on this tile

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| BE tick | `BlockEntityPart::block_entity_tick` | in-port machines at this pin | **open** |
| periodic cadence | `LevelRef::game_time` (`% 5`, upstream's `ticksElapsed % 5`) | generated host `:1944`; support precedent | **open** (global phase, deviation below) |
| powered read | `LevelRef::has_neighbor_signal` | generated host `:2012` | **open** |
| pulse toggle | — | `TileEntityVerticalDigger` overrides neither `isRedstoneToggle` (base `false`) nor `activateOnPulse`; upstream has no pulse mode on this tile | **open as absent-by-design** — a neighbour signal only freezes the walk |
| non-player break with drops, per mined cell | `LevelRef::destroy_block(host,pos,drop,tool,collect)` | generated host `:2344`; slice 26 proven in game | **open** |
| drop preview for the room gate | `LevelRef::block_drops(host,pos,tool,entity)` | generated host `:2480` | **open** |
| unbreakable gate | `BlockStates::destroy_speed` (`>= 0` required, `:149`) | vocab `block_states.rs:125`; slice-26 usage | **open** |
| block read + ore tag | `LevelRef::block`; `Host::block_in_tag` | generated host `:1881`; `host/tags.rs:21`; in-port fluid precedent (`fluid_in_tag`) | **open** (two-tag deviation below) |
| build-height floor | `LevelRef::height` → `(min_y, height)` | generated host `:1911`; `host/levels.rs:421-426` | **open** |
| range upgrade (boosters above) | block reads of the cells at +1..+3 | `TileEntityPhantomface.upgradeRange:43-55` re-derived | **open** as a rule; the Phantom Booster block itself is not shipped (below) |
| FE buffer | `Registrar::block_energy` (`ModEnergyBuffer`) | in-port long-range breaker precedent | **open** |
| FE charging (harness) | `/actuallyadditions charge` through the capability | in-port harness command, allowlisted for this block | **open** |
| slots / container | `event.entity.items`; `Registrar::block_container` | slice-26 `breaker_container()` reused (9, manual-only) | **open** |
| ore-only toggle + reset buttons (GUI) | — | no single-player mod screen (slice 2 measurement) | **blocked(no-single-player-mod-screen)** — mode set via the harness `ores` command; the reset-walk button is not ported |
| GUI screen | — | same | **blocked(no-single-player-mod-screen)** |

### Behaviour (from the artefact)

`TileEntityVerticalDigger.serverTick` (`cd9d9c63:98-135`) is not a single column: while no
neighbour signal powers it, every fifth tick (`ticksElapsed % 5 == 0`, `:102`) it mines **one**
cell and advances. The cursor starts at the layer under the machine (`checkY` sentinel
`minBuildHeight - 1` on load, reset to `posY - 1`), `checkX/checkZ` at `-range`, and walks the
layer in raster order (x, then z), then down one layer (`:106-124`), resting when the cursor
reaches `minBuildHeight` (`:104` — the bottom layer itself is never mined). `mine()`
(`:137-172`) first gates on the buffer holding the mode's cost (650 FE, or 1,950 FE in ore-only
mode), then breaks the cursor's cell only when the fake AIOT harvests it, its destroy speed is
>= 0, it is minable (not blacklisted; in ore-only mode an ore by item/block tag or the extra
whitelist), the harvest chance passes and the slots hold its drops — charging the cost for that
block alone. Air, refused and chance-failed cells advance free; an unpayable call or drops that
fit nowhere stall the walk on that cell (returns false, no advance). The range is
`DEFAULT_RANGE = 2` upgraded by `TileEntityPhantomface.upgradeRange`: each consecutive Phantom
Booster in the cells directly above (up to three) doubles it. The booklet: "When mining a
block, it uses about <rf> CF … Its default radius is <range>". The config lists
`verticalDiggerBlacklist` and `verticalDiggerExtraWhitelist` both default to **empty**, so the
default-config behaviour is: mine everything breakable, ores only in ore-only mode.

| Item | Upstream | This port |
|---|---|---|
| slots | 9, manual-only acceptor (`super(..., 9)` `:63`; `getAcceptor: !automation` `:218-220`) | slice 26's `breaker_container()`; player click inserts, automation cannot (`src/digger.rs::declare`) |
| buffer | `CustomEnergyStorage(200000, 2000, 0)` (`:52`) | `block_energy` 200,000 / 2,000 in / 0 out, all faces; the tick spends the saved `energy` int |
| cadence | one cell per fifth server tick while unpowered (`:102`) | `game_time % 5 == 0` while `has_neighbor_signal` is false (global phase instead of a per-tile counter, deviation below) |
| walk order | top layer first (directly under the machine), x then z raster, then down (`:106-124`) | `runtime::VerticalDigger` cursor (`ensure_started`/`advance`); the in-game shaft proves cells in order |
| per-block cost | 650 FE, 1,950 FE ore-only (`:50,138-140`), charged only on a break | `runtime::digger_mine`; exact FE parsed before/after in game (15,600 for the layer, 650 one block, 1,950 the ore) |
| stall rules | no FE or drops-fit-nowhere returns false — cursor stays (`:141,164`) | pure rule; the uncharged rig stalls at `check -2,99,-2` in game |
| range | 2, doubled per consecutive Phantom Booster above, max 16 (`:51`, `upgradeRange`) | `runtime::digger_range` over the three cells above; default 2 proven (±2 boundary cells stand), boosters unshipped (below) |
| ore-only mode | GUI button 0 toggles `onlyMineOres` (`:224-226`); GUI only | harness `/actuallyadditions ores` command toggles the saved flag (the filter/autosplit precedent); cost triples |
| reset walk | GUI button 1 resets the cursor to the top (`:227-231`) | **not ported** — the GUI button is the blocked screen; a fresh digger starts at the top |
| blacklist / extra whitelist | config lists, both empty by default (`CommonConfig:62-67`) | empty defaults reproduced (nothing ported to configure); ore-only admits the two tags below |
| redstone | no toggle override: a neighbour signal freezes the walk; no pulse mode | powered rig proven frozen, resumes unpowered; no pulse leg exists to run |
| facing | `DirectionalBlock.HORIZONTAL_FACING` (four-dir), placement opposite the horizontal look (`BlockVerticalDigger`, jar blockstate) | furnace template (jet horizontal `facing` + `lit` bound per facing in the blockstate, the coal-generator patch); facing is cosmetic — the shaft is symmetric |
| comparator | inventory fill (`TileEntityInventoryBase.getComparatorStrength`) | `inventory_fill_signal` over the nine slots; info line + analog mirror publish |
| saved state | `Energy` + `OnlyOres` saved; cursor sync-only (`:67-90`) | `energy`/`ores`/`checkx`/`checky`/`checkz` ints in the BE compound (cursor saved here — deviation below), clamped on read/restore |
| block props | `defaultPickProps(8F, 30F)` — stone copy, strength 8/30, stone sound (`BlockVerticalDigger:34`) | furnace declaration, hardness 8.0, resistance 30.0, stone sounds; pickaxe tag member |
| own craft | `IRI/RCR/IDI` keys `empowered_void_crystal`, `actuallyadditions:drills`, `iron_casing`, `c:storage_blocks/redstone` | **not carried** — `empowered_void_crystal` and the drills tag are not shipped (dead data, as slices 23–28) |
| break carry | loot is a plain self-drop, no component copy | nothing added to the break allowlist: a broken digger loses its FE/cursor, upstream's own behaviour; the restored clamp is unit-tested and ready |

### Upstream defects fixed

- **Each mined cell's drops are computed with no tool.** `TileEntityVerticalDigger:150` calls
  `Block.getDrops(state, level, pos, be)` — no tool — so tool-gated drops (stone ->
  cobblestone, ores) roll empty, while `:149` gates each break on the fake player's netherite
  AIOT being the correct tool and `:151` on its harvest chance. The port passes the netherite
  pickaxe as the tool to the pin's `destroy_block`/`block_drops` preview, so the promised drop
  is the collected one — slice 26's fix, now underground. Pinned by
  `the_digger_charges_650_fe_or_triple_in_ore_mode` and the in-game coal drop below (the coal
  ore cell yields `minecraft:coal`, which the no-tool roll would have vaporized).
- **Kept, not fixed:** the walk resting at `minBuildHeight` without mining that layer, and the
  free step-over of air/standing cells — both are upstream's stated walk rules, reproduced
  exactly and unit-tested (`VerticalDigger::finished`).

### Deviations

- **Ore-only admits two block tags.** Upstream's `isMinable` admits a cell whose clone stack is
  in NeoForge's `c:ores` item tag or whose state is in its `c:ores` block tag (`:182`). At 26.3
  the merged `c:ores` **block** tag carries only this package's black-quartz entry (vanilla
  ores are in `minecraft:ores`: `coal_ores`, `iron_ores`, …), so the port admits
  `block_in_tag(.., "c:ores") || block_in_tag(.., "minecraft:ores")`. Measured the hard way:
  with `c:ores` alone the in-game coal ore read as standing and the walk descended past the
  floor. The item-tag half has no typed block-entity surface claimed here; the block tags cover
  the vanilla and modded ore families this package ships.
- **The walk cursor is saved.** Upstream's cursor is sync-only (`writeSyncableNBT` skips it for
  `SAVE_BLOCK`, `:70-74`), so a reloaded digger restarts at its top layer; this port saves
  `checkx/checky/checkz` in the BE compound, so a reloaded digger resumes its walk. Recorded,
  not hidden — the restart is arguably the worse behaviour, but it is upstream's.
- **Cadence phase is the level's game time**, not a per-tile tick counter: every digger mines
  on the same fifth tick. Upstream's `ticksElapsed` phase differs per tile; observable only as
  which fifth tick a given digger fires on.
- **Liquids are left standing** (slice 26's deviation, kept): a water/lava/bubble cell is a
  standing cell — stepped over, no charge — rather than drained. Upstream's destroy-speed gate
  admits a liquid (speed 0) and its empty drop list would clear the cell.
- **Phantom Booster range upgrade is rule-only.** `runtime::digger_range` implements
  `upgradeRange` exactly (consecutive boosters above, capped at three, 2 -> 16) and the glue
  surveys the three cells above every mining tick, but the `actuallyadditions:phantom_booster`
  block is a later family this package does not ship, so no in-game rig can raise the range
  yet. The default ±2 boundary is proven in game.
- **No GUI** (`blocked(no-single-player-mod-screen)`): a right click inserts, an empty hand
  reads the status, `/actuallyadditions ores` flips ore-only mode, `/actuallyadditions charge`
  fills the buffer through its capability and `/actuallyadditions take` is the harness slot
  route. The GUI reset-walk button (`onButtonPressed` 1) has no stand-in.
- **Break-state carry:** upstream's loot copies nothing, so the port strips nothing and carries
  nothing; the restored clamp (`restored_vertical_digger`) is unit-tested.

### TDD

- RED: `sdk-test-red-verticaldigger.log`, exit 101, **173 passed / 6 failed** — named `todo!()`
  failures for the range upgrade, the two FE costs, the step-over rule, the stall rule, the
  raster walk and the restored clamp.
- GREEN: **181 passed, 0 failed** (173 + 6 `runtime::` digger rules + 2 `src/digger.rs` glue
  tests), `Compiling actuallyadditions v0.2.31` — `sdk-test-0.2.31.log`. Clippy `-D warnings`
  exit 0; `cargo fmt --check` exit 0 (fix scoped local); recipe-keys exit 0
  (`10 recipe(s), 44 craftable, 0 blocked, 0 failure(s)`).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.31.log`, 0.2.31)

```
  uncharged: Vertical Digger at 0,100,-60: inv empty (comparator 0, check -2,99,-2, ores off, powered off, energy 0/200000 FE, t=24157) | first cell=minecraft:stone
  charged shaft: Vertical Digger at 0,100,-60: inv minecraft:cobblestone x23@0, minecraft:coal x1@1 (comparator 1, check -2,98,-2, ores off, powered off, energy 0/200000 FE, t=24593) | first=minecraft:air centre=minecraft:bedrock last=minecraft:air below=minecraft:stone outx=minecraft:stone outz=minecraft:stone
  take: took minecraft:cobblestone x23 from actuallyadditions:vertical_digger at 0,100,-60 slot 0 into player slot 0
  after the take: Vertical Digger at 0,100,-60: inv minecraft:coal x1@1 (comparator 1, check -2,98,-2, ores off, powered off, energy 0/200000 FE, t=24833)
  powered digger: Vertical Digger at 36,100,-60: inv empty (comparator 0, check -,-,-, ores off, powered on, energy 650/200000 FE, t=25111) | first cell=minecraft:stone
  after unpowering: Vertical Digger at 36,100,-60: inv minecraft:cobblestone x1@0 (comparator 1, check -1,99,-2, ores off, powered off, energy 0/200000 FE, t=25321) | first cell=minecraft:air
  ores: ores actuallyadditions:vertical_digger at 54,100,-60: on
  ore-only shaft: Vertical Digger at 54,100,-60: inv minecraft:coal x1@0 (comparator 1, check 0,99,-2, ores on, powered off, energy 0/200000 FE, t=25551) | stone=minecraft:stone ore=minecraft:air next=minecraft:stone
```

Exact accounting: uncharged, the walk starts at `check -2,99,-2` and stalls — first cell
standing stone, inv empty, 0 FE. Charged to exactly 15,600 FE (24 breakable cells of the top
5x5 layer at 650 FE), it removes that layer in raster order past the bedrock centre cell —
which stands — collecting `minecraft:cobblestone x23@0` plus `minecraft:coal x1@1` from the
coal ore in the layer's last cell (the pickaxe-tool drop), comparator 1, taken x23 leaving
exactly the coal; the buffer reads exactly 0 and the cursor stalls at `-2,98,-2` with the layer
below untouched, and the stone cells one block past the ±2 boundary on +x and +z stand. The
powered rig at 650 FE spends nothing and mines nothing while `powered on` (its cursor never
starts, `check -,-,-`), then mines exactly one cell for its 650 FE once unpowered. Ore-only
mode (harness `ores` command) steps over its first stone cell free and breaks only the coal
ore for exactly 1,950 FE (`coal x1@0`, 0 left, stalled at `check 0,99,-2` on the next stone).
Counterfactual `SELFTEST=vertical-digger`: `FAIL: SELFTEST vertical-digger: the charged digger
mined its layer to cobblestone x23@0 and coal x1@1 (the real assertion); the flipped assertion
'the inventory stays empty' fails, so the real one can fail` + `EXIT:1`
(`e2e-launcher-selftest-vertical-digger-0.2.31.log`). Ranged-collector/long-range-breaker/
breaker/placer/XP/lava/fluid/oil/coffee/ferment legs and the unmodded control green in the same
default run. No screenshot: the run is `--headless` ctl only, so no visual check is claimed.

### Harness facts measured while getting there

1. **`take_block` has its own kind gate** (`src/breakerplacer.rs`): routing the digger through
   the harness `take` command in `support.rs` was not enough — the first default leg failed at
   "has no take slot" with the shaft already mined exactly. The gate now names the digger too.
2. **The ore tag at 26.3 is split** (see Deviations): `c:ores` (block) carries only
   `#c:ores/black_quartz` in this package; vanilla ores are under `minecraft:ores`. The first
   ore-mode leg walked its whole shaft down through air to y=32 with the buffer untouched —
   the parsed `check` line is what showed it.
3. **A one-cell poll window races a 5-tick cadence.** The powered rig first missed its exact
   `x1@0, 5850 FE` read because the digger mined ten cells between polls; charging exactly one
   block's fee (650 FE) makes the resume observation exact at any poll rate.
4. **A selftest leg can die at launch under memory pressure** (1 GB available at one point):
   the first selftest attempt exited 1 with no `FAIL:` verdict, which the strict log gate
   rightly refuses. Re-running it reached the real flipped assertion.
5. **The stale truncated `repin-11cd443/e2e-launcher.log`** (sha256 `918ff03e…`, a Dec 9 copy)
   reappeared twice during the slice and was removed again, as in slices 20–28.
6. **`cargo fmt` forwarded does not sync sources back** (slice 26/27/28's measurement): the fix
   landed with a scoped-local (`BUILD_LOCAL=1`) fmt-fix lease. The slot runner's local cwd is
   the campaign root, so the lease must name the script by its full port path.
7. **The e2e guard's idle limit is read from the slot process's environment**:
   `E2E_IDLE_TIMEOUT=3600 E2E_LEG_TIMEOUT=14400` exported to `build-slot.sh e2e` itself.

### Ladder (0.2.31, slot `W29-actuallyadditions`, `CARGO_INCREMENTAL=0`)

| Step | Result |
|---|---|
| tests (forwarded) | **181 passed, 0 failed** — `sdk-test-0.2.31.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.31.log` |
| format (forwarded check; fix scoped local) | exit 0 — `sdk-fmt-0.2.31.log` |
| recipe keys | exit 0, `10 recipe(s), 44 craftable, 0 blocked` — `check-recipe-keys-0.2.31.log` |
| package ×2 (scoped local) | **414,885 B**, 395 entries, byte-identical — `sdk-build{,-second}-0.2.31.log` |
| check (scoped local) | `actuallyadditions 0.2.31 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.31.log` |
| fits (scoped local) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.31.log` |
| launcher build (scoped local) | `native-11cd443-14df3d4d5e65 built and selected`, exit 0 — `launcher-build-0.2.31.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.31.log` |
| counterfactual | `SELFTEST=vertical-digger` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-vertical-digger-0.2.31.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 (27 logs including this slice's two copied into `repin-11cd443/`; the stale truncated `repin-11cd443/e2e-launcher.log` duplicate, sha256 `918ff03e…`, removed again as in slices 20–28) and `actuallyadditions-e2e --strict` exit 0 (45 logs) |

Artifact: `actuallyadditions.hmod`, **414,885 B**, sha256
`c637ba9dcfc8c6dfd97333b4fc92cded781fc746b3617c206856fde475279e62`, **395 entries**
(0.2.30: 383; +11 content files — blockstate/items/models/textures+mcmeta/loot/declaration —
+1 source file), no `Cargo.lock` packed (R9). Content carry reproducible: assemble + stamp
rerun byte-identical (374 files).

### Coverage (slice 29)

| Family | State |
|---|---|
| vertical digger block + item, loot, models/textures, creative tab, pickaxe tag | **tested** — `expect_block` reads the block at all three rigs; id refused on the unmodded control |
| uncharged stall at the first cell | **tested** — `check -2,99,-2`, first cell stone standing, inv empty, 0 FE |
| charged top-layer walk in raster order, exact FE, exact drops | **tested** — 15,600 FE -> 0, `cobblestone x23@0, coal x1@1`, taken x23, comparator 1, cells parsed air/bedrock/below-stone |
| range boundary (±2 in, ±3 out on +x/+z) | **tested** — outx/outz stone standing after the layer |
| powered freeze + resume (no pulse mode upstream) | **tested** — `powered on`, 650 FE kept, cell standing; unpowered mines exactly one cell to 0 FE |
| ore-only mode: stone stepped over free, ore at triple cost | **tested** — harness `ores` on, stone standing, coal ore broken, 1,950 -> 0, stalled at `check 0,99,-2` |
| stall on drops-fit-nowhere | **unit-tested** (`digger_mine` room gate); no full-inventory leg in game |
| raster advance + layer descent + floor rest | **unit-tested** (`VerticalDigger::advance`/`finished`); layer descent proven in game by the `-2,98,-2` stall |
| Phantom Booster range upgrade (2 -> 4 -> 8 -> 16) | **unit-tested** (`digger_range`); the booster block is not shipped, so no in-game leg |
| comparator (inventory fill) | **tested** — 1 at x23+coal/x1, 0 empty (info line); analog hook + mirror declared |
| reset-walk GUI button | **not ported** — the GUI button is `blocked(no-single-player-mod-screen)` |
| miner blacklist / extra-whitelist config | **not ported** — upstream defaults are empty lists; the defaults are reproduced |
| own craft (`empowered_void_crystal` + drills tag + iron casing + redstone block tag) | **not carried** — `empowered_void_crystal` and the drills tag are not shipped |
| break-state carry (FE/cursor on the item) | **not ported** — upstream loot copies nothing; restored clamp unit-tested |
| GUI | **blocked(no-single-player-mod-screen)** |
| everything 0.2.30 shipped (ranged collector, long-range breaker, breaker/placer, XP, lava, fluid, oil, coffee, ferment, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.31)

> **0.2.31 — the Vertical Digger.** Nine slots and a 200,000 FE buffer (2,000 a call in, none
> out): every fifth tick while no neighbour signal powers it, it mines one cell of the shaft
> below — a five-by-five square starting at the layer under the machine, walking across then
> down — at 650 FE a block broken (1,950 FE in ore-only mode, which admits only ores),
> stepping over air and unbreakable cells for free and stalling on a cell it cannot pay for or
> whose drops fit nowhere; its half-width is 2, doubled per Phantom Booster above it, and a
> neighbour signal simply freezes the walk (this tile has no pulse mode). Its in-game proof is
> a charged shaft removing its whole top layer for exactly 15,600 FE (cobblestone x23 plus the
> coal ore's coal, the bedrock centre standing, the layer below and the ±2 boundary untouched),
> an uncharged rig stalled on its first cell, a powered rig frozen until unpowered, and
> ore-only mode stepping over stone to break one ore at triple cost. Package: 395 entries,
> **414,885 B**, sha256 `c637ba9d…e62`; check, fits and the launcher build exit 0, two builds
> byte-identical, gate 1/1, e2e `PASS`/`EXIT:0` with `SELFTEST=vertical-digger` `FAIL`/`EXIT:1`.

## Slice 30 (0.2.32, 2026-12-13) — the Automatic Precision Dropper

**Family / gap line** (slice 29's `## Next slice (0.2.32)` above): the Automatic Precision
Dropper (`actuallyadditions:dropper`), gating its faced-side item-spawn surface at `11cd443`
first. The jar inventory (one blockstate with six `facing` variants, block/item models,
`block_dropper_front` / `block_dropper_side` textures over the already-carried
`base_texture` / `base_texture_back` / `base_texture_arrow`, a self-drop loot table copying
the `actuallyadditions:pulse_mode` component, shaped craft `CPC/CDA/CPC` keying
`advanced_coil`, `#c:cobblestones`, a vanilla dropper and `palis_crystal`) and the upstream
sources at `cd9d9c63` read before any code (`TileEntityDropper.java:35-142`,
`BlockDropper.java:27-52`, `FullyDirectionalBlock`, `WorldUtil.dropItemAtSide:209-218`,
`TileEntityBase.respondsToPulses:257-259`, `BlockContainerBase.updateRedstoneState:149-165`,
booklet `dropper.text.1`); gate log
`evidence/actuallyadditions/repin-11cd443/gate-dropper-0.2.32.log` (fresh pin greps,
re-derived, not assumed from slices 26/29).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Report:
`var/migration/slice-actuallyadditions-dropper.md`.

### Gate verdicts (pin 11cd443) — every core part OPEN; GUI blocked only

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| BE tick | `BlockEntityPart::block_entity_tick` | in-port machines at this pin | **open** |
| faced-side item spawn, zero motion | `LevelRef::spawn_item_with_motion(host,x,y,z,stack,motion,pickup_delay)` | generated host `:2699` (`spawn_item` `:2692` beside it) | **open** — motion `[0,0,0]` is upstream's `setDeltaMovement(0,0,0)`; pickup delay 0 (upstream never calls `setPickupDelay`) |
| faced cell from state | `LevelRef::block_property(host,pos,"facing")` | generated host `:1886`; slice-26 `faced_cell` precedent | **open** |
| placement facing (six-dir) | `BlockPart::state_for_placement` + `runtime::facing_for_placement` | slice-26 macro precedent; `FullyDirectionalBlock` opposite-nearest-looking | **open** |
| powered read | `LevelRef::has_neighbor_signal` | generated host `:2012` | **open** |
| pulse rising edge | own saved `Signal` edge in the tick | slice-26/27 precedent; `respondsToPulses` re-derived | **open** as a port-internal rule |
| first-filled slot, count-1 drop | pure rule | `TileEntityDropper.removeFromInventory:93-105`, `doWork:82-91` | **open** (pure, unit-tested) |
| level cycle (reload 5, period 6) | pure rule | `serverTick:69-78` re-read — **not** the breaker's 15 | **open** (pure, unit-tested) |
| slots / container | `Registrar::block_container`; `event.entity.items` | `TileEntityInventoryBase:47-53` acceptor/remover defaults, unoverridden here | **open** — inputs and outputs on all nine slots, unlike the breaker's manual-only acceptor |
| comparator | `has_analog_output`/`analog_output` + `publish_analog_value` | slice-26 precedent, inventory fill | **open** |
| redstone torch toggle | click route | slice-26 precedent (`minecraft:redstone_torch`) | **open** |
| GUI / buttons | — | no single-player mod screen (slice 2 measurement) | **blocked(no-single-player-mod-screen)** — right-click insert and the torch toggle stand in |
| pulse carry on break | upstream loot copies `actuallyadditions:pulse_mode` | component unregistered in this package; slice-26 precedent strips `copy_components` | **open as absent-by-port** (deviation below); restored cycle clamp unit-tested |

### Behaviour (from the artefact)

`TileEntityDropper` extends the shared nine-slot inventory tile with **no FE storage**.
`serverTick` (`:65-80`) runs its `currentTime` cycle only while `!isRedstonePowered &&
!isPulseMode`: tick one reloads 5, the next five ticks count 5 down to 0 and fire — a
**six-tick period**, first firing on the sixth tick (the breaker's reload-15/16-tick shape
was re-derived, not copied). `doWork` (`:82-91`) takes `removeFromInventory(false)` — a copy
of the **first filled slot** (lowest index) — sets its count to **1**, spawns it at the faced
cell's centre (`pos.relative(facing)` + 0.5 on every axis) with zero velocity
(`WorldUtil.dropItemAtSide:209-218`), then shrinks that slot by one **unconditionally** (the
spawn result is ignored upstream; kept, unreachable in a loaded rig). So a count-3 stack
loses exactly one item per firing and the machine walks slot by slot in index order until
empty — the brief's "drops exactly its first slot's stack, slot emptied" is the count-1 case
of this rule, proved as its own leg below. `isRedstoneToggle() == true` (`:107-115`): a
neighbour signal in level mode freezes the countdown where it stands, and in pulse mode a
rising edge fires `doWork` once (`activateOnPulse`, `BlockContainerBase:149-165`); the mode
toggles on a right click holding the config's redstone configurator (default a redstone
torch). The facing is the full six-direction property (`FullyDirectionalBlock`, placement
opposite the nearest looking direction, default north), so the dropper can point up or down
as well as horizontally. The comparator is the shared inventory fill.

| Item | Upstream | This port |
|---|---|---|
| slots | 9, `ACCEPT_TRUE`/`REMOVE_TRUE` defaults unoverridden (`TileEntityInventoryBase:47-53`) | `dropper_container()`: inputs and outputs on all nine, every face |
| buffer | none (no `CustomEnergyStorage`) | none declared; a firing costs nothing |
| level cycle | reload 5, fire on the sixth tick, every sixth tick while unpowered (`:69-78`) | `runtime::Dropper::tick` with `DROPPER_CYCLE_TICKS = 5`; unit-tested period and freeze |
| drop | one item, count-1 copy of the first filled slot, at faced centre, zero velocity (`:82-91`, `WorldUtil:209-218`) | `drop_work`: `spawn_item_with_motion(..., [0,0,0], 0)`, then shrink one |
| powered | neighbour signal freezes the countdown | `has_neighbor_signal` gate in the tick; proven held, then resumes |
| pulse mode | torch toggle; one `doWork` per rising edge (`:107-115`) | saved `pulse` flag flipped by the torch click; own signal edge, slice-26 shape |
| facing | six-direction, opposite nearest looking (`BlockDropper`, jar blockstate) | `state_for_placement` six-dir route; blockstate carries all six variants |
| comparator | inventory fill (shared base) | `inventory_fill_signal`; info line + analog mirror publish |
| saved state | `CurrentTime` sync-only; `IsPulseMode`/`Redstone` saved (`TileEntityBase:109-135`) | `cycle`/`pulse`/`redstone` ints in the BE compound (cycle saved here — deviation below), clamped on read/restore |
| block props | `defaultPickProps()` — stone copy, strength 1.5/10, stone sound (`BlockDropper:30`) | end_rod declaration, hardness 1.5, resistance 10.0, stone sounds; pickaxe tag member |
| own craft | `CPC/CDA/CPC` keys `advanced_coil`, `#c:cobblestones`, `minecraft:dropper`, `palis_crystal` | **not carried** — `advanced_coil` and `palis_crystal` are not shipped |
| break carry | loot copies `actuallyadditions:pulse_mode` only | **not carried** (deviation below); restored clamp unit-tested |

### Upstream defects fixed

- **Kept, not fixed:** `doWork` ignores `dropItemAtSide`'s result (`:88-89`), so against an
  unloaded faced chunk the slot still shrinks and the item is lost. Reproduced exactly (the
  spawn result is ignored before the shrink); it cannot occur in a loaded rig.
- **No defect in the drop itself was found:** the count-1 drop, the first-filled order and
  the six-tick cycle are deliberate (booklet: "drop them straight into the direction you
  point it at"). The one surprise was the brief's whole-stack shorthand, corrected above —
  the artefact wins.

### Deviations

- **One item per firing, not the whole stack.** The slice brief and slice 29's next-slice
  note said "drops exactly its first slot's stack ... slot emptied". Upstream sets the drop
  count to 1 and shrinks by 1 (`:86-89,98`), so only a count-1 stack drops whole. The port
  follows upstream; the e2e proves both shapes (count-1 empties in level mode; count-3 steps
  x3 -> x2 -> x1 across pulse edges).
- **The cycle counter is saved.** Upstream's `CurrentTime` is sync-only (`:43-57`), so a
  reloaded dropper restarts its countdown upstream; this port saves `cycle` in the BE
  compound, so a reloaded dropper resumes its countdown. Same recorded deviation as the
  digger's cursor.
- **No GUI** (`blocked(no-single-player-mod-screen)`): a right click inserts, a held
  redstone torch flips pulse mode (the upstream click, no GUI needed), an empty hand reads
  the status, and `/actuallyadditions take` is the harness slot route.
- **Pulse mode does not travel on the broken item.** Upstream's loot copies the
  `actuallyadditions:pulse_mode` component (`copy_components` include); that component type
  is not registered in this package, so the modifier is stripped from the carried loot table
  exactly as for the breaker pair (slice 26), and a broken-and-replaced dropper comes back
  in level mode. The restored clamp (`restored_dropper`) is unit-tested.
- **Its own craft is not carried** (`advanced_coil`/`palis_crystal` unshipped), as slices
  23–29; the reset recipe (`reset/dropper.json`, a shapeless self-cycle) is likewise not
  carried, as for the breaker.

### TDD

- RED: `sdk-test-red-dropper.log`, exit 101, **181 passed / 4 failed** — named `todo!()`
  failures on the six-tick cycle, the pulse edge, the first-filled rule and the restored
  clamp.
- GREEN: **187 passed, 0 failed** (181 + 4 `runtime::` dropper rules + 2 `src/dropper.rs`
  glue tests), `Compiling actuallyadditions v0.2.32` — `sdk-test-0.2.32.log`. Clippy
  `-D warnings` exit 0; `cargo fmt --check` exit 0 (fix scoped local); recipe-keys exit 0
  (`10 recipe(s), 44 craftable, 0 blocked, 0 failure(s)`).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.32.log`, 0.2.32)

```
  block(0,100,-70) = actuallyadditions:dropper[facing=east]
  level drop: Automatic Precision Dropper at 0,100,-70: inv empty (comparator 0, cycle 4/5, mode Deactivation, powered off, t=24380) | faced cell items: [{"item":"minecraft:cobblestone","count":1,"pos":[1.5,100.0,-69.5]}]
  powered dropper: Automatic Precision Dropper at 12,100,-70: inv minecraft:cobblestone x1@0 (comparator 1, cycle 0/5, mode Deactivation, powered on, t=24501) | faced cobble=0
  after unpowering: Automatic Precision Dropper at 12,100,-70: inv empty (comparator 0, cycle 2/5, mode Deactivation, powered off, t=24542) | faced cobble=1
  pulse rig fed: Automatic Precision Dropper at 20,100,-70: inv minecraft:dirt x3@0 (comparator 1, cycle 4/5, mode Pulse, powered off, t=24738) | faced dirt=0
  after the first rising edge: Automatic Precision Dropper at 20,100,-70: inv minecraft:dirt x2@0 (comparator 1, cycle 4/5, mode Pulse, powered on, t=24756) | faced dirt=1
  after the second rising edge: Automatic Precision Dropper at 20,100,-70: inv minecraft:dirt x1@0 (comparator 1, cycle 4/5, mode Pulse, powered on, t=24835) | faced dirt=2
  pulse rig re-fed: Automatic Precision Dropper at 20,100,-70: inv minecraft:dirt x1@0, minecraft:cobblestone x1@1 (comparator 1, cycle 4/5, mode Pulse, powered off, t=24928)
  after the third rising edge: Automatic Precision Dropper at 20,100,-70: inv minecraft:cobblestone x1@1 (comparator 1, cycle 4/5, mode Pulse, powered on, t=24942) | faced dirt=3 faced cobble=0
  after the fourth rising edge: Automatic Precision Dropper at 20,100,-70: inv empty (comparator 0, cycle 4/5, mode Pulse, powered on, t=24978) | faced cobble=1
```

Exact accounting: the level rig, fed one cobblestone, drops it whole within a cycle — parsed
`ctl entities` shows exactly one `minecraft:cobblestone` x1 at `[1.5, 100.0, -69.5]`, the
faced cell's centre, and slot 0 reads empty (comparator 0). The powered rig (redstone block
placed before the machine) holds its cobblestone x1@0 under signal with zero faced-cell
items, then drops exactly that one once unpowered. The pulse rig, toggled by torch and fed
dirt x3, holds through 40 ticks with nothing dropped; the first rising edge steps it to x2
with exactly one dirt at the faced cell; the held-high signal drops nothing more; the second
edge steps x2 -> x1 (two dirt at the cell). A cobblestone fed behind the dirt lands in slot 1
(`dirt x1@0, cobblestone x1@1`); the third edge drops the dirt ahead of it (faced dirt=3,
cobble=0, slot 1 intact) and the fourth drops the cobblestone — first-filled order proven
item by item. Counterfactual `SELFTEST=dropper`: `FAIL: SELFTEST dropper: the fed dropper
dropped its count-1 cobblestone stack at the faced cell and emptied slot 0 (the real
assertion); the flipped assertion 'the stack stays in slot 0' fails, so the real one can
fail` + `EXIT:1` (`e2e-launcher-selftest-dropper-0.2.32.log`; the first selftest attempt
inverted its own condition and failed at the wrong branch, fixed in the harness and re-run).
Vertical-digger/ranged-collector/long-range-breaker/breaker/placer/XP/lava/fluid/oil/coffee/
ferment legs and the unmodded control green in the same default run. No screenshot: the run
is `--headless` ctl only, so no visual check is claimed.

### Harness facts measured while getting there

1. **The drop is one item, so exactness needs the pulse rig.** In level mode a count-3 stack
   would step every six ticks — faster than a poll round-trip reads — so the per-edge count
   proof rides the pulse rig, where nothing moves without an edge.
2. **`feed`/`dp_at` pickup geometry:** the player stands two blocks south of every faced
   cell (feed tp), outside pickup reach of a zero-delay drop at the faced centre; the parsed
   entity position `[1.5, 100.0, -69.5]` is the faced centre on x/z.
3. **A selftest condition copied from the digger's shape inverted wrongly** (the real state
   there is non-empty; here it is empty): the first selftest leg exited 1 at its own wording
   branch. The flipped assertion now expects the stack to stay, which the real drop falsifies.
4. **The stale truncated `repin-11cd443/e2e-launcher.log`** (sha256 `918ff03e…`, a Dec 9 copy)
   was removed again, as in slices 20–29, and this slice's two legs copied into
   `repin-11cd443/` under their versioned names.
5. **`cargo fmt` forwarded does not sync sources back** (slice 26/27/28/29's measurement):
   the fix landed with a scoped-local (`BUILD_LOCAL=1`) fmt-fix lease naming the script by
   its full port path. A plain deref error in the first-filled rule was caught by the same
   ladder's first run and fixed before the green run.
6. **The e2e guard's idle limit is read from the slot process's environment**:
   `E2E_IDLE_TIMEOUT=3600 E2E_LEG_TIMEOUT=14400` exported to `build-slot.sh e2e` itself.

### Ladder (0.2.32, slot `W30-actuallyadditions`, `CARGO_INCREMENTAL=0`)

| Step | Result |
|---|---|
| tests (forwarded) | **187 passed, 0 failed** — `sdk-test-0.2.32.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.32.log` |
| format (forwarded check; fix scoped local) | exit 0 — `sdk-fmt-0.2.32.log` |
| recipe keys | exit 0, `10 recipe(s), 44 craftable, 0 blocked` — `check-recipe-keys-0.2.32.log` |
| package ×2 (scoped local) | **425,910 B**, 404 entries, byte-identical — `sdk-build{,-second}-0.2.32.log` |
| check (scoped local) | `actuallyadditions 0.2.32 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.32.log` |
| fits (scoped local) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.32.log` |
| launcher build (scoped local) | `native-11cd443-cdf89f2406af built and selected`, exit 0 — `launcher-build-0.2.32.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.32.log` |
| counterfactual | `SELFTEST=dropper` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-dropper-0.2.32.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 and `actuallyadditions-e2e --strict` exit 0 (this slice's two legs also copied into `repin-11cd443/`; the stale truncated `repin-11cd443/e2e-launcher.log` duplicate, sha256 `918ff03e…`, removed again as in slices 20–29) |

Artifact: `actuallyadditions.hmod`, **425,910 B**, sha256
`e3a6865e5d5cf6ea407107998982c51d53cd68fcb3a0b46942ab2de1552c37d3`, **404 entries**
(0.2.31: 395; +8 content files — blockstate/items/models/textures/loot/declaration —
+1 source file), no `Cargo.lock` packed (R9). Content carry reproducible: assemble + stamp
rerun byte-identical (382 files).

### Coverage (slice 30)

| Family | State |
|---|---|
| dropper block + item, loot, models/textures, creative tab, pickaxe tag | **tested** — `expect_block` reads the block at all three rigs; id refused on the unmodded control |
| level mode: count-1 stack drops whole at the faced cell, slot emptied | **tested** — parsed `ctl entities` cobblestone x1 at `[1.5,100.0,-69.5]`, slot empty, comparator 0 |
| powered freeze + resume | **tested** — stack held at x1@0 under signal (0 faced items), dropped exactly once unpowered |
| pulse mode: one item per rising edge, held signal inert | **tested** — dirt x3 -> x2 -> x1 across two edges, faced dirt 1 then 2 |
| first-filled-slot order | **tested** — dirt in slot 0 drops ahead of the cobblestone in slot 1; cobblestone drops fourth |
| six-tick level period + freeze under redstone | **unit-tested** (`Dropper::tick`); in-game drops land within one cycle |
| automation acceptor (all slots in/out, unlike the breaker) | **unit-tested** (`dropper_container`); no hopper leg in game |
| comparator (inventory fill) | **tested** — 0 empty, 1 holding (info line); analog hook + mirror declared |
| pulse carry on break | **not ported** — upstream copies an unregistered component; loot stripped (slice-26 precedent), restored clamp unit-tested |
| own craft (`advanced_coil` + cobblestone tag + vanilla dropper + `palis_crystal`) | **not carried** — `advanced_coil` and `palis_crystal` are not shipped |
| GUI | **blocked(no-single-player-mod-screen)** |
| everything 0.2.31 shipped (vertical digger, ranged collector, long-range breaker, breaker/placer, XP, lava, fluid, oil, coffee, ferment, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices

### Changelog (0.2.32)

> **0.2.32 — the Automatic Precision Dropper.** Nine slots and no FE buffer, automation-fed:
> every sixth tick while no neighbour signal powers it (or once per redstone rising edge in
> pulse mode, toggled by a right click with a redstone torch), it drops exactly one item — a
> count-1 copy of its first filled slot's stack — at the centre of the cell it faces, spending
> that one item, so a stack empties one item per firing in slot order. Its in-game proof is a
> fed count-1 cobblestone dropping whole at the faced cell (parsed entity at the cell centre,
> slot emptied, comparator 0), a powered rig holding its stack until unpowered, and a pulse
> rig stepping a dirt x3 stack down one per rising edge with a held signal inert, then
> dropping the dirt ahead of the cobblestone behind it. Package: 404 entries, **425,910 B**,
> sha256 `e3a6865e…d3`; check, fits and the launcher build exit 0, two builds byte-identical,
> gate 1/1, e2e `PASS`/`EXIT:0` with `SELFTEST=dropper` `FAIL`/`EXIT:1`.

## Next slice (0.2.33)

**Family:** the **Farmer** (`actuallyadditions:farmer`, `TileEntityFarmer` at `cd9d9c63`) —
the next machine in `FINDINGS.md`'s "Automation/transport" list after the shipped
Dropper/Farmer boundary set (slices 28–30 named the Farmer exactly here).

- **Gap line** (jar automation list, `FINDINGS.md` "Automation/transport"): *"Farmer"*
  beside the shipped Placer/Breaker/Fluid pair/collectors/diggers/Dropper. Read at
  `cd9d9c63`: twelve slots, a 100,000 CF buffer (1,000 in / 0 out), a hinge-area walk over a
  `9x9` (configurable) area in front of it dispatching per-crop `IFarmerBehavior`s — plant
  seeds into tilled ground and harvest mature crops into the inventory side, cactus/sugar-cane
  topped, melon/pumpkin checkerboarded (booklet `farmer.text.1-6`). Its area changes by
  right-clicking with a hoe-like valid item.
- **Why it fits `machines`:** a block entity sharing the inventory-tile shape, extended by an
  area walk plus per-cell break/place — the pin surfaces slices 26–30 proved (non-player
  break with drops, block placement, FE buffers, slot routing, faced/area reads) are the
  precedents; the per-crop behaviour dispatch is this slice's own rule set.
- **Gate first:** read `TileEntityFarmer` + its built-in behaviours and the jar's
  blockstate/models/loot/craft at `cd9d9c63`; surfaces to confirm at `11cd443`, each
  `blocked(<symbol>)` if absent: breaking a mature crop cell with drops collected (slice-26
  route), placing a seed/crop block into a farmland cell (slice-26 placer route at default
  state), tilling dirt/grass to farmland if expressible, the area walk + FE spend per
  operation, seed-side vs harvest-side slot routing (12 slots), and the hoe area-change
  click. Absent part -> `blocked(<symbol>)` per part, audit-only complete acceptable; a
  minimal wheat-only subset is acceptable if the full behaviour set gates closed.
- **In-game assertion that can fail:** a charged farmer over a prepared wheat patch harvests
  exactly its mature wheat into its slots for the exact FE, replants one seed per harvested
  cell from its seed side, and leaves an immature/outside-area cell standing; a powered or
  uncharged rig holds; `SELFTEST=farmer` flips the harvest assertion to `EXIT:1`. The
  0.2.32 dropper, vertical digger, ranged collector, long-range breaker, breaker/placer, XP,
  lava, fluid, oil, coffee and ferment legs stay green in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), cactus/cane/melon/
  pumpkin/nether-wart behaviours unless the gate proves them cheap, other-mod farmer
  behaviours (the `IFarmerBehavior` API registrations), break-state carries, the craft if
  its keys still name unshipped ids.

## Slice 31 (0.2.33, 2026-12-13) — the Farmer (minimal wheat subset)

**Family / gap line** (slice 30's `## Next slice (0.2.33)` above): the **Farmer**
(`actuallyadditions:farmer`, `TileEntityFarmer` at `cd9d9c63`), gating its
area-walk/behaviour surface first (`blocked(<symbol>)` per absent part), minimal wheat
subset acceptable. The jar inventory (one blockstate with four horizontal `facing`
variants, block/item models, `farmer_front_animation` / `farmer_top_animation` textures
over the already-carried base textures, a self-drop loot table copying the
`actuallyadditions:energy` component, shaped craft `ISI/SCS/ISI` keying `iron_casing`,
`enori_crystal_block` and `#c:seeds`) and the upstream sources at `cd9d9c63` read before
any code (`TileEntityFarmer.java`, `BlockFarmer.java`, `DefaultFarmerBehavior.java`,
`Cactus/Reed/MelonPumpkin/NetherWartFarmerBehavior.java`, `ContainerFarmer.java`,
`StackUtil.canAddAll/addAll`, `CommonConfig` farmer defaults); gate log
`evidence/actuallyadditions/repin-11cd443/gate-farmer-0.2.33.log` (fresh pin greps,
re-derived per part — the dropper/digger surfaces were not inherited blindly).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Report:
`var/migration/slice-actuallyadditions-farmer.md`.

### Gate verdicts (pin 11cd443) — the wheat subset is expressible; GUI and foreign behaviours blocked

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| BE tick | `BlockEntityPart::block_entity_tick` | in-port machines at this pin | **open** |
| FE buffer | `Registrar::block_energy` (`CustomEnergyStorage(100000, 1000, 0)`) | digger precedent; `TileEntityFarmer:52` | **open** |
| facing read + placement | `LevelRef::block_property(..,"facing")`; `state_for_placement` + `runtime::farmer_horizontal_facing` | generated host `:1886`; `DirectionalBlock` horizontal only | **open** |
| area centre + walk | pure rule (`Farmer::advance`, centre `radius+1` along facing) | `TileEntityFarmer:104-132` re-derived | **open** (pure) |
| crop survey | `LevelRef::block` + `block_property(..,"age")` | wheat `age=7` is max age (26.3 loot, below) | **open** |
| harvest drops, one roll | `LevelRef::block_drops(pos, None, None)` | generated host `:2480`; pin impl `native_entity_refs.rs:420-439` ("`Block.getDrops` without breaking it"; `None` is an empty hand, `:569`) = upstream's `TOOL=EMPTY` roll | **open** |
| remove the crop | `LevelRef::remove_block(host,pos,false)` | generated host `:2308`; pin impl `:512-525` (`Level.removeBlock` = upstream's set-air after inserting the drops) | **open** — preview → room-check → remove → insert the previewed stacks: exactly one loot roll, unlike slice 26's destroy+collect |
| seed placement | `block_state_default(wheat)` + `LevelRef::set_block(..,CLIENTS)` behind a manual farmland check | placer precedent (`breakerplacer:399-414`) | **open** |
| tilling dirt/grass | `set_block` of the farmland default state below the cell | `defaultPlant:51-55` | **open** (`dirt_path` not tilled — minimal subset) |
| powered read | `LevelRef::has_neighbor_signal` | generated host `:2012` | **open** |
| seed/output routing | pure `farmer_harvest` over slot ranges + `add_drops` sub-slices | `StackUtil.canAddAll(0,6)`/`(6,12)` (`:253-270`) | **open** (pure) |
| compass area cycle | own BE-data write on the click | `cycleArea:210-220`, `BlockFarmer:62-65` | **open** |
| comparator | `has_analog_output`/`analog_output` + mirror | slice-26 precedent, inventory fill over 12 slots | **open** |
| break FE carry | `support::on_block_drops` keys `["energy"]` | upstream loot copies only `actuallyadditions:energy` | **open** (energy travels; slots/area/cursor do not) |
| GUI | — | no single-player mod screen (slice 2 measurement) | **blocked(no-single-player-mod-screen)** |
| foreign behaviours | — | the pin has no registration surface for other mods' `IFarmerBehavior`s | **blocked(no-foreign-farmer-behavior-registration)** |
| cactus/reed/melon/pumpkin/nether-wart | — | readable upstream, out of the minimal subset (see Deviations) | **not ported** |

### Behaviour (from the artefact)

`TileEntityFarmer` extends the shared inventory tile: twelve slots and a
`CustomEnergyStorage(100000, 1000, 0)`. `serverTick` (`:104-132`) runs its `waitTime`
countdown only while `!isRedstonePowered && energy > 0`: a wait of 0 reloads to 5, the
next five ticks count down and the sixth checks one cell, then the cursor advances
(`checkX` first, wrapping to the next `checkY` row). The area centre stands
`radius + 1` cells along the horizontal facing (`radius = effectiveArea/2`, default area
9 by config, even sizes bumped odd); a fresh farmer's cursor starts at the centre
`(0,0)`, so the centre cell is always checked first. `checkBehaviors` (`:149-174`) tries
the harvest behaviours first, then — re-reading the cell state per seed slot — plants the
first seed-side stack (slots 0..6) that takes in a replaceable cell, in the **same**
visit. The default behaviour is the wheat subset ported here: harvest (`use = 250`,
energy ≥ 250) takes a `CropBlock` at max age, rolls its drops with an **empty tool**,
partitions them into seeds (`isPlantable`/special-plantable) versus other, requires the
other drops to fit the output side (slots 6..12) whole, sends the seeds to the seed side
when they all fit there and to the output side otherwise, then removes the crop and
charges 250; plant (`use = 350`, energy ≥ **700** even on farmland — upstream's gate,
`:79`) tills dirt/grass below first for another 350 (`defaultPlant`), plants the crop's
default state and charges 350, shrinking the seed slot by one. Automation inserts only
into the seed side and takes only from the output side (`getAcceptor`/`getRemover`,
`:177-184`); a player click or hopper-free manual insert may use any slot. A held compass
(the config's `farmerConfigurator` default) cycles the area (`cycleArea`: 9 wraps to 1,
else +2, cursor reset) and is claimed by the click. There is no pulse mode on this tile:
a neighbour signal freezes the whole countdown. At 26.3 the wheat loot roll (no tool
condition) drops exactly `minecraft:wheat x1` at age 7 plus `wheat_seeds x(1+binomial)`
= 1..4 — so the wheat count is exact and the seed count is the roll's, both parsed in
game below.

| Item | Upstream | This port |
|---|---|---|
| slots | 12; automation in 0..6 (seeds), out 6..12 (harvest) (`:177-184`) | `farmer_container()`: inputs 0..6, outputs 6..12, every face; manual click inserts anywhere |
| buffer | `CustomEnergyStorage(100000, 1000, 0)` (`:52`) | `farmer_battery()`: 100,000 FE, 1,000 a call in, 0 out |
| walk cadence | reload 5, one cell every sixth tick while unpowered and charged | `runtime::Farmer::tick_due`; frozen under signal or at 0 FE |
| area | config default 9x9, saved `area`, centre `radius+1` ahead, raster walk from (0,0) | `runtime::Farmer` (effective area clamped 1..9, even bumped odd); compass click cycles |
| harvest | 250 FE, empty-tool drops, seed/output routing above | `farmer_harvest` + one-roll `block_drops(None)` → `remove_block` → insert |
| plant | 350 FE behind a 700 FE gate; till first on dirt/grass for +350 | `farmer_plant`; wheat default state via `set_block`, farmland check manual |
| powered | freezes the countdown (no pulse mode on this tile) | `has_neighbor_signal` gate in the tick |
| comparator | inventory fill (shared base) | `inventory_fill_signal` over 12 slots; info line + analog mirror |
| saved state | `WaitTime` sync-only, `CheckX/Y` block-save only, `Area`/`Energy` saved (`:67-92`) | `wait`/`checkx`/`checky`/`area`/`energy` ints in the BE compound (deviation below) |
| block props | `defaultPickProps()` + metal sound (`BlockFarmer:38`) | end_rod declaration, hardness 1.5, resistance 10.0, iron_block (metal) sounds; pickaxe tag member |
| own craft | `ISI/SCS/ISI` keys `iron_casing`, `enori_crystal_block`, `#c:seeds` | **not carried** — `enori_crystal_block` is not shipped |
| break carry | loot copies `actuallyadditions:energy` only | `on_block_drops` keys `["energy"]`; restored clamp unit-tested |

### Upstream defects fixed

- **Kept, not fixed:** the 700 FE planting gate applies even on farmland where no tilling
  spend follows (`DefaultFarmerBehavior:79` requires `use * 2` unconditionally). The port
  keeps the gate (unit-tested at 699/700 on both grounds) because it is the artefact's
  observable charge rule; the powered rig below proves the consequence in game (a 350 FE
  remainder harvests but cannot replant).
- **No defect in the walk/harvest itself was found.** The one surprise was the brief's
  "exact FE" shorthand against the wheat roll: the wheat item is exactly x1, but the seed
  roll is 1..4, so the seed-side count is asserted as parsed accounting
  (fed + rolled − planted), not as a constant — the artefact wins.

### Deviations

- **Minimal wheat subset.** Only the default behaviour on wheat is ported: harvestable =
  `minecraft:wheat` at age 7, seed = `minecraft:wheat_seeds`, ground = farmland (or
  dirt/grass to till). Cactus (harvests the blocks above the base), sugar cane (same
  shape), melon/pumpkin (checkerboard planting parity, 500 FE harvest) and nether wart
  (soul-sand sustenance, 500 FE) behaviours are **not ported**, and foreign
  `IFarmerBehavior` registrations are `blocked(no-foreign-farmer-behavior-registration)`.
  Generic crops match upstream's `AGE_7` fallback in Java; here another crop simply
  stands (and is never planted over, cells being non-replaceable) — recorded, not silent.
- **Wait and cursor saved.** Upstream's `WaitTime` is sync-only and `CheckX/Y` save only
  in the block save, so a reloaded farmer restarts its countdown (and, in a fresh chunk
  save, its cursor) upstream; this port saves all of it, so a reloaded farmer resumes —
  the digger/dropper deviation, kept consistent.
- **Tilling** accepts dirt and grass block only (upstream's hoe route also takes
  `dirt_path` via the dirt tag); sounds and the break-particle event (`levelEvent 2001`)
  are not played (no pin surface used by the earlier machines either).
- **No GUI** (`blocked(no-single-player-mod-screen)`): a right click inserts, a held
  compass cycles the area, an empty hand reads the status, and `/actuallyadditions take`
  is the harness slot route.
- **Break carry is energy only** (upstream's component): slots, area and cursor are lost
  when a farmer breaks, exactly upstream; the restored clamp (`restored_farmer`, energy
  clamped to capacity) is unit-tested.
- **Its own craft is not carried** (`enori_crystal_block` unshipped), as slices 23–30; the
  reset recipe (`reset/farmer.json`) is likewise not carried, as for the breaker.

### TDD

- RED: `sdk-test-red-farmer.log`, exit 101, **187 passed / 7 failed** — named `todo!()`
  failures on the wait cycle, the walk advance/area cycle, the harvest routing, the plant
  cost, the seed classification/slot, the harvestable check and the restored clamp.
- GREEN: **196 passed, 0 failed** (187 + 7 `runtime::` farmer rules + 2 `src/farmer.rs`
  glue tests), `Compiling actuallyadditions v0.2.33` — `sdk-test-0.2.33.log`. Clippy
  `-D warnings` exit 0; `cargo fmt --check` exit 0 (fix scoped local); recipe-keys exit 0
  (`10 recipe(s), 44 craftable, 0 blocked, 0 failure(s)`).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.33.log`, 0.2.33)

```
  uncharged farmer: Farmer at 0,100,-80: inv minecraft:wheat_seeds x8@0 (comparator 1, area 9x9, check 0,0, powered off, energy 0/100000 FE, t=25594) | centre=minecraft:wheat[age=7]
  charged farmer: Farmer at 0,100,-80: inv minecraft:wheat_seeds x10@0, minecraft:wheat x1@6 (comparator 1, area 9x9, check 2,0, powered off, energy 350/100000 FE, t=25622) | centre=minecraft:wheat[age=0] immature=minecraft:wheat[age=3] outside=minecraft:wheat[age=7]
  till farmer: Farmer at 20,100,-80: inv minecraft:wheat_seeds x3@0 (comparator 1, area 9x9, check 1,0, powered off, energy 0/100000 FE, t=25724) | cell=minecraft:wheat[age=0] below=minecraft:farmland[moisture=0]
  powered farmer: Farmer at 36,100,-80: inv minecraft:wheat_seeds x4@0 (comparator 1, area 9x9, check 0,0, powered on, energy 600/100000 FE, t=25884) | centre=minecraft:wheat[age=7]
  after unpowering: Farmer at 36,100,-80: inv minecraft:wheat_seeds x8@0, minecraft:wheat x1@6 (comparator 1, area 9x9, check 4,0, powered off, energy 350/100000 FE, t=25922) | centre=minecraft:air
  after the compass click: Farmer at 52,100,-80: inv empty (comparator 0, area 1x1, check 0,0, powered off, energy 0/100000 FE, t=26004)
  area farmer: Farmer at 52,100,-80: inv minecraft:wheat_seeds x9@0, minecraft:wheat x1@6 (comparator 1, area 1x1, check 0,0, powered off, energy 350/100000 FE, t=26094) | centre1=minecraft:wheat[age=0] oldcentre=minecraft:wheat[age=7]
```

Exact accounting: charged to 950 FE with eight seeds fed, the main farmer's first cell
check (its centre, x=5) harvests the mature wheat — parsed `wheat x1@6`, energy
950 -> 700 after the 250 FE charge — routes the rolled seeds (x3 this run) to slot 0
(8 + 3 = 11) and replants one seed from slot 0 in the same visit for 350 FE
(slot 0 x10, buffer 350, centre `wheat[age=0]`); the immature wheat at x=6 and the
out-of-area mature wheat at x=10 stand untouched. The till rig, charged to exactly the
700 FE gate over dirt, tills (farmland below, read back) and plants for 700 FE total
(seeds x4 -> x3, buffer 0). The powered rig holds 600 FE under signal (centre wheat
standing, seeds untouched), then harvests once unpowered for 250 FE (600 -> 350,
`wheat x1@6`, seeds x4 -> x8 with the x4 roll) and cannot replant below the 700 FE gate,
leaving the cell air. The compass click cycles 9x9 -> 1x1 with the cursor reset (check
0,0, compass claimed, not fed), and the 1x1 walk harvests and replants only its single
centre cell (x=53, 950 -> 350 FE, seeds 8 + 2 rolled − 1 planted = x9) while the old 9x9
centre at x=57 stands. Counterfactual `SELFTEST=farmer`: `FAIL: SELFTEST farmer: the
charged farmer harvested its mature wheat to wheat x1@6, replants one seed in the same
visit and spends exactly 600 FE (950 -> 350) (the real assertion); the flipped assertion
'the inventory holds only the fed seeds' fails, so the real one can fail` + `EXIT:1`
(`e2e-launcher-selftest-farmer-0.2.33.log`). Crop growth was frozen for the phase
(`random_tick_speed 0`, the snake_case rule id) so ages are deterministic.
Dropper/vertical-digger/ranged-collector/long-range-breaker/breaker/placer/XP/lava/
fluid/oil/coffee/ferment legs and the unmodded control green in the same default run.
No screenshot: the run is `--headless` ctl only, so no visual check is claimed.

### Harness facts measured while getting there

1. **The 1x1 centre is one cell ahead, not two.** `radius + 1` with radius 0 puts the
   single-cell area's centre at facing×1 (x=53 for a farmer at x=52); the first compass
   leg farmed x=54 and harvested nothing (950 FE untouched, centre standing) — the
   harness geometry was corrected to the artefact's rule, and that cell now stands as
   the old-9x9-centre control at x=57 instead.
2. **`fm_info` takes (x, z), not (x, y, z).** The first farmer leg died on
   `$3: unbound variable` under `set -u` because the helper was copied in the digger's
   three-argument shape while its call sites passed two; the definition now builds the
   info call at y=100 itself.
3. **Seed counts are a roll, accounted not constant.** Main rig x10 = 8 fed + 3 rolled
   − 1 planted; powered rig x8 = 4 fed + 4 rolled (no plant below the gate); area rig
   x9 = 8 + 2 − 1. The wheat item is x1 exactly in every leg (26.3 age-7 pool 1).
4. **The stale truncated `repin-11cd443/e2e-launcher.log`** (sha256 `918ff03e…`, a Dec 9
   copy) was removed again, as in slices 20–30, and this slice's two legs copied into
   `repin-11cd443/` under their versioned names.

### Ladder (0.2.33, slot `W31-actuallyadditions`, `CARGO_INCREMENTAL=0`)

| Step | Result |
|---|---|
| tests (forwarded) | **196 passed, 0 failed** — `sdk-test-0.2.33.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.33.log` |
| format (forwarded check; fix scoped local) | exit 0 — `sdk-fmt-0.2.33.log` |
| recipe keys | exit 0, `10 recipe(s), 44 craftable, 0 blocked` — `check-recipe-keys-0.2.33.log` |
| package ×2 (scoped local) | **445,321 B**, 416 entries, byte-identical — `sdk-build{,-second}-0.2.33.log` |
| check (scoped local) | `actuallyadditions 0.2.33 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.33.log` |
| fits (scoped local) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.33.log` |
| launcher build (scoped local) | `native-11cd443-bd8aa26ca935 built and selected`, exit 0 — `launcher-build-0.2.33.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.33.log` |
| counterfactual | `SELFTEST=farmer` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-farmer-0.2.33.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 and `actuallyadditions-e2e --strict` exit 0 (this slice's two legs also copied into `repin-11cd443/`; the stale truncated `repin-11cd443/e2e-launcher.log` duplicate, sha256 `918ff03e…`, removed again as in slices 20–30) |

Artifact: `actuallyadditions.hmod`, **445,321 B**, sha256
`d8cfae9ceb28032bdaa6c1b9061add0d4e809f3482ac3b038bba9b46998e7370`, **416 entries**
(0.2.32: 404; +11 content files — blockstate/items/models/textures/loot/declaration —
+1 source file), no `Cargo.lock` packed (R9). Content carry reproducible: assemble +
stamp rerun byte-identical.

### Coverage (slice 31)

| Family | State |
|---|---|
| farmer block + item, loot, models/textures, creative tab, pickaxe tag | **tested** — `expect_block` reads the block at all four rigs; id refused on the unmodded control |
| harvest exactly the mature wheat at exact FE, replant same visit | **tested** — parsed `wheat x1@6`, 950 -> 350 FE, centre `wheat[age=0]`, seed accounting 8+S−1 |
| uncharged rig holds | **tested** — 0 FE, fed seeds intact x8@0, centre wheat[age=7] standing after 40 ticks |
| till + plant gate (700 FE) | **tested** — dirt → farmland read back, seeds x4 -> x3, 700 -> 0 FE; 699 FE gate unit-tested |
| powered freeze + harvest-only resume | **tested** — held at 600 FE under signal; unpowered harvests once (600 -> 350), cell left air below the plant gate |
| compass area cycle 9 -> 1, walk follows | **tested** — area 1x1 read in the info line, single centre cell (x=53) harvested/replanted, old centre (x=57) standing, compass claimed not fed |
| seed-side vs output-side routing, automation split | **tested** in game for the fit case (seeds to slot 0, wheat to slot 6); overflow-to-output fallback **unit-tested** (`farmer_harvest`); container split unit-tested |
| walk cadence (6 ticks/cell), raster order, freeze rules | **unit-tested** (`Farmer::tick_due`/`advance`); in-game centre-first harvest lands on the first check |
| placement facing (horizontal) | **unit-tested** (`farmer_horizontal_facing` vs the six-way rule on a steep look); e2e rigs are setblock-placed |
| comparator (inventory fill over 12) | **tested** — 1 holding (info line); analog hook + mirror declared |
| break FE carry | **unit-tested** (restored clamp; keys `["energy"]` only); no in-game break leg this slice |
| cactus / sugar-cane / melon-pumpkin / nether-wart behaviours | **not ported** — minimal wheat subset (see Deviations) |
| foreign `IFarmerBehavior` registrations | **blocked(no-foreign-farmer-behavior-registration)** |
| own craft (`iron_casing` + `enori_crystal_block` + `#c:seeds`) | **not carried** — `enori_crystal_block` is not shipped |
| GUI | **blocked(no-single-player-mod-screen)** |
| everything 0.2.32 shipped (dropper, vertical digger, ranged collector, long-range breaker, breaker/placer, XP, lava, fluid, oil, coffee, ferment, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Changelog (0.2.33)

> **0.2.33 — the Farmer (wheat subset).** Twelve slots (seeds in automation, harvest out)
> and a 100,000 FE buffer: every sixth tick while unpowered and charged it checks one
> cell of its hinge area — a 9x9 default (compass-cycled 9 -> 1 -> +2.., cursor reset) —
> harvesting mature wheat into its output side for 250 FE (the empty-tool loot roll,
> wheat exactly x1, seeds routed to the seed side when they fit) and replanting one seed
> from that side in the same visit for 350 FE behind a 700 FE gate, tilling dirt or grass
> first for another 350. Its in-game proof is a 950 FE charge landing exactly wheat x1@6
> and a replanted age-0 centre at 350 FE with the seed accounting parsed (8 fed + rolled
> − 1 planted), an uncharged rig holding, a dirt rig tilling and planting for exactly
> 700 FE, a powered rig frozen at 600 FE then harvesting once without replanting below
> the plant gate, and a compass click shrinking the walk to its single centre cell.
> Package: 416 entries, **445,321 B**, sha256 `d8cfae9c…370`; check, fits and the
> launcher build exit 0, two builds byte-identical, gate 1/1, e2e `PASS`/`EXIT:0` with
> `SELFTEST=farmer` `FAIL`/`EXIT:1`.

## Next slice (0.2.34)

**Family:** the **Feeder** (`actuallyadditions:feeder`, `TileEntityFeeder` at `cd9d9c63`) —
the next machine in `FINDINGS.md`'s "Automation/transport" list after the shipped
Placer/Breaker/Fluid pair/collectors/diggers/Dropper/Farmer boundary set (slices 26–31
named the next automation machine exactly here).

- **Gap line** (jar automation list, `FINDINGS.md` "Automation/transport"): *"Feeder"*
  beside the shipped Placer/Breaker/Dropper/Farmer/Fluid pair/collectors/diggers. Read at
  `cd9d9c63`: one slot, no FE storage of its own, an `AABB(pos).inflate(range)` animal
  scan (`currentAnimalAmount`, threshold 30 animals: feeds a feedable animal only while
  at least two but fewer than thirty are in range, `TileEntityFeeder:90-95,114-134`) —
  feeding/healing animals with the held food, shrinking the stack per feed.
- **Why it fits `machines`:** a block entity sharing the inventory-tile shape, extended by
  an entity-in-box survey plus a per-animal feed/heal — the pin surfaces slices 25–31
  proved (entity reads in `level_tick_post`/BE tick, slot routing, FE-free tiles) are the
  precedents; the animal scan and feed rules are this slice's own gate.
- **Gate first:** read `TileEntityFeeder` and its blockstat/consumption helpers at
  `cd9d9c63` plus the jar's blockstate/models/loot/craft; surfaces to confirm at
  `11cd443`, each `blocked(<symbol>)` if absent: enumerating animals in an inflated box
  around the feeder, testing whether an animal accepts a held food item (the
  `canBeFed` rule beyond a hardcoded wheat/cow subset), applying heal/feed effects to a
  chosen animal and spending one food item, the ≥2-animal and <30-animal gates, and the
  powered state read if this tile has one. Absent part -> `blocked(<symbol>)` per part,
  audit-only complete acceptable; a minimal wheat-fed-cow subset is acceptable if the
  general feedable test gates closed.
- **In-game assertion that can fail:** a feeder holding wheat feeds exactly one cow in
  its box (parsed health/food-level rise and one wheat spent, a second animal outside
  the box untouched), holds its stack with a single animal or thirty-plus animals in
  range, and leaves a non-feedable mob alone; `SELFTEST=feeder` flips the fed assertion
  to `EXIT:1`. The 0.2.33 farmer, 0.2.32 dropper, vertical digger, ranged collector,
  long-range breaker, breaker/placer, XP, lava, fluid, oil, coffee and ferment legs stay
  green in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), breeding/love-mode
  semantics beyond what the gate proves cheap, other-mod animal types (the minimal
  subset names its own), the craft if its keys still name unshipped ids.

## Slice 32 (0.2.34, 2026-12-13) — the Feeder (minimal wheat-fed-cow subset)

**Family / gap line** (slice 31's `## Next slice (0.2.34)` above): the **Feeder**
(`actuallyadditions:feeder`, `TileEntityFeeder` at `cd9d9c63`), gating its
entity-survey/feedable/count surface first (`blocked(<symbol>)` per absent part),
minimal wheat-fed-cow subset acceptable. The jar inventory (one blockstate with a
single "" variant, block/item models, the `feeder_top` texture and the four
`animal_feeder_side_*` textures over the already-carried `base_texture`, a plain
self-drop loot table with no functions, shaped craft `PGP/BCB/PGP` keying
`basic_coil`, `wood_casing`, `minecraft:golden_carrot` and `#minecraft:planks`)
and the upstream sources at `cd9d9c63` read before any code
(`TileEntityFeeder.java`, `BlockFeeder.java`, `ContainerFeeder.java`, `GuiFeeder`,
`CommonConfig`); gate log
`evidence/actuallyadditions/repin-11cd443/gate-feeder-0.2.34.log` (fresh pin greps,
re-derived per part).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Report:
`var/migration/slice-actuallyadditions-feeder.md`.

### Gate verdicts (pin 11cd443) — the wheat-fed-cow subset is expressible

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| BE tick | `BlockEntityPart::block_entity_tick` | in-port machines at this pin | **open** |
| one slot container | `Registrar::block_container` (acceptor ACCEPT_TRUE; remover `!automation`, `:110-112`) | press precedent (inputs [0], outputs []) | **open** |
| FE cost | — | the tile declares no `CustomEnergyStorage` and its tick spends no FE (`TileEntityFeeder:49-107`) | **none upstream** — no buffer declared |
| redstone gate | — | `serverTick` never reads `isRedstonePowered` (`:82-107`) | **none upstream** — no powered read |
| survey box | `LevelRef::entities_in(min,max)` over `AABB(pos).inflate(5)` | generated host; xp.rs precedent | **open** |
| animal class for the count | hardcoded pin vanilla list (`entity_nbt::is_animal` at the pin: 34 kinds saving `InLove`) | no pin class query on `entities_in` | **open for the pin list**; modded animals `blocked(no-animal-class-enumeration)` |
| age / in-love reads | entity saved NBT `Age` / `InLove` via `EntityRef::nbt` | xp.rs orb precedent; pin love-mode tests read `InLove` the same way | **open** |
| general feedable test | — | no `Animal.isFood` surface in the SDK | **blocked(no-animal-is-food-surface)** — subset names cow+wheat |
| apply the feed | `EntityRef::merge_nbt {InLove: 600}` + `broadcast_event(18)` | no typed setter in the SDK (`blocked(no-set-in-love-surface)` as a typed call); pin `entity_merge_nbt` reloads the mob `/data merge entity`-style, and 600 + event 18 is exactly `setInLove`'s saved effect | **open** via NBT |
| spend one food | slot shrink in the BE tick | farmer plant precedent | **open** |
| count gates + timer | pure rules (`feeder_count_gate`, `Feeder::tick_timer`) | `:87-99` re-derived | **open** (pure) |
| comparator | `has_analog_output`/`analog_output` + mirror (`animals/30` lerp, `:133-136`) | farmer precedent | **open** |
| GUI | — | no single-player mod screen (slice 2 measurement) | **blocked(no-single-player-mod-screen)** |
| tamed-horse branch | — | readable upstream (`:125-128`), outside the minimal subset | **not ported** |
| own craft | keys `basic_coil` (shipped), `wood_casing` (not shipped), `golden_carrot`, planks | gate log | **not carried** (dead key) |

### Artefact correction to the brief's shorthand

The dispatch asked for a "parsed health rise" on feeding. The artefact does not
heal: `feedAnimal` (`TileEntityFeeder:114-122`) is `setInLove(null)` plus seven
heart particles, and the booklet says only "automatically feed the animals". The
exact parsed rise proved in game is therefore **InLove 0 -> 600** (read back as
600 minus the ticks elapsed since the feed, since the countdown runs every tick)
on exactly one cow, with every parsed health unchanged. No FE is spent either
(there is no buffer), and no redstone state gates the tick.

### Behaviour (from the artefact)

`TileEntityFeeder` extends the shared inventory tile with one slot and no energy
storage. `serverTick` (`:82-107`) increments `currentTimer` (clamped to 100) every
tick, client and server alike; only at 100 with a non-empty slot does it survey
`level.getEntitiesOfClass(Animal.class, AABB(pos).inflate(5))` (range hardcoded
5), set `currentAnimalAmount` to the list size, and — while `2 <= amount < 30` —
feed the first `canBeFed` animal: an adult (`getAge() == 0`), not-in-love animal
whose food the held stack is (`isFood`), or a tamed horse with a golden
apple/carrot. A feed sets love, shrinks the stack by one and resets the timer to
0; a scan that feeds nothing leaves the timer at 100, so it re-scans next tick.
`getComparatorStrength` lerps the last scan's count over 30 into 0..15. Automation
inserts into the slot but never extracts (`getRemover` returns `!automation`).

| Item | Upstream | This port |
|---|---|---|
| slots | 1 (`:50`); acceptor ACCEPT_TRUE, remover `!automation` | `feeder_container()`: inputs [0], outputs [], every face |
| buffer / redstone | none, none | no energy declaration; no powered read |
| timer | `TIME=100`, clamp, reset on feed | `runtime::Feeder::tick_timer`/`reset_after_feed` |
| survey box | `AABB(pos).inflate(5)`, `Animal` class | `entities_in` over the same box, pin animal-kind list |
| count gate | `>= 2 && < 30` (`THRESHOLD`, `:42,92`) | `feeder_count_gate` (pure) |
| feedable | age 0, not in love, `isFood` (+ tamed-horse branch) | cow + wheat + `Age==0` + `InLove<=0` (subset) |
| feed effect | `setInLove(null)` (600) + hearts | `merge_nbt {InLove: 600}` + `broadcast_event(18)` |
| spend | `stack.shrink(1)`, timer 0 | slot shrink, `reset_after_feed` |
| comparator | `lerpDiscrete(amount/30, 0, 15)` | `feeder_comparator` + analog mirror |
| saved state | `Timer` in the block save, `Animals` sync-only (`:57-73`) | `timer`/`animals` ints in the BE compound (deviation below) |
| block props | `defaultPickProps(0.5, 6)` stone copy (`BlockFeeder:30`) | furnace-template declaration, hardness 0.5, resistance 6.0, stone sound, requires_tool |
| own craft | `PGP/BCB/PGP` keys above | **not carried** — `wood_casing` is not shipped |
| break carry | plain self-drop loot (no functions) | nothing carried; the slot spills as usual |

### Deviations

- **Minimal wheat-fed-cow subset.** Only a cow fed wheat is ported: the survey
  counts the pin's 34 vanilla Animal kinds for the gates, but sheep/pig/chicken/
  rabbit/horse foods, the tamed-horse golden branch and modded animals are not
  fed (`blocked(no-animal-is-food-surface)`, `blocked(no-animal-class-enumeration)`
  for the count). Upstream's `findAny` becomes the first feedable cow in
  `entities_in` order.
- **The count is saved.** Upstream saves `Animals` only in the sync payload, so a
  reloaded feeder restarts its count (and comparator) at 0 until the next scan;
  this port saves it in the block entity compound, so it resumes — the
  farmer/dropper deviation, kept consistent. The timer saves upstream too.
- **No GUI** (`blocked(no-single-player-mod-screen)`): a right click inserts any
  stack (the upstream slot acceptor is ACCEPT_TRUE) and an empty hand reads the
  status; `/actuallyadditions take` is the harness slot route.
- **Its own craft is not carried** (`wood_casing` unshipped), as slices 23–31.

### TDD

- RED: `sdk-test-red-feeder.log`, exit 101, **196 passed / 6 failed** — named
  `todo!()` failures on the timer clamp, the count gate, the feedable test, the
  animal-kind list, the comparator lerp and the restored clamp.
- GREEN: **204 passed, 0 failed** (196 + 6 `runtime::` feeder rules + 2
  `src/feeder.rs` glue tests), `Compiling actuallyadditions v0.2.34` —
  `sdk-test-0.2.34.log`. Clippy `-D warnings` exit 0; `cargo fmt --check` exit 0
  (fix scoped local after the forwarded check failed); recipe-keys exit 0.

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.34.log`, 0.2.34)

```
  before the feed: FeedA InLove='0' hp=4, FeedB InLove='0' hp=4, FeedC(outside) InLove='0' hp=4
  main feeder: Feeder at 0,100,-100: inv minecraft:wheat x3@0 (comparator 1, animals 2, timer 31, t=25838) | FeedA InLove=551 hp=4, FeedB InLove=0 hp=4, FeedC(outside) InLove=0 hp=4
  single-animal feeder: Feeder at 20,100,-100: inv minecraft:wheat x4@0 (comparator 0, animals 1, timer 100, t=26080) | SoloA InLove=0
  crowded feeder: Feeder at 40,100,-100: inv minecraft:wheat x4@0 (comparator 15, animals 30, timer 100, t=26306) | Crowd0 InLove=0 Crowd29 InLove=0
```

Exact accounting: the cows are summoned hurt at 4 HP (parsed from `ctl entities`
before and after — unchanged, because feeding sets love and does not heal). The
main feeder, fed wheat x4 with FeedA and FeedB inside its ±5 box and FeedC
outside at x=8, spends exactly one wheat (x4 -> x3, parsed in the info line) and
sets exactly one in-box cow in love: FeedA reads InLove 551 (600 minus the ticks
to the readback) while FeedB and the out-of-box FeedC read exactly 0. The single
rig holds its x4 through a full scan period at animals 1 (comparator 0, the lone
cow at InLove 0); the crowded rig holds its x4 at animals 30 (comparator 15,
sampled cows at InLove 0). Counterfactual `SELFTEST=feeder`: `FAIL: SELFTEST
feeder: exactly one cow was fed into love for exactly one wheat (x4 -> x3,
animals 2) while the second in-box cow and the out-of-box cow stayed at InLove 0
(the real assertion); the flipped assertion 'the wheat is untouched' fails, so
the real one can fail` + `EXIT:1`
(`e2e-launcher-selftest-feeder-0.2.34.log`). Farmer/dropper/vertical-digger/
ranged-collector/long-range-breaker/breaker/placer/XP/lava/fluid/oil/coffee/
ferment legs and the unmodded control green in the same default run. No
screenshot: the run is `--headless` ctl only, so no visual check is claimed.

### Harness facts measured while getting there

1. **The name and position selectors match nothing at this pin.** `name=FeedA`
   and `x/y/z/distance=` entity selectors both answer "No entity was found" for a
   summoned named cow, while `sort=nearest` works. The oracle therefore teleports
   onto the cow's cell and reads the nearest cow's whole-entity data
   (`InLove: N` in the SNBT), proven in the feeder probes before the leg.
2. **Health parses as `4.0`, not `4`.** `ctl entities` prints the float; the
   helper normalizes it before comparing.
3. **A cow between player and feeder intercepts the click.** The first crowded
   rig fed a cow instead of inserting (slot stayed empty, animals read 0); the
   thirty now stand in the box's west half and the rig is fed from the clear east
   lane.
4. **The guard idle bound tripped under full-box load.** Two default attempts
   were killed at the coffee-ingredient phase with no output for 900 s; a probe
   replaying that exact sequence in isolation completed every call (the phase is
   silent for 700 waits while the box tick rate collapses under five other
   games). The green legs ran with `E2E_IDLE_TIMEOUT=2400` and
   `E2E_LEG_TIMEOUT=10800` exported to the slot wrapper — a harness bound, no
   product change.
5. **The stale truncated `repin-11cd443/e2e-launcher.log`** (sha256 `918ff03e…`,
   the Dec 9 copy) was removed again, as in slices 20–31, and this slice's two
   legs copied into `repin-11cd443/` under their versioned names.

### Ladder (0.2.34, slot `W32-actuallyadditions`, `CARGO_INCREMENTAL=0`)

Forwarded first per step (BUILD_LOCAL unset): unit/clippy/fmt-check/recipe-keys,
package x2 + check, and fits all ran forwarded and green. Scoped local exactly
where the forwarded step failed or cannot land: fmt-fix (the forwarded fmt check
failed exit 1 and does not sync sources back), the launcher build (forwarded
logged exit 10 — ALSA/udev development files missing on the far box), and the e2e
legs (the launcher-exported game; the runner also keeps the leg local for its
absolute paths, and one port-relative invocation exited 127 before the
root-relative re-issue, as the farmer slice measured).

| Step | Result |
|---|---|
| tests (forwarded) | **204 passed, 0 failed** — `sdk-test-0.2.34.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.34.log` |
| format (forwarded check; fix scoped local) | exit 0 — `sdk-fmt-0.2.34.log` |
| recipe keys | exit 0 — `check-recipe-keys-0.2.34.log` |
| package x2 (forwarded) | **460,673 B**, 428 entries, byte-identical — `sdk-build{,-second}-0.2.34.log` |
| check (forwarded) | `actuallyadditions 0.2.34 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.34.log` |
| fits (forwarded) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.34.log` |
| launcher build (scoped local) | `native-11cd443-a9ed650f2f82 built and selected`, exit 0 — `launcher-build-0.2.34.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.34.log` |
| counterfactual | `SELFTEST=feeder` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-feeder-0.2.34.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 and `actuallyadditions-e2e --strict` exit 0 (this slice's two legs also copied into `repin-11cd443/`) |

Artifact: `actuallyadditions.hmod`, **460,673 B**, sha256
`90b6c7f21a8b007d4b2e4b40ee54ece161948761579bc2223d17dde517c62886`, **428 entries**
(0.2.33: 416; +11 content files — blockstate/items/models/textures/loot/
declaration — +1 source file), no `Cargo.lock` packed (R9). Content carry
reproducible: assemble + stamp rerun byte-identical.

### Coverage (slice 32)

| Family | State |
|---|---|
| feeder block + item, loot, models/textures, creative tab, pickaxe tag | **tested** — `expect_block` reads the block at all three rigs; id refused on the unmodded control |
| exactly one cow fed into love for exactly one wheat, second in-box and out-of-box cows untouched | **tested** — parsed wheat x4 -> x3, animals 2, comparator 1; fed cow InLove 0 -> 551 (600 less elapsed ticks), both others exactly 0 |
| health unchanged by feeding (artefact sets love, does not heal) | **tested** — parsed 4 HP before and after on all three cows |
| single-animal gate (>= 2) | **tested** — wheat x4 held at animals 1 over a full scan period, lone cow InLove 0 |
| crowded gate (< 30) | **tested** — wheat x4 held at animals 30, comparator 15, sampled cows InLove 0 |
| 100-tick timer, reset on feed, re-scan while unfed | **unit-tested** (`Feeder::tick_timer`/`scan_due`); in-game timer reads 31 after the feed and 100 holding |
| count gates at 1/2/29/30, comparator lerp | **unit-tested** (`feeder_count_gate`, `feeder_comparator`) |
| adult/not-in-love feedable test (age, love, kind, item) | **unit-tested** (`feeder_feedable`); in-game adult cows only |
| automation split (in [0], out none) | **unit-tested** (container declaration) |
| restored clamp | **unit-tested** (`restored_feeder`, glue read/write) |
| break carry | **not ported** — upstream loot is a plain self-drop (no component to copy); no in-game break leg this slice |
| sheep/pig/chicken/rabbit/horse foods, tamed-horse golden branch, modded animals | **blocked(no-animal-is-food-surface)** / **blocked(no-animal-class-enumeration)** — minimal cow+wheat subset |
| own craft (`basic_coil` + `wood_casing` + golden carrot + planks) | **not carried** — `wood_casing` is not shipped |
| GUI | **blocked(no-single-player-mod-screen)** |
| everything 0.2.33 shipped (farmer, dropper, vertical digger, ranged collector, long-range breaker, breaker/placer, XP, lava, fluid, oil, coffee, ferment, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Changelog (0.2.34)

> **0.2.34 — the Feeder (wheat-fed-cow subset).** One slot, no FE buffer and no
> redstone gate upstream: every hundredth tick while fed it surveys the animals
> in its +-5 box and, while at least two but fewer than thirty stand in range,
> feeds one adult cow wheat into love (the artefact's feedAnimal sets love with
> hearts — it does not heal), spending exactly one wheat and resetting the
> timer. Its in-game proof is exactly one of two in-box hurt cows rising from
> InLove 0 to 551 (600 less the elapsed ticks) for one wheat (x4 -> x3, animals
> 2, comparator 1) with every parsed health unchanged at 4 HP and the out-of-box
> cow at InLove 0, a single-animal rig holding its stack at animals 1, and a
> thirty-animal rig holding its stack at animals 30 (comparator 15).
> Package: 428 entries, **460,673 B**, sha256 `90b6c7f2…2886`; check, fits and
> the launcher build exit 0, two builds byte-identical, gate 1/1, e2e
> `PASS`/`EXIT:0` with `SELFTEST=feeder` `FAIL`/`EXIT:1`.

## Next slice (0.2.35)

**Family:** the **Item Interface** (`actuallyadditions:item_interface` family,
`TileEntityItemInterface` at `cd9d9c63`) — the next machine in `FINDINGS.md`'s
"Automation/transport" list after the shipped
Placer/Breaker/Fluid pair/collectors/diggers/Dropper/Farmer/Feeder boundary set
(slices 26–32 named the next automation machine exactly here).

- **Gap line** (jar automation list, `FINDINGS.md` "Automation/transport"):
  *"Item Interface (+ Hopping)"* beside the shipped Placer/Breaker/Dropper/
  Farmer/Feeder/Fluid pair/collectors/diggers. Read at `cd9d9c63` next slice:
  the interface tile, its phantom-face binding (which inventory it fronts, how
  the binding is set/cleared), its slot/acceptor behaviour and the hopping
  variant's difference.
- **Why it fits `machines`:** a block entity sharing the inventory-tile shape,
  extended by a remote-inventory binding — the pin surfaces slices 25–32 proved
  (slot routing in a tick, cross-block inventory capability reads/writes, FE-free
  tiles) are the precedents; the binding and remote access are this slice's gate.
- **Gate first:** read `TileEntityItemInterface` (+ hopping tile) and the jar's
  blockstate/models/loot/craft at `cd9d9c63`; surfaces to confirm at `11cd443`,
  each `blocked(<symbol>)` if absent: binding the interface to a target inventory
  (stored face/position or UUID), reaching the bound inventory's slots from the
  interface's tick/click (the pin's item capability on a non-adjacent block
  entity), automation insert/extract through the interface, the comparator
  source, and the hopping tick. Absent part -> `blocked(<symbol>)` per part,
  audit-only complete acceptable; a minimal bound-chest subset is acceptable if
  the general binding gates closed.
- **In-game assertion that can fail:** an interface bound to a filled chest (or
  machine container) inserts a fed item into the bound inventory (parsed count
  rise in the target, one spent at the interface) and extracts one back, while an
  unbound interface holds its stack; `SELFTEST=item-interface` flips the insert
  assertion to `EXIT:1`. The 0.2.34 feeder, 0.2.33 farmer, 0.2.32 dropper,
  vertical digger, ranged collector, long-range breaker, breaker/placer, XP,
  lava, fluid, oil, coffee and ferment legs stay green in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), player
  inventory binding (Player Interface is its own family), phantom-face linking
  beyond what the interface's own binding needs, the craft if its keys still
  name unshipped ids.

## Slice 33 (0.2.35, 2026-12-13) — the Item Interface pair (minimal bound-inventory subset)

**Family / gap line** (slice 32's `## Next slice (0.2.35)` above): the **Item
Interface** (`actuallyadditions:item_interface`) and its **Hopping** variant
(`actuallyadditions:hopping_item_interface`, `TileEntityItemInterface` +
`TileEntityItemInterfaceHopping` at `cd9d9c63`), gating binding/remote-access
first (`blocked(<symbol>)` per absent part), minimal bind+insert subset
acceptable. The jar inventory (one blockstate variant each, block/item models,
`item_interface_side`/`_top`/`_hopper` textures over the already-carried
`base_texture`, plain self-drop loot tables with no functions, shaped craft
`OBO/RCR/OBO` keying `basic_coil`, `restonia_crystal`, `#c:dusts/redstone` and
`#c:chests/wooden`, shapeless hopping upgrade from the interface) and the
upstream sources at `cd9d9c63` read before any code (`TileEntityItemInterface`,
`TileEntityItemInterfaceHopping`, `TileEntityLaserRelayItem`,
`BlockItemInterface{,Hopping}`); gate log
`evidence/actuallyadditions/repin-11cd443/gate-iteminterface-0.2.35.log`
(fresh pin greps, re-derived per part).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Report:
`var/migration/slice-actuallyadditions-iteminterface.md`.

### Gate verdicts (pin 11cd443) — the bound-inventory subset is expressible; the relay network is not

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| BE tick | `BlockEntityPart::block_entity_tick` | in-port machines at this pin | **open** |
| pass-through slot | `Registrar::block_container` (inputs [0], outputs []) | feeder precedent | **open** |
| FE cost / redstone | — | neither tile declares an energy buffer or reads powered upstream (`TileEntityItemInterface` has no tick work at all; the hopping tick is transfer-only, `:49-103`) | **none upstream** — no declaration |
| remote inventory access | `LevelRef::capability(&ITEMS, pos, side)` (the `horizon:items` capability answers a vanilla chest's `WorldlyContainer` sides as readily as a mod container's) + `ResourceHandler::insert_any` in a transaction | Modern Dynamics / Ender IO conduit precedents at this pin | **open** — any position, not only adjacent |
| binding | exactly-one inventory-bearing neighbour scan (`runtime::interface_binding`) | upstream's exactly-one-adjacent-relay rule (`:245-268`, two relays clear it) | **open as the stand-in** (below) |
| laser relay network | — | no relay block ships in this port; the network is the mod's laser API (`TileEntityLaserRelayItem.getItemHandlersInNetwork`, `:122-147`) with no pin surface | **blocked(no-laser-relay-network-surface)** |
| proxy slot presentation | `Registrar::provide_block_entity_capability` with a forwarding `ResourceHandlerItemResource` provider | the provider surface exists (`BlockSide` carries pos/level/side); a forwarding handler is unverified at slice scope | **blocked(no-item-interface-proxy-provider)** |
| whitelist / relay priority | — | upstream checks each relay's whitelist on insert/extract (`:270-278`) and orders handlers by relay priority | **blocked(no-laser-relay-network-surface)** with the network |
| hopping collect | `LevelRef::entities_in` over `AABB(x, y+0.5, z, x+1, y+2, z+1)` (:60), whole-stack add + discard | Ranged Collector precedent (same route) | **open** |
| hopping pull-from-above / push-to-facing | the same `ITEMS` capability above / at the faced neighbour | `WorldUtil.doItemInteraction(..., 4)` on the ten-tick beat (`:54-56,98-100`) | **surfaces open, deferred** from the minimal subset (not ported) |
| GUI | — | no single-player mod screen (slice 2 measurement) | **blocked(no-single-player-mod-screen)** |

### Artefact correction to the brief's shorthand

The dispatch described the interface as "binding to a target inventory". The
artefact does not: `TileEntityItemInterface` holds no inventory and binds to no
position. It fronts exactly one adjacent **Laser Relay Item** (`:245-268`), and
through that relay's laser network it exposes every inventory handler around
every relay in the network as its own slots (`:49-112`, `:176-219`). There is
no click-to-bind and no stored target. The minimal subset therefore keeps
upstream's exactly-one rule over the neighbours answering the pin's item
capability and fronts the one bound inventory through a single pass-through
slot — the slice-1 adjacency stand-in for a relay, kept consistent — instead
of pretending a network exists.

### Behaviour (from the artefact)

The plain interface tile does no tick work upstream; all movement is automation
insert/extract through its proxy handler. The hopping tile ticks: every tenth
tick it pulls up to 4 items from the handler above into the proxy (or, with
nothing above, collects item entities in its column every twentieth tick) and
pushes up to 4 items from the proxy into the faced handler. Neither tile
declares FE storage; neither reads redstone.

| Item | Upstream | This port |
|---|---|---|
| slots | none of its own (proxy slots = bound handlers' slots) | 1 pass-through slot (`interface_container()`: inputs [0], outputs [], every face) |
| binding | exactly one adjacent Laser Relay Item; two clear it (`:257-260`) | exactly one inventory-bearing neighbour (`interface_binding`); the interface family itself never counts |
| insert | forwarded to the bound handler's slot, whitelist-checked (`:67-78`) | tick-forward of the whole slot into the bound inventory via the `ITEMS` capability, one transaction |
| extract | forwarded from the bound handler (`:82-96`) | **not ported** — `blocked(no-item-interface-proxy-provider)` |
| hopping collect | item entities in `AABB(x, y+0.5, z, x+1, y+2, z+1)` inserted into the proxy every 20 ticks when nothing is above (`:58-95`) | whole stacks from the column added to the slot on the 20-tick beat while bound (collector route), then forwarded the same tick |
| hopping pull/push | 4 items above→proxy and proxy→faced handler every 10 ticks (`:54-56,98-100`) | **not ported** — surfaces open, deferred from the subset |
| buffer / redstone | none, none | no energy declaration; no powered read |
| block props | `defaultPickProps()` (1.5/10, stone copy + sound) | furnace-template declarations, hardness 1.5, resistance 10.0, stone sound, requires_tool |
| own crafts | interface keys shipped items + the two `c:` tags; hopping is its shapeless upgrade | **both carried**; `#c:chests/wooden` declared with the single 26.3 member `minecraft:chest` (NeoForge's per-wood list collapsed in 26.3) |
| break carry | plain self-drop loot (no functions) | nothing carried; the slot spills as usual |

### Deviations

- **Adjacency stand-in for the relay network.** The binding is the one
  inventory-bearing neighbour, not a relay plus a laser network
  (`blocked(no-laser-relay-network-surface)`); the binding is re-scanned every
  tick and saved in the compound for the readout (upstream re-finds its relay
  on change and saves nothing).
- **One pass-through slot, not proxy slots.** Items are forwarded on the tick
  after they land in the slot instead of at insert time, and automation cannot
  extract back through the interface
  (`blocked(no-item-interface-proxy-provider)`). Upstream's whitelist and
  relay-priority ordering do not exist here (same blocked network).
- **Hopping collect only.** Pull-from-above and push-to-facing are gated open
  (the same capability) but deferred; unbound, the hopping interface collects
  nothing, matching upstream's zero-slot proxy.
- **No GUI** (`blocked(no-single-player-mod-screen)`): a right click inserts
  or reads the status; `/actuallyadditions info` is the readout.

### TDD

- RED: `sdk-test-red-iteminterface.log`, exit 101, **204 passed / 3 failed** —
  named `todo!()` failures on the exactly-one binding, the collect beat/box
  and the restored flag.
- GREEN: **209 passed, 0 failed** (204 + 3 `runtime::` interface rules + 2
  `src/iteminterface.rs` glue tests), `Compiling actuallyadditions v0.2.35` —
  `sdk-test-0.2.35.log`. Clippy `-D warnings` exit 0; `cargo fmt --check`
  exit 0 (fix scoped local after the forwarded check failed); recipe-keys
  exit 0 (46 craftable, +2).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.35.log`, 0.2.35)

```
  bound interface: Item Interface at 0,100,-110: inv empty (bound 1,100,-110, t=26637) | chest coal x6
  unbound interface: Item Interface at 10,100,-110: inv minecraft:coal x4@0 (unbound, t=26775)
  two-chest interface: Item Interface at 20,100,-110: inv minecraft:coal x4@0 (unbound, t=26911)
  hopping interface: Hopping Item Interface at 30,100,-110: inv empty (bound 31,100,-110, t=26951) | chest coal x3 dropped x0
```

Exact accounting: the bound chest is seeded to coal x2 through its own
container (parsed), the interface is fed coal x4 by click, and the forward
lands exactly those four in the chest (x2 -> x6 parsed in the chest, the
pass-through slot empty, `bound 1,100,-110` in the line). The unbound rig
holds its x4 untouched; the two-chest rig holds its x4 under the exactly-one
rule with both chests at coal x0. The hopping rig's dropped coal x3 is
collected whole into its bound chest (parsed x3, entity gone, slot empty).
Counterfactual `SELFTEST=item-interface`: `FAIL: SELFTEST item-interface: the
bound interface forwarded exactly its fed coal x4 into the chest (x2 -> x6,
slot empty, bound 1,100,-110) (the real assertion); the flipped assertion
'the slot still holds x4' fails, so the real one can fail` + `EXIT:1`
(`e2e-launcher-selftest-iteminterface-0.2.35.log`). Feeder/farmer/dropper/
vertical-digger/ranged-collector/long-range-breaker/breaker/placer/XP/lava/
fluid/oil/coffee/ferment legs and the unmodded control green in the same
default run. No screenshot: the run is `--headless` ctl only, so no visual
check is claimed.

### Harness facts measured while getting there

1. **A negative coordinate suffix is not a centre.** The first three default
   attempts failed at the hopping drop with the entity "gone": the summon
   used `$IIZ.5` with `IIZ=-110`, i.e. z=-110.5 — the cell *north* of the rig,
   where the item rested on the floor at y=100.0, below the collect box's
   y+0.5 floor. A raw entity dump in the fourth attempt showed
   `[30.5, 100.0, -110.5]`; the fix summons at `$(centre "$IIZ")` (-109.5).
   Two isolation probes (`tools/probe-iteminterface{,2}-0.2.35.sh`) proved
   the collect leg itself green from the first probe.
2. **The collect can beat the read.** With the position fixed, the dropped
   x3 was already in the chest (dropped x0, chest x3) at the first post-drop
   read four ticks after the summon — the %20 beat landed inside the wait.
   The leg therefore asserts only the poll's end state, which can still fail
   (three attempts did).
3. **The local launcher lock is contended.** The first scoped-local launcher
   build exited 10 with "A native build or cache cleanup is running" while
   five other ports' e2e legs held the box; the re-issue queued and built
   `native-11cd443-85569371f8ad` green.
4. **The stale truncated `repin-11cd443/e2e-launcher.log`** was removed
   again, as in slices 20–32, and this slice's two legs copied into
   `repin-11cd443/` under their versioned names.

### Ladder (0.2.35, slot `W33-actuallyadditions`, `CARGO_INCREMENTAL=0`)

Forwarded first per step (BUILD_LOCAL unset): unit/clippy/fmt-check/
recipe-keys, package x2 + check, and fits all ran forwarded and green.
Scoped local exactly where the forwarded step failed or cannot land: fmt-fix
(the forwarded fmt check failed exit 1 and does not sync sources back; one
root-relative re-issue after an exit 127 path miss, as the farmer slice
measured), the launcher build (forwarded logged exit 10 — ALSA/udev
development files missing on the far box), and the e2e legs (the
launcher-exported game; the runner also keeps the leg local for its absolute
paths).

| Step | Result |
|---|---|
| tests (forwarded) | **209 passed, 0 failed** — `sdk-test-0.2.35.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.35.log` |
| format (forwarded check; fix scoped local) | exit 0 — `sdk-fmt-0.2.35.log` |
| recipe keys | exit 0 (46 craftable) — `check-recipe-keys-0.2.35.log` |
| package x2 (forwarded) | **477,693 B**, 447 entries, byte-identical — `sdk-build{,-second}-0.2.35.log` |
| check (forwarded) | `actuallyadditions 0.2.35 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.35.log` |
| fits (forwarded) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.35.log` |
| launcher build (scoped local) | `native-11cd443-85569371f8ad built and selected`, exit 0 — `launcher-build-0.2.35.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.35.log` |
| counterfactual | `SELFTEST=item-interface` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-iteminterface-0.2.35.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 and `actuallyadditions-e2e --strict` exit 0 (this slice's two legs also copied into `repin-11cd443/`) |

Artifact: `actuallyadditions.hmod`, **477,693 B**, sha256
`c57230543999b475e2ab01863421d6310718a63de27b569af76d952806e46aeb`, **447
entries** (0.2.34: 428; +18 content files — blockstates/items/models ×2,
textures ×3, loot ×2, declarations ×2, recipes ×2, one tag — +1 source file),
no `Cargo.lock` packed (R9). Content carry reproducible: assemble + stamp
rerun byte-identical (422 files hashed both runs).

### Coverage (slice 33)

| Family | State |
|---|---|
| both blocks + items, loot, models/textures, creative tab, pickaxe tag | **tested** — `expect_block` reads both interface blocks and the chest; ids refused on the unmodded control |
| bound insert: fed coal x4 forwarded into the bound chest, source spent, chest exact | **tested** — parsed chest x2 -> x6, slot empty, `bound 1,100,-110` |
| unbound hold (no transfer) | **tested** — coal x4 held, `unbound` read, over 60+ ticks |
| exactly-one rule (two bound neighbours hold) | **tested** — coal x4 held, both chests coal x0, `unbound` read |
| automation insert into the slot | **unit-tested** (container declaration); the click route is the in-game feed |
| hopping collect of dropped items above | **tested** — dropped coal x3 collected whole into the bound chest (x3 parsed, entity x0, slot empty) |
| collect beat/box, binding rule, restored flag | **unit-tested** (`interface_binding`, `hopping_collect_due`, `hopping_collect_box`, `restored_interface`, glue compound round-trip) |
| extract back through the interface | **blocked(no-item-interface-proxy-provider)** |
| laser relay network binding, whitelist, relay priority | **blocked(no-laser-relay-network-surface)** |
| hopping pull-from-above (4/10t) and push-to-facing (4/10t) | **not ported** — surfaces gated open, deferred from the minimal subset |
| break carry | **not ported** — upstream loot is a plain self-drop (no component to copy); no in-game break leg this slice |
| own crafts (interface + hopping upgrade) | **carried, keys resolve** (46 craftable, recipe-keys exit 0); not crafted in game this slice |
| GUI | **blocked(no-single-player-mod-screen)** |
| everything 0.2.34 shipped (feeder, farmer, dropper, vertical digger, ranged collector, long-range breaker, breaker/placer, XP, lava, fluid, oil, coffee, ferment, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Changelog (0.2.35)

> **0.2.35 — the Item Interface pair (bound-inventory subset).** Upstream the
> interface has no inventory of its own: it fronts exactly one adjacent Laser
> Relay Item and exposes that network's inventories as its slots — a network
> with no pin surface (`blocked(no-laser-relay-network-surface)`), so this
> slice keeps upstream's exactly-one rule over the neighbours answering the
> pin's item capability and fronts the one bound inventory through a single
> pass-through slot. Its in-game proof is a fed coal x4 forwarded into the
> bound chest (x2 -> x6 parsed in the chest, slot empty, bound named) while
> an unbound interface and a two-chest interface hold their x4 with neither
> chest touched, and the Hopping Item Interface collecting its dropped coal
> x3 into its bound chest with the entity gone.
> Package: 447 entries, **477,693 B**, sha256 `c5723054…6aeb`; check, fits and
> the launcher build exit 0, two builds byte-identical, gate 1/1, e2e
> `PASS`/`EXIT:0` with `SELFTEST=item-interface` `FAIL`/`EXIT:1`.

## Next slice (0.2.36)

**Family:** the **Player Interface** (`TileEntityPlayerInterface` at
`cd9d9c63`) — the next family in `FINDINGS.md`'s "Automation/transport" list
after the shipped Item Interface pair (slice 33 named it exactly there).

- **Gap line** (jar automation list, `FINDINGS.md` "Automation/transport"):
  *"Player Interface"* beside the shipped Item Interface (+ Hopping). Read at
  `cd9d9c63` next slice: how the player interface binds a player (the stored
  player reference/UUID and how it is set), which inventory view it fronts
  (the player's own inventory as automation reaches it), and its slot/
  acceptor behaviour.
- **Why it fits `machines`:** a block entity in the same inventory-tile shape
  as slice 33, extended by a player binding — the pin surfaces slice 33
  proved (remote `ITEMS` capability access from a tick/click, exactly-one
  binding scans) are the precedents; the player lookup and inventory reach
  are this slice's gate.
- **Gate first:** read `TileEntityPlayerInterface` and the jar's
  blockstate/models/loot/craft at `cd9d9c63`; surfaces to confirm at
  `11cd443`, each `blocked(<symbol>)` if absent: naming/finding the bound
  player from the tile (entity lookup by UUID or dimension player list),
  reaching that player's inventory slots from the tile's tick/click (the
  pin's entity-items capability), automation insert/extract through it, and
  the unbound/offline hold. Absent part -> `blocked(<symbol>)` per part,
  audit-only complete acceptable; a minimal bound-to-the-online-player
  subset is acceptable if the general binding gates closed.
- **In-game assertion that can fail:** an interface bound to the (only)
  player inserts a fed item into that player's inventory (parsed count rise
  in `ctl inventory`, one spent at the interface) while an unbound interface
  holds its stack; `SELFTEST=player-interface` flips the insert assertion to
  `EXIT:1`. The 0.2.35 item-interface, 0.2.34 feeder, 0.2.33 farmer, 0.2.32
  dropper, vertical digger, ranged collector, long-range breaker,
  breaker/placer, XP, lava, fluid, oil, coffee and ferment legs stay green
  in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), the
  laser relay network behind the faithful item-interface binding
  (`blocked(no-laser-relay-network-surface)`), phantom-face linking, and the
  craft if its keys still name unshipped ids.

## Slice 34 (0.2.36, 2026-12-13) — the Player Interface (minimal bound-to-online-player subset)

**Family / gap line** (slice 33's `## Next slice (0.2.36)` above): the **Player
Interface** (`actuallyadditions:player_interface`, `TileEntityPlayerInterface` +
`BlockPlayerInterface` at `cd9d9c63`), gating player lookup/inventory reach first
(`blocked(<symbol>)` per absent part), minimal bound-to-online subset acceptable.
The jar inventory (one blockstate variant, block/item models,
`player_interface.png` texture over the already-carried `base_texture`, plain
self-drop loot table with no functions) and the upstream sources at `cd9d9c63`
read before any code; gate log
`evidence/actuallyadditions/repin-11cd443/gate-playerinterface-0.2.36.log`
(fresh pin greps, re-derived per part).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`. Report:
`var/migration/slice-actuallyadditions-playerinterface.md`.

### Gate verdicts (pin 11cd443) — the bound-to-online subset is expressible

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| BE tick | `BlockEntityPart::block_entity_tick` | in-port machines at this pin | **open** |
| placed-by binding | `hook:on_block_placed_by` (item scope): `placer: Option<PlayerRef>`, `pos`; `ItemPart::on_block_placed_by` writes the BE compound | rftoolsutility `TankItemPart` precedent (same hook, `entity.data` + `replace_data`) | **open** |
| finding the bound player | `LevelRef::online_players` (`ServerLevel.players`, the `getPlayerByUUID` same-level list) + `PlayerRef::uuid()` | computercraft/gateways/iceandfire/moredragoneggs/rftoolsutility precedents | **open** |
| range rule | `EntityRef::position(host)` + pure squared-distance rule (`runtime::player_in_range`) | upstream `getPlayer` (`:46-56`) | **open** |
| player inventory reach | `player.entity().capability(host, &ENTITY_ITEMS, ())` + `ResourceHandler::insert_any` in a transaction | pin `horizon:entity_items` answers a player with `PlayerInventoryWrapper` (0..36 main, 36..40 armour, 40 off hand); toolbelt/refinedstorage precedents. `ENTITY_AUTOMATION` explicitly does **not** reach a player — upstream reaches it through the block's own handler, mirrored here by the slot | **open** (tick route) |
| pass-through slot | `Registrar::block_container` (inputs [0], outputs []) | item-interface precedent | **open** |
| proxy slot presentation / extract back through the block | `Registrar::block_entity_capability` forwarding provider | surface exists; forwarding handler unverified at slice scope (slice 33 verdict) | **blocked(no-player-interface-proxy-provider)** |
| FE buffer | `Registrar::block_energy` `ModEnergyBuffer` (30000/50/0) | upstream `CustomEnergyStorage(30000, 50, 0)` (`:34`); in-port precedents | **open** |
| charging leg | `ItemPlace::PlayerSlot { player, slot }` + `ItemPlace::capability(&ITEM_ENERGY)` + `EnergyHandler::insert` in a transaction; counts via the `ENTITY_ITEMS` handler's `amount` | upstream `serverTick` (`:89-106`); no energy item ships in this package, so no in-game charge proof this slice | **open in glue; unit-tested pure rules** (`blocked(no-energy-item-shipped)` in game) |
| phantom-booster range doubling | — | no Phantom Booster block ships in this port | **blocked(no-phantom-booster)** |
| GUI | — | no single-player mod screen (slice 2 measurement) | **blocked(no-single-player-mod-screen)** |

### Behaviour (from the artefact)

The tile has no inventory of its own. Placement binds the placer by UUID and name,
only while unbound (`BlockPlayerInterface:48-60`); a dispenser placement (null
placer) never binds. While the bound player is online in the same level and within
range, the tile fronts their whole inventory; while unbound, offline or away it
fronts nothing. The binding is saved to the world but never onto the broken item
(`SAVE_BLOCK` excluded, `:124-139`). The 30,000/50/0 buffer's tick charges each
count-1 stack in the bound player's inventory that accepts item energy, spending
the buffer by exactly what the items received. No redstone read anywhere.

| Item | Upstream | This port |
|---|---|---|
| slots | none of its own (proxy = bound player's inventory) | 1 pass-through slot (`player_container()`: inputs [0], outputs [], every face) |
| binding | placer UUID+name on placement, only while unbound (`:51-56`) | `on_block_placed_by` writes the uuid's two `Long` halves + name into the BE compound (`player_interface_bound`); a second placement keeps the first player |
| reach | same-level player within `range` (`:46-56`) | `online_players` uuid match + `player_in_range` every tick and on readout (`unbound`/`offline`/`away`/`bound <name>`) |
| insert | automation into `PlayerInvWrapper` (`:59-73`) | tick-forward of the whole slot into the bound player's `ENTITY_ITEMS` inventory, one transaction |
| extract | automation out of `PlayerInvWrapper` | **not ported** — `blocked(no-player-interface-proxy-provider)` |
| charge leg | count-1 stacks charged from the buffer every tick (`:81-117`) | same loop over the 41 `ENTITY_ITEMS` slots through `ItemPlace::PlayerSlot` + `ITEM_ENERGY`; buffer spent by exactly what items took (pure rules unit-tested; no energy item ships) |
| buffer | `CustomEnergyStorage(30000, 50, 0)`, every face | `player_battery()` — capacity 30,000, insert 50, extract 0 |
| redstone | none | no powered read |
| block props | `defaultPickProps(4.5, 10)` (`BlockPlayerInterface:32`) | furnace-template declaration, hardness 4.5, resistance 10.0, stone sound, requires_tool |
| own craft | `CWC/ECE/CAC` keying `ender_casing`, `wither_skeleton_skull`, `empowered_diamatine_crystal`, `advanced_coil` | **not carried** — the casing/coil/crystal keys are not shipped (only `basic_coil` is) |
| break carry | plain self-drop; binding never travels (`SAVE_BLOCK` exclusion) | nothing carried; a re-placed interface binds its new placer |

### Upstream defects fixed

- **The range comparison mixes units.** `TileEntityPlayerInterface.getPlayer`
  (`:50`, at `cd9d9c63`) compares `distanceToSqr(...) <= this.range` — squared
  distance against the bare range, so the declared 32-block reach (doubled per
  Phantom Booster) is really `sqrt(32)` ≈ 5.66 blocks. The sibling
  `TileEntityPhantomface` compares the same quantities correctly
  (`distSqr <= range * range`, `TileEntityPhantomface.java:169`), so the two tiles
  disagree about what `range` means. This port squares both sides
  (`runtime::player_in_range`, unit-tested at the 32/33-block boundary), so the
  interface reaches the 32 blocks it declares. Worth an upstream report: yes,
  the missing square.

### Deviations

- **One pass-through slot, not the player's slots presented.** Items land in the
  slot first (click or automation) and are forwarded on the next tick while the
  bound player is live; automation cannot extract back out of the player through
  the block (`blocked(no-player-interface-proxy-provider)`). Upstream presents
  the inventory directly, so its insert is immediate and two-way.
- **The range defect above** (squared comparison).
- **No Phantom Booster doubling** (`blocked(no-phantom-booster)`): the booster
  block is unshipped, so the reach stays at the 32 default.
- **No GUI** (`blocked(no-single-player-mod-screen)`): a right click inserts
  or reads the status; `/actuallyadditions info` is the readout (which also
  names the reach state — upstream's HUD shows name+UUID only while bound).

### TDD

- RED: `sdk-test-red-playerinterface.log`, exit 101, **209 passed / 3 failed** —
  named `todo!()` failures on the placement binding/uuid restore, the squared
  range, and the charge-eligibility/slot-numbering rules.
- GREEN: **214 passed, 0 failed** (209 + 3 `runtime::` player rules + 2
  `src/playerinterface.rs` glue tests), `Compiling actuallyadditions v0.2.36` —
  `sdk-test-0.2.36.log`. Clippy `-D warnings` exit 0; `cargo fmt --check`
  exit 0 (fix scoped local after the forwarded check failed exit 1); recipe-keys
  exit 0 (46 craftable, unchanged — the craft is not carried).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.36.log`, 0.2.36)

```
  placed player interface: Player Interface at 0,100,-120: inv empty (bound Player69782, energy 0, t=27219)
  away player interface: Player Interface at 0,100,-120: inv minecraft:coal x4@0 (away, energy 0, t=27655) | player coal x4 (baseline x4) hopper coal x0
  bound player interface after return: Player Interface at 0,100,-120: inv empty (bound Player69782, energy 0, t=27867) | player coal x8 (baseline x4)
  unbound player interface: Player Interface at 12,100,-120: inv minecraft:coal x4@0 (unbound, energy 0, t=28297) | player coal x8 (baseline x4)
```

Exact accounting: the interface is really placed by the player (`ctl place`), so
the placed-by hook binds them (the line reads `bound <name>`; the harness player
name is per-run, so the leg asserts the token, not the name). The player then
teleports 40 blocks away — past the 32 range — and only then is coal x4 put in the
hopper above: the hopper drains into the slot (x4 parsed, hopper x0) and the slot
holds it (`away` in the line) with the player's parsed coal unchanged at the x4
baseline. On return to 2 blocks, the forward lands exactly those four in the
player's inventory (x4 -> x8 parsed in `ctl inventory` counts, slot empty). The
setblock rig (no placer) receives its hopper x4 and holds it `unbound` with the
player's coal unchanged. Counterfactual `SELFTEST=player-interface`:
`FAIL: SELFTEST player-interface: the bound interface forwarded exactly its held
coal x4 into the placing player (coal x4 -> x8, slot empty, bound) (the real
assertion); the flipped assertion 'the slot still holds x4' fails, so the real
one can fail` + `EXIT:1`
(`e2e-launcher-selftest-playerinterface-0.2.36.log`). Item-interface/feeder/
farmer/dropper/vertical-digger/ranged-collector/long-range-breaker/breaker/
placer/XP/lava/fluid/oil/coffee/ferment legs and the unmodded control green in
the same default run. No screenshot: the run is `--headless` ctl only, so no
visual check is claimed.

### Harness facts measured while getting there

1. **Feed after teleporting away, never before.** The isolation probe
   (`tools/probe-playerinterface-0.2.36.sh`) fed the hopper while the player was
   still beside the rig: two of the four crossed into the player before the
   teleport landed (hopper read x2, player coal x2 at the first away read). The
   e2e therefore teleports 40 blocks away first and feeds second, which made the
   away hold exact on the first full run.
2. **The harness player name is per-run** (`Player57800`, `Player69782`, …), so
   the bound assertion matches the `bound ` token, never the name.
3. **A hopper feeds a mod container from above** through the declared inputs —
   measured here for the first time in this port (slice 1 recorded the hopper
   path as unexercised); the transfer also completes while the player stands 40
   blocks away.
4. **Forwarded e2e cannot land** (logged): the forwarded probe leg failed with
   exit 1 — no exported launcher game on the far box (`SOCK` unbound). The legs
   ran scoped local, as in slices 32–33. The forwarded launcher build likewise
   failed (exit 127 on the remote path layout; slice 33 logged exit 10
   ALSA/udev), and the scoped-local build selected
   `native-11cd443-67ce8b7b8f0a`. Unit/clippy/fmt-check/recipe-keys, package x2
   + check and fits all ran forwarded and green.
5. **The stale truncated `repin-11cd443/e2e-launcher.log`** was removed again,
   as in slices 20–33, and this slice's two legs copied into `repin-11cd443/`
   under their versioned names.

### Ladder (0.2.36, slot `W34-actuallyadditions`, `CARGO_INCREMENTAL=0`)

Forwarded first per step (BUILD_LOCAL unset): unit/clippy/fmt-check/
recipe-keys, package x2 + check, and fits all ran forwarded and green.
Scoped local exactly where the forwarded step failed or cannot land: fmt-fix
(the forwarded fmt check failed exit 1 and does not sync sources back), the
launcher build (forwarded exit 127 path / slice 33's logged exit 10 ALSA/udev),
and the e2e legs (launcher-exported game; one forwarded probe leg logged exit 1
with no exported game on the far box).

| Step | Result |
|---|---|
| tests (forwarded) | **214 passed, 0 failed** — `sdk-test-0.2.36.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.36.log` |
| format (forwarded check; fix scoped local) | exit 0 — `sdk-fmt-0.2.36.log` |
| recipe keys | exit 0 (46 craftable) — `check-recipe-keys-0.2.36.log` |
| package x2 (forwarded) | **490,824 B**, 455 entries, byte-identical — `sdk-build{,-second}-0.2.36.log` |
| check (forwarded) | `actuallyadditions 0.2.36 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.36.log` |
| fits (forwarded) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.36.log` |
| launcher build (scoped local) | `native-11cd443-67ce8b7b8f0a built and selected`, exit 0 — `launcher-build-0.2.36.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.36.log` |
| counterfactual | `SELFTEST=player-interface` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-playerinterface-0.2.36.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 (37 logs) and `actuallyadditions-e2e --strict` exit 0 (55 logs) (this slice's two legs also copied into `repin-11cd443/`) |

Artifact: `actuallyadditions.hmod`, **490,824 B**, sha256
`896614ba5d57733105ad7c7a4ad7e7c32012d131e716f307383d1501964e7313`, **455
entries** (0.2.35: 447; +7 content files — blockstate/items/models ×2, texture,
loot, declaration — +1 source file; pickaxe tag and creative tab extended), no
`Cargo.lock` packed (R9). Content carry reproducible: assemble + stamp rerun
byte-identical (429 files hashed both runs).

### Coverage (slice 34)

| Family | State |
|---|---|
| player_interface block + item, loot, models/texture, creative tab, pickaxe tag | **tested** — `expect_block` reads the placed block at both rigs; id refused on the unmodded control |
| placement binds the placer (uuid+name, only while unbound) | **tested** — `bound <name>` read after real `ctl place` placement; setblock rig reads `unbound` |
| bound insert: hopper-fed coal x4 forwarded into the placing player, slot spent exact | **tested** — parsed player coal x4 -> x8, slot empty, hopper x0 |
| away hold (bound player past the 32 range) | **tested** — slot holds x4 `(away, …)`, player coal unchanged at baseline over the full hopper drain + hold |
| unbound hold | **tested** — slot holds x4 `(unbound, …)`, player coal unchanged |
| offline hold | **unit-tested** (resolve: uuid absent from `online_players` reads `offline` and moves nothing); single-player e2e cannot log the bound player out — the away leg is the same null-handler path upstream takes (`getPlayer` null) |
| range rule incl. the squared-comparison defect fix | **unit-tested** (`player_in_range` at 32/33 blocks, diagonals, the 6-block un-squared case) |
| uuid save/restore, bind-only-once, charge eligibility, slot numbering | **unit-tested** (`restored_player_interface`, `player_interface_bound`, `charge_eligible`, `player_slot_number`, glue compound round-trip) |
| charging count-1 energy items from the buffer | **unit-tested in its pure rules; glue compiled and checked** — no energy item ships, so no in-game charge proof (`blocked(no-energy-item-shipped)`) |
| extract back through the block | **blocked(no-player-interface-proxy-provider)** |
| phantom-booster range doubling | **blocked(no-phantom-booster)** |
| break carry | **not ported** — upstream loot is a plain self-drop and the binding never travels by design; no in-game break leg this slice |
| own craft | **not carried** — `ender_casing`/`advanced_coil`/`empowered_diamatine_crystal` unshipped |
| GUI | **blocked(no-single-player-mod-screen)** |
| everything 0.2.35 shipped (item interface, feeder, farmer, dropper, vertical digger, ranged collector, long-range breaker, breaker/placer, XP, lava, fluid, oil, coffee, ferment, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Changelog (0.2.36)

> **0.2.36 — the Player Interface (bound-to-online-player subset).** Placement
> binds the placer by UUID (only while unbound, as upstream's `setPlacedBy`);
> while that player is online within the declared 32-block range the interface
> forwards items fed into its pass-through slot into their inventory, holds them
> untouched while the player is away, offline or unbound, and charges count-one
> energy items from its 30,000 FE buffer. Its in-game proof is a hopper-fed coal
> x4 held untouched at an `away` rig 40 blocks from its bound player (parsed
> player coal unchanged), then forwarded exactly into that player on their
> return (x4 -> x8 parsed, slot empty, hopper drained), plus an unbound rig
> holding its x4. One upstream defect fixed: the range test compared squared
> distance to the bare range (effective reach ~5.66 blocks where 32 are
> declared) — this port squares both sides, as the sibling phantom face does.
> Package: 455 entries, **490,824 B**, sha256 `896614ba…7313`; check, fits and
> the launcher build exit 0, two builds byte-identical, gate 1/1, e2e
> `PASS`/`EXIT:0` with `SELFTEST=player-interface` `FAIL`/`EXIT:1`.

## Slice 35 (0.2.37, 2026-12-13) — the Phantom Itemface (minimal bound-chest subset)

**Family / gap line** (slice 34's `## Next slice (0.2.37)` below): the **Phantom Face
family** (`TileEntityPhantomface` at `cd9d9c63` — Itemface/Liquiface/Redstoneface/
Energyface/Breaker/Placer variants), gating the binding set/clear, bound-handler reach,
booster range and comparator per part first (`blocked(<symbol>)` per absent part),
minimal bound-chest itemface subset acceptable. The jar inventories (seven phantom
blockstates/models/loot tables, the connector item, the eleven phantom crafts) and the
upstream tiles/blocks/connector at `cd9d9c63` were read before any code; gate log
`evidence/actuallyadditions/repin-11cd443/gate-phantomface-0.2.37.log` (fresh pin
greps, re-derived per part).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### Gate verdicts (pin 11cd443) — the bound-chest itemface subset is expressible

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| BE tick | `BlockEntityPart::block_entity_tick` | in-port machines at this pin | **open** |
| binding set (connector store) | `Hooks::right_click_block` pre-hook (`BlockClick` stack/pos/hand/player) + `ItemPlace::edit` on the held stack; stack `components()`/`apply_components` | bibliocraft menu precedent. **Corrected by measurement** (probe-phantomface-0.2.37.log): `ItemPart::use_on` never fires on a consuming block (a chest opens, the item phase ends), so the store cannot ride `use_on` at this pin; the face *pass* does fire `use_on` (and the face click) on the sneak route | **open** (pre-hook store) |
| binding clear | the same pass clears the storage; rebinding overwrites; auto-clear on self/phantom target in the tick (`hasBoundPosition`) | upstream has no face-click clear either | **open** (upstream shape) |
| bound-handler reach | `LevelRef::capability(&ITEMS, bound, side)` + `insert_any` in a transaction | slice 33's neighbour scan proves the call; the bound pos is that call at distance | **open** |
| booster range | `level.block` id reads in the three cells above + pure doubling rule | upstream `upgradeRange` (`:43-55`); the booster block carries as content | **open** |
| comparator | `BlockPart::has_analog_output`/`analog_output` fed by `support::publish_analog_value` mirror | slice 14's route; no direct read-another-block's-analog surface exists | **open** (mirror) |
| presenting the bound handler as the face's own | forwarding capability provider | unverified at slice scope (slices 33/34 verdict) | **blocked(no-phantom-proxy-provider)** — pass-through slot subset instead |
| extract through the face | same provider | upstream forwards both directions | **blocked(no-phantom-proxy-provider)** |
| liquiface / energyface variants | `FLUIDS` / `ENERGY` capabilities | surfaces exist in-port (fluid tanks, energy buffers) | **not ported** — deferred beyond the minimal subset |
| redstoneface per-face bound signal | — | no surface reads a bound block's per-facing weak/strong signal (`block_signal` is an answer hook; `has_neighbor_signal` is any-neighbour only) | **blocked(no-bound-block-signal-read)** |
| phantom placer/breaker work legs | dropper/breakerplacer precedents | surfaces exist; separate tiles (range 3) | **not ported** — deferred |
| GUI/HUD/particles | — | no single-player mod screen (slice 2 measurement) | **blocked(no-single-player-mod-screen)** |

### Behaviour (from the artefact)

`TileEntityPhantomface` has **zero slots** (`:39`): it fronts a bound block. The
Phantom Connector stores a clicked block's position and dimension on its stack
(`ItemPhantomConnector:57-86`) and passes it to the face on use, clearing the storage;
a face bound to a phantom tile or to itself clears (`:140-150`). The reach is 16,
doubled per Phantom Booster in the three cells directly above (`:43-55`, `:169` —
*squared both sides*, the comparison the Player Interface slice fixed upstream's
sibling defect against). The itemface additionally requires the bound block to answer
an item handler on some facing (`TileEntityPhantomItemface:49-73`) and then forwards
that handler; its comparator forwards the bound block's signal while in range
(`:192-203`). The booster block's own block entity is commented out upstream
(`BlockPhantomBooster`), so it is a plain content block counted by id.

| Item | Upstream | This port |
|---|---|---|
| slots | none (proxy = bound handler) | 1 pass-through slot (`phantom_container()`: inputs [0], outputs [], every face) |
| binding set | connector pass, same dimension only, storage cleared on pass | store on the `right_click_block` pre-hook (a chest consumes the click before the item phase at this pin — measured, see the gate table), pass on the face's click/`use_on`; the position+dimension ride the held stack's `minecraft:custom_data`, written through `ItemPlace::edit`; the store consumes the click (`Success`), so no chest opens behind it |
| binding clear | self/phantom target auto-clears; rebind overwrites; binding sync-only (never saved) | same auto-clear in the tick; saved in the BE compound behind an explicit flag (a relaunch keeps it here, loses it upstream; `(0,0,0)` binds, upstream's sync sentinel cannot name it) |
| reach | 16, doubled per contiguous booster above (cap 3) | `phantom_range` over the three cells above, `phantom_in_range` squared both sides |
| insert | automation into the bound handler | tick-forward of the held slot into the bound block's `ITEMS` handler (first answering facing), one transaction |
| extract | automation out of the bound handler | **not ported** — `blocked(no-phantom-proxy-provider)` |
| comparator | bound block's signal while in range | tick mirror of the bound handler's vanilla container signal (`phantom_container_signal` over amount/limit pairs), published slice-14 style |
| redstone | none on the itemface (own block carries no signal) | no powered read |
| block props | `defaultPickProps(4.5, 10)` (`BlockPhantom:41`) | furnace-template declaration, hardness 4.5, resistance 10.0, stone sound, requires_tool |
| booster props | `defaultPickProps()` stone copy 1.5/10, custom voxel shape | stone-template declaration 1.5/10 stone; the carried model renders the shape on a full-cube template (its BE is commented out upstream too) |
| own crafts | itemface keys `ender_casing`/`advanced_coil`; booster keys `ender_casing`/`diamatine_crystal` | **not carried** (unshipped keys); the connector's craft (ender pearls/eye/wooden rod) **carried** |
| break carry | plain self-drop; binding sync-only, never travels | nothing carried |

### TDD

- RED: `sdk-test-red-phantomface.log`, exit 101, **214 passed / 3 failed** —
  named `todo!()` failures on the booster range doubling, the squared reach + binding
  validity, and the bound container signal.
- GREEN: **219 passed, 0 failed** (214 + 3 `runtime::` phantom rules + 2
  `src/phantomface.rs` glue tests), `Compiling actuallyadditions v0.2.37` —
  `sdk-test-0.2.37.log`. Clippy `-D warnings` exit 0; `cargo fmt --check` exit 0
  (fix scoped local after the forwarded check failed exit 1); recipe-keys exit 0
  (47 craftable, +1 connector).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.37.log`, 0.2.37)

```
  bound phantom itemface: Phantom Itemface at 0,100,-130: inv empty (bound 4,100,-130, range 16, t=28532) | chest coal x2 (baseline)
  bound phantom itemface after the hopper feed: Phantom Itemface at 0,100,-130: inv empty (bound 4,100,-130, range 16, t=28576) | chest coal x6 (baseline x2) hopper coal x0
  bound phantom itemface comparator: wire power 1 (chest coal x6)
  unbound phantom itemface: Phantom Itemface at 16,100,-130: inv minecraft:coal x4@0 (unbound, range 16, t=28650) | chest coal x0
  unbound phantom itemface comparator: wire power 0
  far phantom itemface before the booster: Phantom Itemface at 24,100,-130: inv minecraft:coal x4@0 (bound 44,100,-130 out-of-range, range 16, t=28872) | chest coal x0
  far phantom itemface after the booster: Phantom Itemface at 24,100,-130: inv empty (bound 44,100,-130, range 32, t=28908) | chest coal x4
```

Exact accounting: the connector stores the chest (`custom_data` ax/ay/az/adim, read back
in the probe), the pass binds the face (`bound 4,100,-130` in the line), and the
hopper-fed coal x4 lands exactly in that chest (x2 -> x6 parsed in the chest, slot
empty, hopper x0). The face's comparator mirrors the bound chest (wire power 1 at coal
x6). The setblock face that was never passed a target holds its hopper x4 `unbound`
with the chest beside it at coal x0 and comparator 0. The far face bound to a chest 20
blocks away holds its x4 `out-of-range` at range 16 with the chest untouched; one
Phantom Booster setblock above it doubles the reach (the line reads `range 32`) and
the held four cross (chest coal x4 parsed, slot empty). Counterfactual
`SELFTEST=phantomface`: `FAIL: SELFTEST phantomface: the bound itemface forwarded
exactly its hopper-fed coal x4 into the chest (chest x2 -> x6, slot empty, bound
4,100,-130) (the real assertion); the flipped assertion 'the slot still holds x4'
fails, so the real one can fail` + `EXIT:1`
(`e2e-launcher-selftest-phantomface-0.2.37.log`). Player-interface/item-interface/
feeder/farmer/dropper/vertical-digger/ranged-collector/long-range-breaker/breaker/
placer/XP/lava/fluid/oil/coffee/ferment legs and the unmodded control green in the
same default run. No screenshot: the run is `--headless` ctl only, so no visual
check is claimed.

### Harness facts measured while getting there

1. **`ItemPart::use_on` never runs on a consuming block at this pin** (probe
   `tools/probe-phantomface-0.2.37.sh`, log in the repin dir): a chest opens and the
   item phase ends, in every click route tried (sneak/plain, face-arg/no-face-arg).
   The connector store therefore rides `Hooks::right_click_block` (the bibliocraft
   precedent), which hears the click before consumption; the face pass still fires
   both the face click and `use_on` on the sneak/no-face-arg route. The probe also
   read the stored stack back: `custom_data {ax, ay, az, adim}` present after the
   store, `bound` in the info line after the pass, clear edit = true (the client
   snapshot in `data get SelectedItem` still showed the old components after the
   clear — a sync lag in the headless read, not a second bind).
2. **Guard timeouts must be exported on the build-slot invocation**, not inside the
   leg command: the guard reads its env when build-slot execs it, before the leg's
   `env` runs. Two default legs died at the coffee-ingredient charge polls (900 s
   log-idle under a saturated box — five other ports' games running) before the
   exports landed outside; with `E2E_IDLE_TIMEOUT=2400 E2E_LEG_TIMEOUT=10800` on the
   build-slot command the same leg ran clean.
3. **A setblock read back immediately races the tick** even when the reply is
   discarded: the booster read `air` in the first run while the game log showed
   `Changed the block at 24, 101, -130` in the same second. The leg now waits 12
   ticks after that setblock.
4. **The launcher native-build lock is contended across ports**: the scoped-local
   build exited 10 (`A native build or cache cleanup is running`) twice while another
   port compiled, then built `native-11cd443-2961dd7fab81` on re-issue. The forwarded
   attempt logged the standing exit 10 (ALSA/udev on the far box).
5. **The stale truncated `repin-11cd443/e2e-launcher.log`** was removed again, as in
   slices 20–34, and this slice's two legs copied into `repin-11cd443/` under their
   versioned names.

### Ladder (0.2.37, slot `W35-actuallyadditions`, `CARGO_INCREMENTAL=0`)

Forwarded first per step (BUILD_LOCAL unset): unit/clippy/fmt-check/recipe-keys,
package x2 + check, and fits all ran forwarded and green. Scoped local exactly where
the forwarded step failed or cannot land: fmt-fix (the forwarded fmt check failed
exit 1 and does not sync sources back; its exact diff hunks were applied and the
forwarded recheck exited 0), the launcher build (forwarded exit 10 ALSA/udev; the
pinned fmt-check precedent), and the e2e legs (launcher-exported game; the first
forwarded `run --step e2e` attempt executed local through the guard and is the
failed-bind log above, superseded by the probe).

| Step | Result |
|---|---|
| tests (forwarded) | **219 passed, 0 failed** — `sdk-test-0.2.37.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.37.log` |
| format (forwarded check; fix from its diff, recheck forwarded) | exit 0 — `sdk-fmt-0.2.37.log` |
| recipe keys | exit 0 (47 craftable, +1 connector) — `check-recipe-keys-0.2.37.log` |
| package x2 (forwarded) | **511,811 B**, 476 entries, byte-identical — `sdk-build{,-second}-0.2.37.log` |
| check (forwarded) | `actuallyadditions 0.2.37 (native-mod, format native-1/11cd443…/e59da90…, for 26.3)`, exit 0 — `sdk-check-0.2.37.log` |
| fits (forwarded) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.37.log` |
| launcher build (scoped local, after forwarded exit 10) | `native-11cd443-2961dd7fab81 built and selected`, exit 0 — `launcher-build-0.2.37.log` |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.37.log` |
| counterfactual | `SELFTEST=phantomface` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-phantomface-0.2.37.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 and `actuallyadditions-e2e --strict` exit 0 (this slice's two legs also copied into `repin-11cd443/`) |

Artifact: `actuallyadditions.hmod`, **511,811 B**, sha256
`5ca5f39e0ad53faf1b63aa37c645553399380bf6edead1c545e6305d46c6f01f`, **476
entries** (0.2.36: 455; +21 content files — itemface/booster blockstates/items/models
×2, textures ×2, loot ×2, declarations ×2, connector item/model/texture/declaration/
recipe, one tag — +1 source file), no `Cargo.lock` packed (R9). Content carry
reproducible: assemble + stamp rerun byte-identical (449 files hashed both runs).

### Deviations

- **One pass-through slot, not the bound handler presented.** Items land in the slot
  first (click, hopper or other automation) and are forwarded on the tick while the
  target is live; automation cannot extract back out of the bound block through the
  face (`blocked(no-phantom-proxy-provider)`). Upstream presents the handler directly,
  so its insert is immediate and two-way.
- **The binding is saved** (explicit flag + coordinates) where upstream's is
  sync-only: a relaunch keeps this face bound. The origin `(0,0,0)` also binds here;
  upstream's sync read treats it as "no target".
- **Connector storage rides `minecraft:custom_data`** keys (`ax`/`ay`/`az`/`adim`)
  instead of upstream's `POSITION`/`LEVEL` component types (the coffee cup's route);
  clearing writes an empty custom_data, which the reader reads as nothing stored.
- **The booster is a full-cube template block** carrying the jar's stepped model (its
  custom voxel shape and its commented-out block entity do not port; the range count
  reads block ids, which is all upstream's `upgradeRange` ever reads).
- **No GUI/HUD/particles** (`blocked(no-single-player-mod-screen)`): a right click
  inserts or reads the status, the connector passes at a face, `/actuallyadditions
  info` is the readout (which also names range and the reach state — upstream's HUD
  shows the bound position only).
- The other variants stay unshipped: liquiface/energyface (surfaces open, deferred),
  redstoneface (`blocked(no-bound-block-signal-read)`), phantom placer/breaker
  (separate range-3 tiles, deferred).

### Coverage (slice 35)

| Family | State |
|---|---|
| phantom_itemface block + item, loot, models/texture, creative tab, pickaxe tag | **tested** — `expect_block` reads the face at both rigs; id refused on the unmodded control |
| phantom_booster block + item, loot, model/texture, creative tab, pickaxe tag | **tested** — `expect_block` reads the booster above the far face; its range effect proven below |
| phantom_connector item + model/texture, declaration (max stack 1), craft | **tested in game as the binding tool** (store + pass below); craft **carried, keys resolve** (47 craftable), not crafted in game this slice |
| connector store (clicked block + dimension on the stack) | **tested** — the pass that follows binds exactly the stored chest (bound readout names it) |
| connector pass binds the face; storage cleared on pass | **tested** — `bound 4,100,-130` read after the pass; a second pass is not staged (clearing is the same write path, unit-visible only through the bind) |
| bound insert: hopper-fed coal x4 forwarded into the bound chest, both ends parsed | **tested** — parsed chest x2 -> x6, slot empty, hopper x0 |
| unbound hold (never passed a target) | **tested** — slot holds x4 `(unbound, …)`, chest beside it coal x0, comparator 0 |
| out-of-range hold (bound chest 20 blocks past the 16 reach) | **tested** — slot holds x4 `(bound … out-of-range, range 16, …)`, chest coal x0 |
| booster doubling (one Phantom Booster above the face: 16 -> 32) | **tested** — the held x4 crosses into the far chest (coal x4 parsed, slot empty, `range 32` read) |
| range rule incl. squared-both-sides, booster cap/contiguity, binding validity, restored flag | **unit-tested** (`phantom_range`, `phantom_in_range`, `phantom_binding_valid`, `restored_phantom_face`) |
| comparator forwards the bound chest's signal | **tested** — wire power 1 beside the live bound face (chest coal x6), 0 beside the unbound face; formula unit-tested (`phantom_container_signal`) |
| dimension-mismatched pass refused | **unit-shaped** (the pass compares the stored dimension to the face level; single-dimension e2e cannot stage a second dimension — the away/offline-style null path is the same Fail) |
| extract back through the face | **blocked(no-phantom-proxy-provider)** |
| liquiface / energyface variants | **not ported** — capability surfaces gated open, deferred beyond the minimal subset |
| redstoneface variant | **blocked(no-bound-block-signal-read)** |
| phantom placer / breaker variants | **not ported** — separate range-3 tiles, deferred |
| itemface/booster crafts | **not carried** — `ender_casing`/`advanced_coil`/`diamatine_crystal` unshipped |
| break carry | **not ported** — upstream loot is a plain self-drop and the binding never travels; no in-game break leg this slice |
| GUI/HUD/particles | **blocked(no-single-player-mod-screen)** |
| everything 0.2.36 shipped (player interface, item interface, feeder, farmer, dropper, vertical digger, ranged collector, long-range breaker, breaker/placer, XP, lava, fluid, oil, coffee, ferment, …) | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Changelog (0.2.37)

> **0.2.37 — the Phantom Itemface (bound-chest subset), the Phantom Booster and the
> Phantom Connector.** The connector stores a clicked block on its stack (on the
> pin's right-click pre-hook — measured: `use_on` never runs on a consuming block
> like a chest at this pin) and passes it to the face; while the bound block is
> within the 16-block reach (doubled per Phantom Booster above, squared both sides
> as upstream's phantom face compares) and answers an item handler, the face
> forwards its pass-through slot into that inventory and mirrors its comparator
> signal, holding while unbound, out of range or handler-less. Its in-game proof
> is a hopper-fed coal x4 forwarded into the connector-bound chest (x2 -> x6
> parsed, slot empty, bound named, comparator 1) while an unbound face holds its
> x4 (comparator 0) and a far face holds its x4 out-of-range at 20 blocks until a
> booster above it doubles the reach to 32 and the four cross.
> Package: 476 entries, **511,811 B**, sha256 `5ca5f39e…01f`; check, fits and
> the launcher build exit 0, two builds byte-identical, gate 1/1, e2e
> `PASS`/`EXIT:0` with `SELFTEST=phantomface` `FAIL`/`EXIT:1`.

## Next slice (0.2.38)

**Family:** the **Phantom Liquiface** (`TileEntityPhantomLiquiface` at `cd9d9c63`) —
the next phantom variant after the shipped Itemface (slice 35 coverage table named
it exactly there).

- **Gap line** (slice 35 coverage table): *"liquiface / energyface variants — not
  ported — capability surfaces gated open, deferred beyond the minimal subset"*.
  Read at `cd9d9c63` next slice: `TileEntityPhantomLiquiface` (the `FLUIDS` any-facing
  reach, `:42-66`), the `ISharingFluidHandler` split-share rules it plugs into
  (`TileEntityBase`'s fluid sharing: what it pushes/pulls, when, how much), its
  comparator (the base face forwards the bound block's signal), and the jar's
  blockstate/model/texture/loot/craft (its craft keys a bucket, the itemface, and
  itself — resolvable if the itemface key resolves in the carried tag/item set).
- **Why it fits `machines`:** the same phantom tile shape slice 35 shipped — the
  connector binding, booster range and comparator mirror carry over unchanged; only
  the forwarded handler changes from `ITEMS` to `FLUIDS`, a capability this port
  already proves on its own tanks (press/barrel/oil/fluid pair).
- **Gate first:** surfaces to confirm at `11cd443`, each `blocked(<symbol>)` if
  absent: reaching a bound block's fluid handler from the face's tick (the `FLUIDS`
  capability at a non-adjacent position, any facing — the slice-33/35 reach shape
  over fluids), the sharing cadence/amounts the artefact's base class applies, and
  which shipped block can serve as the bound tank in game (a Fermenting Barrel or
  Canola Press tank read through its existing info line). A minimal subset (one
  direction of transfer through a bound tank) is acceptable if the general sharing
  gates closed.
- **In-game assertion that can fail:** a liquiface bound to a tank block moves a fed
  fluid amount into/out of that tank (parsed mB rise/fall at both ends through the
  bound machine's info line) while an unbound liquiface holds and the bound tank
  stays exact; `SELFTEST=liquiface` flips the transfer assertion to `EXIT:1`. The
  0.2.37 phantom-itemface, player-interface, item-interface and feeder/farmer/
  dropper/digger/collector/breaker-placer/XP/lava/fluid/oil/coffee/ferment legs
  stay green in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), the laser
  relay network (`blocked(no-laser-relay-network-surface)`), the redstoneface
  (`blocked(no-bound-block-signal-read)`), the phantom placer/breaker tiles, and
  any craft whose keys still name unshipped ids.

## Slice 36 (0.2.38, 2026-12-14) — the Phantom Liquiface (minimal bound-tank fill-share subset)

**Family / gap line** (slice 35's `## Next slice (0.2.38)` above): the **Phantom
Liquiface** (`TileEntityPhantomLiquiface` at `cd9d9c63`), gating the
`ISharingFluidHandler` split-share rules and the pin's `FLUIDS` bound reach first
(`blocked(<symbol>)` per absent part), minimal bound-tank fill share acceptable.
Gate log: `evidence/actuallyadditions/repin-11cd443/gate-liquiface-0.2.38.log`
(fresh derivations, file+line, before any code).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0`.

### Gate verdicts — derivation (upstream `cd9d9c63`)

`TileEntityPhantomLiquiface` (:23) extends `TileEntityPhantomface` (25-28: zero
slots, `TileEntityPhantomface:39`) and implements `ISharingFluidHandler`
(`ISharingFluidHandler.java:15-23`). Reach (:43-55): the base rule
(`TileEntityPhantomface:168-170`, squared both sides) plus a bound tile answering
`Capabilities.FluidHandler.BLOCK` on some facing, never a laser relay. Handler
(:58-66): forwards the bound pos capability per asked facing; null out of range.
Sharing (:69-81): `getMaxFluidAmountToSplitShare = Integer.MAX_VALUE`,
`doesShareFluid = true`, sides = all six directions.

The share itself lives in `TileEntityBase.serverTick` (:175-195): per tick,
`amount = total / sides.length` (:182), a non-positive quotient moving the whole
total (:183-185); per side, `WorldUtil.doFluidInteraction` (:134-146) simulates the
drain, fills the neighbour with the drained fluid, then drains exactly what filled
(:139-142) — conservation per tick. Two directions follow:

- **(R1) Liquiface as source:** its total is `MAX_VALUE`, so `MAX/6` a side a tick —
  effectively unbounded. `handlerFrom` is the liquiface proxy = the bound tank, so
  the bound tank drains into adjacent neighbours.
- **(R2) Neighbour source into the liquiface:** the source's own total drives it
  (shipped example Fluid Collector, `TileEntityFluidCollector:230-242`: total = its
  tank amount, sides = all six), so the bound tank fills by `tank/6` a tick through
  the proxy.

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| BE tick | `BlockEntityPart::block_entity_tick` | in-port machines at this pin | **open** |
| binding store/pass | slice 35's `right_click_block` store + face click / `ItemPart::use_on` pass (`custom_data` ax/ay/az/adim) | measured slice 35; liquiface joins the store exclusion (`phantomface.rs`, `support.rs`) | **open** |
| bound fluid reach | `LevelRef::capability(&FLUIDS, bound, side)` (sdk `fluid_capability.rs:236`, name `horizon:fluids`) + read `size`/`resource`/`amount`/`capacity`, write via `move_resources` in a transaction (vocab `resource.rs:489-618`) | the `ITEMS` bound call slice 35 proved, over fluids; in-port `FLUIDS` tanks (press/barrel/oil/collector/placer) | **open** |
| booster range | block-id reads above + `phantom_range` | slice 35 copy | **open** |
| comparator | `has_analog_output`/`analog_output` + tick mirror (`publish_analog_value`) | slice 14/35 route; bound tank signal from its handler pairs | **open** (mirror) |
| presenting the bound handler as the face's own (automation in/out, R1 drain-from-bound) | forwarding provider | none verified at this pin (`Registrar::block_fluids` declares own tanks only); same-pin re-measure found no change | **blocked(no-phantom-proxy-provider)** — tick-driven R2 fill instead |
| redstoneface bound signal | — | no per-facing bound-signal read (unchanged since slice 35) | **blocked(no-bound-block-signal-read)** (stands, not retried) |
| energyface / phantom placer / breaker | `ENERGY` / dropper precedents | separate variants | **not ported** — deferred |
| GUI/HUD/particles | — | no single-player mod screen | **blocked(no-single-player-mod-screen)** |

### Behaviour (this port)

| Item | Upstream | This port |
|---|---|---|
| slots/tank | none (proxy = bound handler) | none declared; the tick drives R2 (`src/liquiface.rs`) |
| binding | connector pass, same dimension, storage cleared; sync-only save | slice 35's route and saved flag (origin binds; relaunch keeps it) |
| reach | 16 doubled per booster above (cap 3), squared | `phantom_range`/`phantom_in_range` (shared with slice 35) |
| fill share | source total/6 a tick per side into the proxy | adjacent tanks only: `liquiface_share_amount(total)` = total/6, whole remainder under 6, moved source->bound in one transaction per adjacent source (`move_resources`) |
| drain from bound (R1) | `MAX/6` a side into neighbours | **not ported** — `blocked(no-phantom-proxy-provider)` |
| comparator | bound analog while in range | tick mirror of the bound tank's fullest-tank fill (`comparator_strength(amount, capacity)`) |
| craft | bucket / itemface / bucket | **carried** — resolves now slice 35 ships the itemface (48 craftable) |
| break carry | plain self-drop | nothing carried |

### TDD

- RED: `sdk-test-red-liquiface.log`, exit 101 — `liquiface_share_amount` not found
  (7 errors), the share test written first.
- GREEN: **221 passed, 0 failed** (219 + the pure share rule incl. run-to-completion
  conservation + the liquiface line test) — `sdk-test-0.2.38.log`. Clippy
  `-D warnings` exit 0; fmt: forwarded `--check` failed exit 1, its exact hunks
  applied locally, forwarded recheck exit 0 (the slice-35 shape); recipe-keys
  exit 0 (48 craftable, +1 liquiface).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.38.log`, 0.2.38)

```
  unbound phantom liquiface: Phantom Liquiface at 0,101,-138: (unbound, range 16, t=29250) | source Fluid Collector at 0,100,-138: tank minecraft:water x1000mB/8000mB (comparator 1, cycle 8/15, mode Deactivation, t=29262) | bound-side tank Fluid Placer at 4,100,-138: tank empty/8000mB (comparator 0, cycle 4/15, mode Deactivation, t=29274)
  bound phantom liquiface: Phantom Liquiface at 0,101,-138: (bound 4,100,-138, range 16, t=29408)
  bound phantom liquiface after the share: Phantom Liquiface at 0,101,-138: (bound 4,100,-138, range 16, t=29444) | source Fluid Collector at 0,100,-138: tank empty/8000mB (comparator 0, cycle 10/15, mode Deactivation, t=29420) | bound tank Fluid Placer at 4,100,-138: tank minecraft:water x1000mB/8000mB (comparator 1, cycle 6/15, mode Deactivation, t=29432)
  bound phantom liquiface comparator: wire power 1 (bound tank minecraft:water x1000)
  far phantom liquiface before the booster: Phantom Liquiface at 24,101,-138: (bound 44,100,-138 out-of-range, range 16, t=29704) | source Fluid Collector at 24,100,-138: tank minecraft:water x1000mB/8000mB (comparator 1, cycle 2/15, mode Deactivation, t=29716) | bound tank Fluid Placer at 44,100,-138: tank empty/8000mB (comparator 0, cycle 14/15, mode Deactivation, t=29728)
  far phantom liquiface after the booster: Phantom Liquiface at 24,101,-138: (bound 44,100,-138, range 32, t=29820) | source Fluid Collector at 24,100,-138: tank empty/8000mB (comparator 0, cycle 2/15, mode Deactivation, t=29796) | bound tank Fluid Placer at 44,100,-138: tank minecraft:water x1000mB/8000mB (comparator 1, cycle 14/15, mode Deactivation, t=29808)
```

Exact accounting: the face placed unbound above its seeded collector holds the
source at exactly `minecraft:water x1000` with the future bound tank `empty` (the
unbound-hold assertion); the connector pass then binds it (`bound 4,100,-138`
read in the line), and the tick's shares move the whole bucket: source `x1000`
becomes `empty` while the bound placer tank becomes `minecraft:water x1000`
(parsed at both ends, 1000 mB lost = 1000 mB gained, the run-to-completion of the
total/6 rule). The comparator beside the live face reads wire power 1 (1000 of
8000 mB). The far rig seeded the same way holds `x1000` source / `empty` bound
`out-of-range` at range 16 (20 blocks out); one Phantom Booster above the far
face reads `range 32` and the same 1000 mB crosses whole (source empty, bound
x1000). Counterfactual `SELFTEST=liquiface`: `FAIL: SELFTEST liquiface: the bound
liquiface shared the source's 1000 mB into the bound tank whole (source empty,
bound x1000, bound 4,100,-138) (the real assertion); the flipped assertion 'the
source still holds x1000' fails, so the real one can fail` + `EXIT:1`
(`e2e-launcher-selftest-liquiface-0.2.38.log`). Phantom-itemface/
player-interface/item-interface/feeder/farmer/dropper/digger/collector/
breaker-placer/XP/lava/fluid/oil/coffee/ferment legs and the unmodded control
green in the same default run. No screenshot: the run is `--headless`-style ctl
only (`--offscreen` launch, no screenshot taken), so no visual check is claimed.

### Harness facts measured while getting there

1. **Slice 35's south pass stance cannot see a face that sits on a machine.**
   `pf_pass_connector` stands the player at z-2 and calls `ctl look-at-block
   ... up` unguarded; for the liquiface at y=101 directly above its collector,
   every face is occluded by the collector from that stance: `ctl
   look-at-block` answers `{"error":"no face of block ... is visible from
   here"}` rc=1 (probe-liquiface-0.2.38.log), and under `set -e` the leg died
   silently right after the unbound-hold line in the first 0.2.38 run (EXIT:1,
   no FAIL line). The probe measured the fixes: `ctl interact <coords>
   --sneak` still binds from coordinates, and standing east of the face makes
   `look-at-block ... east` rc=0. The leg now passes from the east stance.
2. **A comparator (and its wire) at y=101 needs solid cells below both.** The
   first full run's comparator read wire power `''` (the wire popped unsupported:
   the cell below it was the collected water cell, air); with only the wire
   supported it read power=0 (the comparator itself unsupported). With stone
   under both, the probe and the leg read power=1. The bound placer faces a
   stone wall for the same reason in reverse: `place_outcome` is inert against
   a non-replaceable faced cell, so its tank only changes through the liquiface.
3. **Guard timeouts on the build-slot invocation** (slice 35's fact, reused):
   `E2E_IDLE_TIMEOUT=2400 E2E_LEG_TIMEOUT=10800` exported on the `build-slot.sh
   run --step e2e` command, `BUILD_LOCAL=1` scoped local (the launcher game and
   the run-leg absolute paths cannot land on the far box; the forwarded
   launcher build's exit 10 ALSA/udev is logged in
   `launcher-build-forwarded-0.2.38.log`).
4. The two failed first attempts' logs were overwritten by the re-runs under
   the same versioned names (the launcher leg always truncates its log); the
   probe log (`probe-liquiface-0.2.38.log`) keeps the measured stance/support
   facts.

### Ladder (0.2.38, slot `S36-actuallyadditions`, `CARGO_INCREMENTAL=0`)

Forwarded first per step (BUILD_LOCAL unset): unit (red exit 101, green 221),
clippy, fmt-check (recheck after applying its hunks), recipe-keys, package x2 +
check + fits all ran forwarded and green. Scoped local exactly where the forwarded
step failed or cannot land: the launcher build (forwarded exit 10 ALSA/udev on the
far box, the slices 33-35 precedent; scoped-local `native-11cd443-0ed4d8f638fc`),
and the e2e legs (launcher-exported game, absolute paths).

| Step | Result |
|---|---|
| tests (forwarded) | **221 passed, 0 failed** — `sdk-test-0.2.38.log` |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.38.log` |
| format (forwarded check; hunks applied, recheck forwarded) | exit 0 — `sdk-fmt-0.2.38.log` |
| recipe keys | exit 0 (48 craftable, +1 liquiface) — `check-recipe-keys-0.2.38.log` |
| package x2 (forwarded) | **522,524 B**, 485 entries, byte-identical — `sdk-build{,-second}-0.2.38.log`; delivered `actuallyadditions.hmod` sha256 `90a3354e157ae8ad405e79df1986853b79b721328fabb3f4e3826e48bdc18062` |
| check (forwarded) | `actuallyadditions 0.2.38 (native-mod, format native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)`, exit 0 — `sdk-check-0.2.38.log` |
| fits (forwarded) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.38.log` |
| launcher build (scoped local, after forwarded exit 10) | `native-11cd443-0ed4d8f638fc built and selected`, exit 0 — `launcher-build-0.2.38.log` (forwarded attempt `launcher-build-forwarded-0.2.38.log`, exit 10 ALSA/udev) |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.38.log` |
| counterfactual | `SELFTEST=liquiface` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-liquiface-0.2.38.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 and `actuallyadditions-e2e --strict` exit 0 (this slice's two legs also copied into `repin-11cd443/`) |

Artifact: `actuallyadditions.hmod`, **522,524 B**, sha256
`90a3354e157ae8ad405e79df1986853b79b721328fabb3f4e3826e48bdc18062`, **485 entries**
(0.2.37: 476; +9 — liquiface blockstate/`items/`/block+item models, liquid texture,
horizon declaration, loot, craft, + `src/liquiface.rs`), no `Cargo.lock` packed
(R9). Content carry reproducible: assemble + stamp rerun byte-identical (457 files
hashed both runs — `content-hashes-0.2.38.txt`).

### Coverage (slice 36)

| Family | State |
|---|---|
| phantom_liquiface block + item, loot, models/texture, creative tab, pickaxe tag | **tested** — `expect_block` reads the face at both rigs |
| liquiface craft (bucket / itemface / bucket) | **carried, keys resolve** (48 craftable), not crafted in game this slice |
| connector store/pass binds the liquiface | **tested** — `bound 4,100,-138` read after the pass |
| bound fill share: adjacent collector's 1000 mB into the bound placer tank, both ends parsed | **tested** — source empty, bound `minecraft:water x1000` parsed |
| unbound hold (face placed, never passed) | **tested** — source holds x1000, target tank empty, line reads `unbound` |
| out-of-range hold (bound tank 20 blocks past the 16 reach) | **tested** — source holds x1000, bound tank empty, line reads `out-of-range` |
| booster doubling (16 -> 32) | **tested** — the held 1000 mB crosses whole, line reads `range 32` |
| share rule incl. total/6, remainder-whole, run-to-completion conservation | **unit-tested** (`liquiface_share_amount`) |
| comparator mirrors the bound tank's signal | **tested** — wire power 1 beside the live bound face (tank x1000/8000) |
| drain from bound tank through the face (R1) | **blocked(no-phantom-proxy-provider)** |
| automation insert/drain through the face | **blocked(no-phantom-proxy-provider)** |
| redstoneface variant | **blocked(no-bound-block-signal-read)** (stands) |
| energyface / phantom placer / breaker variants | **not ported** — deferred |
| break carry | **not ported** — upstream loot is a plain self-drop; binding never travels |
| GUI/HUD/particles | **blocked(no-single-player-mod-screen)** |
| everything 0.2.37 shipped | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Changelog (0.2.38)

> **0.2.38 — the Phantom Liquiface (bound-tank fill-share subset).** Bound with the
> Phantom Connector to a tank block, the face shares each adjacent tank's fluid
> into that bound tank — the source tank's contents split six ways a tick (the
> remainder whole under 6 mB, upstream's `ISharingFluidHandler` rule) — while the
> target is within its 16-block reach, doubled per Phantom Booster above, and
> mirrors the bound tank's comparator signal; unbound, out of range or facing a
> block with no fluid handler it holds. Its craft (a bucket, a Phantom Itemface, a
> bucket) crafts. In-game proof: an adjacent Fluid Collector's exactly 1000 mB
> shared whole into the connector-bound Fluid Placer tank (source empty, bound
> x1000 parsed at both ends, comparator 1) while an unbound face held its source
> at x1000 with the bound tank empty and a far face held out-of-range at 20
> blocks until a Phantom Booster doubled the reach to 32 and the same 1000 mB
> crossed. Package: 485 entries,
> **522,524 B**, sha256 `90a3354e…8062`; check, fits and the launcher build exit 0,
> two builds byte-identical, gate 1/1.

## Next slice (0.2.39)

**Family:** the **Phantom Energyface** (`TileEntityPhantomEnergyface` at `cd9d9c63`) —
the next phantom variant after the shipped Itemface (slice 35) and Liquiface
(slice 36).

- **Gap line** (slice 36 coverage table): *"energyface / phantom placer / breaker
  variants — not ported — deferred"*. Read at `cd9d9c63` next slice:
  `TileEntityPhantomEnergyface` (the `ENERGY` any-facing reach, `:43-55`; the
  laser-relay exclusion; `getEnergyToSplitShare = Integer.MAX_VALUE`, `:69-71`;
  all six share sides, `:79-81`; `canShareTo` always true, `:84-86`), the
  `ISharingEnergyProvider` energy-share branch in `TileEntityBase.serverTick`
  (:153-172: `total/sides`, remainder rule, `canShareTo` gate) and
  `WorldUtil.doEnergyInteraction`, plus the jar's blockstate/model/texture/loot/craft
  (`phantom_energyface` keys the itemface and an empowered crystal stack — resolvable
  only if the crystal key resolves in the carried set).
- **Why it fits `machines`:** the same phantom tile shape slices 35-36 shipped —
  connector binding, booster range and comparator mirror carry over; only the
  forwarded handler changes to `ENERGY`, and this port already proves energy buffers
  and `move_energy` between blocks (generator/crusher/reconstructor).
- **Gate first:** surfaces to confirm at `11cd443`, each `blocked(<symbol>)` if
  absent: reading a bound block's energy buffer from the face's tick (the `ENERGY`
  capability at a non-adjacent position — the slice-36 reach shape over energy),
  moving energy out of the bound buffer into an adjacent sink in the derived
  per-tick share (the energyface's own R1-shaped share: its total is
  `MAX_VALUE`, so `MAX/6` a side — effectively the bound buffer's whole insert-
  limited amount), and which shipped pair can serve as bound source and adjacent
  sink in game (a charged Coal Generator bound, an adjacent Crusher filling,
  amounts read through their info lines). Whether the R1 drain-from-bound
  direction gates open for energy (where `move_energy` is a pin primitive) while
  it stayed `blocked(no-phantom-proxy-provider)` for fluids is the gate's central
  question — answer it from the surface, do not assume symmetry.
- **In-game assertion that can fail:** an energyface bound to a charged generator
  moves a parsed FE amount into an adjacent crusher/battery (FE rise/fall exact at
  both ends through the info lines, per the derived share rule) while an unbound
  energyface holds and the sink stays exact; `SELFTEST=energyface` flips the
  transfer assertion to `EXIT:1`. The 0.2.38 liquiface, 0.2.37 phantom-itemface and
  earlier legs stay green in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), the laser
  relay network (`blocked(no-laser-relay-network-surface)`), the redstoneface
  (`blocked(no-bound-block-signal-read)`), the phantom placer/breaker tiles, and
  any craft whose keys still name unshipped ids.

## Slice 37 (0.2.39, 2026-12-14) — the Phantom Energyface (bound-buffer transfer, both directions)

**Family / gap line** (slice 36's `## Next slice (0.2.39)` above): the **Phantom
Energyface** (`TileEntityPhantomEnergyface` at `cd9d9c63`), gating the
`ISharingEnergyProvider` split-share rules and the pin's `ENERGY` bound reach
first, per direction (`blocked(<symbol>)` per absent part), minimal bound
transfer acceptable. Gate log:
`evidence/actuallyadditions/repin-11cd443/gate-energyface-0.2.39.log`
(fresh derivations, file+line, before any code; slot status first — 5/5
running other ports, no orphan actuallyadditions lease to adopt).

**Pin:** Horizon `11cd4438f756aa5ed1fb90802dfde0cf7a9e38be` + mixins
`e59da9094f0c2fdda6c627fe9eff22dec6a906f0` (in-flight slice at the retired pin,
finished as briefed after the campaign moved to `7ec3f5b`).

### Gate verdicts — derivation (upstream `cd9d9c63`)

`TileEntityPhantomEnergyface` (:23) extends `TileEntityPhantomface` (zero
slots, `TileEntityPhantomface:39`) and implements `ISharingEnergyProvider`
(`ISharingEnergyProvider.java:16-25`). Reach (:43-55): the base rule
(`TileEntityPhantomface:168-170`, squared both sides) plus a bound tile
answering `Capabilities.EnergyStorage.BLOCK` on some facing, never a laser
relay. Handler (:58-66): forwards the bound pos capability per asked facing;
null out of range. Sharing (:69-86): `getEnergyToSplitShare =
Integer.MAX_VALUE`, `doesShareEnergy = true`, sides = all six directions,
`canShareTo` always true.

The share itself lives in `TileEntityBase.serverTick` (:153-172): per tick,
`amount = total / sides.length` (:160), a non-positive quotient moving the
whole total (:161-163); per side, `WorldUtil.doEnergyInteraction` (:117-132)
simulates the extract, receives into the neighbour, then extracts exactly
what was received (:127-130) — conservation per tick. Two directions:

- **(R1) Energyface as source:** its total is `MAX_VALUE`, so `MAX/6` a side a
  tick — effectively unbounded, capped by the bound buffer's per-call extract
  limit (Coal Generator 80/call) and each neighbour's insert limit/space.
  `handlerFrom` is the face proxy = the bound buffer, so the bound buffer
  drains into adjacent neighbours through the face.
- **(R2) Neighbour source into the energyface:** the source's own total drives
  it (shipped example Coal Generator, `TileEntityCoalGenerator:153-155`:
  total = stored FE), so the bound buffer fills by `stored/6` a tick through
  the proxy, capped by both buffers' per-call limits.

| Part | Surface | Evidence | Verdict |
|---|---|---|---|
| BE tick | `BlockEntityPart::block_entity_tick` | in-port machines at this pin | **open** |
| binding store/pass | slice 35's `right_click_block` store + face click / `ItemPart::use_on` pass (`custom_data` ax/ay/az/adim) | measured slice 35; energyface joins both exclusions (`phantomface.rs`, `support.rs`) | **open** |
| bound energy reach + exact transfer, both directions | `LevelRef::capability(&ENERGY, bound, side)` (sdk `energy_capability.rs:27`, `horizon:energy`) answering the game's `GameEnergy` for declared buffers; `move_energy` (`energy_capability.rs:72-95`) over arbitrary handles in one transaction, capped by the buffers' per-call extract/insert answers | the `ITEMS`/`FLUIDS` bound calls slices 35-36 proved, over `ENERGY`; in-port generator push (`support.rs:2135-2144`) is the same primitive | **open** tick-driven, **R1 and R2 separately** (gate log) |
| booster range | block-id reads above + `phantom_range` | slice 35 copy | **open** |
| comparator | `has_analog_output`/`analog_output` + tick mirror (`publish_analog_value`) | slice 14/35/36 route; bound signal from its `(amount, capacity)` pair | **open** (mirror) |
| presenting the bound handler as the face's own (cables/other mods through the face pos) | forwarding provider | none verified at this pin (`Registrar::block_energy` declares own buffers only); same-pin re-measure found no change | **blocked(no-phantom-proxy-provider)** — tick-initiated R1/R2 instead |
| redstoneface bound signal | — | no per-facing bound-signal read (unchanged since slice 35; same pin) | **blocked(no-bound-block-signal-read)** (stands, not retried) |
| phantom placer / breaker | dropper/breakerplacer precedents | separate range-3 tiles | **not ported** — deferred |
| GUI/HUD/particles | — | no single-player mod screen (slice 2 measurement) | **blocked(no-single-player-mod-screen)** |

Charged source/sink measured in-port: the Coal Generator (60,000 buffer,
extract 80/call) as bound source and the empty Crusher (insert 100/call,
spends nothing idle) as sink; the Battery Box ships no block here, and the
FluxNetworks sibling (`Registrar::block_energy`, read-only precedent) is not
needed — both ends are this package's own shipped blocks.

### Behaviour (this port)

| Item | Upstream | This port |
|---|---|---|
| slots/buffer | none (proxy = bound handler) | none declared; the tick drives R1+R2 (`src/energyface.rs`) |
| binding | connector pass, same dimension, storage cleared; sync-only save | slice 35's route and saved flag (origin binds; relaunch keeps it) |
| reach | 16 doubled per booster above (cap 3), squared | `phantom_range`/`phantom_in_range` (shared with slices 35-36) |
| drain share (R1) | `MAX/6` a side into neighbours | adjacent sinks only: `energyface_drain_share()` = `MAX/6`, landed at the buffers' per-call caps through `move_energy` (80 FE/tick generator->crusher) |
| fill share (R2) | source `stored/6` a tick into the bound buffer | adjacent sources only: `energyface_share_amount(source amount)` = total/6, whole remainder under 6, moved source->bound in one transaction per adjacent source (`move_energy`) |
| comparator | bound analog while in range | tick mirror of the bound buffer's fill (`comparator_strength(amount, capacity)`) |
| craft | empowered Restonia crystal cross around the itemface | **carried** — both keys ship (49 craftable) |
| break carry | plain self-drop | nothing carried |

### TDD

- RED: `sdk-test-red-energyface.log`, exit 101 — `energyface_share_amount` /
  `energyface_drain_share` not found (8 errors), the share tests written first.
- GREEN: **223 passed, 0 failed** (221 + the pure energy share rule incl.
  run-to-completion conservation + the `MAX/6` drain share + the energyface
  line test) — `sdk-test-0.2.39.log`. Clippy `-D warnings` exit 0; fmt:
  forwarded `--check` failed exit 1, its exact hunks applied locally,
  forwarded recheck exit 0 (the slice-35/36 shape); recipe-keys exit 0
  (49 craftable, +1 energyface).

### In-game transcript (`evidence/actuallyadditions-e2e/e2e-launcher-0.2.39.log`, 0.2.39)

```
  unbound phantom energyface: Phantom Energyface at 0,100,-146: (unbound, range 16, t=30879) | gen Coal Generator at 8,100,-146: 20600/60000 FE (comparator 5, burning 570/1600 ticks, fuel minecraft:coal x4, t=30789) -> Coal Generator at 8,100,-146: 21920/60000 FE (comparator 5, burning 504/1600 ticks, fuel minecraft:coal x4, t=30855) | sink Crusher at 1,100,-146: 0/60000 FE … t=30801) -> Crusher … 0/60000 FE … t=30867)
  bound phantom energyface: Phantom Energyface at 0,100,-146: (bound 8,100,-146, range 16, t=31007)
  bound phantom energyface sink filling: Crusher at 1,100,-146: 3680/60000 FE (comparator 0, progress 0/100, input empty, out0 empty, out1 empty, crushing into nothing, bonus none, t=31019)
  bound phantom energyface comparator: wire power 5 (bound generator Coal Generator at 8,100,-146: 19600/60000 FE (comparator 4, burning 308/1600 ticks, fuel minecraft:coal x4, t=31051))
  bound phantom energyface (R1 drain-from-bound) rates: gen […18880/60000 FE … burning 296/1600 ticks … t=31063] -> […14920/60000 FE … burning 230/1600 ticks … t=31129] (loss+gen 5280 FE over 66 ticks) | sink […8160/60000 FE … t=31075] -> […13440/60000 FE … t=31141] (gain 5280 FE over 66 ticks)
  bound phantom energyface (R2 rig): Phantom Energyface at 16,101,-146: (bound 20,100,-146, range 16, t=32355)
  bound phantom energyface (R2 fill-bound) rates: gen […18760/60000 FE … burning 430/1600 ticks … t=32379] -> […14800/60000 FE … burning 364/1600 ticks … t=32445] (loss+gen 5280 FE over 66 ticks) | sink [Crusher at 20,100,-146: 5600/60000 FE … t=32391] -> […10880/60000 FE … t=32457] (gain 5280 FE over 66 ticks)
  far phantom energyface before the booster: Phantom Energyface at 24,100,-146: (bound 44,100,-146 out-of-range, range 16, t=33773) | gen …23160/60000 FE … -> …24480/60000 FE … | sink Crusher at 25,100,-146: 0/60000 FE … -> … 0/60000 FE …
  far phantom energyface after the booster: Phantom Energyface at 24,100,-146: (bound 44,100,-146, range 32, t=33905)
  boosted far phantom energyface (R1) rates: gen […23240/60000 FE … t=33815] -> […19280/60000 FE … t=33881] (loss+gen 5280 FE over 66 ticks) | sink […3520/60000 FE … t=33827] -> […8800/60000 FE … t=33893] (gain 5280 FE over 66 ticks)
```

Exact accounting: FE windows are asserted against each end's own parsed
`t=` window, since the two info reads land ticks apart (read-window offset
ticks cannot be shared): while the share saturates, the sink gains exactly
`80 * dt` (the gated rate: the face's `MAX/6` share capped by the generator's
80 FE/call extract and the crusher's 100 FE/call insert, no gated loss in
`move_energy`) and the generator's loss plus its `20 FE/tick x burn ticks
elapsed` generation equals the same `80 * dt` — R1 both ends 5280 FE over 66
ticks parsed. R2 (adjacent generator charging the bound crusher) is the
same gated 80 FE/tick at both ends. The comparator beside the live face
reads wire power 5 mirroring the bound generator (19600/60000). The unbound
face holds its sink at exactly 0 with the generator moving only by
generation (20600 -> 21920 over burn 570 -> 504, +1320 = 20 x 66). The far
face bound 20 blocks out holds sink 0 `out-of-range` at range 16 with the
generator moving only by generation; one Phantom Booster above it reads
`range 32` and the same gated 5280 FE crosses. Counterfactual
`SELFTEST=energyface`: `FAIL: SELFTEST energyface: the bound energyface
drained its generator into the adjacent crusher at the gated 80 FE/tick
(moved 5280 FE in the measured window, bound 8,100,-146) (the real assertion);
the flipped assertion 'nothing moved' fails, so the real one can fail` +
`EXIT:1` (`e2e-launcher-selftest-energyface-0.2.39.log`). Phantom-liquiface/
itemface/player-interface/item-interface/feeder/farmer/dropper/digger/
collector/breaker-placer/XP/lava/fluid/oil/coffee/ferment legs and the
unmodded control green in the same default run. No screenshot: the run is
`--offscreen` launch, ctl only, no screenshot taken, so no visual check is
claimed.

### Harness facts measured while getting there

1. **The generator starves at 6000 FE** (`probe-energyface-0.2.39.log`,
   three rounds): round 1 was exact at both ends (3920 = 80 x 49,
   3840 = 80 x 48), but by rounds 2-3 the buffer emptied and the transfer
   fell to the generation-limited 20 FE/tick (980 = 20 x 49, conservation
   still exact). The rig now charges to 20000 FE, which keeps the gated
   80/tick saturated through the bind/hold/measurement reads with burn to
   spare; the unbound hold and the far hold assert generation-only movement
   over their own windows so no rate is assumed there.
2. **Comparator placement follows this engine's read direction.** Slice 14's
   rig measured it: the comparator reads the block in its `facing`
   direction (face it back at the machine, wire one cell further on). My
   first placement (west of the face, `facing=west`) read the wire cell and
   stayed 0 through a charged generator — two failed legs; north of the
   face `facing=south` reads the face and mirrors signal 5. Reading it
   after the measurement window also fails honestly: the drain empties the
   generator and the mirror correctly reads back down (first run), so the
   read sits before the measurement window while the buffer is charged.
3. **The R2 charge click needs the east stance.** The R2 face sits on its
   generator (y=101); from the south the face occludes the generator's top
   (`look-at-block … up` rc=1, silent `set -e` death after the expect_block
   lines — the slice-36 occlusion again). `ef_charge … east` clicks the
   generator's east face instead.
4. **Launcher build at the retired pin.** The campaign launcher script now
   hard-pins `7ec3f5b` and refuses this port (forwarded exit 5,
   `launcher-build-forwarded-0.2.39.log`); launcher 0.2.109 also refuses the
   11cd443 SDK index ("missing SDK assets: sdk.json", exit 10). The slice
   builds with its own pinned copy `tools/launcher-game-11cd443.sh`
   (only `SDK_PIN`/`SDK_DL`/`ROOT` changed, launcher 0.2.92 — the powah
   same-day precedent), scoped-local after those logged forwarded failures:
   `native-11cd443-fb0c7591e7cf built and selected`, exit 0.
5. **Prior-leg flakes under load.** Two default attempts died in earlier
   legs (reconstructor break-drop read, XP take slot) while the box ran
   5/5 slots with 10-19 waiters; the same legs were green in the runs
   before and after. The failed attempts' logs were overwritten by the
   re-runs under the same versioned names (the launcher leg truncates its
   log); the guard logs keep each attempt.
6. **Guard timeouts on the build-slot invocation** (slices 35-36 facts,
   reused): `E2E_IDLE_TIMEOUT=2400 E2E_LEG_TIMEOUT=10800` and
   `BUILD_LOCAL=1` on the `build-slot.sh run --step e2e` command (the
   launcher game and the run-leg absolute paths keep the leg local by
   design; every compile/package step this slice ran forwarded first).

### Ladder (0.2.39, slot `S37-actuallyadditions`, `CARGO_INCREMENTAL=0`)

Forwarded first per step (BUILD_LOCAL unset; queue 5/5 running with a
non-trivial waiting list at every launch): unit (red exit 101, green 223),
clippy, fmt-check (recheck after applying its hunks), recipe-keys, package
x2 + check + fits all ran forwarded. Scoped local exactly where the
forwarded step failed or cannot land: the launcher build (forwarded exit 5
pin refusal, then the pinned-copy 0.2.109 exit 10; scoped-local pinned copy
on launcher 0.2.92, `native-11cd443-fb0c7591e7cf`), and the e2e legs
(launcher-exported game, absolute paths).

| Step | Result |
|---|---|
| tests (forwarded) | **223 passed, 0 failed** — `sdk-test-0.2.39.log` (red: `sdk-test-red-energyface.log`, exit 101) |
| clippy (forwarded) | exit 0, 0 warnings — `sdk-clippy-0.2.39.log` |
| format (forwarded check; hunks applied, recheck forwarded) | exit 0 — `sdk-fmt-recheck-0.2.39.log` |
| recipe keys | exit 0 (49 craftable, +1 energyface) — `check-recipe-keys-0.2.39.log` |
| package x2 (forwarded) | **533,502 B**, 494 entries, byte-identical — `sdk-build{,-second}-0.2.39.log`; delivered `actuallyadditions.hmod` sha256 `19bb9cf7aa1201a4289a268aeffaf2900aaa762d77b8496ab34ad1050e26efe1` |
| check (forwarded) | `actuallyadditions 0.2.39 (native-mod, format native-1/11cd4438f756aa5ed1fb90802dfde0cf7a9e38be/e59da9094f0c2fdda6c627fe9eff22dec6a906f0, for 26.3)`, exit 0 — `sdk-check-0.2.39.log` |
| fits (forwarded, full pin hash) | `11cd443  made for`, exit 0 — `sdk-fits-0.2.39.log` |
| launcher build (scoped local pinned copy, after forwarded exit 5 / pinned 0.2.109 exit 10) | `native-11cd443-fb0c7591e7cf built and selected`, exit 0 — `launcher-build-0.2.39.log` (forwarded attempt `launcher-build-forwarded-0.2.39.log`, exit 5) |
| gate | `verify-sdk-package.py actuallyadditions` → **1/1**, exit 0 |
| in-game (scoped local, launcher game) | `PASS` + `EXIT:0` — `e2e-launcher-0.2.39.log` |
| counterfactual | `SELFTEST=energyface` → `FAIL` + `EXIT:1` — `e2e-launcher-selftest-energyface-0.2.39.log` |
| log audits | `check-e2e-logs.py actuallyadditions --strict` exit 0 and `actuallyadditions-e2e --strict` exit 0 (this slice's two legs also copied into `repin-11cd443/`) |

Artifact: `actuallyadditions.hmod`, **533,502 B**, sha256
`19bb9cf7aa1201a4289a268aeffaf2900aaa762d77b8496ab34ad1050e26efe1`, **494
entries** (0.2.38: 485; +9 — energyface blockstate/`items/`/block+item
models, energy texture, horizon declaration, loot, craft, +
`src/energyface.rs`), no `Cargo.lock` packed (R9). Content carry
reproducible: assemble + stamp rerun byte-identical (465 files hashed both
runs — `content-hashes-0.2.39.txt`).

### Coverage (slice 37)

| Family | State |
|---|---|
| phantom_energyface block + item, loot, models/texture, creative tab, pickaxe tag | **tested** — `expect_block` reads the face at all three rigs |
| energyface craft (empowered Restonia crystal cross / itemface) | **carried, keys resolve** (49 craftable), not crafted in game this slice |
| connector store/pass binds the energyface | **tested** — `bound 8,100,-146` / `bound 20,100,-146` read after the passes |
| drain share (R1): bound generator -> adjacent crusher, both ends parsed | **tested** — 5280 FE over 66 ticks at both ends (80 FE/tick gated), generation accounted |
| fill share (R2): adjacent generator -> bound crusher, both ends parsed | **tested** — 5280 FE over 66 ticks at both ends (80 FE/tick gated) |
| unbound hold (face placed, never passed) | **tested** — sink exactly 0, generator moves only by generation (+1320 = 20 x 66 burn ticks), line reads `unbound` |
| out-of-range hold (bound generator 20 blocks past the 16 reach) | **tested** — sink exactly 0, generator generation-only, line reads `out-of-range` |
| booster doubling (16 -> 32) | **tested** — the gated 5280 FE crosses after the booster, line reads `range 32` |
| share rules incl. total/6, remainder-whole, run-to-completion conservation, `MAX/6` drain share | **unit-tested** (`energyface_share_amount`, `energyface_drain_share`) |
| comparator mirrors the bound buffer's signal | **tested** — wire power 5 beside the live face (generator 19600/60000) |
| presenting the bound handler through the face (automation/cables in/out) | **blocked(no-phantom-proxy-provider)** |
| drain/fill through the face by other mods' pulls | **blocked(no-phantom-proxy-provider)** (tick-initiated shares only here) |
| liquiface R1 drain-from-bound (slice 36) | **blocked(no-phantom-proxy-provider)** (unchanged) |
| redstoneface variant | **blocked(no-bound-block-signal-read)** (stands) |
| phantom placer / breaker variants | **not ported** — deferred |
| break carry | **not ported** — upstream loot is a plain self-drop; binding never travels |
| GUI/HUD/particles | **blocked(no-single-player-mod-screen)** |
| everything 0.2.38 shipped | **re-proved green in the same default run** |

Skills: superpowers/using-superpowers,writing-plans,test-driven-development,systematic-debugging,verification-before-completion; BeautifulRust/rust-best-practices,rust-port

### Changelog (0.2.39)

> **0.2.39 — the Phantom Energyface (bound-buffer transfer, both directions).**
> Bound with the Phantom Connector to a charged block, the face drains that
> buffer into the machines beside it at its unbounded share (capped by each
> buffer's per-call limits — a Coal Generator into an adjacent Crusher runs
> at the gated 80 FE/tick, parsed exact at both ends against their own
> windows with generation accounted) and fills the bound buffer from
> adjacent charged machines at their stored-sixth share, the same gated
> rate; while the target is within its 16-block reach, doubled per Phantom
> Booster above, it mirrors the bound buffer's comparator signal, and
> unbound, out of range or facing a block with no energy handler it holds.
> Its craft (an empowered Restonia crystal cross around a Phantom Itemface)
> crafts. In-game proof: a connector-bound Coal Generator draining into the
> adjacent crusher at 80 FE/tick (5280 FE over 66 ticks at both ends,
> comparator 5) while an unbound face held its generator exact with the sink
> at 0 and a far face held out-of-range at 20 blocks until a Phantom Booster
> doubled the reach to 32 and the same gated transfer ran; the fill
> direction (adjacent generator into a bound crusher) proved at the same
> exact rate. Package: 494 entries, **533,502 B**, sha256 `19bb9cf7…6efe1`;
> check, fits and the launcher build exit 0, two builds byte-identical,
> gate 1/1.

## Next slice (0.2.40)

**Family:** the **Phantom Placer and Phantom Breaker**
(`TileEntityPhantomPlacer` / `TileEntityPhantomBreaker` at `cd9d9c63`) — the
remaining phantom variants after the shipped Itemface (slice 35), Liquiface
(slice 36) and Energyface (slice 37).

- **Gap line** (slice 37 coverage table): *"phantom placer / breaker
  variants — not ported — deferred"*. Read at `cd9d9c63` next slice: the
  range-3 tiles (their own reach rule, not the face's 16), what work each
  does on the bound cell (place the fed block / break the bound block and
  collect), their redstone/cycle rules, and the jar's
  blockstate/model/texture/loot/craft inventories.
- **Why it fits `machines`:** the same phantom tile shape slices 35-37
  shipped — connector binding, booster range and comparator mirror carry
  over; the work legs re-derive from this port's shipped Auto-Placer /
  Auto-Breaker precedents (slice 25's nine-slot tile, cycle and faced-cell
  rules) at a bound cell instead of a faced one.
- **Gate first:** surfaces to confirm at the slice's pin, each
  `blocked(<symbol>)` if absent: placing a block at a non-adjacent bound
  cell from the face's tick, breaking/collecting at a non-adjacent bound
  cell, and the cycle/redstone reads the tiles need. A minimal subset (one
  work leg through a bound cell) is acceptable if the general case gates
  closed.
- **In-game assertion that can fail:** a phantom placer bound to an empty
  cell places its fed block there (block id read back at the bound cell)
  while an unbound placer places nothing, and a phantom breaker bound to a
  stone cell breaks it and collects the drop (parsed inventory rise, cell
  air) while an unbound breaker leaves its cell standing;
  `SELFTEST=phantomplacer` / `SELFTEST=phantomworker` flips the transfer
  assertion to `EXIT:1`. The 0.2.39 energyface, 0.2.38 liquiface,
  0.2.37 phantom-itemface and earlier legs stay green in the same run.
- **Out of scope:** the GUI (`blocked(no-single-player-mod-screen)`), the
  laser relay network (`blocked(no-laser-relay-network-surface)`), the
  redstoneface (`blocked(no-bound-block-signal-read)`), and any craft whose
  keys still name unshipped ids. Note the campaign pin is now `7ec3f5b`:
  the first slice at the new pin re-measures the launcher/calls tooling
  before its build ladder.


