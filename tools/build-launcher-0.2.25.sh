#!/usr/bin/env bash
# Launcher build of the delivered 0.2.25 package. Runs in a LOCAL slot: the far box lacks
# libxkbcommon-x11.so.0, so the game itself cannot launch there.
set -uo pipefail
cd /home/adlf/Desktop/all_the_mods_10_rust_rewrite || exit 1
EV=ports/_shared/evidence/actuallyadditions/repin-11cd443
mkdir -p "$EV"
{
    echo "== gh-slice.sh prepare (hosted) actuallyadditions --rebuild (0.2.25) =="
    # REMOVED launcher-game local path (GH-only 2026-12-15): hosted workflow sets env/builds — see gh-slice.sh
    echo "exit=$?"
    echo "== env =="
    # REMOVED launcher-game local path (GH-only 2026-12-15): hosted workflow sets env/builds — see gh-slice.sh
} >"$EV/launcher-build-0.2.25.log"
grep -E 'Compiling actuallyadditions|built and selected|native-mods.json|actuallyadditions 0\.2\.24|^exit=' "$EV/launcher-build-0.2.25.log" | head -20
