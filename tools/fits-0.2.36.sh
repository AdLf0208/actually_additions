#!/usr/bin/env bash
# fits at the pin, forwarded first (BUILD_LOCAL unset); scoped local only after a logged
# forwarded failure (the far box may lack the signed 11cd443 SDK channel).
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV="$PWD/../_shared/evidence/actuallyadditions/repin-11cd443"
PIN=11cd4438f756aa5ed1fb90802dfde0cf7a9e38be
export HORIZON_SDK_BASE="${HORIZON_SDK_BASE:-/home/adlf/Desktop/all_the_mods_10_rust_rewrite/ports/_shared/sdk/11cd443/channel}"
{
    echo "== cargo horizon-mod fits actuallyadditions.hmod --build $PIN (HORIZON_SDK_BASE=$HORIZON_SDK_BASE) =="
    cargo horizon-mod fits actuallyadditions.hmod --build "$PIN" 2>&1
    echo "exit=$?"
} >"$EV/sdk-fits-0.2.36.log"
cat "$EV/sdk-fits-0.2.36.log"
