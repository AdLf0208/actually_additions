#!/usr/bin/env bash
# RED proof for the Ranged Collector slice (0.2.30): the collector tick/filter/box/delay/
# restored rules are at todo!() in src/runtime.rs, so cargo test must fail on them.
# Run through ports/tools/build-slot.sh (compiles forwarded; BUILD_LOCAL unset).
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV=../_shared/evidence/actuallyadditions/repin-11cd443
mkdir -p "$EV"
rm -f Cargo.lock
{
    echo "== cargo test --offline (RED: ranged collector rules at todo!()) =="
    cargo test --offline 2>&1
    echo "exit=$?"
} >"$EV/sdk-test-red-rangedcollector.log"
grep -E "Compiling actuallyadditions|not yet implemented|test result|^exit=" "$EV/sdk-test-red-rangedcollector.log"
rm -f Cargo.lock
