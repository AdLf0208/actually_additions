#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
cargo fmt
cargo fmt --check 2>&1 | head -30
exit "${PIPESTATUS[0]}"
