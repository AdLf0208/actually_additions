#!/usr/bin/env bash
# The control leg: the same Nightly with NO package installed. Every modded id is absent, so the
# first placed machine reads 'minecraft:air' and the leg ends EXIT:1. This is the differential
# that proves the ids/behaviour come from the delivered package, not the game.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV=../_shared/evidence/actuallyadditions-e2e
CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
eval "$("$CLONE/ports/tools/launcher-game.sh" env actuallyadditions)"
export CTL RES HORIZON_RES E2E_TMP SOCK GSOCK CONTROL_GAME
export GAME="$CONTROL_GAME"
echo "package: $(sha256sum "$CLONE/ports/actuallyadditions/actuallyadditions.hmod" | cut -d' ' -f1) $(stat -c %s "$CLONE/ports/actuallyadditions/actuallyadditions.hmod") bytes" >"$EV/e2e-launcher-control.log"
bash tools/e2e.sh >>"$EV/e2e-launcher-control.log" 2>&1
rc=$?
echo "run-leg: e2e-launcher-control.log exit=$rc"
grep -E '^(PASS|FAIL|EXIT:)' "$EV/e2e-launcher-control.log" | tail -5
exit "$rc"
