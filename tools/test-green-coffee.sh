#!/usr/bin/env bash
# GREEN cargo-test check for the Coffee Machine slice (run through build-slot.sh).
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
rm -f Cargo.lock
cargo test --offline 2>&1 | grep -E "Compiling actuallyadditions|test result|coffee|^error" | tail -25
exit "${PIPESTATUS[0]}"
