#!/usr/bin/env bash
# RED proof for the Canola Press slice (0.2.18): the 30-tick/35-FE, starve/idle and
# restored-clamp rules are at todo!() in src/runtime.rs, so cargo test must fail on them.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV=../_shared/evidence/actuallyadditions
rm -f Cargo.lock
{
    echo "== cargo test --offline (RED: canola-press rules at todo!()) =="
    cargo test --offline 2>&1
    echo "exit=$?"
} >"$EV/sdk-test-red-press.log"
grep -E "Compiling actuallyadditions|not yet implemented|test result|^exit=" "$EV/sdk-test-red-press.log"
