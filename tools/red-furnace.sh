#!/usr/bin/env bash
# RED proof for the Powered Furnace slice (0.2.17): the two smelt-track/FE rules and the
# restored-state clamp are at todo!() in src/runtime.rs, so cargo test must fail on them.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV=../_shared/evidence/actuallyadditions
rm -f Cargo.lock
{
    echo "== cargo test --offline (RED: powered-furnace rules at todo!()) =="
    cargo test --offline 2>&1
    echo "exit=$?"
} >"$EV/sdk-test-red-furnace.log"
grep -E "Compiling actuallyadditions|not yet implemented|test result|^exit=" "$EV/sdk-test-red-furnace.log"
