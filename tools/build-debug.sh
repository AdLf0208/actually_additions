#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
rm -f Cargo.lock
cargo test --offline 2>&1 | grep -A 14 -E '^error|^warning' | head -120
exit 0
