# Validation

**0.2.72 (2026-12-23, pin `c666da0`)** - slice 72: the Laser Relay's exact shape from its block
entity and the Double Crusher's own screen. The hosted workflow on
`test/github-actions-actuallyadditions` ran the whole ladder (GitHub-hosted `ubuntu-24.04`, run
`51374814003`, the push-triggered `test-pipeline`).

| Check | Command | Result |
|---|---|---|
| rules (red, hosted) | run `51364855333`, `unit.log` | the four new tests at `todo!()`, `278 passed; 4 failed`, fmt `EXIT:0`, e2e skipped by `needs: ladder` |
| tests (hosted) | run `51374814003`, `unit.log` | **282 passed, 0 failed**, `EXIT:0` |
| clippy / fmt (hosted) | `clippy.log`, `fmt.log` | `EXIT:0` both, 0 warnings |
| package x2 (hosted) | `package-manifest.txt` | **807,227 B**, `BUILD_CMP=identical`, sha256 `ba9360032df830eb79e7cce58b89b2ea89711c41d625089694a609b723a50491` |
| check / fits (hosted) | `package-check.log`, `package-fits.log` | `CHECK_EXIT=0`, `FITS_EXIT=0` (`c666da0  made for`) |
| e2e (hosted) | `e2e-human.log` | `PASS` + `EXIT:0` - the relay collision 472 voxels for facing up and north, the Double Crusher screen read as `mod` with its button, the button toggling auto-split on and back off |
| inverted SELFTEST (hosted) | `e2e-selftest-1.log` | `FAIL: SELFTEST flipped: the placed machine kept 3120 FE, not 0 (selftest, must fail)` + `EXIT:1` |
| shots | `ports/_shared/evidence/actuallyadditions/shots-51374814003/` | 23 frames read-open against the parsed assertions, verdict in `VISUAL-VERDICT.txt`, PNGs deleted |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1** (package matches the tree, 282 tests, clippy 0 warnings, skills gate PASS) |

