#!/usr/bin/env bash
# RED proof for the Oil Generator slice (0.2.24): the liquid-fuel rate, the generator tick and
# the restored clamp are at todo!() in src/runtime.rs, so cargo test must fail on them.
# Run through ports/tools/build-slot.sh (compiles forwarded; BUILD_LOCAL unset).
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV=../_shared/evidence/actuallyadditions/repin-11cd443
mkdir -p "$EV"
rm -f Cargo.lock
{
    echo "== cargo test --offline (RED: oil-generator rules at todo!()) =="
    cargo test --offline 2>&1
    echo "exit=$?"
} >"$EV/sdk-test-red-oil.log"
grep -E "Compiling actuallyadditions|not yet implemented|test result|^exit=" "$EV/sdk-test-red-oil.log"
rm -f Cargo.lock
