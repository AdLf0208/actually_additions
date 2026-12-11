#!/usr/bin/env bash
# 0.2.16 red proof: the Double Crusher's 150-tick/shared-buffer, auto-split and
# restored-state rules do not exist yet. Run inside a build slot.
set -uo pipefail
PORT=/home/adlf/Desktop/all_the_mods_10_rust_rewrite/ports/actuallyadditions
EV=/home/adlf/Desktop/all_the_mods_10_rust_rewrite/ports/_shared/evidence/actuallyadditions
cd "$PORT" || exit 1
rm -f Cargo.lock
{
    echo "== cargo test --offline (the double-crusher rules are still todo!()) =="
    cargo test --offline 2>&1
    echo "exit=$?"
} >"$EV/sdk-test-red-double.log"
rm -f Cargo.lock
grep -E "not yet implemented|^test result|^exit=|the_double_crusher|the_auto_split|a_restored_double" "$EV/sdk-test-red-double.log" | head -40
