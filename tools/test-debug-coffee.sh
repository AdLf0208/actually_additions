#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
rm -f Cargo.lock
cargo test --offline runtime::tests::coffee 2>&1 | tail -30
cargo test --offline runtime::tests::a_restored_coffee 2>&1 | tail -30
exit 0
