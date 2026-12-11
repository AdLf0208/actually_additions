#!/usr/bin/env bash
# One-shot diagnostic: is the pressing recipe table decoded and does a canola click match it?
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
eval "$("$CLONE/ports/tools/launcher-game.sh" env actuallyadditions)"
export GAME CTL CONTROL_GAME RES HORIZON_RES E2E_TMP SOCK GSOCK
SCRATCH=$(mktemp -d "$E2E_TMP/aa-press-probe.XXXXXX")
export HORIZON_HOME=$SCRATCH/game XDG_DATA_HOME=$SCRATCH/data XDG_CONFIG_HOME=$SCRATCH/config HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"
ctl() { "$CTL" --socket "$SOCK" "$@"; }
echo "== launch =="
ctl launch --game "$GAME" --world AAProbe --seed 20261105 --creative --offscreen --wait --resources "$RES" 2>&1 | tail -3
ctl wait 10 >/dev/null
ctl command "fill -10 99 -10 10 99 10 minecraft:stone" >/dev/null
ctl wait 6
ctl command "fill -2 100 -5 8 100 -5 minecraft:air" >/dev/null
ctl command "setblock 0 100 -3 actuallyadditions:canola_press" >/dev/null
ctl wait 12
ctl command "tp @s 0.5 100 -5.5" >/dev/null
ctl wait 4
echo "== give =="
ctl give actuallyadditions:canola 1 2>&1 | tail -2
ctl wait 4
echo "== inventory =="
ctl inventory 2>&1 | head -5
ctl select 1 >/dev/null
ctl wait 2
echo "== look =="
ctl look-at-block 0 100 -3 up 2>&1 | tail -2
ctl wait 2
echo "== interact =="
ctl interact 0 100 -3 2>&1 | tail -3
ctl wait 8
echo "== messages =="
ctl messages 20 | jq -c '.'
echo "== info =="
ctl chat "/actuallyadditions info 0 100 -3" >/dev/null
ctl wait 8
ctl messages 20 | jq -r '.chat[]' | grep -E 'Canola Press|No Actually' | head -1
echo "== logs =="
ctl logs --lines 200 2>&1 | grep -iE 'pressing|canola|recipe serializer|unknown fluid|error|warn' | tail -30
ctl quit >/dev/null 2>&1 || true
