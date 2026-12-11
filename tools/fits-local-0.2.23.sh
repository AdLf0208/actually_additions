#!/usr/bin/env bash
# fits at the pin, run locally in a slot lease (BUILD_LOCAL=1): the remote runner has no signed
# 11cd443 SDK channel (its release answers 404), while the local HORIZON_SDK_BASE channel below
# is the cached signed SDK. Not a compile step.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
EV="$PWD/../_shared/evidence/actuallyadditions/repin-11cd443"
PIN=11cd4438f756aa5ed1fb90802dfde0cf7a9e38be
export HORIZON_SDK_BASE="${HORIZON_SDK_BASE:-/home/adlf/Desktop/all_the_mods_10_rust_rewrite/ports/_shared/sdk/11cd443/channel}"
{
    echo "== cargo horizon-mod fits actuallyadditions.hmod --build $PIN (local, HORIZON_SDK_BASE=$HORIZON_SDK_BASE) =="
    cargo horizon-mod fits actuallyadditions.hmod --build "$PIN" 2>&1
    echo "exit=$?"
} >"$EV/sdk-fits-0.2.23.log"
cat "$EV/sdk-fits-0.2.23.log"
