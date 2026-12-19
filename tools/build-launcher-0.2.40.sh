#!/usr/bin/env bash
# Launcher build of the delivered 0.2.40 package at pin 7ec3f5b.
# Released launcher 0.2.110 PRIMARY (calls-tolerant); forwarded first via
# build-slot (BUILD_LOCAL unset). The pin-built override is used ONLY on a
# fresh logged refusal (exit 10) of this exact leg.
set -uo pipefail
cd "$(dirname "$0")/../../.." || exit 1
EV=ports/_shared/evidence/actuallyadditions
mkdir -p "$EV"
{
    echo "== forwarded first: build-slot run --step build -- launcher-game.sh build (released 0.2.110) =="
    ports/tools/build-slot.sh run --job launcher40-actuallyadditions --port ports/actuallyadditions \
        --step build -- bash -c '/home/adlf/Desktop/all_the_mods_10_rust_rewrite/ports/tools/launcher-game.sh build actuallyadditions --rebuild; echo LAUNCHER_BUILD_EXIT:$?'
    echo "forwarded_exit=$?"
    echo "== env =="
    ports/tools/launcher-game.sh env actuallyadditions 2>&1
} >"$EV/launcher-build-forwarded-0.2.40.log" 2>&1
cat "$EV/launcher-build-forwarded-0.2.40.log"
