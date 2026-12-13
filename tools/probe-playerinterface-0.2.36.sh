#!/usr/bin/env bash
# Probe (0.2.36): the player-interface leg in isolation -- player placement binding, hopper
# feed into the pass-through slot, away hold, return forward into the player inventory,
# and the setblock unbound rig. Raw reads only.
set -uo pipefail
CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
eval "$("$CLONE/ports/tools/launcher-game.sh" env actuallyadditions)"
export GAME CTL CONTROL_GAME RES HORIZON_RES E2E_TMP SOCK GSOCK
SCRATCH=$(mktemp -d /tmp/opencode/aa-probe-pi-home.XXXXXX)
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
PIZ=-120
ctl command "fill -4 99 $((PIZ - 4)) 44 99 $((PIZ + 4)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((PIZ - 4)) 44 102 $((PIZ + 4)) minecraft:air" >/dev/null
info() {
    ctl chat "/actuallyadditions info $1 100 $2" >/dev/null
    ctl wait 14 >/dev/null
    ctl messages 5 | jq -r '.chat[]?' | grep -E "Interface at $1,100,$2:" | head -1 || true
}
coal_total() { ctl inventory | jq -r '.counts["minecraft:coal"] // 0'; }
# Bound rig: real player placement (the reconstructor precedent at e2e.sh:1752).
ctl give actuallyadditions:player_interface 1 >/dev/null
ctl wait 3 >/dev/null
ctl select actuallyadditions:player_interface >/dev/null
ctl wait 3 >/dev/null
ctl tp "0.5" 100 "$((PIZ - 2)).5" >/dev/null
ctl look 0 0 >/dev/null
ctl wait 4 >/dev/null
ctl place 0 100 "$PIZ"
echo "placed block: $(ctl block 0 100 $PIZ)"
ctl wait 20 >/dev/null
echo "bound info: $(info 0 $PIZ)"
echo "coal baseline: $(coal_total)"
# Hopper above the bound interface, coal x4 into the hopper.
ctl command "setblock 0 101 $PIZ minecraft:hopper[facing=down]" >/dev/null
ctl container 0 101 $PIZ minecraft:coal 4 >/dev/null
ctl wait 6 >/dev/null
echo "hopper coal: $(ctl container 0 101 $PIZ | jq -c '[.slots[]? | select((.item // .id) == "minecraft:coal") | (.count // 0)] | add // 0')"
# Away: 40 blocks east, past the 32 range. The slot must hold.
ctl tp "40.5" 100 "$((PIZ)).5" >/dev/null
for i in 1 2 3 4 5 6 7 8 9 10; do
    ctl wait 20 >/dev/null
    LINE=$(info 0 $PIZ)
    echo "away[$i]: $LINE | coal=$(coal_total)"
done
# Back in range: the forward must land exactly the hopper's four in the player inventory.
ctl tp "2.5" 100 "$((PIZ)).5" >/dev/null
for i in 1 2 3 4 5 6 7 8 9 10; do
    ctl wait 20 >/dev/null
    LINE=$(info 0 $PIZ)
    echo "back[$i]: $LINE | coal=$(coal_total)"
    case "$LINE" in *"inv empty"*) break ;; esac
done
echo "final coal: $(coal_total) hopper: $(ctl container 0 101 $PIZ | jq -c '[.slots[]? | select((.item // .id) == "minecraft:coal") | (.count // 0)] | add // 0')"
# Unbound rig: setblock (no placer), hopper feeds, the stack holds.
ctl command "setblock 12 100 $PIZ actuallyadditions:player_interface" >/dev/null
ctl command "setblock 12 101 $PIZ minecraft:hopper[facing=down]" >/dev/null
ctl container 12 101 $PIZ minecraft:coal 4 >/dev/null
ctl tp "14.5" 100 "$((PIZ)).5" >/dev/null
ctl wait 80 >/dev/null
echo "unbound info: $(info 12 $PIZ) | coal=$(coal_total)"
ctl quit >/dev/null 2>&1 || true
echo "PROBE EXIT:0"
