#!/usr/bin/env bash
# Probe (0.2.34): replicate the coffee-ingredient feed sequence against the launcher game
# with a timeout on every ctl call, to find which call hangs. Run inside a build slot.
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
ctl() { echo "+ ctl $*"; timeout 180 "$CTL" --socket "$SOCK" "$@"; echo "rc=$?"; }
cd "$SCRATCH" || exit 1
echo "+ launch"
timeout 600 "$CTL" --socket "$SOCK" launch --game "$GAME" --world ProbeWorld --seed 20261105 --creative --offscreen --wait --resources "$RES"
echo "launch rc=$?"
ctl wait-ready 120
ctl wait 40
ctl tp 0.5 101 3.5
ctl wait 20
ctl command "fill -8 99 -8 24 99 24 minecraft:stone"
ctl command "fill -8 100 -8 24 110 24 minecraft:air"
ctl tp 0.5 100 3.5
ctl wait 20
ctl command "fill -2 99 -23 8 99 -19 minecraft:stone"
ctl command "setblock 0 100 -20 actuallyadditions:coffee_machine"
ctl command "setblock 1 100 -20 minecraft:redstone_block"
ctl wait 12
ctl chat "/actuallyadditions charge 0 100 -20 75000"
ctl wait 20
ctl chat "/actuallyadditions fill 0 100 -20 minecraft:water 1000"
ctl wait 20
ctl command "execute in minecraft:overworld run tp @s 0.5 100 -22.5"
ctl wait 6
ctl command "item replace entity @s hotbar.0 with actuallyadditions:coffee_beans 18"
ctl wait 4
ctl select 1
ctl look-at-block 0 100 -20 up
ctl interact 0 100 -20
echo "beans interact done"
ctl wait 10
ctl command "execute in minecraft:overworld run tp @s 0.5 100 -22.5"
ctl command "item replace entity @s hotbar.0 with actuallyadditions:empty_cup 1"
ctl wait 4
ctl select 1
ctl look-at-block 0 100 -20 up
ctl interact 0 100 -20
echo "cup interact done"
ctl wait 10
ctl wait 200
echo "wait200 done"
ctl chat "/actuallyadditions info 0 100 -20"
ctl wait 20
ctl messages 20
ctl quit
echo "PROBE DONE"
