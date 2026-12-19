#!/usr/bin/env bash
# TEMP-DIAG probe (remove before landing): place an Empowerer with its four stands fed and
# charged, then print the readout. GAME/CTL/RES come from hosted workflow env (gh-slice.sh).
set -uo pipefail
GAME=${GAME:?set GAME from hosted workflow env (gh-slice.sh)}
CTL=${CTL:?set CTL from hosted workflow env (gh-slice.sh)}
RES=${RES:-/home/adlf/Desktop/horizon/.local/horizon-client/26.3}
SOCK=/tmp/opencode/aa-probe.sock
SCRATCH=$(mktemp -d /tmp/opencode/aa-probe-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data XDG_CONFIG_HOME=$SCRATCH/config HORIZON_NO_AUDIO=1
mkdir -p "$XDG_CONFIG_HOME"; rm -f "$SOCK"
ctl() { "$CTL" --socket "$SOCK" "$@"; }
cleanup() { ctl quit >/dev/null 2>&1 || true; sleep 1; rm -rf "$SCRATCH"; echo "EXIT:$?"; }
trap cleanup EXIT
cd "$SCRATCH"
"$CTL" --socket "$SOCK" launch --game "$GAME" --world ProbeAA --seed 20261105 \
    --creative --offscreen --wait --resources "$RES" >/dev/null || exit 1
ctl wait-ready 120 >/dev/null; ctl wait 40 >/dev/null
ctl tp 0.5 101 3.5 >/dev/null
ctl command "fill -12 99 -15 20 99 0 minecraft:stone" >/dev/null
ctl command "fill -12 100 -15 20 106 0 minecraft:air" >/dev/null
ctl wait 6
EMPX=0; EMPZ=-8
ctl command "setblock $EMPX 100 $EMPZ actuallyadditions:empowerer" >/dev/null
ctl command "setblock $EMPX 100 $((EMPZ+3)) actuallyadditions:empowerer" >/dev/null
ctl command "setblock $((EMPX-3)) 100 $EMPZ actuallyadditions:empowerer" >/dev/null
ctl command "setblock $EMPX 100 $((EMPZ-3)) actuallyadditions:empowerer" >/dev/null
ctl command "setblock $((EMPX+3)) 100 $EMPZ actuallyadditions:empowerer" >/dev/null
ctl wait 8
feed() {
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(( $3 - 2 )).5" >/dev/null
    ctl wait 6
    ctl command "item replace entity @s hotbar.0 with $4 ${5:-1}" >/dev/null
    ctl wait 4
    ctl select 1 >/dev/null; ctl wait 3
    ctl look-at-block "$1" "$2" "$3" up >/dev/null; ctl wait 2
    ctl interact "$1" "$2" "$3" >/dev/null 2>&1 || true
    ctl wait 4
}
info1() {
    ctl chat "/actuallyadditions info $1 $2 $3" >/dev/null
    ctl wait 10 >/dev/null
    ctl messages 20 | jq -r '.chat[]' | grep -E "Empowerer at $1,$2,$3:" | head -1
}
charge1() {
    ctl chat "/actuallyadditions charge $1 $2 $3 $4" >/dev/null
    ctl wait 8 >/dev/null
}
feed $EMPX 100 $EMPZ actuallyadditions:restonia_crystal 1
feed $EMPX 100 $((EMPZ+3)) minecraft:brick 1
feed $((EMPX-3)) 100 $EMPZ minecraft:nether_brick 1
feed $EMPX 100 $((EMPZ-3)) minecraft:redstone 1
feed $((EMPX+3)) 100 $EMPZ minecraft:red_dye 1
echo "loaded: $(info1 $EMPX 100 $EMPZ)"
for sx in "$EMPX" "$((EMPX-3))" "$((EMPX+3))"; do
    for sz in "$EMPZ" "$((EMPZ+3))" "$((EMPZ-3))"; do
        if [ "$sx" = "$EMPX" ] && [ "$sz" = "$EMPZ" ]; then continue; fi
        charge1 "$sx" 100 "$sz" 8000
    done
done
ctl wait 60
echo "charged+waited: $(info1 $EMPX 100 $EMPZ)"
ctl wait 120
echo "later: $(info1 $EMPX 100 $EMPZ)"
echo "PROBE-DONE"
