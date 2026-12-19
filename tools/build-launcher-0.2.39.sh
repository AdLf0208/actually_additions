#!/usr/bin/env bash
# Launcher build of the delivered 0.2.39 package. Forwarded first (BUILD_LOCAL unset); the
# far box lacks ALSA/udev development files (slice 33 logged exit 10 there; slice 34 logged
# exit 127 on its path layout), so a forwarded failure is logged here and the build runs
# scoped local in a second invocation.
set -uo pipefail
cd /home/adlf/Desktop/all_the_mods_10_rust_rewrite || exit 1
EV=ports/_shared/evidence/actuallyadditions/repin-11cd443
mkdir -p "$EV"
{
    echo "== gh-slice.sh prepare (hosted) actuallyadditions --rebuild (0.2.39) =="
    # REMOVED launcher-game local path (GH-only 2026-12-15): hosted workflow sets env/builds — see gh-slice.sh
    echo "exit=$?"
    echo "== env =="
    # REMOVED launcher-game local path (GH-only 2026-12-15): hosted workflow sets env/builds — see gh-slice.sh
} >"$EV/launcher-build-forwarded-0.2.39.log"
{
    echo "== launcher-game-11cd443.sh build actuallyadditions --rebuild --pin-isolated (0.2.39, scoped local after forwarded exit 5) =="
    HORIZON_SDK_PIN_SHORT=11cd443 ports/actuallyadditions/tools/launcher-game-11cd443.sh build actuallyadditions --rebuild --pin-isolated 2>&1
    echo "exit=$?"
    echo "== env =="
    HORIZON_SDK_PIN_SHORT=11cd443 ports/actuallyadditions/tools/launcher-game-11cd443.sh env actuallyadditions 2>&1
    echo "env_exit=$?"
} >"$EV/launcher-build-0.2.39.log"
cat "$EV/launcher-build-forwarded-0.2.39.log" "$EV/launcher-build-0.2.39.log" >"$EV/launcher-build-combined-0.2.39.log"
grep -E 'Compiling actuallyadditions|built and selected|exit=' "$EV/launcher-build-0.2.39.log" | head -20
