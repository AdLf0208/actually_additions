#!/usr/bin/env bash
# RED proof for the Farmer slice (0.2.33): the farmer walk/harvest/plant/restored rules are at
# todo!() in src/runtime.rs, so cargo test must fail on them.
# Run through ports/tools/build-slot.sh (compiles forwarded; BUILD_LOCAL unset).
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV=../_shared/evidence/actuallyadditions/repin-11cd443
mkdir -p "$EV"
rm -f Cargo.lock
{
    echo "== cargo test --offline (RED: farmer rules at todo!()) =="
    cargo test --offline 2>&1
    echo "exit=$?"
} >"$EV/sdk-test-red-farmer.log"
grep -E "Compiling actuallyadditions|not yet implemented|test result|^exit=" "$EV/sdk-test-red-farmer.log"
rm -f Cargo.lock
