#!/usr/bin/env bash
# 0.2.25 package (scoped LOCAL step, BUILD_LOCAL=1: the delivered .hmod must land in this tree
# and check needs the local signed 11cd443 channel; the remote runner has neither). Two builds,
# byte-compared, delivered bytes copied to the port root, then the registry check. Run through
# ports/tools/build-slot.sh. R9: no registry dependency, so no Cargo.lock may travel.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV="$PWD/../_shared/evidence/actuallyadditions/repin-11cd443"
PKG=target/horizon-mod/actuallyadditions.hmod
mkdir -p "$EV"
export HORIZON_SDK_BASE="${HORIZON_SDK_BASE:-/home/adlf/Desktop/all_the_mods_10_rust_rewrite/ports/_shared/sdk/11cd443/channel}"

log() { local name=$1; shift; { echo "== $* =="; "$@" 2>&1; echo "exit=$?"; } >"$EV/$name"; }

rm -f Cargo.lock
log sdk-build-0.2.25.log cargo horizon-mod build
cp "$PKG" "$EV/aa-0.2.25-build1.hmod"
rm -f Cargo.lock
log sdk-build-second-0.2.25.log cargo horizon-mod build
if cmp -s "$EV/aa-0.2.25-build1.hmod" "$PKG"; then
    echo "cmp: the two 0.2.25 builds are byte-identical"
else
    echo "cmp: the two 0.2.25 builds DIFFER"
fi
sha256sum "$PKG" >"$EV/sdk-sha256-0.2.25.txt"
stat -c '%s bytes' "$PKG" >>"$EV/sdk-sha256-0.2.25.txt"
unzip -l "$PKG" | awk '/files$/ {print $2 " entries"}' >>"$EV/sdk-sha256-0.2.25.txt"
unzip -p "$PKG" horizon-mod.toml | grep '^version' >>"$EV/sdk-sha256-0.2.25.txt"
# Deliver the built bytes in the port root, never only under target/.
cp "$PKG" actuallyadditions.hmod
rm -f Cargo.lock

log sdk-check-0.2.25.log cargo horizon-mod check actuallyadditions.hmod
log sdk-entries-0.2.25.log unzip -l actuallyadditions.hmod
rm -f Cargo.lock

echo "=== summary ==="
grep -E "^exit=" "$EV/sdk-build-0.2.25.log" "$EV/sdk-build-second-0.2.25.log" "$EV/sdk-check-0.2.25.log"
cat "$EV/sdk-check-0.2.25.log"
cat "$EV/sdk-sha256-0.2.25.txt"
