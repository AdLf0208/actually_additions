#!/usr/bin/env bash
# Probe 2 (0.2.35): replicate the e2e item-interface phase neighborhood (all four rigs,
# the feeds in e2e order) then the hopping summon with raw reads.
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
ctl command "execute in minecraft:overworld run tp @s 0.5 100 3.5" >/dev/null
ctl wait 20 >/dev/null
IIZ=-110
ctl command "fill -4 99 $((IIZ - 4)) 36 99 $((IIZ + 4)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((IIZ - 4)) 36 102 $((IIZ + 4)) minecraft:air" >/dev/null
ctl command "setblock 0 100 $IIZ actuallyadditions:item_interface" >/dev/null
ctl command "setblock 1 100 $IIZ minecraft:chest" >/dev/null
ctl command "setblock 10 100 $IIZ actuallyadditions:item_interface" >/dev/null
ctl command "setblock 19 100 $IIZ minecraft:chest" >/dev/null
ctl command "setblock 20 100 $IIZ actuallyadditions:item_interface" >/dev/null
ctl command "setblock 21 100 $IIZ minecraft:chest" >/dev/null
ctl command "setblock 30 100 $IIZ actuallyadditions:hopping_item_interface" >/dev/null
ctl command "setblock 31 100 $IIZ minecraft:chest" >/dev/null
ctl wait 12 >/dev/null
feed() {
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(( $3 - 2 )).5" >/dev/null
    ctl wait 6 >/dev/null
    ctl command "item replace entity @s hotbar.0 with $4 ${5:-1}" >/dev/null
    ctl wait 4 >/dev/null
    ctl select 1 >/dev/null
    ctl wait 3 >/dev/null
    ctl look-at-block "$1" "$2" "$3" up >/dev/null
    ctl wait 2 >/dev/null
    ctl interact "$1" "$2" "$3" >/dev/null 2>&1 || true
    ctl wait 4 >/dev/null
}
ctl container 1 100 $IIZ minecraft:coal 2 >/dev/null
ctl wait 6 >/dev/null
feed 0 100 $IIZ minecraft:coal 4
ctl wait 40 >/dev/null
echo "== bound chest: $(ctl container 1 100 $IIZ | jq -c '.slots[0:3]') =="
feed 10 100 $IIZ minecraft:coal 4
ctl wait 40 >/dev/null
feed 20 100 $IIZ minecraft:coal 4
ctl wait 40 >/dev/null
echo "== hopping rig before summon: block=$(ctl block 30 100 $IIZ) chest=$(ctl container 31 100 $IIZ | jq -c '.slots[0:3]') =="
ctl chat "/actuallyadditions info 30 100 $IIZ" >/dev/null
ctl wait 20 >/dev/null
ctl messages 5 | jq -r '.chat[]?' | grep -E "Interface at" | head -3
ctl command "execute in minecraft:overworld run tp @s 32.5 100 -107.5" >/dev/null
ctl wait 6 >/dev/null
echo "== summon reply =="
ctl command "summon minecraft:item 30.5 101.5 -109.5 {Item:{id:\"minecraft:coal\",count:3},PickupDelay:32767s}"
ctl wait 4 >/dev/null
echo "== entities after 4t =="
ctl entities 40 item | jq -c '.entities[] | select(.item.item == "minecraft:coal") | {pos, item, distance}'
echo "== chest after 4t: $(ctl container 31 100 $IIZ | jq -c '.slots[0:3]') =="
for i in 1 2 3; do
    ctl wait 20 >/dev/null
    ctl chat "/actuallyadditions info 30 100 $IIZ" >/dev/null
    ctl wait 10 >/dev/null
    echo "-- round $i: $(ctl messages 5 | jq -r '.chat[]?' | grep -E "^Hopping Item Interface at" | head -1) | chest $(ctl container 31 100 $IIZ | jq -c '.slots[0]') | dropped $(ctl entities 40 item | jq -c '[.entities[] | select(.item.item == "minecraft:coal") | .pos]')"
done
ctl quit >/dev/null 2>&1 || true
echo "PROBE DONE"
