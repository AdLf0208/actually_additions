#!/usr/bin/env bash
# Launcher build of the delivered 0.2.31 package. Runs in a LOCAL slot: the far box lacks
# libxkbcommon-x11.so.0, so the game itself cannot launch there.
set -uo pipefail
cd /home/adlf/Desktop/all_the_mods_10_rust_rewrite || exit 1
EV=ports/_shared/evidence/actuallyadditions/repin-11cd443
mkdir -p "$EV"
{
    echo "== launcher-game.sh build actuallyadditions --rebuild (0.2.31) =="
    ports/tools/launcher-game.sh build actuallyadditions --rebuild 2>&1
    echo "exit=$?"
    echo "== env =="
    ports/tools/launcher-game.sh env actuallyadditions 2>&1
} >"$EV/launcher-build-0.2.31.log"
grep -E 'Compiling actuallyadditions|built and selected|native-mods.json|actuallyadditions 0\.2\.24|^exit=' "$EV/launcher-build-0.2.31.log" | head -20
