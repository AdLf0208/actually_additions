#!/usr/bin/env bash
# Run one 0.2.40 e2e leg through the launcher-built game and record its log.
# Usage: bash tools/run-leg-0.2.40.sh <log-name> [extra env, e.g. SELFTEST=phantomplacer]
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV=../_shared/evidence/actuallyadditions-e2e
log=$1
shift
CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
eval "$("$CLONE/ports/tools/launcher-game.sh" env actuallyadditions)"
export GAME CTL CONTROL_GAME RES HORIZON_RES E2E_TMP SOCK GSOCK CLONE
echo "package: $(sha256sum "$CLONE/ports/actuallyadditions/actuallyadditions.hmod" | cut -d' ' -f1) $(stat -c %s "$CLONE/ports/actuallyadditions/actuallyadditions.hmod") bytes" >"$EV/$log"
env "$@" bash tools/e2e.sh >>"$EV/$log" 2>&1
rc=$?
echo "run-leg: $log exit=$rc"
grep -E '^(PASS|FAIL|EXIT:)' "$EV/$log" | tail -5
exit "$rc"
