#!/usr/bin/env bash
# Probe: which click route stores/passes the Phantom Connector binding? Route A sneak
# interact (the e2e route), route B plain interact. Dumps the held stack after each step
# and the face info line; the mod's own debug lines land in /tmp/opencode/aa-phantom-debug.log.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
eval "$("$CLONE/ports/tools/launcher-game.sh" env actuallyadditions)"
export GAME CTL CONTROL_GAME RES HORIZON_RES E2E_TMP SOCK GSOCK
PORT=$CLONE/ports/actuallyadditions
SCRATCH=$(mktemp -d /tmp/opencode/aa-phantom-probe-home.XXXXXX)
export HORIZON_HOME=$SCRATCH/game HORIZON_LAUNCHER_HOME=$SCRATCH/launcher
export XDG_DATA_HOME=$SCRATCH/data XDG_CONFIG_HOME=$SCRATCH/config HORIZON_NO_AUDIO=1
mkdir -p "$XDG_CONFIG_HOME"
rm -f "$SOCK" /tmp/opencode/aa-phantom-debug.log
ctl() { "$CTL" --socket "$SOCK" "$@"; }
centre() { awk -v v="$1" 'BEGIN { printf "%.1f", v + 0.5 }'; }
cd "$SCRATCH" || exit 1
"$CTL" --socket "$SOCK" launch --game "$GAME" --world AAProbe --seed 20261105 --creative --offscreen --wait --resources "$RES" >/dev/null
ctl wait-ready 120 >/dev/null
ctl tp 0.5 101 3.5 >/dev/null
ctl command "fill -8 99 -20 30 99 10 minecraft:stone" >/dev/null
ctl command "fill -8 100 -20 30 105 10 minecraft:air" >/dev/null
ctl command "kill @e[type=!player]" >/dev/null
ctl tp 0.5 100 3.5 >/dev/null
ctl wait 20 >/dev/null

dump_held() { # LABEL
    ctl command "data get entity @s SelectedItem" >/dev/null
    ctl wait 8 >/dev/null
    echo "HELD[$1]: $(ctl messages 5 | jq -r '.chat[]?' | grep -i 'SelectedItem\|phantom_connector\|custom_data' | tail -1)"
    echo "AB[$1]: $(ctl messages 5 | jq -r '.action_bar // empty')"
    echo "INV: $(ctl inventory | jq -c '.slots // .counts' | head -c 400)"
}

use_on_block() { # X Y Z MODE(sneak-face|plain-face|sneak|plain) REPLACE(1/0)
    ctl command "execute in minecraft:overworld run tp @s $1.5 100 $(centre "$(( $3 - 2 ))")" >/dev/null
    ctl wait 6 >/dev/null
    if [ "$5" = 1 ]; then
        ctl command "item replace entity @s hotbar.0 with actuallyadditions:phantom_connector 1" >/dev/null
        ctl wait 4 >/dev/null
        ctl select 1 >/dev/null
        ctl wait 3 >/dev/null
    fi
    ctl look-at-block "$1" "$2" "$3" up >/dev/null
    ctl wait 2 >/dev/null
    case "$4" in
        sneak-face) ctl interact "$1" "$2" "$3" up --sneak >/dev/null 2>&1 || true ;;
        plain-face) ctl interact "$1" "$2" "$3" up >/dev/null 2>&1 || true ;;
        sneak) ctl interact "$1" "$2" "$3" --sneak >/dev/null 2>&1 || true ;;
        plain) ctl interact "$1" "$2" "$3" >/dev/null 2>&1 || true ;;
    esac
    ctl wait 8 >/dev/null
}

info_line() { # X Z NAME
    ctl chat "/actuallyadditions info $1 100 $2" >/dev/null
    ctl wait 12 >/dev/null
    ctl messages 10 | jq -r '.chat[]?' | grep -E "^$3 at $1,100,$2:" | head -1
}

route() { # LABEL FACE_X CHEST_X MODE
    echo "== route $1 ($4) =="
    ctl command "setblock $2 100 -10 actuallyadditions:phantom_itemface" >/dev/null
    ctl command "setblock $3 100 -10 minecraft:chest" >/dev/null
    ctl wait 6 >/dev/null
    use_on_block "$3" 100 -10 "$4" 1
    dump_held "$1 after store on chest"
    use_on_block "$2" 100 -10 "$4" 0
    dump_held "$1 after pass on face"
    echo "INFO-$1: $(info_line "$2" -10 'Phantom Itemface')"
}

route A 0 4 sneak
route B 10 14 sneak

ctl quit >/dev/null 2>&1 || true
echo "== debug log =="
cat /tmp/opencode/aa-phantom-debug.log 2>/dev/null || echo "(no debug lines)"
