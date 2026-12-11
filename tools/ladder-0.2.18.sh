#!/usr/bin/env bash
# 0.2.18 SDK ladder: rules, lints, content rule, two cmp-identical builds, check and both fits.
# Run through ports/tools/build-slot.sh (cargo steps are forwarded to AdLf-PC, no BUILD_LOCAL=1).
# The SDK writes target/horizon-mod/actuallyadditions.hmod; the delivered copy is the port root's.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV=../_shared/evidence/actuallyadditions
PIN=0a875da91dbb0fdcb7ba8c42c11341aa229af51a
OTHER=0b14f8acfd97fa2c750e42795249dcc981178ca4
PKG=target/horizon-mod/actuallyadditions.hmod

log() { local name=$1; shift; { echo "== $* =="; "$@" 2>&1; echo "exit=$?"; } >"$EV/$name"; }

cargo clean -p actuallyadditions >/dev/null 2>&1 || true
rm -f Cargo.lock
log sdk-test-pre.log cargo test --offline
rm -f Cargo.lock
log sdk-clippy.log cargo clippy --all-targets --offline -- -D warnings
rm -f Cargo.lock
log sdk-fmt.log cargo fmt --check
log check-recipe-keys.log python3 tools/check_recipe_keys.py

# R9: no registry dependency, so no Cargo.lock may travel with the package.
rm -f Cargo.lock
log sdk-build.log cargo horizon-mod build
cp "$PKG" "$EV/aa-0.2.18-build1.hmod"
rm -f Cargo.lock
log sdk-build-second.log cargo horizon-mod build
if cmp -s "$EV/aa-0.2.18-build1.hmod" "$PKG"; then
    echo "cmp: the two 0.2.18 builds are byte-identical"
else
    echo "cmp: the two 0.2.18 builds DIFFER"
fi
sha256sum "$PKG" >"$EV/sdk-sha256.txt"
stat -c '%s bytes' "$PKG" >>"$EV/sdk-sha256.txt"
unzip -l "$PKG" | awk '/files$/ {print $2 " entries"}' >>"$EV/sdk-sha256.txt"
unzip -p "$PKG" horizon-mod.toml | grep '^version' >>"$EV/sdk-sha256.txt"
# Deliver the built bytes in the port root, never only under target/.
cp "$PKG" actuallyadditions.hmod

log sdk-check.log cargo horizon-mod check actuallyadditions.hmod
log sdk-fits.log cargo horizon-mod fits actuallyadditions.hmod --build "$PIN"
log sdk-fits-other.log cargo horizon-mod fits actuallyadditions.hmod --build "$OTHER"
log sdk-entries.log unzip -l actuallyadditions.hmod

# The final test log is regenerated from the delivered tree, after both builds and all doc edits.
cargo clean -p actuallyadditions >/dev/null 2>&1 || true
rm -f Cargo.lock
log sdk-test.log cargo test --offline

echo "=== summary ==="
grep -E "Compiling actuallyadditions|test result|^exit=" "$EV/sdk-test.log"
grep -E "^exit=" "$EV/sdk-clippy.log" "$EV/sdk-fmt.log" "$EV/check-recipe-keys.log" \
    "$EV/sdk-build.log" "$EV/sdk-build-second.log" "$EV/sdk-check.log" "$EV/sdk-fits.log" \
    "$EV/sdk-fits-other.log"
cat "$EV/sdk-sha256.txt"
