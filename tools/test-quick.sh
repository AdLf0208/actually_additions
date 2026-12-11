#!/usr/bin/env bash
# Quick cargo-test check used while implementing a slice (run through build-slot.sh).
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
rm -f Cargo.lock
cargo test --offline 2>&1 | grep -E "Compiling actuallyadditions|test result|canola|^error" | tail -20
exit "${PIPESTATUS[0]}"
