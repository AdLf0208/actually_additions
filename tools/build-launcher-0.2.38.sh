#!/usr/bin/env bash
# Launcher build of the delivered 0.2.38 package. Forwarded first (BUILD_LOCAL unset); the
# far box lacks ALSA/udev development files (slice 33 logged exit 10 there; slice 34 logged
# exit 127 on its path layout), so a forwarded failure is logged here and the build runs
# scoped local in a second invocation.
set -uo pipefail
cd /home/adlf/Desktop/all_the_mods_10_rust_rewrite || exit 1
EV=ports/_shared/evidence/actuallyadditions/repin-11cd443
mkdir -p "$EV"
{
    echo "== gh-slice.sh prepare (hosted) actuallyadditions --rebuild (0.2.38) =="
    # REMOVED launcher-game local path (GH-only 2026-12-15): hosted workflow sets env/builds — see gh-slice.sh
    echo "exit=$?"
    echo "== env =="
    # REMOVED launcher-game local path (GH-only 2026-12-15): hosted workflow sets env/builds — see gh-slice.sh
} >"$EV/launcher-build-0.2.38.log"
grep -E 'Compiling actuallyadditions|built and selected|exit=' "$EV/launcher-build-0.2.38.log" | head -20
