#!/usr/bin/env bash
# Probe: does the connector store on a Fluid Placer + pass to a Phantom Liquiface
# bind, and does the tick share the adjacent collector's water into the bound tank?
# No set -e: every step echoes its marker so the death point in the e2e leg shows.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
eval "$("$CLONE/ports/tools/launcher-game.sh" env actuallyadditions)"
export GAME CTL CONTROL_GAME RES HORIZON_RES E2E_TMP SOCK GSOCK
SOCK=/tmp/opencode/aa-liquiface-probe.sock
SCRATCH=$(mktemp -d /tmp/opencode/aa-liquiface-probe-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data XDG_CONFIG_HOME=$SCRATCH/config HORIZON_NO_AUDIO=1
mkdir -p "$XDG_CONFIG_HOME"
rm -f "$SOCK"
ctl() { "$CTL" --socket "$SOCK" "$@"; }
centre() { awk -v v="$1" 'BEGIN { printf "%.1f", v + 0.5 }'; }
say() { ctl chat "/$1" >/dev/null; }
info() {
    say "actuallyadditions info $1 $2 $3"
    ctl wait 10 >/dev/null
    ctl messages 20 | jq -r '.chat[]?' | grep -E "at $1,$2,$3:" | head -1
}
cd "$SCRATCH" || exit 1
echo "STEP launch"
"$CTL" --socket "$SOCK" launch --game "$GAME" --world AAProbe --seed 20261105 --creative --offscreen --wait --resources "$RES" >/dev/null
ctl wait-ready 120 >/dev/null
ctl tp 0.5 101 3.5 >/dev/null
ctl command "fill -8 99 -145 50 99 10 minecraft:stone" >/dev/null
ctl command "fill -8 100 -145 50 105 10 minecraft:air" >/dev/null
ctl command "kill @e[type=!player]" >/dev/null
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 20 >/dev/null
echo "STEP rig"
ctl command "setblock 0 100 -138 actuallyadditions:fluid_collector[facing=east]" >/dev/null
ctl command "setblock 1 100 -138 minecraft:water" >/dev/null
ctl command "setblock 1 100 -139 minecraft:stone" >/dev/null
ctl command "setblock 1 100 -137 minecraft:stone" >/dev/null
ctl command "setblock 4 100 -138 actuallyadditions:fluid_placer[facing=east]" >/dev/null
ctl command "setblock 5 100 -138 minecraft:stone" >/dev/null
ctl command "setblock 0 101 -138 actuallyadditions:phantom_liquiface" >/dev/null
ctl wait 60 >/dev/null
echo "SRC: $(info 0 100 -138)"
echo "LIQ: $(info 0 101 -138)"
echo "TGT: $(info 4 100 -138)"
echo "STEP store on placer"
ctl command "execute in minecraft:overworld run tp @s 4.5 100 $(centre $(( -138 - 2 )))" >/dev/null
ctl wait 6 >/dev/null
ctl command "item replace entity @s hotbar.0 with actuallyadditions:phantom_connector 1" >/dev/null
ctl wait 4 >/dev/null
ctl select 1 >/dev/null
ctl wait 3 >/dev/null
ctl look-at-block 4 100 -138 up; echo "look-at placer rc=$?"
ctl wait 2 >/dev/null
ctl interact 4 100 -138 --sneak; echo "interact placer rc=$?"
ctl wait 6 >/dev/null
ctl command "data get entity @s SelectedItem" >/dev/null
ctl wait 8 >/dev/null
echo "HELD: $(ctl messages 5 | jq -r '.chat[]?' | grep -i 'SelectedItem' | tail -1)"
echo "STEP pass on liquiface (east stance; the south stance occludes the face)"
ctl command "execute in minecraft:overworld run tp @s 2.5 100 $(centre -138)" >/dev/null
ctl wait 6 >/dev/null
ctl look-at-block 0 101 -138 east; echo "look-at liquiface rc=$?"
ctl wait 2 >/dev/null
ctl interact 0 101 -138 --sneak; echo "interact liquiface rc=$?"
ctl wait 10 >/dev/null
echo "LIQ after pass: $(info 0 101 -138)"
ctl wait 120 >/dev/null
echo "SRC after share: $(info 0 100 -138)"
echo "LIQ after share: $(info 0 101 -138)"
echo "TGT after share: $(info 4 100 -138)"
echo "STEP comparator mirror"
ctl command "setblock 2 100 -138 minecraft:stone" >/dev/null
ctl command "setblock 1 100 -138 minecraft:stone" >/dev/null
ctl command "setblock 1 101 -138 minecraft:comparator[facing=west]" >/dev/null
ctl command "setblock 2 101 -138 minecraft:redstone_wire" >/dev/null
ctl wait 40 >/dev/null
echo "WIRE: $(ctl block 2 101 -138)"
echo "LIQ line: $(info 0 101 -138)"
ctl quit >/dev/null 2>&1 || true
echo "PROBE DONE"
