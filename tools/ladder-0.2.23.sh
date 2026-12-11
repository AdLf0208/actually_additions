#!/usr/bin/env bash
# 0.2.23 SDK ladder (compiles forwarded; BUILD_LOCAL unset): tests, lints, format check and the
# content rule. Run through ports/tools/build-slot.sh. Logs land in the repin-11cd443 evidence
# dir the slice gate reads. Package/check/fits/launcher/e2e are scoped local steps in their own
# scripts (tools/package-0.2.23.sh, tools/fits-local-0.2.23.sh), as in slice 20 (0.2.22).
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV="$PWD/../_shared/evidence/actuallyadditions/repin-11cd443"
mkdir -p "$EV"

log() { local name=$1; shift; { echo "== $* =="; "$@" 2>&1; echo "exit=$?"; } >"$EV/$name"; }

cargo clean -p actuallyadditions >/dev/null 2>&1 || true
rm -f Cargo.lock
log sdk-test-0.2.23.log cargo test --offline
rm -f Cargo.lock
log sdk-clippy-0.2.23.log cargo clippy --all-targets --offline -- -D warnings
rm -f Cargo.lock
log sdk-fmt-0.2.23.log cargo fmt --check
log check-recipe-keys-0.2.23.log python3 tools/check_recipe_keys.py

echo "=== summary ==="
grep -E "Compiling actuallyadditions|test result|^exit=|warning" "$EV/sdk-test-0.2.23.log" | head -n 10
grep -E "^exit=" "$EV/sdk-clippy-0.2.23.log" "$EV/sdk-fmt-0.2.23.log" "$EV/check-recipe-keys-0.2.23.log"
