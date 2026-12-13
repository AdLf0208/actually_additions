#!/usr/bin/env bash
# Probe (0.2.35): the hopping rig in isolation with raw replies printed — place the
# hopping interface + bound chest, summon a coal item in its column, then read the item
# entities, the info line and the chest over time.
set -uo pipefail
CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
eval "$("$CLONE/ports/tools/launcher-game.sh" env actuallyadditions)"
export GAME CTL CONTROL_GAME RES HORIZON_RES E2E_TMP SOCK GSOCK
SCRATCH=$(mktemp -d /tmp/opencode/aa-probe-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game
export HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data
export XDG_CONFIG_HOME=$SCRATCH/config
export HORIZON_NO_AUDIO=1
mkdir -p "$(dirname "$SOCK")" "$XDG_CONFIG_HOME"
rm -f "$SOCK"
ctl() { "$CTL" --socket "$SOCK" "$@"; }
cd "$SCRATCH" || exit 1
timeout 600 "$CTL" --socket "$SOCK" launch --game "$GAME" --world ProbeWorld --seed 20261105 --creative --headless --wait --resources "$RES"
echo "launch rc=$?"
ctl wait-ready 120 >/dev/null
ctl wait 40 >/dev/null
ctl command "execute in minecraft:overworld run tp @s 32.5 100 -108.5" >/dev/null >/dev/null
ctl wait 20 >/dev/null
ctl command "fill 24 99 -114 38 99 -106 minecraft:stone" >/dev/null
ctl command "fill 24 100 -114 38 102 -106 minecraft:air" >/dev/null
ctl command "setblock 30 100 -110 actuallyadditions:hopping_item_interface"
ctl command "setblock 31 100 -110 minecraft:chest"
ctl wait 400 >/dev/null
echo "== blocks =="
ctl block 30 100 -110
ctl block 31 100 -110
echo "== info before drop =="
ctl chat "/actuallyadditions info 30 100 -110" >/dev/null
ctl wait 20 >/dev/null
ctl messages 5 | jq -r '.chat[]?' | grep -E "Interface at" | head -1
echo "== summon (reply shown) =="
ctl command "summon minecraft:item 30.5 101.5 -109.5 {Item:{id:\"minecraft:coal\",count:3},PickupDelay:32767s}"
ctl wait 4 >/dev/null
echo "== entities item after 4t =="
ctl entities 40 item
echo "== container chest after 4t =="
ctl container 31 100 -110
for i in 1 2 3 4 5 6; do
    ctl chat "/actuallyadditions info 30 100 -110" >/dev/null
    ctl wait 20 >/dev/null
    echo "-- round $i: $(ctl messages 5 | jq -r '.chat[]?' | grep -E "^Hopping Item Interface at" | head -1)"
    echo "   dropped: $(ctl entities 40 item | jq -c '[.entities[] | select(.item.item == "minecraft:coal") | {pos, item}]')"
    echo "   chest: $(ctl container 31 100 -110 | jq -c '.slots')"
done
ctl quit >/dev/null 2>&1 || true
echo "PROBE DONE"
