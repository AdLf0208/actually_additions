# Plan — 0.2.19 Coffee Machine slice

Slice chosen from `notes.md` → "Next slice (0.2.19, after the blocked gate)": the
**Coffee Machine** (`actuallyadditions:coffee_machine`), tier `machines`, class `content`.
The Fermenting Barrel is `blocked(fluid-insert-water-lava-only)`; the Coffee Machine's fill
tank takes `minecraft:water`, which the pin accepts.

## Gate (done before any code)
`cd9d9c63` `TileEntityCoffeeMachine.java:64-81` tank `isFluidValid → Fluids.WATER`;
`:187` `brew()` requires `Fluids.WATER && amount >= WATER_USE(500)`; `:53-60` slots
0 beans / 1 empty cup / 2 output / 3-10 ingredients, `CACHE_USE 35`, `ENERGY_USED 150`,
`TIME_USED 500`, cache max 300, tank 4,000 mB. Recipe is item+water+FE→item; no mod fluid.
**Gate passes.**

## Order (TDD)
1. Red: `runtime.rs` CoffeeMachine rules at `todo!()` → capture verbatim failure.
2. Green: implement the pure rules; carry coffee content in `assemble_content.py`.
3. Glue: `src/coffee.rs` (block entity, container, 300k FE buffer, fill-only water tank,
   click, info line, `fill` harness command using the real FLUIDS capability).
4. Wire `lib.rs` + `support.rs` (status line, charge allowlist, commands).
5. Ladder: test/clippy/fmt → package ×2 (cmp) → check → fits ×2 → gate 1/1.
6. Launcher build (local slot) → e2e: 18 existing legs green + coffee leg
   PASS/EXIT:0, `SELFTEST=coffee` EXIT:1, control EXIT:1 → `--strict`.
7. notes.md + VALIDATION.md.

## Out of scope / gaps to record
- `coffee_ingredient` recipes (item→potion effect on the cup): secondary effect family,
  needs effect-component writes; **not carried** this slice.
- `recipe/coffee_machine.json` needs `actuallyadditions:void_crystal` (not carried): dead
  data, not carried; the rig gives the block.
- GUI/screen (`blocked(no-single-player-mod-screen)`), renderer, new hook: none.
