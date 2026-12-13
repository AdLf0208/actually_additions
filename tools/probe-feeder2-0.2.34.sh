#!/usr/bin/env bash
# Probe (0.2.34): the feeder rig in isolation with raw replies printed — summon a named
# hurt cow, read its InLove/health several ways, feed it through the feeder, re-read.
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
timeout 600 "$CTL" --socket "$SOCK" launch --game "$GAME" --world ProbeWorld --seed 20261105 --creative --offscreen --wait --resources "$RES"
echo "launch rc=$?"
ctl wait-ready 120 >/dev/null
ctl wait 40 >/dev/null
ctl tp 0.5 101 3.5 >/dev/null
ctl wait 20 >/dev/null
ctl command "fill -8 99 -106 16 99 -94 minecraft:stone" >/dev/null
ctl command "fill -8 100 -106 16 102 -94 minecraft:air" >/dev/null
ctl command "setblock 0 100 -100 actuallyadditions:feeder"
ctl wait 12 >/dev/null
echo "== summon =="
ctl command "summon minecraft:cow 2.5 100 -99.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b,Health:4.0f,CustomName:'\"FeedA\"'}"
ctl command "summon minecraft:cow -1.5 100 -100.5 {NoAI:1b,Silent:1b,PersistenceRequired:1b,Health:4.0f,CustomName:'\"FeedB\"'}"
ctl wait 20 >/dev/null
echo "== entities =="
ctl entities 40 cow
echo "== data get whole by name =="
ctl command "data get entity @e[type=minecraft:cow,name=FeedA,limit=1]"
echo "== data get whole by position A =="
ctl command "data get entity @e[type=minecraft:cow,x=2,y=100,z=-100,distance=1.5,limit=1]"
echo "== data get InLove field by position A =="
ctl command "data get entity @e[type=minecraft:cow,x=2,y=100,z=-100,distance=1.5,limit=1] InLove"
echo "== data get whole by position B =="
ctl command "data get entity @e[type=minecraft:cow,x=-2,y=100,z=-101,distance=1.5,limit=1]"
echo "== feed wheat x4 =="
ctl command "execute in minecraft:overworld run tp @s 0.5 100 -102.5" >/dev/null
ctl wait 6 >/dev/null
ctl command "item replace entity @s hotbar.0 with minecraft:wheat 1"
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl look-at-block 0 100 -100 up >/dev/null
ctl interact 0 100 -100
ctl wait 10 >/dev/null
ctl chat "/actuallyadditions info 0 100 -100"
ctl wait 20 >/dev/null
for i in 1 2 3 4 5 6 7 8 9 10; do
    ctl chat "/actuallyadditions info 0 100 -100" >/dev/null
    ctl wait 20 >/dev/null
    ctl messages 5 | jq -r '.chat[]?' | grep -E "^Feeder at" | head -1
done
echo "== after: data get whole by position A =="
ctl command "data get entity @e[type=minecraft:cow,x=2,y=100,z=-100,distance=1.5,limit=1]"
echo "== after: data get whole by position B =="
ctl command "data get entity @e[type=minecraft:cow,x=-2,y=100,z=-101,distance=1.5,limit=1]"
echo "== after: entities =="
ctl entities 40 cow
ctl quit >/dev/null 2>&1 || true
echo "PROBE DONE"
