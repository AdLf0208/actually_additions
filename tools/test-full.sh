#!/usr/bin/env bash
# Full cargo-test log for diagnosing compile errors (run through build-slot.sh).
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV=../_shared/evidence/actuallyadditions
rm -f Cargo.lock
cargo test --offline >"$EV/press-compile.log" 2>&1
status=$?
grep -n -A18 '^error' "$EV/press-compile.log" | head -120
echo "exit=$status"
exit "$status"
