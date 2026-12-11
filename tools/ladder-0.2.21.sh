#!/usr/bin/env bash
# 0.2.21 SDK ladder at pin 11cd443: tests, lints, format, content rule, two cmp-identical
# builds, check and fits. Run through ports/tools/build-slot.sh (compiles forwarded remotely).
# Logs land in the repin-11cd443 evidence dir the slice gate reads.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV="$PWD/../_shared/evidence/actuallyadditions/repin-11cd443"
PIN=11cd4438f756aa5ed1fb90802dfde0cf7a9e38be
OTHER=0b14f8acfd97fa2c750e42795249dcc981178ca4
PKG=target/horizon-mod/actuallyadditions.hmod
mkdir -p "$EV"

log() { local name=$1; shift; { echo "== $* =="; "$@" 2>&1; echo "exit=$?"; } >"$EV/$name"; }

cargo clean -p actuallyadditions >/dev/null 2>&1 || true
rm -f Cargo.lock
log sdk-test.log cargo test --offline
rm -f Cargo.lock
log sdk-clippy.log cargo clippy --all-targets --offline -- -D warnings
rm -f Cargo.lock
log sdk-fmt.log cargo fmt --check
log check-recipe-keys.log python3 tools/check_recipe_keys.py

# R9: no registry dependency, so no Cargo.lock may travel with the package.
rm -f Cargo.lock
log sdk-build.log cargo horizon-mod build
cp "$PKG" "$EV/aa-0.2.21-build1.hmod"
rm -f Cargo.lock
log sdk-build-second.log cargo horizon-mod build
if cmp -s "$EV/aa-0.2.21-build1.hmod" "$PKG"; then
    echo "cmp: the two 0.2.21 builds are byte-identical"
else
    echo "cmp: the two 0.2.21 builds DIFFER"
fi
sha256sum "$PKG" >"$EV/sdk-sha256.txt"
stat -c '%s bytes' "$PKG" >>"$EV/sdk-sha256.txt"
unzip -l "$PKG" | awk '/files$/ {print $2 " entries"}' >>"$EV/sdk-sha256.txt"
unzip -p "$PKG" horizon-mod.toml | grep '^version' >>"$EV/sdk-sha256.txt"
# Deliver the built bytes in the port root, never only under target/.
cp "$PKG" actuallyadditions.hmod

log sdk-check.log cargo horizon-mod check actuallyadditions.hmod
# fits at the pin runs locally after this ladder (tools/fits-local-0.2.21.sh): the remote
# runner has no signed 11cd443 SDK channel (its release answers 404), while the local
# HORIZON_SDK_BASE channel does. A fits against the older 0b14f8a build is not run: the
# pin's delta from it removes items this package now uses (`Tags::name`), so it cannot fit.
log sdk-entries.log unzip -l actuallyadditions.hmod
rm -f Cargo.lock

echo "=== summary ==="
grep -E "Compiling actuallyadditions|test result|^exit=" "$EV/sdk-test.log"
grep -E "^exit=" "$EV/sdk-clippy.log" "$EV/sdk-fmt.log" "$EV/check-recipe-keys.log" \
    "$EV/sdk-build.log" "$EV/sdk-build-second.log" "$EV/sdk-check.log"
cat "$EV/sdk-sha256.txt"
