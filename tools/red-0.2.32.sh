#!/usr/bin/env bash
# RED proof for the Automatic Precision Dropper slice (0.2.32): the dropper cycle /
# pulse-edge / first-filled / restored rules are at todo!() in src/runtime.rs, so
# cargo test must fail on them.
# Run through ports/tools/build-slot.sh (compiles forwarded; BUILD_LOCAL unset).
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV=../_shared/evidence/actuallyadditions/repin-11cd443
mkdir -p "$EV"
rm -f Cargo.lock
{
    echo "== cargo test --offline (RED: dropper rules at todo!()) =="
    cargo test --offline 2>&1
    echo "exit=$?"
} >"$EV/sdk-test-red-dropper.log"
grep -E "Compiling actuallyadditions|not yet implemented|test result|^exit=" "$EV/sdk-test-red-dropper.log"
rm -f Cargo.lock