Migration notes for the pin: the port needed `facing: None` on its container/buffer literals,
`PlacementSource` instead of the flat `yaw`/`pitch`, `JavaString` reads, the `use_animation`
`&dyn Host` signature, and the carried crop loot tables' `minecraft:block_state_property` ->
`minecraft:match_block` rename (26.3's registry refuses the old id).

<!-- 2026-12-23: this file was overwritten during slice 72 and restored from the surviving copies.
     The sections 0.2.20-0.2.52 are lost; the per-slice record for those versions is in notes.md
     (the slice sections and their hosted-run tables). The 0.2.53 section below is the fragment
     that survives, and everything from 0.2.19 down is the copy in the author repository main. -->

**0.2.53 (2026-12-18, pin `7ec3f5b`)** - slice 52: the Empowerer's **Emeradic** chain. The hosted
workflow on `test/github-actions-actuallyadditions` ran the whole ladder (GitHub-hosted
`ubuntu-24.04`, run `50225944112`, dispatched with `selftest_name=empower`). The artefact
(`bd1826f1` jar) gives `laser/crystalize_emeradic_crystal` (`#c:gems/emerald` -> the crystal at
100 CF) and `empowering/emeradic` (base crystal; `#c:dyes/lime`, short grass,
`#minecraft:saplings`, `#c:slimeballs`; 5,000 FE per stand, 50 ticks).

| Check | Command | Result |
|---|---|---|
| content rule (red) | `python3 tools/check_empowerer_chain.py` against the 0.2.52 tree | **15 failure(s)**, exit 1 - `evidence/actuallyadditions-emeradic/check-chain-red.log` |
| content rule (green) | after `tools/assemble_content.py` | `ok empowerer chain data: …`, exit 0; 636 -> 649 carried files |
| recipe keys | `python3 tools/check_recipe_keys.py` | `28 recipe(s), 66 craftable, 0 blocked, 0 failure(s)` |
| rules (red, hosted) | run `50192443536` (row absent, test present) | `the_emeradic_empowering_row_mixes_plain_items_and_tags ... FAILED`, `243 passed; 1 failed`, `EXIT:101`, fmt `EXIT:0` - `run-50192443536/unit.log` |
| tests (hosted) | run `50225944112`, `unit.log` | **244 passed, 0 failed**, `EXIT:0` |
| clippy / fmt (hosted) | `clippy.log`, `fmt.log` | `EXIT:0` both, 0 warnings |
| package x2 (hosted) | `package-manifest.txt` | **628,751 B**, `BUILD_CMP=identical`, sha256 `8766479fd28e3f4e2e65f27e70a821a8c72837365cd5fbea79cd5175591021bb` |
| check / fits (hosted) | `package-check.log`, `package-fits.log` | `CHECK_EXIT=0`, `FITS_EXIT=0` (`7ec3f5b  made for`) |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1** (package matches the tree, 244 tests, clippy 0 warnings, skills gate PASS) |

**0.2.19 (2026-11-25, pin `0a875da`)** — slice 18: the **Coffee Machine**. Cargo steps were
forwarded to the remote runner (`REMOTE_HOST` defaults to `deepseek@192.168.1.115`, hostname
`AdLf-PC`; no `BUILD_LOCAL=1` for the cargo steps); the launcher build ran in a local slot because
the far box lacks `libxkbcommon-x11.so.0`. The artefact (`cd9d9c63`) gives eleven slots (0 beans,
1 empty cup, 2 output, 3-10 additives), a `CustomEnergyStorage(300000, 250, 0)`, a fill-only
4,000 mB tank whose `isFluidValid` is `Fluids.WATER`, two cache points per bean (cap 300), and
150 FE/tick for 500 ticks + 500 mB of water → one coffee cup. The gate passed: water is a fluid
the pin's `native_fluid_insert` accepts, so the tank is seeded through the real `horizon:fluids`
capability, not a bespoke NBT write. The `coffee_ingredient` effect family and the
`void_crystal` craft are not carried (recorded gaps).

| Check | Command | Result |
|---|---|---|
| surface gate | read `TileEntityCoffeeMachine.java` / `BlockCoffeeMachine.java` / `recipe/coffee_ingredient/*.json` at `cd9d9c63` | tank `isFluidValid → Fluids.WATER`, `brew()` item+water+FE→item; **no `blocked(...)`** |
| rules (red) | `cargo test --offline`, the four coffee rules at `todo!()` | **91 passed / 4 failed**, four `not yet implemented: a cup needs …` / `clamp a restored coffee machine…` / `a coffee bean adds two cache points…` — `evidence/actuallyadditions/sdk-test-red-coffee.log` |
| tests (final tree) | `cargo test --offline` | **97 passed / 0 failed**, `Compiling actuallyadditions v0.2.19` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **241,245 B** both, `cmp` identical, sha256 `a835942854bde4d5da82861316e5fe8f688fa74afb4ed5915097a1c6fafd5148`, **262 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.19 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 241,245 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, `package matches the tree`, R9 rows green, `tests 97 passed` |
| launcher build | fresh `native-0a875da-b6a68e687cc0` | `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.19.log` |
| in-game | `tools/e2e.sh` (`--offscreen`, the final package's launcher build) | `PASS` + `EXIT:0` — `e2e-launcher.log` (first line names the delivered sha) |
| counterfactual | `SELFTEST=coffee` | `FAIL: SELFTEST coffee: the machine brewed a cup (the real assertion); the flipped assertion 'the output stays empty' fails, so the real one can fail` + `EXIT:1` — `e2e-launcher-selftest-coffee.log` |
| counterfactual | `SELFTEST={comparator,disenchant,killer,detonation,lens-effect,lens,1,drops,ore,laser,item,pulse,double,furnace,press}` | each `FAIL:` + `EXIT:1` — the fifteen earlier selftest logs (`lens-effect`'s label is inverted in the harness: a *replaced* stone falls through to "the flipped assertion passed", but the leg still exits 1 and the main leg proves the swap) |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour)` + `EXIT:1` — `e2e-launcher-negative.log` |
| control | the unmodded game as `GAME` (same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=19 ok=19 missing-exit=0 bad-exit=0`, exit 0 |

The Coffee Machine phase's own lines (`e2e-launcher.log`): a fill-only tank takes 1,000 mB of
`minecraft:water` through the real fluid capability (the route a bucket empty uses); 18 beans
build 36 cache points; 75,000 FE and 500 ticks later the parsed `info` line reads
`0/300000 FE (cache 1/300, … output actuallyadditions:coffee_cup x1, water minecraft:water x500mB)`
— **one cup, 500 mB and all 75,000 FE spent**. The no-water differential keeps all 75,000 FE
with an empty output; the lava one keeps its 1,000 mB of lava, its FE and an empty output; a fresh
machine at 0 FE stays empty. `SELFEST=coffee` flips the cup assertion to "the output stays empty",
which the brewed cup makes false. The 17 earlier phases re-proved green under `--strict`.

**2026-11-25 — 0.2.19 gate: `blocked(fluid-insert-water-lava-only)` (the Fermenting Barrel).**
No version spent (tree stays **0.2.18**, `src/*.rs` byte-identical), no package, no ladder, no
in-game leg. The gate asked whether `actuallyadditions:canola_oil` can be seeded into the barrel's
saved `fluids` input list through a declared fill-only tank. It cannot: the pin's only insert
implementation, `native_fluid_insert`, returns the full offer untouched for any fluid other than
`minecraft:water`/`minecraft:lava` (`horizon/.../machines/native_fluids.rs:206`); `Host::fluid_insert`
(`generated_host.rs:637-643`, implemented at `mod_api_host_generated.rs:432-433`) delegates to it,
and `native_move_fluids` fills through the same helper (`native_fluids.rs:469`). `native_fluid_extract`
(the drain) has no such restriction — which is why the Canola Press's oil is readable but cannot be
moved into the barrel. `horizon/docs/native-mods.md:623-625` states "Water and lava … are the
fluids", and the old `mod_fluids` fragment is absent at this pin. Seeding would need a bespoke NBT
write, i.e. the faked insert the brief forbids. Full grep evidence and the re-check trigger are in
`notes.md` → "Gate (2026-11-25)". Next slice proposed there: the **Coffee Machine** (water input,
a fluid the pin accepts); the **Empowerer** is the item/FE fallback.

**0.2.18 (2026-11-25, pin `0a875da`)** — slice 17: the **Canola Press**. Cargo steps were forwarded
to the remote runner (`REMOTE_HOST` defaults to `deepseek@192.168.1.115`, hostname `AdLf-PC`; no
`BUILD_LOCAL=1` for the cargo steps); the launcher build ran in a local slot because the far box
lacks `libxkbcommon-x11.so.0`. The artefact (`cd9d9c63`) gives one input slot, a
`CustomEnergyStorage(40000, 100, 0)`, an output-only 2,000 mB tank, 35 FE/tick for 30 ticks and the
`actuallyadditions:pressing` recipe (the carried file turns `actuallyadditions:canola` into 80 mB of
`canola_oil`). Its own craft needs `advanced_coil` and `enori_crystal`, so the recipe and
advancement are not carried. The Fermenting Barrel was deferred: its mod-fluid **input** cannot be
filled through the pin's water/lava-only insert.

| Check | Command | Result |
|---|---|---|
| surface gate | grep `surface.json` for `block_fluids`, `ModFluidTanks`, `declare_fluid`, `register_raw_recipe_serializer`, `capability:horizon:fluids` | all present; **no `blocked(...)`** (the bare-vs-quoted `recipe_ingredient` trap is recorded in `notes.md`) |
| rules (red) | `cargo test --offline`, the 30-tick/35-FE, starve/idle and restored-clamp rules at `todo!()` | **86 passed / 3 failed**, three named `not yet implemented: press a tick against the one FE buffer and the 30-tick timer` / `clamp a restored press's buffer, timer and tank` — `evidence/actuallyadditions/sdk-test-red-press.log` |
| tests (final tree) | `cargo test --offline` | **91 passed / 0 failed** (3 new runtime + 2 new glue), `Compiling actuallyadditions v0.2.18` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **223,497 B** both, `cmp` identical, sha256 `afb28907d7146ad326c6cb57fa3840f4e9cddd4717d948a4b6ad529cb0c7e585`, **242 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.18 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 223,497 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, `package matches the tree`, R9 rows green, `tests 91 passed` |
| launcher build | fresh `native-0a875da-89c8883e2912` | `Compiling actuallyadditions (1 of 1)`; `native-mods.json` names 0.2.18 — `launcher-build-0.2.18.log` |
| in-game | `tools/e2e.sh` (`--offscreen`, the final package's launcher build) | `PASS` + `EXIT:0` — `e2e-launcher.log` (first line names the delivered sha) |
| counterfactual | `SELFTEST=press` | `FAIL: SELFTEST press: the press filled its tank (the real assertion); the flipped assertion 'the tank stays empty' fails, so the real one can fail` + `EXIT:1` — `e2e-launcher-selftest-press.log` |
| counterfactual | `SELFTEST={comparator,disenchant,killer,detonation,lens-effect,lens,1,drops,ore,laser,item,pulse,double,furnace}` | each `FAIL:` + `EXIT:1` — the fourteen earlier selftest logs, unchanged |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour)` + `EXIT:1` — `e2e-launcher-negative.log` |
| control | the unmodded game as `GAME` (same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=18 ok=18 missing-exit=0 bad-exit=0`, exit 0 |

The Canola Press phase's own lines (`e2e-launcher.log`): a press charged to 2,100 FE is fed two
canola items; after the feeds and 100 ticks the parsed `info` line reads
`0/40000 FE, input empty, tank actuallyadditions:canola_oil x160mB` — **two 30-tick operations made
160 mB and spent all 2,100 FE**. The one-input differential reads `1050/40000 FE, tank … x80mB`;
the uncharged one reads `0/40000 FE, input actuallyadditions:canola x1, tank empty`.
`SELFTEST=press` flips the tank to "stays empty", which the two operations make false. The 16
earlier legs re-proved green under `--strict`; no `ctl messages` window changed.

### Defects fixed while getting there (harness, not upstream)

1. `Host::recipe_ingredient` takes recipe-file JSON text: a bare `actuallyadditions:canola` is
   invalid JSON, so the first run decoded zero pressing rules and every click was refused
   (`actionbar: "… has no pressing recipe"`). The key is now JSON-quoted via `Json::String`, as the
   crusher's parser already does.
2. The early "fed" assertion accepted only `input canola x1` or `tank x80`; two right clicks plus an
   `info` poll cost ~200 ticks, so both operations had already finished (`tank x160`) by the time it
   ran. It now accepts the input or any oil; the final-state assertion is the real proof.
3. The control leg must run the unmodded game as `GAME`; passing `CONTROL=1` only adds the
   unmodded-id checks to a normal modded leg and leaves it `PASS`, which proves nothing.

**0.2.17 (2026-11-25, pin `0a875da`)** — slice 16: the **Powered Furnace**. Cargo steps were
forwarded to the remote runner (`REMOTE_HOST` defaults to `deepseek@192.168.1.115`, hostname
`AdLf-PC`; no `BUILD_LOCAL=1` for the cargo steps); the launcher build ran in a local slot because
the far box lacks `libxkbcommon-x11.so.0`. The artefact (`cd9d9c63`) gives four slots (inputs 0/2,
outputs 1/3), one shared `CustomEnergyStorage(30000, 150, 0)`, 25 FE/tick per track, a fixed
80-tick smelt against **vanilla `RecipeType.SMELTING`**, and the Double Crusher's `autoSplit`
helper at slots 0/2. Its own craft needs `actuallyadditions:enori_crystal`, so the recipe and
advancement are not carried.

| Check | Command | Result |
|---|---|---|
| surface gate | grep `surface.json` + `api-source` for `LevelRef::recipe_for` / `RecipeInput::Single` | both present; smelting is matchable, so **no `blocked(...)`** |
| rules (red) | `cargo test --offline`, the 80-tick/two-track, shared-buffer and restored-clamp rules at `todo!()` | **81 passed / 3 failed**, three named `not yet implemented: both powered-furnace smelt tracks share one 25 FE/tick buffer` / `clamp a restored powered furnace's buffer and both timers` — `evidence/actuallyadditions/sdk-test-red-furnace.log` |
| tests (final tree) | `cargo test --offline` | **86 passed / 0 failed** (3 new runtime + 2 new glue), `Compiling actuallyadditions v0.2.17` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **208,877 B** both, `cmp` identical, sha256 `2745c7bfcfa45d2e2c0930e5b9b9036c6850a1b292165138698d692b28253703`, **228 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.17 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 208,877 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, `package matches the tree`, R9 rows green, `tests 86 passed` |
| launcher build | fresh `native-0a875da-dfcb0b729a43` | `Compiling actuallyadditions (1 of 1)`; `native-mods.json` names 0.2.17 — `launcher-build-0.2.17.log` |
| in-game | `tools/e2e.sh` (`--offscreen`, the final package's launcher build) | `PASS` + `EXIT:0` — `e2e-launcher.log` (line 4 names the delivered sha) |
| counterfactual | `SELFTEST=furnace` | `FAIL: SELFTEST furnace: the second smelt track filled its output (the real assertion); the flipped assertion 'out1 stays empty' fails, so the real one can fail` + `EXIT:1` — `e2e-launcher-selftest-furnace.log` |
| counterfactual | `SELFTEST={comparator,disenchant,killer,detonation,lens-effect,lens,1,drops,ore,laser,item,pulse,double}` | each `FAIL:` + `EXIT:1` — the thirteen earlier selftest logs |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour)` + `EXIT:1` — `e2e-launcher-negative.log` |
| control | `CONTROL=1` (the same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=17 ok=17 missing-exit=0 bad-exit=0`, exit 0 |

The Powered Furnace phase's own lines (`e2e-launcher.log`): two right clicks carry raw iron into
slots 0 and 2 of a 4,000 FE-charged machine. After 120 ticks it reads `0/30000 FE, in0 empty,
out0 iron_ingot x1, in1 empty, out1 iron_ingot x1` — **two outputs from two 80-tick tracks, both
inputs consumed and all 4,000 FE spent**. The one-input differential, charged to 4,000 FE, reads
`2000/30000 FE, out0 iron_ingot x1, out1 empty`. `SELFTEST=furnace` flips the second output to
"stays empty", which two tracks make false. The auto-split rig, deliberately uncharged, holds
`raw_iron x8` in slot 0 and the harness toggle halves it to `x4`/`x4` between slots 0 and 2.
All sixteen earlier legs re-proved green under `--strict`.

### Defects fixed while getting there (harness, not upstream)

1. The first "fed" assertion read the pre-smelt input state, but two right clicks plus an `info`
   poll cost ~160 ticks, so track 1 had already finished (slot 0 empty, out0 full). The assertion
   now accepts the input *or* its product; the final-state assertion is the real proof.
2. The SDK builds `target/horizon-mod/actuallyadditions.hmod`; comparing/copying the stale port-root
   copy gave a false 0.2.16/199,105 B result. The ladder now compares and `cp`s the target copy
   before `check`/`fits`, and a final `cargo clean -p` regenerates `sdk-test.log` with
   `Compiling actuallyadditions v0.2.17`.

**0.2.16 (2026-11-24, pin `0a875da`)** — slice 15: the **Double Crusher**. Cargo steps were
forwarded to the remote runner (`REMOTE_HOST` defaults to `deepseek@192.168.1.115`, hostname
`AdLf-PC`; no `BUILD_LOCAL=1` for the cargo steps); the launcher build ran in a local slot because
the far box lacks `libxkbcommon-x11.so.0`. The artefact (`cd9d9c63`) gives six slots (two inputs,
four outputs), one shared `CustomEnergyStorage(60000, 100, 0)`, 40 FE/tick per track, 150 ticks per
operation, and `autoSplit(inv, 0, 3)` halving between the two inputs. The jar's own craft needs
`advanced_coil`, which this package does not ship, so the recipe and advancement are not carried.

| Check | Command | Result |
|---|---|---|
| rules (red) | `cargo test --offline`, the 150-tick/shared-buffer, auto-split and restored-state rules at `todo!()` | **75 passed / 4 failed**, four named `not yet implemented: the double crusher's auto-split redistribution` / `both double-crusher tracks spend from the one buffer` / `clamp a restored double crusher's buffer and both timers` — `evidence/actuallyadditions/sdk-test-red-double.log` |
| tests (final tree) | `cargo test --offline` | **81 passed / 0 failed** (59 runtime + 4 json + 32 reconstructor + the new double rules, 22 glue), `Compiling actuallyadditions v0.2.16` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **199,105 B** both, `cmp` identical, sha256 `a2a371a6e19980870696bff0106b9d335948a90de153548f78160b9f40de94d3`, **217 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.16 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 199,105 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da91dbb0fdcb7ba8c42c11341aa229af51a` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8acfd97fa2c750e42795249dcc981178ca4` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` (the tool needs the **full 40-hex** build id; a 7-char prefix answers `no SDK release for a build starting …`) |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, `package matches the tree`, R9 rows green, `tests 81 passed` |
| launcher build | fresh `native-0a875da-7a7d24a62911` | `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.16.log` |
| in-game | `tools/e2e.sh` (`--offscreen`, the final package's launcher build) | `PASS` + `EXIT:0` — `e2e-launcher.log` (first line names the delivered sha) |
| counterfactual | `SELFTEST=double` | `FAIL: SELFTEST double: the second track filled its output (the real assertion); the flipped assertion 'out1 stays empty' fails, so the real one can fail` + `EXIT:1` — `e2e-launcher-selftest-double.log` |
| counterfactual | `SELFTEST={comparator,disenchant,killer,detonation,lens-effect,lens,1,drops,ore,laser,item,pulse}` | each `FAIL:` + `EXIT:1` — the twelve earlier selftest logs |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour)` + `EXIT:1` — `e2e-launcher-negative.log` |
| control | `CONTROL=1` (the same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=16 ok=16 missing-exit=0 bad-exit=0`, exit 0 |

The Double Crusher phase's own lines (`e2e-launcher.log`): the machine is charged to **12,000 FE**
(two `/charge` commands, 100 FE per insert call); two right clicks carry coal ore into slots 0 and
3 (the first into the empty slot, the second into the other empty slot), and the parsed `info` line
then reads `in0 coal_ore x1, in1 coal_ore x1`. After 220 ticks it reads `0/60000 FE, in0 empty,
out0 coal x3, in1 empty, out1 coal x3` — **two outputs from two tracks, both inputs consumed and
all 12,000 FE spent** (150 ticks × 2 tracks × 40 FE/t). The differential single crusher, charged to
4,000 FE with one coal ore, reads `out0 coal x3, out1 empty, 0 FE` (one output, one operation).
`SELFTEST=double` flips the second output to "stays empty", which the two tracks make false.
The auto-split rig (deliberately uncharged, so its tracks are starved) holds `coal_ore x8` in slot
0; after `/actuallyadditions autosplit` toggles the flag it reads `in0 coal_ore x4, in1 coal_ore
x4` — the artefact's `ceil`/`floor` halving. The 15 earlier legs re-proved green under `--strict`.

### Harness facts and defects fixed while getting there

1. **The generator→crusher FE link interfered with the spend assertion.** The comparator phase
   leaves a fuelled generator at `(0,100,-5)`, adjacent to the new machine at `(0,100,-4)`; since
   the port's `push_generator_energy` now includes the Double Crusher, its buffer rose from 12,000
   to 27,920 while both tracks drained it. The phase clears that row first, so the FE assertion
   measures the machine's own spend. (The link itself stayed green in the earlier legs.)
2. **The auto-split toggle wiped the container.** The first `/actuallyadditions autosplit`
   implementation wrote a fresh compound with only the four state keys through
   `entity.replace_data`, which cleared the container's `Items` on the placed machine — the in-game
   rig read both slots empty one tick after the toggle. Fixed by preserving the whole compound and
   setting only the `auto_split` int; the in-game leg then read the 4/4 split. This is a port defect
   found by the game leg, not an upstream one.
3. **A pre-existing differential assertion was flaky.** The 0.2.12 detonator leg compared the
   plain-lens fire count with strict equality across 120+ ticks, and ambient fire burnt out
   (`51 -> 50`). It now allows the count to fall (burnout) but no more than one cell to rise; a real
   blast lights ~50 cells, so the assertion still fails on the defect.
4. `fits` requires the full 40-hex build id; the notes' `--build 0a875da` was shorthand.
5. A row at `z=-6` puts the right-click stand position at `z=-8.5`, off the arena floor; the phase
   uses `z=-4` (stand `-6.5`) instead.

**0.2.15 (2026-11-24, pin `0a875da`)** — slice 14: the three machines' **comparator output**. Cargo
steps were forwarded to the remote runner (`REMOTE_HOST` defaults to `deepseek@192.168.1.115`,
hostname `AdLf-PC`; no `BUILD_LOCAL=1` for the cargo steps); the launcher build ran in a local slot
because the far box lacks `libxkbcommon-x11.so.0`. The artefact's formulas are
`floor(energy/60000*15)` for the generator and crusher and `clamp(energy/20000,0,15)` for the
reconstructor. **Surface gate passed first:** `has_analog_output`/`analog_output` and their
`BlockPart` methods are stamped; the hook's `&dyn LevelHost` cannot resolve a block entity from a
position, so the machine's tick mirrors the strength into a per-world table and the Part reads it.

| Check | Command | Result |
|---|---|---|
| rules (red) | `cargo test --offline`, `analog_strength` at `todo!()` | **74 passed / 1 failed**, `not yet implemented: the per-machine comparator formula` — `evidence/actuallyadditions/sdk-test-red-comparator.log` |
| tests (final tree) | `cargo test --offline` | **75 passed / 0 failed** (56 runtime incl. the new dispatcher, 19 glue), `Compiling actuallyadditions v0.2.15` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (the `type_complexity` finding fixed by a named `AnalogCache` alias, the `collapsible_if` by a let-chain) — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **189,592 B** both, `cmp` identical, sha256 `752e6132578ddf75c472c6de5570d0cc1b05f0d681dc0ed93c15e5f9c58429aa`, **210 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.15 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 189,592 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, `package matches the tree`, R9 rows green |
| launcher build | fresh `native-0a875da-261b1a8eb68d` | `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.15.log` |
| in-game | `tools/e2e.sh` (`--offscreen`, the final package's launcher build) | `PASS` + `EXIT:0` — `e2e-launcher.log` (first line names the delivered sha) |
| counterfactual | `SELFTEST=comparator` | `FAIL: SELFTEST comparator: the generator's comparator read 8 (the real assertion); …` + `EXIT:1` — `e2e-launcher-selftest-comparator.log` |
| counterfactual | `SELFTEST={disenchant,killer,detonation,lens-effect,lens,1,drops,ore,laser,item,pulse}` | each `FAIL:` + `EXIT:1` — the eleven earlier selftest logs |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour)` + `EXIT:1` — `e2e-launcher-negative.log` |
| control | `CONTROL=1` (the same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=15 ok=15 missing-exit=0 bad-exit=0`, exit 0 |

The comparator phase's own lines (`e2e-launcher.log`): the generator is charged with one coal to a
stable 32,000 FE, the crusher takes eight `/charge` calls to reach 30,000 FE, and the reconstructor
takes one 40,000 CF charge with a redstone block freezing its cycle. The five comparators face
**west** at their machines; a redstone wire one cell east of each reports its `power` — 8, 7, 2 for
the three machines and 0 for plain stone and a fresh uncharged generator. `SELFTEST=comparator`
flips the generator's assertion to "reads 0", which the wired package makes false. The 14 earlier
legs are unchanged and re-proved in the same run.

**0.2.14 (2026-11-24, pin `0a875da`)** — slice 13: the **disenchanting lens's own beam effect**.
Cargo steps were forwarded to the remote runner (`REMOTE_HOST` defaults to
`deepseek@192.168.1.115`, hostname `AdLf-PC`; no `BUILD_LOCAL=1` for the cargo steps); the launcher
build ran in a local slot because the far box lacks `libxkbcommon-x11.so.0`. The artefact is
`LensDisenchanting.invoke` (`cd9d9c63`): 250,000 CF on top of the 1,000 CF gate, the hit cell's
`AABB(x,y,z,x+1,y+1,z+1)`, one book + one enchanted item, the first enchantment moved onto the
book, reach 5, stop only on a disenchant. **Component gate passed first:** the `ItemEnchantments`
handle and an enchanted-book component write (`ItemResource::with_component` →
`minecraft:stored_enchantments`) both exist at this pin, so no `blocked(...)`.

| Check | Command | Result |
|---|---|---|
| component gate | grep `surface.json` + api-source for `ItemEnchantments` and the component write | both present — `surface.json:81763-81845`, `:82385`, `resource.rs:351` |
| rules (red) | `cargo test --offline`, the disenchant rules undefined | **13 errors**, `cannot find value LENS_OF_DISENCHANTING`, `cannot find value DISENCHANTING_LENS_ENERGY`, `no variant … named Disenchanting`, `cannot find function disenchant_stop`, `cannot find function disenchant_split` — `evidence/actuallyadditions/sdk-test-red-disenchant.log` |
| tests | `cargo test --offline` | **74 passed / 0 failed** (55 runtime incl. 4 json and 32 reconstructor, 19 glue), `Compiling actuallyadditions v0.2.14` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings (the `type_complexity` finding fixed by a `SplitEnchantments` alias) — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **186,835 B** both, `cmp` identical, sha256 `a27b5aec081b974255f36bd06ffaebcae74ea9db054f648aa6a72a364f94bca5`, **210 entries, no `Cargo.lock`** — `sdk-build-combined-0.2.14.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.14 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 186,835 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, `package matches the tree`, R9 rows green — `verify-gate-0.2.14.log` |
| launcher build | fresh `native-0a875da-39c995531ce8` | `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.14.log` |
| in-game | `tools/e2e.sh` (`--offscreen`, the final package's launcher build) | `PASS` + `EXIT:0` — `e2e-launcher.log` (first line names the delivered sha) |
| counterfactual | `SELFTEST=disenchant` | `FAIL: SELFTEST disenchant: the book gained stored_enchantments and the buffer read 0 (the real assertion) …` + `EXIT:1` — `e2e-launcher-selftest-disenchant.log` |
| counterfactual | `SELFTEST={killer,detonation,lens-effect,lens,1,drops,ore,laser,item,pulse}` | each `FAIL:` + `EXIT:1` — the ten earlier selftest logs |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour)` + `EXIT:1` — `e2e-launcher-negative.log` |
| control | `CONTROL=1` (the same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=14 ok=14 missing-exit=0 bad-exit=0`, exit 0 — `e2e-audit-0.2.14.log` (kept outside the e2e dir so it is not audited as a 15th log) |

The disenchant phase's own lines (`e2e-launcher.log`): the harness-given `lens_of_disenchanting`
fills the slot and the readout names `minecraft:stone -> disenchanting @ 250000 CF`; a 251,000 CF
shot moves `minecraft:sharpness` from a dropped diamond sword's `minecraft:enchantments` onto a
dropped book's `minecraft:stored_enchantments`, the sword's enchantments are gone and the buffer
reads 0; the default-lens differential leaves the book plain, the sword enchanted and keeps 250,000
CF. `SELFTEST=disenchant` flips it to "both unchanged and only the gate spent", which fails on this
package. The 13 earlier legs are unchanged and re-proved in the same run.

**0.2.13 (2026-11-24, pin `0a875da`)** — slice 12: the **killer lens's own beam effect**. Every
cargo step was forwarded to the remote runner (`REMOTE_HOST` defaults to `deepseek@192.168.1.115`,
whose hostname is `AdLf-PC`; no `BUILD_LOCAL=1` for the cargo steps); the launcher build ran in a
**local** slot because the far box lacks `libxkbcommon-x11.so.0`. The artefact is `LensKiller extends
LensDeath` (`cd9d9c63`): 2,500 CF per entity after the 1,000 CF gate, 20 damage through
`playerAttack(FakePlayerFactory.getMinecraft)`, the hit cell's `AABB` queried before the air check,
reach 15, stop on non-air. The **lens item is `actuallyadditions:lens_of_the_killer`** —
`lens_of_certain_death` is plain `LensDeath` (350 CF). First gate: `EntityRef::hurt` and the
fake-player factory both exist; the pin has no `DamageSource` object, so the source is the
`minecraft:player_attack` type string with a connectionless fake as its `causing` handle.

| Check | Command | Result |
|---|---|---|
| rules (red) | `cargo test --offline`, the killer rules undefined | **12 errors**, `cannot find value LENS_OF_THE_KILLER`, `cannot find value KILLER_LENS_ENERGY`, `cannot find value KILLER_DAMAGE`, `no variant … named Killer`, `cannot find function killer_stop` — `evidence/actuallyadditions/sdk-test-red-killer.log` |
| tests | `cargo test --offline` | **70 passed / 0 failed** (51 runtime incl. 4 json and 28 reconstructor, 19 glue), `Compiling actuallyadditions v0.2.13` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **181,126 B** both, `cmp` identical, sha256 `5812fce939c1a12b45975812e134c459f42d6cc19c76f43fd8d306af68f2c39c`, **205 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.13 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 181,126 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, `package matches the tree`, R9 rows green — `verify-gate-0.2.13.log` |
| launcher build | stale 0.2.13 `native-*` tags moved aside, `native-0a875da-ebec6a089275` | `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.13.log` |
| in-game | `tools/e2e.sh` (`--offscreen`, the final package's launcher build) | `PASS` + `EXIT:0` — `e2e-launcher.log` (first line names the delivered sha) |
| counterfactual | `SELFTEST=killer` | `FAIL:` + `EXIT:1` — `e2e-launcher-selftest-killer.log` |
| counterfactual | `SELFTEST={detonation,lens-effect,lens,1,drops,ore,laser,item,pulse}` | each `FAIL:` + `EXIT:1` — the nine earlier selftest logs |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour)` + `EXIT:1` — `e2e-launcher-negative.log` |
| control | `CONTROL=1` (the same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=13 ok=13 missing-exit=0 bad-exit=0`, exit 0 — `e2e-audit-0.2.13.log` |

The killer phase's own lines (`e2e-launcher.log`): the harness-given lens fills the slot and the
readout names `minecraft:stone -> killer @ 2500 CF`; a 3,500 CF shot hurts a NoAI cow in the sighted
**air** cell (the cell box is queried before the air check) — the cow's parsed health goes to 0 and
the buffer reads 0; the differential default-lens machine keeps its cow at health 10 and 2,500 CF.
A dead cow stays in `ctl entities` for a while at this pin, so the assertion is on parsed
`health > 0`, not on the list being empty. `SELFTEST=killer` flips it to "the cow survives and
2,500 CF is left", which this package makes false. The 12 earlier legs are unchanged and re-proved.

**0.2.12 (2026-11-24, pin `0a875da`)** — slice 11: the **detonator lens's own beam effect**. Every
cargo step was forwarded to the remote runner (`REMOTE_HOST=AdLf-PC`, no `BUILD_LOCAL=1` for the
cargo steps); the launcher build ran in a **local** slot because the far box lacks
`libxkbcommon-x11.so.0`. `LensDetonation.invoke` (`cd9d9c63`) spends 250,000 CF after the shot's
1,000 CF gate on a sourceless radius-10 blast with `fire=true` and `ExplosionInteraction.NONE`.
The artefact wins over the brief's proposed crater: at this pin `NONE` **keeps blocks**, so the
in-game leg proves the blast by its energy spend and its fire, and asserts the stone stays.

| Check | Command | Result |
|---|---|---|
| rules (red) | `cargo test --offline`, the three detonator rules undefined | **10 errors**, `cannot find value LENS_OF_DETONATION`, `cannot find value DETONATION_LENS_ENERGY`, `no variant Detonation`, `cannot find function detonation_stop` — `evidence/actuallyadditions/sdk-test-red-detonation.log` |
| tests | `cargo test --offline` | **67 passed / 0 failed** (48 runtime incl. 4 json and the detonator rules, 19 glue), `Compiling actuallyadditions v0.2.12` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **177,060 B** both, `cmp` identical, sha256 `abafd0075c23eeb80a7f1b25b3fdea0b0587719171a591d5774a8eecd6249a57`, **201 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.12 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 177,060 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, `package matches the tree`, R9 rows green — `verify-gate-0.2.12.log` |
| launcher build | `native-0a875da-301e07058952` | `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.12.log` |
| in-game | `tools/e2e.sh` (`--offscreen`, the launcher build of this package) | `PASS` + `EXIT:0` — `e2e-launcher.log` (first line names the delivered sha) |
| counterfactual | `SELFTEST=detonation` | `FAIL: SELFTEST detonation: the shot spent 250000 CF and lit 50 fire block(s) (the real assertion)` + `EXIT:1` — `e2e-launcher-selftest-detonation.log` |
| counterfactual | `SELFTEST={lens-effect,lens,1,drops,ore,laser,item,pulse}` | each `FAIL:` + `EXIT:1` — the eight earlier selftest logs |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour)` + `EXIT:1` — `e2e-launcher-negative.log` |
| control | `CONTROL=1` (the same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=12 ok=12 missing-exit=0 bad-exit=0`, exit 0 — `e2e-audit-0.2.12.log` |

The detonator phase's own lines (`e2e-launcher.log`): the harness-given lens fills the slot and the
readout names `sight minecraft:stone -> detonation @ 250000 CF`; a 251,000 CF shot spends the gate
and the lens's 250,000 CF (buffer 0) and lights **53** fire blocks in the blast box, while the
sighted stone **stays** (the artefact's `NONE`), and the differential default-lens machine keeps
250,000 CF, starts no fire and keeps its stone. `SELFTEST=detonation` flips the assertion to
"nothing spent, no fire", which fails on this package.

**0.2.11 (2026-11-24, pin `0a875da`)** — slice 10: the **miner lens's own beam effect**. Every cargo
step was forwarded to the remote runner (`REMOTE_HOST=AdLf-PC`, no `BUILD_LOCAL=1`). The launcher
game was built locally (`Compiling actuallyadditions (1 of 1)`, `native-0a875da-f6e610072fc5`).
The jar's 20 top-level `mining_lens` recipes, the two `*_ore_replaceables` tags, the
`c:ore_bearing_ground/netherrack` tag and the miner lens item ship; with it installed a 61,000 CF
shot swaps the sighted stone for a weighted ore, while the plain lens keeps its stone.

| Check | Command | Result |
|---|---|---|
| rules (red) | `cargo test --offline`, the four miner rules at `todo!()` | **60 passed / 4 failed**, four named `not yet implemented`/assertion failures — `evidence/actuallyadditions/sdk-test-red-lens-effect.log` |
| tests | `cargo test --offline` | **64 passed / 0 failed** (45 runtime incl. 4 json, 19 glue), `Compiling actuallyadditions v0.2.11` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `7 recipe(s), 36 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **174,980 B** both, `cmp` identical, sha256 `b360583de142d0bea5e0036396e4d9149efb9977b0216f1c95d1039c3a069838`, **201 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.11 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 174,980 bytes, EXIT 0 — `check-run-0.2.11.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, `package matches the tree`, R9 rows green — `verify-gate-0.2.11.log` |
| launcher build | stale `native-0a875da-e321921d7f83` removed, `native-0a875da-f6e610072fc5` | `Compiling actuallyadditions (1 of 1)` — `launcher-build-0.2.11.log` |
| in-game | `tools/e2e.sh` (`--offscreen`, the launcher build of this package) | `PASS` + `EXIT:0` — `e2e-launcher.log` (first line names the delivered sha) |
| counterfactual | `SELFTEST=lens-effect` | `FAIL: SELFTEST lens-effect: the stone was replaced (the real assertion); the flipped assertion 'the stone stays' fails, so the real one can fail` + `EXIT:1` — `e2e-launcher-selftest-lens-effect.log` |
| counterfactual | `SELFTEST={lens,1,drops,ore,laser,item,pulse}` | each `FAIL:` + `EXIT:1` — the seven earlier selftest logs |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour)` + `EXIT:1` — `e2e-launcher-negative.log` |
| control | `CONTROL=1` (the same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=11 ok=11 missing-exit=0 bad-exit=0`, exit 0 — `e2e-audit-0.2.11.log` |

The miner phase's own lines: the harness-given miner lens (its craft needs crystals this package
lacks) fills the slot; a 61,000 CF shot (1,000 gate + 60,000 miner) replaces `minecraft:stone` with
`minecraft:iron_ore` in the delivered run, read back with `ctl block`; the differential's plain lens
keeps its stone and spends exactly the gate (60,000 CF left). Three legs first exited 3 when a
concurrent port's game exhausted memory; re-run one at a time with ≥4 GB free, all green.

**0.2.10 (2026-11-24, pin `0a875da`)** — the **lens items and the lens slot**. Every cargo step
was forwarded to the second box (`build-slot: forwarding … to the remote runner`,
`REMOTE_HOST=AdLf-PC`); no `BUILD_LOCAL=1`. The launcher game was built locally so the
`--offscreen` e2e had its binary — `Compiling actuallyadditions (1 of 1)`,
`native-0a875da-b7cae93da59c`. The four lens ring items, the `lens` recipe and the four 5,000 CF
conversions are carried; a right click fills the slot, a non-lens and a second lens are refused,
and a dropped lens converts for gate + 5,000 CF.

| Check | Command | Result |
|---|---|---|
| rules (red) | `cargo test --offline`, `lens_slot_accepts` at `todo!()` | **59 passed / 1 failed**, `not yet implemented: the lens slot's acceptance rule` — `evidence/actuallyadditions/sdk-test-red-lens.log` |
| tests | `cargo test --offline` | **60 passed / 0 failed** (19 runtime, 4 json, 18 reconstructor, 19 glue), `Compiling actuallyadditions v0.2.10` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `7 recipe(s), 16 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package ×2 | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **162,102 B** both, `cmp` identical, sha256 `63f263561061eede2b60fcd2886917004a998cc0321c302b32bfc02e6ca7b54b`, **174 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.10 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 162102 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, `package matches the tree`, R9 rows green |

| in-game | `tools/e2e.sh` (`--offscreen`, launcher build `native-0a875da-b7cae93da59c`) | `PASS` + `EXIT:0` — `e2e-launcher.log` (first line names the delivered sha, 162102 bytes) |
| counterfactual | `SELFTEST=lens` | `FAIL: SELFTEST lens: the slot accepted the lens (the real assertion); the flipped assertion 'it stays empty' fails, so the real one can fail` + `EXIT:1` — `e2e-launcher-selftest-lens.log` |
| counterfactual | `SELFTEST=1` | `FAIL: SELFTEST flipped: the placed machine kept 2560 FE, not 0` + `EXIT:1` |
| counterfactual | `SELFTEST=drops` | `FAIL: SELFTEST drops: the payload carries no Items (the fixed behaviour)` + `EXIT:1` |
| counterfactual | `SELFTEST=ore` | `FAIL: SELFTEST ore: the ore dropped Black Quartz (the real assertion)` + `EXIT:1` |
| counterfactual | `SELFTEST=laser` | `FAIL: SELFTEST laser: the beam made a crystal (the real assertion)` + `EXIT:1` |
| counterfactual | `SELFTEST=item` | `FAIL: SELFTEST item: the beam converted the dropped item (the real assertion)` + `EXIT:1` |
| counterfactual | `SELFTEST=pulse` | `FAIL: SELFTEST pulse: the rising edge fired a shot (the real assertion)` + `EXIT:1` |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour)` + `EXIT:1` |
| control | `CONTROL=1` (the same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` |
| log audit | `check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=10  ok=10  missing-exit=0  bad-exit=0`, exit 0 |

All e2e legs stayed local: the brief's `build-slot.sh run … --step e2e` path (the workaround for
launcher-migrated ports) does not take the e2e forwarder's remote branch, and the script is
`--offscreen` (the far box has no renderer). Every cargo step was forwarded to `AdLf-PC`.
The 0.2.9 section follows.

**0.2.9 (2026-11-23, pin `0a875da`)** — packaging: the **registry's R9**. The automated check at
`495701cf` refused 0.2.8 (*"refused rules R9"*), because `Cargo.toml` declared
`serde_json = "=1.0.151"` and the package packed the lock that dependency forces; the registry
refuses any dependency but the SDK path dep, so a package with a registry dependency cannot be
published at all. The dependency is removed and `src/runtime.rs` reads the recipe JSON with its own
reader (`Json`: parse, `Display`, the accessors serde_json's `as_i64`/`as_f64` had), which is the
path the world's data packs feed — a table resolved at build time would freeze what a pack can
override. No family changed. The reversal of this campaign's old "pack the lock" rule, the choice
and the traps are in `notes.md` → "Slice 8" and "The registry `Cargo.lock` now ships — and 0.2.9
reverses it".

| Check | Command | Result |
|---|---|---|
| rules (red) | `cargo test --offline`, `Json::parse` at `todo!()` | **12 failed / 47 passed**, every failure the reader's own `not yet implemented` panic — `evidence/actuallyadditions/sdk-test-red-json.log` |
| tests | `cargo test --offline` after `cargo clean -p actuallyadditions` | **59 passed / 0 failed** (19 runtime, 4 json, 17 reconstructor, 19 glue), `Compiling actuallyadditions v0.2.9` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `6 recipe(s), 11 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | **151,085 B** both, `cmp` identical, sha256 `964b0a83c110f3eabb00a763b338246dc7860eb241c2727705a94bcf8ccd9911`, **151 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log`, `sdk-sha256.txt` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.9 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 151085 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` (the first attempt, with the local type named `Reader`, answered `does not fit — the type wire::Reader can no longer be built with a literal`; the name collided with the SDK's own surface, see `notes.md` trap 1) |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1**, R9 rows included (tables, SDK-only dependency, no build script, `[lib]` is `src/lib.rs`, no packed lock) |
| launcher build | `ports/tools/launcher-game.sh build actuallyadditions --rebuild` | `native-0a875da-90007b61b7ec`, `Compiling actuallyadditions (1 of 1)`, `native-mods.json` names `actuallyadditions 0.2.9` — `evidence/actuallyadditions/launcher-build.log` |
| in-game | `tools/e2e.sh` on the launcher build of this package | `PASS` + `EXIT:0` — `evidence/actuallyadditions-e2e/e2e-launcher.log` |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour), …` + `EXIT:1` — `e2e-launcher-negative.log` |
| counterfactual | `SELFTEST=1` | `FAIL: SELFTEST flipped: the placed machine kept 2500 FE, not 0` + `EXIT:1` — `e2e-launcher-selftest.log` |
| counterfactual | `SELFTEST=drops` | `FAIL: SELFTEST drops: the payload carries no Items (the fixed behaviour); …` + `EXIT:1` — `e2e-launcher-selftest-drops.log` |
| counterfactual | `SELFTEST=ore` | `FAIL: SELFTEST ore: the ore dropped Black Quartz (the real assertion); …` + `EXIT:1` — `e2e-launcher-selftest-ore.log` |
| counterfactual | `SELFTEST=laser` | `FAIL: SELFTEST laser: the beam made a crystal (the real assertion); …` + `EXIT:1` — `e2e-launcher-selftest-laser.log` |
| counterfactual | `SELFTEST=item` | `FAIL: SELFTEST item: the beam converted the dropped item (the real assertion); …` + `EXIT:1` — `e2e-launcher-selftest-item.log` |
| counterfactual | `SELFTEST=pulse` | `FAIL: SELFTEST pulse: the rising edge fired a shot (the real assertion); …` + `EXIT:1` — `e2e-launcher-selftest-pulse.log` |
| control | `CONTROL=1` (the same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `python3 ports/tools/check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=9 ok=9` |

Every log prints the package's sha256 and size it was run against. The 0.2.9 scripts are
`evidence/actuallyadditions/{ladder,build,check}-0.2.9.sh` and
`evidence/actuallyadditions-e2e/run-leg-0.2.9.sh`; the 0.2.8 logs they replace stay in place as the
record of that version.

**0.2.8 (2026-11-23, pin `0a875da`)** — slice 7: the Atomic Reconstructor's **redstone mode** and the
**conversion's order**. `isPulseMode` is upstream's second mode: `serverTick` runs the 100-tick cycle only
under `!isRedstonePowered && !isPulseMode`, and a rising edge of `getBestNeighborSignal` fires one whole
shot (`activateOnPulse` → `invokeReconstructor`, the 1,000 CF gate included); a click holding
`CommonConfig.Other.redstoneConfigurator` — a config value whose default is `minecraft:redstone_torch` —
flips it and claims the click. The mode is saved, printed by `/actuallyadditions info` (`pulse on|off`)
and carried on the broken machine's item. The reviewer's finding on 0.2.6/0.2.7 is fixed in both
halves: the source goes first and its answer is checked, the result only then, the source is put back if
the result cannot be made, and the recipe's energy is charged only when the conversion happened
(`runtime::convert`). The rules, the artefact lines and the two pre-code checks are in `notes.md` →
"Slice 7"; the upstream defect is under "Upstream defects fixed" there.

| Check | Command | Result |
|---|---|---|
| rules (red) | `cargo test --offline` before the implementation | **12 failed / 44 passed**: six named `not yet implemented` panics (pulse ×3, restored mode, conversion ×3 at `src/runtime.rs:628/657/684`) and two `support` assertion failures (the `pulse off` field, the `pulse` payload key) — `evidence/actuallyadditions/sdk-test-red-pulse.log` |
| tests | `cargo test --offline` after `cargo clean -p actuallyadditions` | **56 passed / 0 failed** (20 runtime, 17 reconstructor — 8 rules + 3 pulse + 3 conversion + the restored-mode one, 19 glue), `Compiling actuallyadditions v0.2.8` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `6 recipe(s), 11 craftable, 0 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys.log` |
| package | `cargo horizon-mod build` twice, **lock kept** | **150,252 B** both, `cmp` identical, sha256 `5440228fe6a14f9fa35fedd6efe924c1c099a1d5832f466fb6d2438daf123097`, **152 entries with `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log`, `sdk-sha256.txt` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.8 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 150252 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1** (packed lock, tree match, runtime hash, skills gate) |
| in-game | `tools/e2e.sh` (`--offscreen`, launcher build `native-0a875da-f04bebbba937`) | `PASS` + `EXIT:0` — `actuallyadditions-e2e/e2e-launcher.log` |
| counterfactual | `SELFTEST=pulse` | `FAIL: SELFTEST pulse: the rising edge fired a shot (the real assertion); …` + `EXIT:1` — `e2e-launcher-selftest-pulse.log` |
| counterfactual | `SELFTEST=1` | `FAIL: SELFTEST flipped: the placed machine kept 2520 FE, not 0` + `EXIT:1` |
| counterfactual | `SELFTEST=drops` | `FAIL: SELFTEST drops: the payload carries no Items …` + `EXIT:1` |
| counterfactual | `SELFTEST=ore` | `FAIL: SELFTEST ore: …` + `EXIT:1` |
| counterfactual | `SELFTEST=laser` | `FAIL: SELFTEST laser: …` + `EXIT:1` |
| counterfactual | `SELFTEST=item` | `FAIL: SELFTEST item: …` + `EXIT:1` |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour), …` + `EXIT:1` |
| control | `GAME=$CONTROL_GAME` (same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` |
| log audit | `python3 ports/tools/check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=9 ok=9` |

The pulse phase prints (from `e2e-launcher.log`): the machine placed reads `pulse off`; a stick click
leaves it off; a redstone-torch click reads `pulse on` and the cell above the machine is still air; 140
ticks with no signal leave `2080/300000 CF` and `cycle 97/100` untouched; the first rising edge gives
`1040/300000 CF` and one crystal, the falling edge nothing, a second rising edge `0/300000 CF` and two
crystals, the cycle still 97; and the same machine without the toggle stays at `2080/300000 CF` and
`cycle 56/100` across 147 ticks of the same signal. `src/runtime.rs` gained `Signal`, the mode and
`Conversion`/`convert`; `src/support.rs` the toggle click and the two `Conversion` implementations;
`src/lib.rs` is unchanged. Every log names the sha above.

**0.2.7 (2026-11-23, pin `0a875da`)** — slice 6: the beam's **item-entity half**. The Atomic
Reconstructor's `invokeConversionLens` also converts the **dropped items** in the box from the
machine to the block it hit (`new AABB(tile, hit + 1).inflate(0.02).expandTowards(facing)`), as many
of a stack as the buffer pays for, one entity per beam step, its result marked `aa_cnv` — plus the
two `laser/` recipes whose terms only ever match an item (`rotten_flesh` → leather at 20,000 CF,
`quartz` → prismarine shard at 30,000 CF). The rules as the artefact states them are in `notes.md` →
"Slice 6"; the one upstream defect (the box is inverted on `north`/`west`/`down`, so those three
facings converted no item) is recorded under "Upstream defects fixed" there and fixed here.

| Check | Command | Result |
|---|---|---|
| rules (red) | `cargo test --offline` before the implementation | `error[E0425]: cannot find function item_scan_box / items_possible / may_convert` + `cannot find value CONVERTED_MARKER`, 19 errors, exit 101 — `evidence/actuallyadditions/sdk-test-red-item-half.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `6 recipe(s), 11 craftable, 0 blocked, 0 failure(s)`, exit 0; both new `laser/` files `ok … every ingredient and its result resolve (laser)` — `check-recipe-keys.log` |
| content carry | `tools/assemble_content.py` + `tools/stamp_license.py` re-run | the two new `laser/` files are the only bytes that moved (140 files before, 142 after) |
| tests | `cargo test --offline` after `cargo clean -p actuallyadditions` | **50 passed / 0 failed** (20 runtime, 11 reconstructor, 19 glue), `Compiling actuallyadditions v0.2.7` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| package | `cargo horizon-mod build` twice, **lock kept** | **145,399 B** both, `cmp` identical, sha256 `7d35fc805d9e49c05d2cc4e30a1a5f1cc261da0a6d0bf6d3b18b8a5d909bc5e4`, **152 entries with `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log`, `sdk-sha256.txt` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.7 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 145399 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1** (packed lock, tree match, runtime hash, skills gate) |
| in-game | `tools/e2e.sh` (`--offscreen`, launcher build `native-0a875da-7ac0c4c42e48`) | `PASS` + `EXIT:0` — `actuallyadditions-e2e/e2e-launcher.log` |
| counterfactual | `SELFTEST=item` | `FAIL: SELFTEST item: the beam converted the dropped item (the real assertion); …` + `EXIT:1` — `e2e-launcher-selftest-item.log` |
| counterfactual | `SELFTEST=laser` | `FAIL: SELFTEST laser: …` + `EXIT:1` |
| counterfactual | `SELFTEST=1` | `FAIL: SELFTEST flipped: the placed machine kept 2540 FE, not 0` + `EXIT:1` |
| counterfactual | `SELFTEST=ore` | `FAIL: SELFTEST ore: …` + `EXIT:1` |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked …` + `EXIT:1` |
| control | `GAME=$CONTROL_GAME` (same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` |
| log audit | `python3 ports/tools/check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=7 ok=7` |

In game the item half prints (from `e2e-launcher.log`): the dropped item settled at
`[2.5,100.0,20.5]`; after the shot `1 restonia crystal(s), 0 redstone left`; the converted entity's
`Tags` read `["aa_cnv"]`; the differential item two blocks across the beam stayed redstone with the
buffer at `40/300000 CF`; a stack of three gave `1 crystal(s), 2 redstone left`, the leftover
unmarked; a **west**-facing beam converted its item too (the fixed defect); rotten flesh → `1
leather` at 20,000 CF and quartz → `1 shard` at 30,000 CF. The launcher build is
`native-0a875da-7ac0c4c42e48`, exported to `~/.cache/horizon-e2e/0a875da/actuallyadditions/`, and the
leg's first line names the delivered sha256. The 0.2.6 block below is superseded.

**0.2.6 (2026-11-23, pin `0a875da`)** — slice 5: the Atomic Reconstructor (a facing block entity, a
300,000 CF buffer, a lens slot, a 100-tick cycle, a ten-block beam converting the 3×3 plane it hits)
and the three block-reachable `laser/` recipes it fires, the `restonia_crystal` item, the
`c:dusts/redstone` and `c:sands` tags and the machine's own recipe — which closes the chain: the
Crusher's recipe now crafts. `tools/recipe-blockers.json` is empty. The conversion rules as the
artefact states them (buffer 300,000 / shot gate 1,000 / recipe energy on top / distance 10 / cycle
100 / plane 3×3) are in `notes.md` → "Slice 5".

| Check | Command | Result |
|---|---|---|
| pure rules (red) | `cargo test --offline` before the implementation | `error[E0422]: cannot find struct … Reconstructor` + `E0425: … RECONSTRUCTOR_TICKS`, exit 101 — `evidence/actuallyadditions/sdk-test-red-laser.log` |
| content rule (red) | `python3 tools/check_recipe_keys.py` with the 0.2.5 blocker still in place | `FAIL actuallyadditions:crusher: blocked(restonia_crystal_source) is stale — the recipe resolves now`, `6 recipe(s), 9 craftable, 1 blocked, 1 failure(s)`, exit 1 — `check-recipe-keys-red-0.2.6.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `6 recipe(s), 9 craftable, 0 blocked, 0 failure(s)`, exit 0; the three `laser/` files `ok … every ingredient and its result resolve (laser)` — `check-recipe-keys.log` |
| tests | `cargo test --offline` | **47 passed / 0 failed** (20 runtime, 8 reconstructor, 19 glue), `Compiling actuallyadditions v0.2.6` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| package | `cargo horizon-mod build` twice, **lock kept** | **140,841 B** both, `cmp` identical, sha256 `414c0ab9ad5da8795420261ecd04720d5cc030c76d001832d395d2c34693d52b`, **150 entries with `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.6 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, 140,841 bytes, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1** (packed lock, tree match, skills gate) |
| in-game | `tools/e2e.sh` (`--offscreen`) on the launcher build of this package | `PASS` + `EXIT:0` — `actuallyadditions-e2e/e2e-launcher.log` |
| counterfactual | `SELFTEST=laser` | `FAIL: SELFTEST laser: the beam made a crystal (the real assertion); …` + `EXIT:1` — `e2e-launcher-selftest-laser.log` |
| counterfactual | `SELFTEST=1` | `FAIL: SELFTEST flipped: the placed machine kept 2520 FE, not 0` + `EXIT:1` — `e2e-launcher-selftest.log` |
| counterfactual | `SELFTEST=ore` | `FAIL: SELFTEST ore: the ore dropped Black Quartz (the real assertion); …` + `EXIT:1` — `e2e-launcher-selftest-ore.log` |
| counterfactual | `NEGATIVE=1` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour) …` + `EXIT:1` — `e2e-launcher-negative.log` |
| control | `GAME=$CONTROL_GAME` (same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `python3 ports/tools/check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=6 ok=6` |

The launcher build the leg used is `native-0a875da-226ec8d9c3ec` (its `native-mods.json` records
`actuallyadditions 0.2.6`), exported to `~/.cache/horizon-e2e/0a875da/actuallyadditions/`; the leg's
first line names the delivered sha256. The 0.2.5 block below is superseded.

**0.2.5 (2026-11-23, pin `0a875da`)** — slice 4: the Black Quartz Ore, the gem it drops, its loot
table and three recipes, the `c:ores`/`c:gems` tags, the `c:ingots/iron` + `c:rods/wooden` tags and
the Iron Casing's own recipe. The ore's **generation** is `blocked(configured-feature-not-registered)`
at this pin (measured; the same gap silentgems recorded) and the e2e asserts it.

| Check | Command | Result |
|---|---|---|
| generation rule (red) | `cargo test --offline` before the implementation | `error[E0425]: cannot find … black_quartz_ore_generation / is_namespaced / VANILLA_GENERATION_STEPS`, exit 101 — `evidence/actuallyadditions/sdk-test-red-generation.log` |
| content rule (red) | `python3 tools/check_recipe_keys.py --port <pre-slice tree + 3 new recipes>` | 3 failures, exit 1 — `check-recipe-keys-red-0.2.5.log` |
| content rule | `python3 tools/check_recipe_keys.py` | `5 recipe(s), 4 craftable, 1 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys-0.2.5.log` |
| worldgen probe | `place feature` + the content root's bundles | `Can't find element … in registry 'minecraft:worldgen/feature'`; `features.json` a symlink, `placed_features.json` merged, `biome-modifiers.json` carries the data file — `worldgen-probe-0.2.5.md` |
| tests | `cargo test --offline` | **34 passed / 0 failed** (20 runtime, 14 glue), `Compiling actuallyadditions v0.2.5` — `sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| package | `cargo horizon-mod build` twice, **lock kept** | **121,206 B** both, `cmp` identical, sha256 `de43f029…62486`, **130 entries with `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | `actuallyadditions 0.2.5 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`, EXIT 0 — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1** (includes the packed lock) |
| in-game | `tools/e2e.sh` (`--offscreen`) on the launcher-built game | `PASS` + `EXIT:0` — `actuallyadditions-e2e/e2e-launcher.log` |
| counterfactual | `SELFTEST=ore tools/e2e.sh` | `FAIL: SELFTEST ore: the ore dropped Black Quartz (the real assertion); …` + `EXIT:1` — `e2e-launcher-selftest-ore.log` |
| counterfactual | `SELFTEST=1 tools/e2e.sh` | `FAIL: SELFTEST flipped: the placed machine kept 2520 FE, not 0` + `EXIT:1` — `e2e-launcher-selftest.log` |
| counterfactual | `NEGATIVE=1 tools/e2e.sh` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour) …` + `EXIT:1` — `e2e-launcher-negative.log` |
| control | `GAME=$CONTROL_GAME tools/e2e.sh` (same Nightly, no package) | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `python3 ports/tools/check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=5 ok=5` |

The launcher build the leg used is `native-0a875da-5b58559626c6`, exported to
`~/.cache/horizon-e2e/0a875da/actuallyadditions/`. The 0.2.4 block below is superseded; its
`SELFTEST=drops` log moved to `actuallyadditions-e2e/retired-0.2.4/`.

**0.2.5 investigation (2026-11-23, pin `0a875da`)** — historical: the brief's "restonia crystal
growth" was **not in the artefact**; that dispatch stopped **blocked** and produced no package. The
version number went to slice 4 above. The record is in `notes.md` → "0.2.5 investigation #1".

| Check | Command | Result |
|---|---|---|
| artefact audit | `tools/audit_restonia_source.sh` | 499 lines, exit 0: no growth tick, no seed item, no cluster worldgen feature, no cluster recipe; `restonia_crystal` = the Atomic Reconstructor's `#c:dusts/redstone` conversion; `black_quartz` = ore feature + engineer-house loot — `evidence/actuallyadditions/restonia-source-audit.log` |
| recipe keys | `python3 tools/check_recipe_keys.py` | `blocked actuallyadditions:crusher: restonia_crystal_source — actuallyadditions:restonia_crystal`; `2 recipe(s), 1 craftable, 1 blocked, 0 failure(s)`, exit 0 — `check-recipe-keys-blocker-rename.log` |
| tooling | `python3 -m py_compile tools/craft_check.py`; `bash -n tools/e2e.sh` | both clean |
| package unchanged | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1** — `110,156 B`, sha256 `f7767eba…dd1d67`, `package matches the tree`, packed `Cargo.lock`, 103 entries |

No ladder, no build and no in-game leg: nothing in `src/`, `assets/` or `data/` changed. The 0.2.4 block
below remains the current evidence for the delivered package.

**0.2.4 (2026-11-23, pin `0a875da`)** — slice 3: the Iron Casing block, the Basic Coil item and the
`c:cobblestones` item tag, so the Coal Generator's own recipe resolves and crafts. No Rust change
(`src/*.rs` byte-identical to 0.2.3).

| Check | Command | Result |
|---|---|---|
| content rule | `python3 tools/check_recipe_keys.py` | red on the pre-slice `data/` (`coal_generator: unresolved #c:cobblestones, actuallyadditions:iron_casing`, exit 1), green after (`2 recipe(s), 1 craftable, 1 blocked, 0 failure(s)`) — `evidence/actuallyadditions/check-recipe-keys-red.log`, `check-recipe-keys.log` |
| tests | `cargo test --offline` | **31 passed / 0 failed**, `Compiling actuallyadditions v0.2.4` — `evidence/actuallyadditions/sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| package | `cargo horizon-mod build` twice, **lock kept** | **110,156 B** both, `cmp` identical, sha256 `f7767eba…dd1d67`, **103 entries with `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log`, `sdk-sha256.txt` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | EXIT 0 (`actuallyadditions 0.2.4 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`) — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` (a tautology) |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1** (includes the packed lock) |
| in-game | `tools/e2e.sh --offscreen` on the launcher-built game | `PASS` + `EXIT:0` — `evidence/actuallyadditions-e2e/e2e-launcher.log`; the crafting phase's own line is `recipe PASS: …` |
| counterfactual | `NEGATIVE=1 tools/e2e.sh` | `FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour) …` + `EXIT:1` — `e2e-launcher-negative.log` |
| counterfactual | `SELFTEST=1 tools/e2e.sh` | `FAIL: SELFTEST flipped: the placed machine kept 2620 FE, not 0` + `EXIT:1` — `e2e-launcher-selftest.log` |
| counterfactual | `SELFTEST=drops tools/e2e.sh` | `FAIL: SELFTEST drops: the payload carries no Items …` + `EXIT:1` — `e2e-launcher-selftest-drops.log` |
| control | the same script on the same Nightly **without** the package | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `python3 ports/tools/check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=5 ok=5` |

Every log prints the package's sha256 and size it was run against (and `sdk-test.log` the three
source hashes). The launcher build is `native-0a875da-f3eb138168ab`, exported to
`~/.cache/horizon-e2e/0a875da/actuallyadditions/`. The 0.2.3 logs are the ones this block
supersedes; 0.2.2 and 0.2.1 stay under `retired-0.2.2/` and `retired-0.2.1/`.

**0.2.3 (2026-11-23, pin `0a875da`)** — review fixes for `horizon-mods#1557` round 1: the drop
payload is an allowlist (no `Items`), the registry `Cargo.lock` ships, the upstream MIT notice is
verbatim.

| Check | Command | Result |
|---|---|---|
| tests | `cargo test --offline` | **31 passed / 0 failed** (`runtime::` 17, `support::` 14) — `evidence/actuallyadditions/sdk-test.log`; the new rule's red run is `sdk-test-red-payload.log` (30 passed, 1 failed) |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --manifest-path ports/actuallyadditions/Cargo.toml --check` | exit 0 — `sdk-fmt.log` |
| package | `cargo horizon-mod build` twice, **lock kept** | 105,538 B, `cmp` identical, sha256 `e0b1f95a…9600`, **91 entries with `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | EXIT 0 (`actuallyadditions 0.2.3 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`) — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` (a tautology) |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1** (includes the packed lock) |
| in-game | `tools/e2e.sh` on the launcher-built game | `PASS` + `EXIT:0` — `evidence/actuallyadditions-e2e/e2e-launcher.log` |
| counterfactual | `SELFTEST=drops tools/e2e.sh` | `FAIL: SELFTEST drops: the payload carries no Items (the fixed behaviour) …` + `EXIT:1` — `e2e-launcher-selftest-drops.log` |
| counterfactual | `SELFTEST=1 tools/e2e.sh` | `FAIL: SELFTEST flipped: the placed machine kept 2820 FE, not 0` + `EXIT:1` — `e2e-launcher-selftest.log` |
| control | the same script on the same Nightly **without** the package | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `python3 ports/tools/check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=4 ok=4` |

Every log prints the package's sha256 and size it was run against (and `sdk-test.log` the three
source hashes). The launcher build used for the in-game leg is a `native-0a875da-…` build exported
to `~/.cache/horizon-e2e/0a875da/actuallyadditions/`. The 0.2.2 logs are under
`evidence/actuallyadditions-e2e/retired-0.2.2/`.

**0.2.2 (2026-11-21, pin `0a875da`)** — slice 2: a broken machine keeps its saved state.

| Check | Command | Result |
|---|---|---|
| tests | `cargo test --offline` | **30 passed / 0 failed** (`runtime::` 17, `support::` 13) — `evidence/actuallyadditions/sdk-test.log` |
| lints | `cargo clippy --all-targets --offline -- -D warnings` | exit 0, 0 warnings — `sdk-clippy.log` |
| format | `cargo fmt --check` | exit 0 — `sdk-fmt.log` |
| package | `rm -f Cargo.lock && cargo horizon-mod build`, twice | 100,946 B, `cmp` identical, sha256 `483f4e11…e253ad`, **90 entries, no `Cargo.lock`** — `sdk-build.log`, `sdk-build-second.log` |
| check | `cargo horizon-mod check actuallyadditions.hmod` | EXIT 0 (`actuallyadditions 0.2.2 (native-mod, format native-1/0a875da…/e59da90…, for 26.3)`) — `sdk-check.log` |
| fits (pin) | `cargo horizon-mod fits … --build 0a875da` | `0a875da  made for`, EXIT 0 — `sdk-fits.log` (a tautology) |
| fits (different build) | `cargo horizon-mod fits … --build 0b14f8a` | `0b14f8a  fits`, EXIT 0 — `sdk-fits-other.log` |
| gate | `python3 ports/tools/verify-sdk-package.py actuallyadditions` | **1/1** |
| in-game | `tools/e2e.sh` on the launcher-built game | `PASS` + `EXIT:0` — `evidence/actuallyadditions-e2e/e2e-launcher.log` |
| counterfactual | `SELFTEST=1 tools/e2e.sh` | `FAIL: SELFTEST flipped: the placed machine kept 2820 FE, not 0` + `EXIT:1` — `e2e-launcher-selftest.log` |
| control | the same script on the same Nightly **without** the package | `FAIL: expected actuallyadditions:coal_generator at 0,100,0, got 'minecraft:air'` + `EXIT:1` — `e2e-launcher-control.log` |
| log audit | `python3 ports/tools/check-e2e-logs.py actuallyadditions-e2e --strict` | `logs=3 ok=3` |

Every log prints the package's sha256 and size it was run against (and `sdk-test.log` the three
source hashes). The launcher build used for the in-game leg is
`native-0a875da-ec01b0d091ee`, exported to `~/.cache/horizon-e2e/0a875da/actuallyadditions/`.

Historical: the 0.2.1 and 0.2.0 logs are under
`evidence/actuallyadditions/retired-0.2.1/` and `evidence/actuallyadditions-e2e/retired-0.2.1/`;
they were made at `0b14f8a` and describe the same code without slice 2. The 0.1.0 `.hnmod` runs
below remain the record of the retired container.

## 0.1.0 (the retired `.hnmod` bundle) — historical

Validated on Linux with Rust 1.95.0 on 2026-10-30 and again at the campaign pin
`1d63e0a5` on 2026-11-09, against the `.hnmod` container the mod-API merge has since retired. The
paths it names (`compatibility.json`, `tools/horizon.py`, `tools/test_template.py`,
`tools/test_stage.py`) are in `ports/_shared/evidence/actuallyadditions/retired-hnmod-0.1.0/` and
do not exist in this package.

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | Pass |
| `cargo test --workspace --locked --offline` | 15 runtime tests pass |
| `python3 tools/test_template.py` | The bundle compiled in the fixture; AST audit, shared runtime, unchanged bytes and revision refusal passed |
| `python3 tools/test_stage.py` | The pinned Horizon export staged deterministically; the checkout was unchanged |
| `python3 tools/horizon.py check` / `test` | The game checked with 0 warnings; the 15 embedded tests passed |
| `tools/e2e.sh` + `SELFTEST=1` | `PASS` + `EXIT:0`; the flipped assertion `FAIL` + `EXIT:1` |
