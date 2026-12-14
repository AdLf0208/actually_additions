#!/usr/bin/env bash
# Probe (slice 37): measure the t-aligned FE windows for the energyface R1 rig —
# sink gain vs 80*dt and generator loss+20*dburn vs 80*dt over repeated reads.
set -uo pipefail
cd "$(dirname "$0")/.." || exit 1
CLONE=/home/adlf/Desktop/all_the_mods_10_rust_rewrite
eval "$(HORIZON_SDK_PIN_SHORT=11cd443 "$CLONE/ports/actuallyadditions/tools/launcher-game-11cd443.sh" env actuallyadditions)"
export GAME CTL CONTROL_GAME RES HORIZON_RES E2E_TMP SOCK GSOCK
ctl() { "$CTL" --socket "$SOCK" "$@"; }
centre() { awk -v v="$1" 'BEGIN { printf "%.1f", v + 0.5 }'; }
say() { ctl chat "/$1" >/dev/null; }
fail() { echo "FAIL: $*" >&2; exit 1; }
PAT="(Coal Generator|Crusher|Phantom Energyface) at"
info() {
    local out line before
    before=$(ctl messages 20 | jq -r '.chat[]' | grep -E "$PAT $1,$2,$3:" | head -1 || true)
    say "actuallyadditions info $1 $2 $3"
    for _ in $(seq 1 25); do
        ctl wait 4 >/dev/null
        out=$(ctl messages 20)
        line=$(jq -r '.chat[]' <<<"$out" | grep -E "$PAT $1,$2,$3:" | head -1)
        if [ -n "$line" ] && [ "$line" != "$before" ]; then echo "$line"; return; fi
    done
    echo "NO-INFO"
}
energy_of() { sed -nE 's/.*(Coal Generator|Crusher) at [-0-9]+,[-0-9]+,[-0-9]+: ([0-9]+)\/[0-9]+ (FE|CF).*/\2/p' <<<"$1"; }
burning_of() { sed -nE 's/.*burning ([0-9]+)\/([0-9]+).*/\1/p' <<<"$1"; }
ef_t_of() { sed -nE 's/.*t=([0-9]+).*/\1/p' <<<"$1"; }
pf_bound_of() { sed -nE 's/.*\(bound ([-0-9]+,[-0-9]+,[-0-9]+).*/\1/p' <<<"$1"; }
SCRATCH=$(mktemp -d "${E2E_TMP:-/tmp/opencode}/probe-energyface-home.XXXXXX")
WORLD=ProbeEnergyface
EFZ=-146; EF=0; EF_GEN=8
rm -f "$SOCK"; cd "$SCRATCH" || exit 1
"$CTL" --socket "$SOCK" launch --game "$GAME" --world "$WORLD" --seed 20261105 --creative --offscreen --wait --resources "$RES" >/dev/null
ctl wait-ready 120 >/dev/null; ctl wait 40 >/dev/null
ctl tp 0.5 101 -140 >/dev/null; ctl wait 20 >/dev/null
ctl command "fill -4 99 $((EFZ - 4)) 48 99 $((EFZ + 4)) minecraft:stone" >/dev/null
ctl command "fill -4 100 $((EFZ - 4)) 48 102 $((EFZ + 4)) minecraft:air" >/dev/null
ctl command "kill @e[type=!player]" >/dev/null
ctl tp 0.5 100 3.5 >/dev/null; ctl wait 20 >/dev/null
ctl command "setblock $EF_GEN 100 $EFZ actuallyadditions:coal_generator" >/dev/null
ctl command "setblock $EF 100 $EFZ actuallyadditions:phantom_energyface" >/dev/null
ctl command "setblock $((EF + 1)) 100 $EFZ actuallyadditions:crusher" >/dev/null
ctl wait 12 >/dev/null
# charge generator
ctl command "execute in minecraft:overworld run tp @s $EF_GEN.5 100 $(centre "$((EFZ - 2))")" >/dev/null
ctl wait 6 >/dev/null
ctl give minecraft:coal 5 >/dev/null; ctl wait 3 >/dev/null
ctl select minecraft:coal >/dev/null; ctl wait 3 >/dev/null
ctl look-at-block "$EF_GEN" 100 "$EFZ" up >/dev/null; ctl wait 2 >/dev/null
ctl interact "$EF_GEN" 100 "$EFZ" >/dev/null 2>&1 || true; ctl wait 6 >/dev/null
for _ in $(seq 1 120); do
    line=$(info "$EF_GEN" 100 "$EFZ")
    if [ "$(energy_of "$line")" -ge 6000 ] 2>/dev/null; then break; fi
    ctl wait 10 >/dev/null
done
echo "charged: $line"
# store + pass (copies of pf_store_connector/pf_pass_connector)
ctl command "execute in minecraft:overworld run tp @s $EF_GEN.5 100 $(centre "$((EFZ - 2))")" >/dev/null
ctl wait 6 >/dev/null
ctl command "item replace entity @s hotbar.0 with actuallyadditions:phantom_connector 1" >/dev/null
ctl wait 4 >/dev/null; ctl select 1 >/dev/null; ctl wait 3 >/dev/null
ctl look-at-block "$EF_GEN" 100 "$EFZ" up >/dev/null; ctl wait 2 >/dev/null
ctl interact "$EF_GEN" 100 "$EFZ" --sneak >/dev/null 2>&1 || true; ctl wait 6 >/dev/null
ctl command "execute in minecraft:overworld run tp @s $EF.5 100 $(centre "$((EFZ - 2))")" >/dev/null
ctl wait 6 >/dev/null
ctl look-at-block "$EF" 100 "$EFZ" up >/dev/null; ctl wait 2 >/dev/null
ctl interact "$EF" 100 "$EFZ" --sneak >/dev/null 2>&1 || true; ctl wait 6 >/dev/null
for _ in $(seq 1 30); do
    fline=$(info "$EF" 100 "$EFZ")
    [ "$(pf_bound_of "$fline")" = "$EF_GEN,100,$EFZ" ] && break
    ctl wait 6 >/dev/null
done
echo "face: $fline"
for round in 1 2 3; do
    g1=$(info "$EF_GEN" 100 "$EFZ"); s1=$(info $((EF + 1)) 100 "$EFZ")
    ctl wait 40 >/dev/null
    g2=$(info "$EF_GEN" 100 "$EFZ"); s2=$(info $((EF + 1)) 100 "$EFZ")
    tg1=$(ef_t_of "$g1"); tg2=$(ef_t_of "$g2"); ts1=$(ef_t_of "$s1"); ts2=$(ef_t_of "$s2")
    gain=$(( $(energy_of "$s2") - $(energy_of "$s1") ))
    loss=$(( $(energy_of "$g1") + 20 * ($(burning_of "$g1") - $(burning_of "$g2")) - $(energy_of "$g2") ))
    echo "round $round: dt_g=$((tg2-tg1)) loss+gen=$loss expect=$((80*(tg2-tg1))) | dt_s=$((ts2-ts1)) gain=$gain expect=$((80*(ts2-ts1)))"
    echo "  g1=$g1"
    echo "  g2=$g2"
    echo "  s1=$s1"
    echo "  s2=$s2"
done
ctl quit >/dev/null 2>&1 || true
echo "PROBE-DONE"
