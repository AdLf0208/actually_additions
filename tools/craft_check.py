#!/usr/bin/env python3
"""Craft this package's recipes in a real crafting table.

Called by `tools/e2e.sh` with the open game's control socket. The harness's
crafting table exposes the 3x3 grid as slots 100-108 (row-major) and the result
as 200, and reports them through `ctl screen` (`craft_size` 3). A slot click
needs the rendered screen layout, which is why the e2e launches `--offscreen`.

The recipes under test are `data/actuallyadditions/recipe/*.json`. Until 0.2.4
the loader dropped the Coal Generator's — the load log named `#c:cobblestones`
and the three `actuallyadditions:` items it keys on — so the game had no Coal
Generator recipe at all. The phases:

  A  `recipe give @s actuallyadditions:coal_generator` unlocks exactly one
     recipe, and (0.2.6) `give actuallyadditions:restonia_crystal` now answers:
     the Atomic Reconstructor's beam makes the crystal, so the Crusher's recipe's
     last key exists;
  B  the pattern crafts one Coal Generator, and all nine items are
     consumed (six cobblestone — the pattern's six C cells — two iron casings, one coal) with an
     empty grid;
  C  the tag is a tag: the same pattern with `minecraft:mossy_cobblestone` in the
     cobblestone cells also crafts;
  D  two controls stay empty — `minecraft:iron_ingot` where the casings go (the
     brief's differential) and `minecraft:stone` in the cobblestone cells (a
     block the `c:cobblestones` tag must not contain);
  E  (0.2.6) the Crusher's own recipe (`RFC / BIB / CFR`) now crafts one machine
     from its nine keys — two restonia crystals, two flint, two cobblestone, two
     basic coils and one iron casing — every ingredient consumed. It was
     `blocked(restonia_crystal_source)` until the beam could make the crystal;
  F  the Iron Casing's own recipe (0.2.5, `WSW / SQS / WSW`) unlocks and crafts one
     casing from four iron ingots (`#c:ingots/iron`), four sticks (`#c:rods/wooden`)
     and one `actuallyadditions:black_quartz`, every ingredient consumed;
  G  a tag member that is not a member stays empty — gold ingots where the
     `#c:ingots/iron` cells go (a wildcard tag would craft);
  H  the same for `#c:rods/wooden` — coal in its cells leaves the result empty;
  I  (0.2.6) the Atomic Reconstructor's own recipe (`IRI / RCR / IRI`) crafts one
     machine from four iron ingots (`#c:ingots/iron`), four redstone
     (`#c:dusts/redstone`) and one iron casing, all nine consumed;
  J  its two tag keys are not wildcards — gold ingots in the iron cells and
     glowstone dust in the redstone cells each leave the result empty;
  K  (0.2.10) the lens (`GGG / GBG / GGG`) crafts from eight `#c:glass_blocks`
     members and one Black Quartz, all nine consumed, leaving one lens in the
     inventory for the slot leg; stone in the glass cells leaves the result empty.
  L  (0.2.24) the Oil Generator's own recipe (`CIC / CAC / CIC`, a canola in the
     centre) unlocks and crafts one machine from six cobblestone, two iron
     casings and one canola, all nine consumed; a stick in the centre leaves
     the result empty.
  M  (0.2.28) the Fluid Collector's and Fluid Placer's own recipes (`BFB` / `BPB`,
     a bucket each side and the Auto-Breaker / Auto-Placer in the middle) unlock
     and craft one machine each now that the breaker/placer blocks ship; a stick
     in the middle leaves the result empty. They were uncarried while those
     blocks did not ship (slice 23's recorded remainder).
  N  (0.2.47) the rice products: `actuallyadditions:rice_dough` unlocks and a
     shapeless 3 x rice crafts 2 dough (three rice consumed); two rice is the
     control (the count is checked, not just the item).
  O  (0.2.47) the two rice slimeball crosses (` R / RBR / R`, B a water bucket or
     a potion) unlock and craft one `rice_slimeball` from four dough; the water
     bucket comes back as one empty bucket (vanilla's crafting remainder), the
     potion is consumed; a stick in a dough cell leaves the result empty.
  P  (0.2.48) `actuallyadditions:rice_paper` unlocks and the jar's diagonal
     (`R  `/` R `/`  R`) crafts 3 paper from 3 rice (all three consumed); rice
     off the diagonal is the control (the pattern is checked, not just the item).
  R  (0.2.49) `actuallyadditions:advanced_coil` unlocks and 8 gold nuggets around
     a Basic Coil craft 1 (all consumed); a stick in the ring is the control.
  S  (0.2.49) the three machine recipes that named the Empowerer-chain items as
     their missing keys unlock and craft: the Canola Press (`CEC/CXC/CAC`), the
     Double Crusher (`SAS/CIC/SAS`) and the Powered Furnace (`EXC/FIF/CXE`), every
     ingredient consumed; a stick in the press's enori cell is the control.
  Q  (0.2.48) `actuallyadditions:rice_seeds` unlocks and a shapeless one rice
     crafts 1 `rice_seeds` (the rice consumed); a stick in its grid is the control.
     The crafted seeds are left in the inventory for `tools/e2e.sh` to plant.
  T  (0.2.55) the Restonia crystal block family: the six compress/decompress
     recipes unlock; nine shards craft one crystal, nine crystals one block, a
     block decompresses to nine crystals (both blocks) and a crystal to nine
     shards, every ingredient consumed and the grid empty; the controls are
     eight shards (one item short) and a stick in the ninth shard cell.
   U  (0.2.56) the Palis crystal block family: the same six-recipe ladder over
      `palis_crystal`, every ingredient consumed; the same two controls.
   V  (0.2.57) the Diamatine crystal block family: the same six-recipe ladder
      over `diamatine_crystal`, every ingredient consumed; the same two controls.
   W  (0.2.58) the Void crystal block family: the same six-recipe ladder over
      `void_crystal`, every ingredient consumed; the same two controls.
   X  (0.2.59) the Emeradic crystal block family: the same six-recipe ladder
      over `emeradic_crystal`, every ingredient consumed; the same two controls.
   Y  (0.2.60) the Enori crystal block family: the same six-recipe ladder
      over `enori_crystal`, every ingredient consumed; the same two controls.
   Z  (0.2.67) the Energizer, the Enervator and the single battery: each
      recipe unlocks and crafts one machine (or one battery) from its nine
      keys, every ingredient consumed; a stick in the energizer's casing cell
      and one in the battery's coil cell are the controls. Runs before Q, which
      stays last (it leaves its seeds in the inventory for tools/e2e.sh).

`--negative` is the counterfactual: it asserts the *pre-0.2.4* state (the Coal
Generator's recipe is not unlocked) and therefore must fail on this package,
proving phase A can fail. `--selftest-ricepaper` is the 0.2.48 inversion: it
asserts the diagonal made no paper and therefore must fail too.
`--selftest-restonia` is the 0.2.55 inversion: it asserts the nine shards made
no crystal and therefore must fail too. `--selftest-palis` is the same
inversion for 0.2.56, and `--selftest-diamatine` for 0.2.57, and `--selftest-void`
for 0.2.58, and `--selftest-emeradic` for 0.2.59, and `--selftest-enori` for 0.2.60.

    python3 tools/craft_check.py SOCK CTL X Y Z [--negative] [--selftest-ricepaper] [--selftest-restonia] [--selftest-palis] [--selftest-diamatine] [--selftest-void] [--selftest-emeradic] [--selftest-enori]
"""
import json
import subprocess
import sys

# The crafting table's grid, row-major, and its result slot (`ctl screen`).
GRID = {
    "tl": 100, "tm": 101, "tr": 102,
    "ml": 103, "mm": 104, "mr": 105,
    "bl": 106, "bm": 107, "br": 108,
}
RESULT = 200

# The Coal Generator, `CIC / CAC / CIC`: casings in the four corners and the top
# and bottom middles, cobblestone in the four edge middles, coal in the centre.
C_CELLS = [GRID[c] for c in ("tl", "tr", "ml", "mr", "bl", "br")]
CASING_CELLS = [GRID[c] for c in ("tm", "bm")]
CENTRE = GRID["mm"]
# The Crusher, `RFC / BIB / CFR`.
CRUSHER_CELLS = {
    "r": [GRID["tl"], GRID["br"]],
    "f": [GRID["tm"], GRID["bm"]],
    "c": [GRID["tr"], GRID["bl"]],
    "b": [GRID["ml"], GRID["mr"]],
    "i": [GRID["mm"]],
}
# The Iron Casing (0.2.5), `WSW / SQS / WSW`: `W` = `#c:ingots/iron`,
# `S` = `#c:rods/wooden`, `Q` = `actuallyadditions:black_quartz`.
IRON_CELLS = [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]
ROD_CELLS = [GRID["tm"], GRID["ml"], GRID["mr"], GRID["bm"]]
# The Atomic Reconstructor (0.2.6), `IRI / RCR / IRI`: `I` = `#c:ingots/iron` in
# the corners, `R` = `#c:dusts/redstone` in the edge middles, `C` = the casing.
REDSTONE_CELLS = ROD_CELLS
# The Restonia crystal block family (0.2.55): the jar's 9-to-1 ladder. Every
# shaped leg fills the whole grid with one item; every decompress leg is
# shapeless. The eight-cell list is the pattern one item short.
NINE_CELLS = [GRID[k] for k in ("tl", "tm", "tr", "ml", "mm", "mr", "bl", "bm", "br")]
EIGHT_CELLS = [cell for cell in NINE_CELLS if cell != CENTRE]


def main() -> int:
    argv = sys.argv[1:]
    negative = "--negative" in argv
    # The rice-paper inversion lives here because the paper assertion does: the
    # e2e passes it only under SELFTEST=ricepaper.
    selftest_ricepaper = "--selftest-ricepaper" in argv
    # The Restonia block family's inversion lives here for the same reason: the
    # compress assertion does (SELFTEST=restonia); the Palis family's is U.
    selftest_restonia = "--selftest-restonia" in argv
    selftest_palis = "--selftest-palis" in argv
    selftest_diamatine = "--selftest-diamatine" in argv
    selftest_void = "--selftest-void" in argv
    selftest_emeradic = "--selftest-emeradic" in argv
    selftest_enori = "--selftest-enori" in argv
    argv = [a for a in argv if a not in ("--negative", "--selftest-ricepaper", "--selftest-restonia", "--selftest-palis", "--selftest-diamatine", "--selftest-void", "--selftest-emeradic", "--selftest-enori")]
    if len(argv) != 5:
        raise SystemExit(__doc__)
    sock, ctl, x, y, z = argv

    def run(*args: str):
        out = subprocess.run([ctl, "--socket", sock, *args], text=True, capture_output=True)
        try:
            return json.loads(out.stdout)
        except json.JSONDecodeError:
            raise SystemExit(f"ctl {' '.join(args)}: {out.stdout}{out.stderr}")

    def wait(ticks: int = 4) -> None:
        run("wait", str(ticks))

    def slots() -> list:
        screen = run("screen")
        if "slots" not in screen:
            raise SystemExit(f"FAIL: no menu is open: {json.dumps(screen)[:300]}")
        return screen["slots"]

    def find(item: str) -> int:
        for slot in slots():
            if slot.get("item") == item:
                return slot["slot"]
        raise SystemExit(f"FAIL: the inventory holds no {item} for the grid")

    def result():
        for slot in slots():
            if slot["slot"] == RESULT and slot.get("item"):
                return slot
        return None

    def grid_empty() -> bool:
        return all(not s.get("item") for s in slots() if 100 <= s["slot"] <= 108)

    def count(item: str) -> int:
        return run("inventory").get("counts", {}).get(item, 0)

    def say(*lines: str) -> None:
        for line in lines:
            print(line)

    failures: list[str] = []

    # Phase A: the recipe book knows the recipe, or (under --negative) does not.
    def recipe_gate() -> None:
        reply = run("command", "recipe give @s actuallyadditions:coal_generator")
        text = " ".join(reply.get("chat", []))
        say(f"  recipe give actuallyadditions:coal_generator -> {json.dumps(reply)}")
        if negative:
            if "Unlocked 1 recipe" in text:
                raise SystemExit(
                    "FAIL: NEGATIVE: the Coal Generator's recipe unlocked (0.2.4's behaviour), so "
                    "the flipped assertion 'the recipe is not unlocked' fails — the real assertion "
                    "can fail"
                )
            raise SystemExit(
                "FAIL: NEGATIVE: the recipe did not unlock; the flipped assertion passed, so this "
                "counterfactual proves nothing"
            )
        if "Unlocked 1 recipe" not in text:
            failures.append(
                "`recipe give @s actuallyadditions:coal_generator` did not unlock one recipe "
                f"(the recipe is absent or invalid): {text}"
            )
        # The item the Crusher's recipe waits on (0.2.6): the Atomic Reconstructor's beam makes it,
        # so it must now exist — a refusal here means the crystal did not ship and the Crusher's
        # recipe would be back to `blocked(restonia_crystal_source)`.
        crusher_recipe = run("command", "recipe give @s actuallyadditions:crusher")
        say(f"  recipe give actuallyadditions:crusher -> {json.dumps(crusher_recipe)}")
        if "Unlocked 1 recipe" not in " ".join(crusher_recipe.get("chat", [])):
            failures.append(
                "`recipe give @s actuallyadditions:crusher` did not unlock one recipe — the "
                f"loader dropped it: {json.dumps(crusher_recipe)}"
            )
        # The Iron Casing's own recipe (0.2.5): it resolves only if both `c:` tags and the gem
        # are present. An empty tag file is dropped at load, which drops the recipe with it, so
        # this unlock is the in-game half of the "empty tag" trap.
        casing = run("command", "recipe give @s actuallyadditions:iron_casing")
        say(f"  recipe give actuallyadditions:iron_casing -> {json.dumps(casing)}")
        if "Unlocked 1 recipe" not in " ".join(casing.get("chat", [])):
            failures.append(
                "`recipe give @s actuallyadditions:iron_casing` did not unlock one recipe — the "
                "recipe is absent, or one of its two `c:` tags resolved to nothing and the "
                f"loader dropped it: {json.dumps(casing)}"
            )
        reconstructor = run("command", "recipe give @s actuallyadditions:atomic_reconstructor")
        say(f"  recipe give actuallyadditions:atomic_reconstructor -> {json.dumps(reconstructor)}")
        if "Unlocked 1 recipe" not in " ".join(reconstructor.get("chat", [])):
            failures.append(
                "`recipe give @s actuallyadditions:atomic_reconstructor` did not unlock one "
                f"recipe — `#c:dusts/redstone` did not resolve, or the recipe is absent: "
                f"{json.dumps(reconstructor)}"
            )
        given = run("give", "actuallyadditions:restonia_crystal", "1")
        say(f"  give actuallyadditions:restonia_crystal -> {json.dumps(given)}")
        if "unknown item" in json.dumps(given):
            failures.append(
                "actuallyadditions:restonia_crystal is refused, so the Crusher's recipe's last "
                f"key still cannot exist: {json.dumps(given)}"
            )

    # A fresh table (a replaced block entity, so the grid starts empty), the exact
    # ingredients and the open menu. The player stands ~2.5 blocks off and aims at the
    # table first: `ctl interact` refuses a face the eye cannot see, and standing right
    # beside a block puts the eye above it (the powah port measured both).
    def setup(ingredients: list[tuple[str, int]]) -> None:
        try:
            run("close")
        except SystemExit:
            pass
        wait(4)
        run("setblock", str(x), str(y), str(z), "minecraft:air")
        run("setblock", str(x), str(y), str(z), "minecraft:crafting_table")
        wait(2)
        run("command", f"tp @s {float(x) - 2.5} {float(y)} {float(z) + 0.5}")
        wait(3)
        run("command", "clear @s")
        for item, n in ingredients:
            run("give", item, str(n))
        wait(3)
        run("look-at-block", str(x), str(y), str(z), "up")
        wait(2)
        clicked = run("interact", str(x), str(y), str(z))
        say(f"  interact {x},{y},{z}: {json.dumps(clicked)}")
        wait(5)
        screen = run("screen")
        if screen.get("craft_size") != 3:
            raise SystemExit(
                "FAIL: the crafting table did not open a 3x3 grid "
                f"(screen {screen.get('screen')!r}): {json.dumps(screen)[:300]}"
            )

    # One pickup per target: a single held stack cannot fill several slots with
    # right-clicks while the count is what matters, and re-picking keeps the
    # remainder in the inventory slot it came from.
    def place(item: str, targets: list[int]) -> None:
        for target in targets:
            origin = find(item)
            run("click-slot", str(origin))
            wait(1)
            run("click-slot", str(target), "right")
            wait(1)
            run("click-slot", str(origin))
            wait(1)

    def craft(label, ingredients, placements, left: dict[str, int],
              result_item: str = "actuallyadditions:coal_generator",
              result_count: int = 1, expect_grid_empty: bool = True) -> None:
        setup(ingredients)
        for item, cells in placements:
            place(item, cells)
        got = result()
        say(f"  {label}: result {json.dumps(got)}")
        if not got or got.get("item") != result_item or got.get("count") != result_count:
            grid = [s for s in slots() if 100 <= s["slot"] <= 108]
            failures.append(f"{label}: expected {result_count} {result_item}, got {got} "
                            f"(grid {json.dumps(grid)})")
            return
        run("click-slot", str(RESULT), "shift")
        wait(5)
        say(f"  {label}: inventory after the craft "
            f"{json.dumps({k: count(k) for k in left})}")
        if expect_grid_empty and not grid_empty():
            failures.append(f"{label}: the grid still holds ingredients after the craft")
        for item, want in left.items():
            got_count = count(item)
            if got_count != want:
                failures.append(f"{label}: {item} is {got_count} after the craft, expected {want} "
                                "(the ingredients must be consumed)")

    def empty_control(label: str, ingredients, placements) -> None:
        setup(ingredients)
        for item, cells in placements:
            place(item, cells)
        got = result()
        say(f"  {label}: result {json.dumps(got)}")
        if got is not None:
            failures.append(f"{label}: the control crafted {got.get('item')} x{got.get('count')}")

    recipe_gate()
    if negative:
        # `recipe_gate` answers with the flipped assertion; report and stop.
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        return 1

    # T (0.2.55): the Restonia crystal block family - the jar's 9-to-1 ladder
    # (nine shards -> one crystal -> one block, and each block back to nine).
    shard = "actuallyadditions:restonia_crystal_shard"
    crystal = "actuallyadditions:restonia_crystal"
    block = "actuallyadditions:restonia_crystal_block"
    empowered = "actuallyadditions:empowered_restonia_crystal"
    empowered_block = "actuallyadditions:empowered_restonia_crystal_block"
    if selftest_restonia:
        # The inverted assertion: the compress leg "makes nothing". It passes
        # only on a package without the recipe, so this run must fail.
        setup([(shard, 9)])
        place(shard, NINE_CELLS)
        got = result()
        say(f"  SELFTEST restonia: nine shards -> {json.dumps(got)}")
        if got is not None:
            raise SystemExit(
                f"FAIL: SELFTEST restonia: nine shards made {got.get('item')} x{got.get('count')} "
                "(the real assertion); the flipped assertion 'the grid stays empty' fails, so "
                "the real one can fail (selftest: must fail)"
            )
        raise SystemExit(
            "FAIL: SELFTEST restonia: the flipped assertion passed (no crystal), so it proves nothing"
        )
    for recipe_id in (
        "actuallyadditions:compress/restonia_crystal",
        "actuallyadditions:compress/restonia_crystal_block",
        "actuallyadditions:compress/empowered_restonia_crystal_block",
        "actuallyadditions:decompress/restonia_crystal",
        "actuallyadditions:decompress/restonia_crystal_shard",
        "actuallyadditions:decompress/empowered_restonia_crystal",
    ):
        unlock = run("command", f"recipe give @s {recipe_id}")
        say(f"  recipe give {recipe_id} -> {json.dumps(unlock)}")
        if "Unlocked 1 recipe" not in " ".join(unlock.get("chat", [])):
            failures.append(f"{recipe_id} is not in the recipe book")
    craft(
        "restonia crystal (9 shards -> 1 crystal)",
        [(shard, 9)],
        [(shard, NINE_CELLS)],
        {shard: 0, crystal: 1},
        result_item=crystal,
    )
    empty_control(
        "control: eight shards (the pattern is one item short)",
        [(shard, 8)],
        [(shard, EIGHT_CELLS)],
    )
    empty_control(
        "control: a stick in the ninth shard cell (the pattern is item-checked)",
        [(shard, 8), ("minecraft:stick", 1)],
        [(shard, EIGHT_CELLS), ("minecraft:stick", [CENTRE])],
    )
    craft(
        "restonia crystal block (9 crystals -> 1 block)",
        [(crystal, 9)],
        [(crystal, NINE_CELLS)],
        {crystal: 0, block: 1},
        result_item=block,
    )
    craft(
        "restonia block decompress (1 block -> 9 crystals)",
        [(block, 1)],
        [(block, [GRID["mm"]])],
        {block: 0, crystal: 9},
        result_item=crystal,
        result_count=9,
    )
    craft(
        "empowered restonia crystal block (9 empowered crystals -> 1 block)",
        [(empowered, 9)],
        [(empowered, NINE_CELLS)],
        {empowered: 0, empowered_block: 1},
        result_item=empowered_block,
    )
    craft(
        "empowered restonia block decompress (1 block -> 9 empowered crystals)",
        [(empowered_block, 1)],
        [(empowered_block, [GRID["mm"]])],
        {empowered_block: 0, empowered: 9},
        result_item=empowered,
        result_count=9,
    )
    craft(
        "restonia shard decompress (1 crystal -> 9 shards)",
        [(crystal, 1)],
        [(crystal, [GRID["mm"]])],
        {crystal: 0, shard: 9},
        result_item=shard,
        result_count=9,
    )

    # U (0.2.56): the Palis crystal block family - the same jar ladder over
    # palis_crystal. The Restonia row proves the rule; this row proves the data.
    palis_shard = "actuallyadditions:palis_crystal_shard"
    palis_crystal = "actuallyadditions:palis_crystal"
    palis_block = "actuallyadditions:palis_crystal_block"
    palis_empowered = "actuallyadditions:empowered_palis_crystal"
    palis_empowered_block = "actuallyadditions:empowered_palis_crystal_block"
    if selftest_palis:
        # The inverted assertion: the compress leg "makes nothing". It passes
        # only on a package without the recipe, so this run must fail.
        setup([(palis_shard, 9)])
        place(palis_shard, NINE_CELLS)
        got = result()
        say(f"  SELFTEST palis: nine shards -> {json.dumps(got)}")
        if got is not None:
            raise SystemExit(
                f"FAIL: SELFTEST palis: nine shards made {got.get('item')} x{got.get('count')} "
                "(the real assertion); the flipped assertion 'the grid stays empty' fails, so "
                "the real one can fail (selftest: must fail)"
            )
        raise SystemExit(
            "FAIL: SELFTEST palis: the flipped assertion passed (no crystal), so it proves nothing"
        )
    for recipe_id in (
        "actuallyadditions:compress/palis_crystal",
        "actuallyadditions:compress/palis_crystal_block",
        "actuallyadditions:compress/empowered_palis_crystal_block",
        "actuallyadditions:decompress/palis_crystal",
        "actuallyadditions:decompress/palis_crystal_shard",
        "actuallyadditions:decompress/empowered_palis_crystal",
    ):
        unlock = run("command", f"recipe give @s {recipe_id}")
        say(f"  recipe give {recipe_id} -> {json.dumps(unlock)}")
        if "Unlocked 1 recipe" not in " ".join(unlock.get("chat", [])):
            failures.append(f"{recipe_id} is not in the recipe book")
    craft(
        "palis crystal (9 shards -> 1 crystal)",
        [(palis_shard, 9)],
        [(palis_shard, NINE_CELLS)],
        {palis_shard: 0, palis_crystal: 1},
        result_item=palis_crystal,
    )
    empty_control(
        "control: eight palis shards (the pattern is one item short)",
        [(palis_shard, 8)],
        [(palis_shard, EIGHT_CELLS)],
    )
    empty_control(
        "control: a stick in the ninth palis shard cell (the pattern is item-checked)",
        [(palis_shard, 8), ("minecraft:stick", 1)],
        [(palis_shard, EIGHT_CELLS), ("minecraft:stick", [CENTRE])],
    )
    craft(
        "palis crystal block (9 crystals -> 1 block)",
        [(palis_crystal, 9)],
        [(palis_crystal, NINE_CELLS)],
        {palis_crystal: 0, palis_block: 1},
        result_item=palis_block,
    )
    craft(
        "palis block decompress (1 block -> 9 crystals)",
        [(palis_block, 1)],
        [(palis_block, [GRID["mm"]])],
        {palis_block: 0, palis_crystal: 9},
        result_item=palis_crystal,
        result_count=9,
    )
    craft(
        "empowered palis crystal block (9 empowered crystals -> 1 block)",
        [(palis_empowered, 9)],
        [(palis_empowered, NINE_CELLS)],
        {palis_empowered: 0, palis_empowered_block: 1},
        result_item=palis_empowered_block,
    )
    craft(
        "empowered palis block decompress (1 block -> 9 empowered crystals)",
        [(palis_empowered_block, 1)],
        [(palis_empowered_block, [GRID["mm"]])],
        {palis_empowered_block: 0, palis_empowered: 9},
        result_item=palis_empowered,
        result_count=9,
    )
    craft(
        "palis shard decompress (1 crystal -> 9 shards)",
        [(palis_crystal, 1)],
        [(palis_crystal, [GRID["mm"]])],
        {palis_crystal: 0, palis_shard: 9},
        result_item=palis_shard,
        result_count=9,
    )

    # V (0.2.57): the Diamatine crystal block family - the same jar ladder over
    # diamatine_crystal. The Restonia row proves the rule; this row proves the data.
    diamatine_shard = "actuallyadditions:diamatine_crystal_shard"
    diamatine_crystal = "actuallyadditions:diamatine_crystal"
    diamatine_block = "actuallyadditions:diamatine_crystal_block"
    diamatine_empowered = "actuallyadditions:empowered_diamatine_crystal"
    diamatine_empowered_block = "actuallyadditions:empowered_diamatine_crystal_block"
    if selftest_diamatine:
        # The inverted assertion: the compress leg "makes nothing". It passes
        # only on a package without the recipe, so this run must fail.
        setup([(diamatine_shard, 9)])
        place(diamatine_shard, NINE_CELLS)
        got = result()
        say(f"  SELFTEST diamatine: nine shards -> {json.dumps(got)}")
        if got is not None:
            raise SystemExit(
                f"FAIL: SELFTEST diamatine: nine shards made {got.get('item')} x{got.get('count')} "
                "(the real assertion); the flipped assertion 'the grid stays empty' fails, so "
                "the real one can fail (selftest: must fail)"
            )
        raise SystemExit(
            "FAIL: SELFTEST diamatine: the flipped assertion passed (no crystal), so it proves nothing"
        )
    for recipe_id in (
        "actuallyadditions:compress/diamatine_crystal",
        "actuallyadditions:compress/diamatine_crystal_block",
        "actuallyadditions:compress/empowered_diamatine_crystal_block",
        "actuallyadditions:decompress/diamatine_crystal",
        "actuallyadditions:decompress/diamatine_crystal_shard",
        "actuallyadditions:decompress/empowered_diamatine_crystal",
    ):
        unlock = run("command", f"recipe give @s {recipe_id}")
        say(f"  recipe give {recipe_id} -> {json.dumps(unlock)}")
        if "Unlocked 1 recipe" not in " ".join(unlock.get("chat", [])):
            failures.append(f"{recipe_id} is not in the recipe book")
    craft(
        "diamatine crystal (9 shards -> 1 crystal)",
        [(diamatine_shard, 9)],
        [(diamatine_shard, NINE_CELLS)],
        {diamatine_shard: 0, diamatine_crystal: 1},
        result_item=diamatine_crystal,
    )
    empty_control(
        "control: eight diamatine shards (the pattern is one item short)",
        [(diamatine_shard, 8)],
        [(diamatine_shard, EIGHT_CELLS)],
    )
    empty_control(
        "control: a stick in the ninth diamatine shard cell (the pattern is item-checked)",
        [(diamatine_shard, 8), ("minecraft:stick", 1)],
        [(diamatine_shard, EIGHT_CELLS), ("minecraft:stick", [CENTRE])],
    )
    craft(
        "diamatine crystal block (9 crystals -> 1 block)",
        [(diamatine_crystal, 9)],
        [(diamatine_crystal, NINE_CELLS)],
        {diamatine_crystal: 0, diamatine_block: 1},
        result_item=diamatine_block,
    )
    craft(
        "diamatine block decompress (1 block -> 9 crystals)",
        [(diamatine_block, 1)],
        [(diamatine_block, [GRID["mm"]])],
        {diamatine_block: 0, diamatine_crystal: 9},
        result_item=diamatine_crystal,
        result_count=9,
    )
    craft(
        "empowered diamatine crystal block (9 empowered crystals -> 1 block)",
        [(diamatine_empowered, 9)],
        [(diamatine_empowered, NINE_CELLS)],
        {diamatine_empowered: 0, diamatine_empowered_block: 1},
        result_item=diamatine_empowered_block,
    )
    craft(
        "empowered diamatine block decompress (1 block -> 9 empowered crystals)",
        [(diamatine_empowered_block, 1)],
        [(diamatine_empowered_block, [GRID["mm"]])],
        {diamatine_empowered_block: 0, diamatine_empowered: 9},
        result_item=diamatine_empowered,
        result_count=9,
    )
    craft(
        "diamatine shard decompress (1 crystal -> 9 shards)",
        [(diamatine_crystal, 1)],
        [(diamatine_crystal, [GRID["mm"]])],
        {diamatine_crystal: 0, diamatine_shard: 9},
        result_item=diamatine_shard,
        result_count=9,
    )

    # W (0.2.58): the Void crystal block family - the same jar ladder over
    # void_crystal. The Restonia row proves the rule; this row proves the data.
    void_shard = "actuallyadditions:void_crystal_shard"
    void_crystal = "actuallyadditions:void_crystal"
    void_block = "actuallyadditions:void_crystal_block"
    void_empowered = "actuallyadditions:empowered_void_crystal"
    void_empowered_block = "actuallyadditions:empowered_void_crystal_block"
    if selftest_void:
        # The inverted assertion: the compress leg "makes nothing". It passes
        # only on a package without the recipe, so this run must fail.
        setup([(void_shard, 9)])
        place(void_shard, NINE_CELLS)
        got = result()
        say(f"  SELFTEST void: nine shards -> {json.dumps(got)}")
        if got is not None:
            raise SystemExit(
                f"FAIL: SELFTEST void: nine shards made {got.get('item')} x{got.get('count')} "
                "(the real assertion); the flipped assertion 'the grid stays empty' fails, so "
                "the real one can fail (selftest: must fail)"
            )
        raise SystemExit(
            "FAIL: SELFTEST void: the flipped assertion passed (no crystal), so it proves nothing"
        )
    for recipe_id in (
        "actuallyadditions:compress/void_crystal",
        "actuallyadditions:compress/void_crystal_block",
        "actuallyadditions:compress/empowered_void_crystal_block",
        "actuallyadditions:decompress/void_crystal",
        "actuallyadditions:decompress/void_crystal_shard",
        "actuallyadditions:decompress/empowered_void_crystal",
    ):
        unlock = run("command", f"recipe give @s {recipe_id}")
        say(f"  recipe give {recipe_id} -> {json.dumps(unlock)}")
        if "Unlocked 1 recipe" not in " ".join(unlock.get("chat", [])):
            failures.append(f"{recipe_id} is not in the recipe book")
    craft(
        "void crystal (9 shards -> 1 crystal)",
        [(void_shard, 9)],
        [(void_shard, NINE_CELLS)],
        {void_shard: 0, void_crystal: 1},
        result_item=void_crystal,
    )
    empty_control(
        "control: eight void shards (the pattern is one item short)",
        [(void_shard, 8)],
        [(void_shard, EIGHT_CELLS)],
    )
    empty_control(
        "control: a stick in the ninth void shard cell (the pattern is item-checked)",
        [(void_shard, 8), ("minecraft:stick", 1)],
        [(void_shard, EIGHT_CELLS), ("minecraft:stick", [CENTRE])],
    )
    craft(
        "void crystal block (9 crystals -> 1 block)",
        [(void_crystal, 9)],
        [(void_crystal, NINE_CELLS)],
        {void_crystal: 0, void_block: 1},
        result_item=void_block,
    )
    craft(
        "void block decompress (1 block -> 9 crystals)",
        [(void_block, 1)],
        [(void_block, [GRID["mm"]])],
        {void_block: 0, void_crystal: 9},
        result_item=void_crystal,
        result_count=9,
    )
    craft(
        "empowered void crystal block (9 empowered crystals -> 1 block)",
        [(void_empowered, 9)],
        [(void_empowered, NINE_CELLS)],
        {void_empowered: 0, void_empowered_block: 1},
        result_item=void_empowered_block,
    )
    craft(
        "empowered void block decompress (1 block -> 9 empowered crystals)",
        [(void_empowered_block, 1)],
        [(void_empowered_block, [GRID["mm"]])],
        {void_empowered_block: 0, void_empowered: 9},
        result_item=void_empowered,
        result_count=9,
    )
    craft(
        "void shard decompress (1 crystal -> 9 shards)",
        [(void_crystal, 1)],
        [(void_crystal, [GRID["mm"]])],
        {void_crystal: 0, void_shard: 9},
        result_item=void_shard,
        result_count=9,
    )

    # X (0.2.59): the Emeradic crystal block family - the same jar ladder over
    # emeradic_crystal. The Restonia row proves the rule; this row proves the data.
    emeradic_shard = "actuallyadditions:emeradic_crystal_shard"
    emeradic_crystal = "actuallyadditions:emeradic_crystal"
    emeradic_block = "actuallyadditions:emeradic_crystal_block"
    emeradic_empowered = "actuallyadditions:empowered_emeradic_crystal"
    emeradic_empowered_block = "actuallyadditions:empowered_emeradic_crystal_block"
    if selftest_emeradic:
        # The inverted assertion: the compress leg "makes nothing". It passes
        # only on a package without the recipe, so this run must fail.
        setup([(emeradic_shard, 9)])
        place(emeradic_shard, NINE_CELLS)
        got = result()
        say(f"  SELFTEST emeradic: nine shards -> {json.dumps(got)}")
        if got is not None:
            raise SystemExit(
                f"FAIL: SELFTEST emeradic: nine shards made {got.get('item')} x{got.get('count')} "
                "(the real assertion); the flipped assertion 'the grid stays empty' fails, so "
                "the real one can fail (selftest: must fail)"
            )
        raise SystemExit(
            "FAIL: SELFTEST emeradic: the flipped assertion passed (no crystal), so it proves nothing"
        )
    for recipe_id in (
        "actuallyadditions:compress/emeradic_crystal",
        "actuallyadditions:compress/emeradic_crystal_block",
        "actuallyadditions:compress/empowered_emeradic_crystal_block",
        "actuallyadditions:decompress/emeradic_crystal",
        "actuallyadditions:decompress/emeradic_crystal_shard",
        "actuallyadditions:decompress/empowered_emeradic_crystal",
    ):
        unlock = run("command", f"recipe give @s {recipe_id}")
        say(f"  recipe give {recipe_id} -> {json.dumps(unlock)}")
        if "Unlocked 1 recipe" not in " ".join(unlock.get("chat", [])):
            failures.append(f"{recipe_id} is not in the recipe book")
    craft(
        "emeradic crystal (9 shards -> 1 crystal)",
        [(emeradic_shard, 9)],
        [(emeradic_shard, NINE_CELLS)],
        {emeradic_shard: 0, emeradic_crystal: 1},
        result_item=emeradic_crystal,
    )
    empty_control(
        "control: eight emeradic shards (the pattern is one item short)",
        [(emeradic_shard, 8)],
        [(emeradic_shard, EIGHT_CELLS)],
    )
    empty_control(
        "control: a stick in the ninth emeradic shard cell (the pattern is item-checked)",
        [(emeradic_shard, 8), ("minecraft:stick", 1)],
        [(emeradic_shard, EIGHT_CELLS), ("minecraft:stick", [CENTRE])],
    )
    craft(
        "emeradic crystal block (9 crystals -> 1 block)",
        [(emeradic_crystal, 9)],
        [(emeradic_crystal, NINE_CELLS)],
        {emeradic_crystal: 0, emeradic_block: 1},
        result_item=emeradic_block,
    )
    craft(
        "emeradic block decompress (1 block -> 9 crystals)",
        [(emeradic_block, 1)],
        [(emeradic_block, [GRID["mm"]])],
        {emeradic_block: 0, emeradic_crystal: 9},
        result_item=emeradic_crystal,
        result_count=9,
    )
    craft(
        "empowered emeradic crystal block (9 empowered crystals -> 1 block)",
        [(emeradic_empowered, 9)],
        [(emeradic_empowered, NINE_CELLS)],
        {emeradic_empowered: 0, emeradic_empowered_block: 1},
        result_item=emeradic_empowered_block,
    )
    craft(
        "empowered emeradic block decompress (1 block -> 9 empowered crystals)",
        [(emeradic_empowered_block, 1)],
        [(emeradic_empowered_block, [GRID["mm"]])],
        {emeradic_empowered_block: 0, emeradic_empowered: 9},
        result_item=emeradic_empowered,
        result_count=9,
    )
    craft(
        "emeradic shard decompress (1 crystal -> 9 shards)",
        [(emeradic_crystal, 1)],
        [(emeradic_crystal, [GRID["mm"]])],
        {emeradic_crystal: 0, emeradic_shard: 9},
        result_item=emeradic_shard,
        result_count=9,
    )

    # Y (0.2.60): the Enori crystal block family - the same jar ladder over
    # enori_crystal, the sixth and last family. The Restonia row proves the
    # rule; this row proves the data.
    enori_shard = "actuallyadditions:enori_crystal_shard"
    enori_crystal = "actuallyadditions:enori_crystal"
    enori_block = "actuallyadditions:enori_crystal_block"
    enori_empowered = "actuallyadditions:empowered_enori_crystal"
    enori_empowered_block = "actuallyadditions:empowered_enori_crystal_block"
    if selftest_enori:
        # The inverted assertion: the compress leg "makes nothing". It passes
        # only on a package without the recipe, so this run must fail.
        setup([(enori_shard, 9)])
        place(enori_shard, NINE_CELLS)
        got = result()
        say(f"  SELFTEST enori: nine shards -> {json.dumps(got)}")
        if got is not None:
            raise SystemExit(
                f"FAIL: SELFTEST enori: nine shards made {got.get('item')} x{got.get('count')} "
                "(the real assertion); the flipped assertion 'the grid stays empty' fails, so "
                "the real one can fail (selftest: must fail)"
            )
        raise SystemExit(
            "FAIL: SELFTEST enori: the flipped assertion passed (no crystal), so it proves nothing"
        )
    for recipe_id in (
        "actuallyadditions:compress/enori_crystal",
        "actuallyadditions:compress/enori_crystal_block",
        "actuallyadditions:compress/empowered_enori_crystal_block",
        "actuallyadditions:decompress/enori_crystal",
        "actuallyadditions:decompress/enori_crystal_shard",
        "actuallyadditions:decompress/empowered_enori_crystal",
    ):
        unlock = run("command", f"recipe give @s {recipe_id}")
        say(f"  recipe give {recipe_id} -> {json.dumps(unlock)}")
        if "Unlocked 1 recipe" not in " ".join(unlock.get("chat", [])):
            failures.append(f"{recipe_id} is not in the recipe book")
    craft(
        "enori crystal (9 shards -> 1 crystal)",
        [(enori_shard, 9)],
        [(enori_shard, NINE_CELLS)],
        {enori_shard: 0, enori_crystal: 1},
        result_item=enori_crystal,
    )
    empty_control(
        "control: eight enori shards (the pattern is one item short)",
        [(enori_shard, 8)],
        [(enori_shard, EIGHT_CELLS)],
    )
    empty_control(
        "control: a stick in the ninth enori shard cell (the pattern is item-checked)",
        [(enori_shard, 8), ("minecraft:stick", 1)],
        [(enori_shard, EIGHT_CELLS), ("minecraft:stick", [CENTRE])],
    )
    craft(
        "enori crystal block (9 crystals -> 1 block)",
        [(enori_crystal, 9)],
        [(enori_crystal, NINE_CELLS)],
        {enori_crystal: 0, enori_block: 1},
        result_item=enori_block,
    )
    craft(
        "enori block decompress (1 block -> 9 crystals)",
        [(enori_block, 1)],
        [(enori_block, [GRID["mm"]])],
        {enori_block: 0, enori_crystal: 9},
        result_item=enori_crystal,
        result_count=9,
    )
    craft(
        "empowered enori crystal block (9 empowered crystals -> 1 block)",
        [(enori_empowered, 9)],
        [(enori_empowered, NINE_CELLS)],
        {enori_empowered: 0, enori_empowered_block: 1},
        result_item=enori_empowered_block,
    )
    craft(
        "empowered enori block decompress (1 block -> 9 empowered crystals)",
        [(enori_empowered_block, 1)],
        [(enori_empowered_block, [GRID["mm"]])],
        {enori_empowered_block: 0, enori_empowered: 9},
        result_item=enori_empowered,
        result_count=9,
    )
    craft(
        "enori shard decompress (1 crystal -> 9 shards)",
        [(enori_crystal, 1)],
        [(enori_crystal, [GRID["mm"]])],
        {enori_crystal: 0, enori_shard: 9},
        result_item=enori_shard,
        result_count=9,
    )

    # A: the deliverable craft.
    craft(
        "coal generator (6 cobblestone + 2 iron casings + 1 coal)",
        [("minecraft:cobblestone", 8), ("actuallyadditions:iron_casing", 4), ("minecraft:coal", 2)],
        [
            ("minecraft:cobblestone", C_CELLS),
            ("actuallyadditions:iron_casing", CASING_CELLS),
            ("minecraft:coal", [CENTRE]),
        ],
        {
            "minecraft:cobblestone": 2,
            "actuallyadditions:iron_casing": 2,
            "minecraft:coal": 1,
            "actuallyadditions:coal_generator": 1,
        },
    )

    # B: the brief's differential — an iron ingot where a casing goes.
    empty_control(
        "control: iron ingots where the casings go",
        [("minecraft:cobblestone", 8), ("minecraft:iron_ingot", 4), ("minecraft:coal", 2)],
        [
            ("minecraft:cobblestone", C_CELLS),
            ("minecraft:iron_ingot", CASING_CELLS),
            ("minecraft:coal", [CENTRE]),
        ],
    )

    # C: a tag member that is not plain cobblestone.
    craft(
        "coal generator from mossy cobblestone (a c:cobblestones member)",
        [("minecraft:mossy_cobblestone", 8), ("actuallyadditions:iron_casing", 4),
         ("minecraft:coal", 2)],
        [
            ("minecraft:mossy_cobblestone", C_CELLS),
            ("actuallyadditions:iron_casing", CASING_CELLS),
            ("minecraft:coal", [CENTRE]),
        ],
        {
            "minecraft:mossy_cobblestone": 2,
            "actuallyadditions:iron_casing": 2,
            "minecraft:coal": 1,
            "actuallyadditions:coal_generator": 1,
        },
    )

    # D: a block the tag must not contain.
    empty_control(
        "control: stone in the cobblestone cells (not a c:cobblestones member)",
        [("minecraft:stone", 8), ("actuallyadditions:iron_casing", 4), ("minecraft:coal", 2)],
        [
            ("minecraft:stone", C_CELLS),
            ("actuallyadditions:iron_casing", CASING_CELLS),
            ("minecraft:coal", [CENTRE]),
        ],
    )

    # E: the Crusher's recipe, whose last key the Atomic Reconstructor's beam now makes (0.2.6).
    craft(
        "crusher (2 restonia + 2 flint + 2 cobblestone + 2 coils + 1 casing)",
        [("actuallyadditions:restonia_crystal", 4), ("minecraft:flint", 4),
         ("minecraft:cobblestone", 4), ("actuallyadditions:basic_coil", 4),
         ("actuallyadditions:iron_casing", 2)],
        [
            ("actuallyadditions:restonia_crystal", CRUSHER_CELLS["r"]),
            ("minecraft:flint", CRUSHER_CELLS["f"]),
            ("minecraft:cobblestone", CRUSHER_CELLS["c"]),
            ("actuallyadditions:basic_coil", CRUSHER_CELLS["b"]),
            ("actuallyadditions:iron_casing", CRUSHER_CELLS["i"]),
        ],
        {
            "actuallyadditions:restonia_crystal": 2,
            "minecraft:flint": 2,
            "minecraft:cobblestone": 2,
            "actuallyadditions:basic_coil": 2,
            "actuallyadditions:iron_casing": 1,
            "actuallyadditions:crusher": 1,
        },
        result_item="actuallyadditions:crusher",
    )

    # F: the Iron Casing's own recipe (0.2.5), from the two convention tags and the gem.
    craft(
        "iron casing (4 iron ingots + 4 sticks + 1 black quartz)",
        [("minecraft:iron_ingot", 6), ("minecraft:stick", 6),
         ("actuallyadditions:black_quartz", 3)],
        [
            ("minecraft:iron_ingot", IRON_CELLS),
            ("minecraft:stick", ROD_CELLS),
            ("actuallyadditions:black_quartz", [CENTRE]),
        ],
        {
            "minecraft:iron_ingot": 2,
            "minecraft:stick": 2,
            "actuallyadditions:black_quartz": 2,
            "actuallyadditions:iron_casing": 1,
        },
        result_item="actuallyadditions:iron_casing",
    )

    # G: `#c:ingots/iron` is a tag, not a wildcard — a gold ingot in its cells crafts nothing.
    empty_control(
        "control: gold ingots where #c:ingots/iron goes (not a member)",
        [("minecraft:gold_ingot", 6), ("minecraft:stick", 6),
         ("actuallyadditions:black_quartz", 3)],
        [
            ("minecraft:gold_ingot", IRON_CELLS),
            ("minecraft:stick", ROD_CELLS),
            ("actuallyadditions:black_quartz", [CENTRE]),
        ],
    )

    # H: likewise `#c:rods/wooden` — an iron ingot is not a rod.
    empty_control(
        "control: iron ingots where #c:rods/wooden goes (not a member)",
        [("minecraft:iron_ingot", 6), ("minecraft:coal", 4),
         ("actuallyadditions:black_quartz", 3)],
        [
            ("minecraft:iron_ingot", IRON_CELLS),
            ("minecraft:coal", ROD_CELLS),
            ("actuallyadditions:black_quartz", [CENTRE]),
        ],
    )

    # I: the Atomic Reconstructor's own recipe (0.2.6), `IRI / RCR / IRI`.
    craft(
        "atomic reconstructor (4 iron ingots + 4 redstone + 1 iron casing)",
        [("minecraft:iron_ingot", 6), ("minecraft:redstone", 6),
         ("actuallyadditions:iron_casing", 2)],
        [
            ("minecraft:iron_ingot", IRON_CELLS),
            ("minecraft:redstone", REDSTONE_CELLS),
            ("actuallyadditions:iron_casing", [CENTRE]),
        ],
        {
            "minecraft:iron_ingot": 2,
            "minecraft:redstone": 2,
            "actuallyadditions:iron_casing": 1,
            "actuallyadditions:atomic_reconstructor": 1,
        },
        result_item="actuallyadditions:atomic_reconstructor",
    )

    # J: its two tag keys are not wildcards — gold ingots where `#c:ingots/iron` goes …
    empty_control(
        "control: gold ingots where #c:ingots/iron goes (not a member)",
        [("minecraft:gold_ingot", 6), ("minecraft:redstone", 6),
         ("actuallyadditions:iron_casing", 2)],
        [
            ("minecraft:gold_ingot", IRON_CELLS),
            ("minecraft:redstone", REDSTONE_CELLS),
            ("actuallyadditions:iron_casing", [CENTRE]),
        ],
    )

    # … and glowstone dust where `#c:dusts/redstone` goes.
    empty_control(
        "control: glowstone dust where #c:dusts/redstone goes (not a member)",
        [("minecraft:iron_ingot", 6), ("minecraft:glowstone_dust", 6),
         ("actuallyadditions:iron_casing", 2)],
        [
            ("minecraft:iron_ingot", IRON_CELLS),
            ("minecraft:glowstone_dust", REDSTONE_CELLS),
            ("actuallyadditions:iron_casing", [CENTRE]),
        ],
    )

    # K (0.2.10): the lens's own recipe, `GGG/GBG/GGG`, eight `#c:glass_blocks` members and one
    # Black Quartz. One crafted lens is left in the inventory for the e2e's lens-slot phase.
    lens_unlock = run("command", "recipe give @s actuallyadditions:lens")
    say(f"  recipe give actuallyadditions:lens -> {json.dumps(lens_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(lens_unlock.get("chat", [])):
        failures.append("actuallyadditions:lens is not in the recipe book")
    GLASS_CELLS = [GRID[c] for c in ("tl", "tm", "tr", "ml", "mr", "bl", "bm", "br")]
    # #c:glass_blocks is a tag, not a wildcard: stone in the eight cells crafts nothing. This
    # control runs *before* the craft, whose `setup` clears the inventory and leaves the lens.
    empty_control(
        "control: stone where #c:glass_blocks goes (not a member)",
        [("minecraft:stone", 8), ("actuallyadditions:black_quartz", 1)],
        [
            ("minecraft:stone", GLASS_CELLS),
            ("actuallyadditions:black_quartz", [CENTRE]),
        ],
    )
    craft(
        "lens (8 glass + 1 black quartz)",
        [("minecraft:glass", 8), ("actuallyadditions:black_quartz", 1)],
        [
            ("minecraft:glass", GLASS_CELLS),
            ("actuallyadditions:black_quartz", [CENTRE]),
        ],
        {
            "minecraft:glass": 0,
            "actuallyadditions:black_quartz": 0,
            "actuallyadditions:lens": 1,
        },
        result_item="actuallyadditions:lens",
    )

    # L (0.2.24): the Oil Generator's own recipe, `CIC/CAC/CIC` — the Coal Generator's pattern
    # with canola where the coal goes.
    oil_unlock = run("command", "recipe give @s actuallyadditions:oil_generator")
    say(f"  recipe give actuallyadditions:oil_generator -> {json.dumps(oil_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(oil_unlock.get("chat", [])):
        failures.append("actuallyadditions:oil_generator is not in the recipe book")
    empty_control(
        "control: a stick in the centre where the canola goes",
        [("minecraft:cobblestone", 8), ("actuallyadditions:iron_casing", 4), ("minecraft:stick", 2)],
        [
            ("minecraft:cobblestone", C_CELLS),
            ("actuallyadditions:iron_casing", CASING_CELLS),
            ("minecraft:stick", [CENTRE]),
        ],
    )
    craft(
        "oil generator (6 cobblestone + 2 iron casings + 1 canola)",
        [("minecraft:cobblestone", 8), ("actuallyadditions:iron_casing", 4),
         ("actuallyadditions:canola", 2)],
        [
            ("minecraft:cobblestone", C_CELLS),
            ("actuallyadditions:iron_casing", CASING_CELLS),
            ("actuallyadditions:canola", [CENTRE]),
        ],
        {
            "minecraft:cobblestone": 2,
            "actuallyadditions:iron_casing": 2,
            "actuallyadditions:canola": 1,
            "actuallyadditions:oil_generator": 1,
        },
        result_item="actuallyadditions:oil_generator",
    )

    # M (0.2.28): the fluid pair's own recipes, `BFB` / `BPB` — unblocked now that the
    # Auto-Breaker and Auto-Placer ship (slice 23 carried the machines without them).
    ROW_CELLS = [GRID["ml"], GRID["mm"], GRID["mr"]]
    for fluid_id, middle_item in (
        ("actuallyadditions:fluid_collector", "actuallyadditions:breaker"),
        ("actuallyadditions:fluid_placer", "actuallyadditions:placer"),
    ):
        fluid_unlock = run("command", f"recipe give @s {fluid_id}")
        say(f"  recipe give {fluid_id} -> {json.dumps(fluid_unlock)}")
        if "Unlocked 1 recipe" not in " ".join(fluid_unlock.get("chat", [])):
            failures.append(f"{fluid_id} is not in the recipe book")
        empty_control(
            f"control: a stick in the middle where the {middle_item} goes ({fluid_id})",
            [("minecraft:bucket", 4), ("minecraft:stick", 2)],
            [
                ("minecraft:bucket", [ROW_CELLS[0], ROW_CELLS[2]]),
                ("minecraft:stick", [ROW_CELLS[1]]),
            ],
        )
        craft(
            f"{fluid_id} (2 buckets + 1 " + middle_item.rsplit(":", 1)[-1] + ")",
            [("minecraft:bucket", 4), (middle_item, 2)],
            [
                ("minecraft:bucket", [ROW_CELLS[0], ROW_CELLS[2]]),
                (middle_item, [ROW_CELLS[1]]),
            ],
            {
                "minecraft:bucket": 2,
                middle_item: 1,
                fluid_id: 1,
            },
            result_item=fluid_id,
        )

    # N (0.2.47): the rice products. The jar's rice_dough is a shapeless 3 rice -> 2 dough;
    # two rice is the control that proves the count is checked, not just the item.
    dough_unlock = run("command", "recipe give @s actuallyadditions:rice_dough")
    say(f"  recipe give actuallyadditions:rice_dough -> {json.dumps(dough_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(dough_unlock.get("chat", [])):
        failures.append("actuallyadditions:rice_dough is not in the recipe book")
    # Off the diagonal: the diagonal is paper's (the shaped recipe wins there),
    # and dough is shapeless, so an L proves it just as well.
    craft(
        "rice dough (3 rice, shapeless)",
        [("actuallyadditions:rice", 6)],
        [("actuallyadditions:rice", [GRID["tl"], GRID["tm"], GRID["ml"]])],
        {"actuallyadditions:rice": 3, "actuallyadditions:rice_dough": 2},
        result_item="actuallyadditions:rice_dough",
        result_count=2,
    )
    empty_control(
        "control: two rice in the dough grid (the recipe wants three)",
        [("actuallyadditions:rice", 4)],
        [("actuallyadditions:rice", [GRID["tl"], GRID["br"]])],
    )

    # O (0.2.47): the two slimeball crosses, 4 dough around a water bucket or a potion. The
    # water bucket is the remainder case: it must come back as an empty bucket (vanilla's
    # crafting remainder), so the bucket is counted in the inventory AND in the grid.
    def bucket_total() -> int:
        n = count("minecraft:bucket")
        for slot in slots():
            if 100 <= slot["slot"] <= 108 and slot.get("item") == "minecraft:bucket":
                n += slot.get("count", 0)
        return n

    for recipe_id, filler in (("actuallyadditions:rice_slime", "minecraft:water_bucket"),
                              ("actuallyadditions:rice_slime_potion", "minecraft:potion")):
        slime_unlock = run("command", f"recipe give @s {recipe_id}")
        say(f"  recipe give {recipe_id} -> {json.dumps(slime_unlock)}")
        if "Unlocked 1 recipe" not in " ".join(slime_unlock.get("chat", [])):
            failures.append(f"{recipe_id} is not in the recipe book")
        craft(
            f"rice slimeball ({recipe_id.rsplit(':', 1)[-1]}, 4 dough + {filler})",
            [("actuallyadditions:rice_dough", 6), (filler, 2)],
            [
                ("actuallyadditions:rice_dough", [GRID["tm"], GRID["ml"], GRID["mr"], GRID["bm"]]),
                (filler, [CENTRE]),
            ],
            {
                "actuallyadditions:rice_dough": 2,
                filler: 1,
                "actuallyadditions:rice_slimeball": 1,
            },
            result_item="actuallyadditions:rice_slimeball",
            expect_grid_empty=False,
        )
        if filler == "minecraft:water_bucket":
            buckets = bucket_total()
            say(f"  the water bucket's remainder: {buckets} empty bucket(s) back")
            if buckets != 1:
                failures.append(f"the water bucket did not come back as one empty bucket ({buckets})")
    empty_control(
        "control: a stick where one rice dough goes in the slime cross",
        [("actuallyadditions:rice_dough", 6), ("minecraft:water_bucket", 2),
         ("minecraft:stick", 2)],
        [
            ("actuallyadditions:rice_dough", [GRID["tm"], GRID["ml"], GRID["mr"]]),
            ("minecraft:stick", [GRID["bm"]]),
            ("minecraft:water_bucket", [CENTRE]),
        ],
    )

    # P (0.2.48): the jar's rice_paper, `R  `/` R `/`  R` -> 3 paper. Rice off the
    # diagonal is the control: the pattern is checked, not just the rice item.
    paper_unlock = run("command", "recipe give @s actuallyadditions:rice_paper")
    say(f"  recipe give actuallyadditions:rice_paper -> {json.dumps(paper_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(paper_unlock.get("chat", [])):
        failures.append("actuallyadditions:rice_paper is not in the recipe book")
    craft(
        "rice paper (3 rice on the diagonal)",
        [("actuallyadditions:rice", 6)],
        [("actuallyadditions:rice", [GRID["tl"], GRID["mm"], GRID["br"]])],
        {"actuallyadditions:rice": 3, "minecraft:paper": 3},
        result_item="minecraft:paper",
        result_count=3,
    )
    if selftest_ricepaper:
        made = count("minecraft:paper")
        if made:
            raise SystemExit(
                f"FAIL: SELFTEST ricepaper: the table made {made} paper from 3 rice (the real "
                "assertion); the flipped assertion 'it makes none' fails, so the real one can fail"
            )
        raise SystemExit(
            "FAIL: SELFTEST ricepaper: the flipped assertion passed (no paper made), so it proves nothing"
        )
    # The dough recipe is shapeless, so off-diagonal rice still matches it: the
    # control proves the paper preference is the diagonal's pattern, not a
    # blanket override of the rice recipes.
    craft(
        "control: rice off the diagonal still makes dough",
        [("actuallyadditions:rice", 5)],
        [("actuallyadditions:rice", [GRID["tl"], GRID["tm"], GRID["br"]])],
        {"actuallyadditions:rice": 2, "actuallyadditions:rice_dough": 2},
        result_item="actuallyadditions:rice_dough",
        result_count=2,
    )

    # R (0.2.49): the Advanced Coil, 8 gold nuggets around a Basic Coil - with the
    # Enori Crystal one of the two Empowerer-chain keys three machine recipes
    # named as missing. The stick control proves the ring is item-checked.
    coil_unlock = run("command", "recipe give @s actuallyadditions:advanced_coil")
    say(f"  recipe give actuallyadditions:advanced_coil -> {json.dumps(coil_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(coil_unlock.get("chat", [])):
        failures.append("actuallyadditions:advanced_coil is not in the recipe book")
    craft(
        "advanced coil (8 gold nuggets + 1 basic coil)",
        [("minecraft:gold_nugget", 8), ("actuallyadditions:basic_coil", 1)],
        [
            ("minecraft:gold_nugget", [GRID["tl"], GRID["tm"], GRID["tr"], GRID["ml"],
                                       GRID["mr"], GRID["bl"], GRID["bm"], GRID["br"]]),
            ("actuallyadditions:basic_coil", [GRID["mm"]]),
        ],
        {"minecraft:gold_nugget": 0, "actuallyadditions:basic_coil": 0,
         "actuallyadditions:advanced_coil": 1},
        result_item="actuallyadditions:advanced_coil",
    )
    empty_control(
        "control: a stick where a gold nugget goes in the coil ring",
        [("minecraft:gold_nugget", 8), ("actuallyadditions:basic_coil", 1),
         ("minecraft:stick", 1)],
        [
            ("minecraft:gold_nugget", [GRID["tl"], GRID["tm"], GRID["tr"], GRID["ml"],
                                       GRID["mr"], GRID["bl"], GRID["bm"]]),
            ("minecraft:stick", [GRID["br"]]),
            ("actuallyadditions:basic_coil", [GRID["mm"]]),
        ],
    )

    # S (0.2.49): the three machine recipes that named the two chain items as
    # their missing keys are now carried and craft. Each grid is the jar's.
    press_unlock = run("command", "recipe give @s actuallyadditions:canola_press")
    say(f"  recipe give actuallyadditions:canola_press -> {json.dumps(press_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(press_unlock.get("chat", [])):
        failures.append("actuallyadditions:canola_press is not in the recipe book")
    craft(
        "canola press (CEC/CXC/CAC)",
        [("minecraft:cobblestone", 6), ("actuallyadditions:enori_crystal", 1),
         ("actuallyadditions:canola", 1), ("actuallyadditions:advanced_coil", 1)],
        [
            ("minecraft:cobblestone", [GRID["tl"], GRID["tr"], GRID["ml"], GRID["mr"],
                                       GRID["bl"], GRID["br"]]),
            ("actuallyadditions:enori_crystal", [GRID["tm"]]),
            ("actuallyadditions:canola", [GRID["mm"]]),
            ("actuallyadditions:advanced_coil", [GRID["bm"]]),
        ],
        {"minecraft:cobblestone": 0, "actuallyadditions:enori_crystal": 0,
         "actuallyadditions:canola": 0, "actuallyadditions:advanced_coil": 0,
         "actuallyadditions:canola_press": 1},
        result_item="actuallyadditions:canola_press",
    )
    empty_control(
        "control: a stick where the enori crystal goes in the press grid",
        [("minecraft:cobblestone", 6), ("actuallyadditions:canola", 1),
         ("actuallyadditions:advanced_coil", 1), ("minecraft:stick", 1)],
        [
            ("minecraft:cobblestone", [GRID["tl"], GRID["tr"], GRID["ml"], GRID["mr"],
                                       GRID["bl"], GRID["br"]]),
            ("minecraft:stick", [GRID["tm"]]),
            ("actuallyadditions:canola", [GRID["mm"]]),
            ("actuallyadditions:advanced_coil", [GRID["bm"]]),
        ],
    )
    double_unlock = run("command", "recipe give @s actuallyadditions:crusher_double")
    say(f"  recipe give actuallyadditions:crusher_double -> {json.dumps(double_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(double_unlock.get("chat", [])):
        failures.append("actuallyadditions:crusher_double is not in the recipe book")
    craft(
        "double crusher (SAS/CIC/SAS)",
        [("minecraft:cobblestone", 4), ("actuallyadditions:advanced_coil", 2),
         ("actuallyadditions:crusher", 2), ("actuallyadditions:iron_casing", 1)],
        [
            ("minecraft:cobblestone", [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
            ("actuallyadditions:advanced_coil", [GRID["tm"], GRID["bm"]]),
            ("actuallyadditions:crusher", [GRID["ml"], GRID["mr"]]),
            ("actuallyadditions:iron_casing", [GRID["mm"]]),
        ],
        {"minecraft:cobblestone": 0, "actuallyadditions:advanced_coil": 0,
         "actuallyadditions:crusher": 0, "actuallyadditions:iron_casing": 0,
         "actuallyadditions:crusher_double": 1},
        result_item="actuallyadditions:crusher_double",
    )
    furnace_unlock = run("command", "recipe give @s actuallyadditions:powered_furnace")
    say(f"  recipe give actuallyadditions:powered_furnace -> {json.dumps(furnace_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(furnace_unlock.get("chat", [])):
        failures.append("actuallyadditions:powered_furnace is not in the recipe book")
    craft(
        "powered furnace (EXC/FIF/CXE)",
        [("actuallyadditions:enori_crystal", 2), ("actuallyadditions:basic_coil", 2),
         ("minecraft:cobblestone", 2), ("minecraft:furnace", 2),
         ("actuallyadditions:iron_casing", 1)],
        [
            ("actuallyadditions:enori_crystal", [GRID["tl"], GRID["br"]]),
            ("actuallyadditions:basic_coil", [GRID["tm"], GRID["bm"]]),
            ("minecraft:cobblestone", [GRID["tr"], GRID["bl"]]),
            ("minecraft:furnace", [GRID["ml"], GRID["mr"]]),
            ("actuallyadditions:iron_casing", [GRID["mm"]]),
        ],
        {"actuallyadditions:enori_crystal": 0, "actuallyadditions:basic_coil": 0,
         "minecraft:cobblestone": 0, "minecraft:furnace": 0,
         "actuallyadditions:iron_casing": 0, "actuallyadditions:powered_furnace": 1},
        result_item="actuallyadditions:powered_furnace",
    )

    # Z (0.2.67): the Energizer, the Enervator and the single battery. All three
    # recipes resolve from ids this package ships (advanced_coil, iron_casing,
    # restonia_crystal, enori_crystal), so each unlocks and crafts; a stick in
    # the energizer's casing cell is the control. Runs before the seeds phase,
    # which must be last (it leaves its seeds in the inventory for e2e.sh).
    energizer_unlock = run("command", "recipe give @s actuallyadditions:energizer")
    say(f"  recipe give actuallyadditions:energizer -> {json.dumps(energizer_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(energizer_unlock.get("chat", [])):
        failures.append("actuallyadditions:energizer is not in the recipe book")
    craft(
        "energizer (R R / A I A / R R)",
        [("actuallyadditions:restonia_crystal", 4),
         ("actuallyadditions:advanced_coil", 2),
         ("actuallyadditions:iron_casing", 1)],
        [
            ("actuallyadditions:restonia_crystal",
             [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
            ("actuallyadditions:advanced_coil", [GRID["ml"], GRID["mr"]]),
            ("actuallyadditions:iron_casing", [GRID["mm"]]),
        ],
        {"actuallyadditions:restonia_crystal": 0, "actuallyadditions:advanced_coil": 0,
         "actuallyadditions:iron_casing": 0, "actuallyadditions:energizer": 1},
        result_item="actuallyadditions:energizer",
    )
    empty_control(
        "control: a stick where the iron casing goes in the energizer grid",
        [("actuallyadditions:restonia_crystal", 4),
         ("actuallyadditions:advanced_coil", 2),
         ("minecraft:stick", 1)],
        [
            ("actuallyadditions:restonia_crystal",
             [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
            ("actuallyadditions:advanced_coil", [GRID["ml"], GRID["mr"]]),
            ("minecraft:stick", [GRID["mm"]]),
        ],
    )
    enervator_unlock = run("command", "recipe give @s actuallyadditions:enervator")
    say(f"  recipe give actuallyadditions:enervator -> {json.dumps(enervator_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(enervator_unlock.get("chat", [])):
        failures.append("actuallyadditions:enervator is not in the recipe book")
    craft(
        "enervator ( R / A I A / R )",
        [("actuallyadditions:restonia_crystal", 2),
         ("actuallyadditions:advanced_coil", 2),
         ("actuallyadditions:iron_casing", 1)],
        [
            ("actuallyadditions:restonia_crystal", [GRID["tm"], GRID["bm"]]),
            ("actuallyadditions:advanced_coil", [GRID["ml"], GRID["mr"]]),
            ("actuallyadditions:iron_casing", [GRID["mm"]]),
        ],
        {"actuallyadditions:restonia_crystal": 0, "actuallyadditions:advanced_coil": 0,
         "actuallyadditions:iron_casing": 0, "actuallyadditions:enervator": 1},
        result_item="actuallyadditions:enervator",
    )
    battery_unlock = run("command", "recipe give @s actuallyadditions:single_battery")
    say(f"  recipe give actuallyadditions:single_battery -> {json.dumps(battery_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(battery_unlock.get("chat", [])):
        failures.append("actuallyadditions:single_battery is not in the recipe book")
    craft(
        "single battery ( R / I C I / I I I)",
        [("actuallyadditions:restonia_crystal", 1),
         ("actuallyadditions:enori_crystal", 5),
         ("actuallyadditions:advanced_coil", 1)],
        [
            ("actuallyadditions:restonia_crystal", [GRID["tm"]]),
            ("actuallyadditions:enori_crystal",
             [GRID["ml"], GRID["mr"], GRID["bl"], GRID["bm"], GRID["br"]]),
            ("actuallyadditions:advanced_coil", [GRID["mm"]]),
        ],
        {"actuallyadditions:restonia_crystal": 0, "actuallyadditions:enori_crystal": 0,
         "actuallyadditions:advanced_coil": 0, "actuallyadditions:single_battery": 1},
        result_item="actuallyadditions:single_battery",
    )
    empty_control(
        "control: a stick where the advanced coil goes in the battery grid",
        [("actuallyadditions:restonia_crystal", 1),
         ("actuallyadditions:enori_crystal", 5),
         ("minecraft:stick", 1)],
        [
            ("actuallyadditions:restonia_crystal", [GRID["tm"]]),
            ("actuallyadditions:enori_crystal",
             [GRID["ml"], GRID["mr"], GRID["bl"], GRID["bm"], GRID["br"]]),
            ("minecraft:stick", [GRID["mm"]]),
        ],
    )

    # Z (0.2.68): the Battery Box, shapeless from the Energizer, the Enervator and a
    # Basic Coil - all shipped - so it unlocks and crafts; a stick where the coil
    # goes is the control.
    box_unlock = run("command", "recipe give @s actuallyadditions:battery_box")
    say(f"  recipe give actuallyadditions:battery_box -> {json.dumps(box_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(box_unlock.get("chat", [])):
        failures.append("actuallyadditions:battery_box is not in the recipe book")
    craft(
        "battery box (energizer + enervator + basic coil, shapeless)",
        [("actuallyadditions:energizer", 1),
         ("actuallyadditions:enervator", 1),
         ("actuallyadditions:basic_coil", 1)],
        [
            ("actuallyadditions:energizer", [GRID["tl"]]),
            ("actuallyadditions:enervator", [GRID["tm"]]),
            ("actuallyadditions:basic_coil", [GRID["tr"]]),
        ],
        {"actuallyadditions:energizer": 0, "actuallyadditions:enervator": 0,
         "actuallyadditions:basic_coil": 0, "actuallyadditions:battery_box": 1},
        result_item="actuallyadditions:battery_box",
    )
    empty_control(
        "control: a stick where the basic coil goes in the battery box grid",
        [("actuallyadditions:energizer", 1),
         ("actuallyadditions:enervator", 1),
         ("minecraft:stick", 1)],
        [
            ("actuallyadditions:energizer", [GRID["tl"]]),
            ("actuallyadditions:enervator", [GRID["tm"]]),
            ("minecraft:stick", [GRID["tr"]]),
        ],
    )

    # Z2 (0.2.69): the Energy Laser Relay network. The basic relay is
    # `OBO/RCR/OBO` (obsidian tag, redstone-block tag, Restonia crystal, Advanced Coil)
    # and makes four; the advanced and extreme tiers upgrade one relay with two
    # crystals of their own; the wrench is the linking tool.
    relay_unlock = run("command", "recipe give @s actuallyadditions:laser_relay")
    say(f"  recipe give actuallyadditions:laser_relay -> {json.dumps(relay_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(relay_unlock.get("chat", [])):
        failures.append("actuallyadditions:laser_relay is not in the recipe book")
    craft(
        "laser relay ( O B O / R C R / O B O )",
        [("minecraft:obsidian", 4), ("minecraft:redstone_block", 2),
         ("actuallyadditions:restonia_crystal", 2), ("actuallyadditions:advanced_coil", 1)],
        [
            ("minecraft:obsidian", [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
            ("minecraft:redstone_block", [GRID["tm"], GRID["bm"]]),
            ("actuallyadditions:restonia_crystal", [GRID["ml"], GRID["mr"]]),
            ("actuallyadditions:advanced_coil", [GRID["mm"]]),
        ],
        {"minecraft:obsidian": 0, "minecraft:redstone_block": 0,
         "actuallyadditions:restonia_crystal": 0, "actuallyadditions:advanced_coil": 0,
         "actuallyadditions:laser_relay": 4},
        result_item="actuallyadditions:laser_relay", result_count=4,
    )
    craft(
        "advanced laser relay ( I / X R X / I )",
        [("actuallyadditions:enori_crystal", 2), ("actuallyadditions:restonia_crystal", 2),
         ("actuallyadditions:laser_relay", 1)],
        [
            ("actuallyadditions:enori_crystal", [GRID["tm"], GRID["bm"]]),
            ("actuallyadditions:restonia_crystal", [GRID["ml"], GRID["mr"]]),
            ("actuallyadditions:laser_relay", [GRID["mm"]]),
        ],
        {"actuallyadditions:enori_crystal": 0, "actuallyadditions:restonia_crystal": 0,
         "actuallyadditions:laser_relay": 0, "actuallyadditions:laser_relay_advanced": 1},
        result_item="actuallyadditions:laser_relay_advanced",
    )
    craft(
        "extreme laser relay ( I / X R X / I )",
        [("actuallyadditions:empowered_diamatine_crystal", 2),
         ("actuallyadditions:restonia_crystal", 2), ("actuallyadditions:laser_relay_advanced", 1)],
        [
            ("actuallyadditions:empowered_diamatine_crystal", [GRID["tm"], GRID["bm"]]),
            ("actuallyadditions:restonia_crystal", [GRID["ml"], GRID["mr"]]),
            ("actuallyadditions:laser_relay_advanced", [GRID["mm"]]),
        ],
        {"actuallyadditions:empowered_diamatine_crystal": 0,
         "actuallyadditions:restonia_crystal": 0, "actuallyadditions:laser_relay_advanced": 0,
         "actuallyadditions:laser_relay_extreme": 1},
        result_item="actuallyadditions:laser_relay_extreme",
    )
    craft(
        "laser wrench ( C / S / S )",
        [("actuallyadditions:advanced_coil", 1), ("actuallyadditions:enori_crystal", 2)],
        [
            ("actuallyadditions:advanced_coil", [GRID["tl"]]),
            ("actuallyadditions:enori_crystal", [GRID["mm"], GRID["br"]]),
        ],
        {"actuallyadditions:advanced_coil": 0, "actuallyadditions:enori_crystal": 0,
         "actuallyadditions:laser_wrench": 1},
        result_item="actuallyadditions:laser_wrench",
    )
    # Slice 71 (0.2.71): the advanced item relay, shapeless from the item relay, an
    # Advanced Coil and Black Quartz. The basic item relay's own recipe is a laser
    # conversion of the fluid relay (out of scope), so the harness gives the item relay.
    item_relay_unlock = run("command", "recipe give @s actuallyadditions:laser_relay_item_advanced")
    say(f"  recipe give actuallyadditions:laser_relay_item_advanced -> {json.dumps(item_relay_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(item_relay_unlock.get("chat", [])):
        failures.append("actuallyadditions:laser_relay_item_advanced is not in the recipe book")
    craft(
        "advanced item relay (item relay + advanced coil + black quartz, shapeless)",
        [("actuallyadditions:laser_relay_item", 1),
         ("actuallyadditions:advanced_coil", 1),
         ("actuallyadditions:black_quartz", 1)],
        [
            ("actuallyadditions:laser_relay_item", [GRID["tl"]]),
            ("actuallyadditions:advanced_coil", [GRID["tm"]]),
            ("actuallyadditions:black_quartz", [GRID["tr"]]),
        ],
        {"actuallyadditions:laser_relay_item": 0, "actuallyadditions:advanced_coil": 0,
         "actuallyadditions:black_quartz": 0,
         "actuallyadditions:laser_relay_item_advanced": 1},
        result_item="actuallyadditions:laser_relay_item_advanced",
    )
    # Slice 70 (0.2.70): the range upgrade the relay's slot reads, `GGC/RCR/CGG`
    # (Restonia crystals, Advanced Coils, compasses) -> two.
    craft(
        "laser range upgrade ( G G C / R C R / C G G )",
        [("actuallyadditions:restonia_crystal", 4), ("actuallyadditions:advanced_coil", 3),
         ("minecraft:compass", 2)],
        [
            ("actuallyadditions:restonia_crystal", [GRID["tl"], GRID["tm"], GRID["bm"], GRID["br"]]),
            ("actuallyadditions:advanced_coil", [GRID["tr"], GRID["mm"], GRID["bl"]]),
            ("minecraft:compass", [GRID["ml"], GRID["mr"]]),
        ],
        {"actuallyadditions:restonia_crystal": 0, "actuallyadditions:advanced_coil": 0,
         "minecraft:compass": 0, "actuallyadditions:laser_upgrade_range": 2},
        result_item="actuallyadditions:laser_upgrade_range", result_count=2,
    )
    empty_control(
        "control: a stick where the compass goes in the range-upgrade grid",
        [("actuallyadditions:restonia_crystal", 4), ("actuallyadditions:advanced_coil", 3),
         ("minecraft:stick", 2)],
        [
            ("actuallyadditions:restonia_crystal", [GRID["tl"], GRID["tm"], GRID["bm"], GRID["br"]]),
            ("actuallyadditions:advanced_coil", [GRID["tr"], GRID["mm"], GRID["bl"]]),
            ("minecraft:stick", [GRID["ml"], GRID["mr"]]),
        ],
    )
    empty_control(
        "control: a stick where the Advanced Coil goes in the relay grid",
        [("minecraft:obsidian", 4), ("minecraft:redstone_block", 2),
         ("actuallyadditions:restonia_crystal", 2), ("minecraft:stick", 1)],
        [
            ("minecraft:obsidian", [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
            ("minecraft:redstone_block", [GRID["tm"], GRID["bm"]]),
            ("actuallyadditions:restonia_crystal", [GRID["ml"], GRID["mr"]]),
            ("minecraft:stick", [GRID["mm"]]),
        ],
    )

    # Slice 76 (0.2.76): the Shock Suppressor, `OAO/ACA/OAO` (O = `#c:obsidians`,
    # A = `empowered_void_crystal`, C = `advanced_coil`). All shipped, so it unlocks
    # and crafts; the obsidian cells use `minecraft:crying_obsidian` (the tag's
    # second member) and the control puts a stick in the coil cell and stone in the
    # obsidian cells.
    shock_unlock = run("command", "recipe give @s actuallyadditions:shock_suppressor")
    say(f"  recipe give actuallyadditions:shock_suppressor -> {json.dumps(shock_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(shock_unlock.get("chat", [])):
        failures.append("actuallyadditions:shock_suppressor is not in the recipe book")
    craft(
        "shock suppressor ( O A O / A C A / O A O )",
        [("minecraft:crying_obsidian", 4),
         ("actuallyadditions:empowered_void_crystal", 4),
         ("actuallyadditions:advanced_coil", 1)],
        [
            ("minecraft:crying_obsidian", [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
            ("actuallyadditions:empowered_void_crystal",
             [GRID["tm"], GRID["ml"], GRID["mr"], GRID["bm"]]),
            ("actuallyadditions:advanced_coil", [GRID["mm"]]),
        ],
        {"minecraft:crying_obsidian": 0, "actuallyadditions:empowered_void_crystal": 0,
         "actuallyadditions:advanced_coil": 0, "actuallyadditions:shock_suppressor": 1},
        result_item="actuallyadditions:shock_suppressor",
    )
    empty_control(
        "control: a stick where the advanced coil goes in the shock suppressor grid",
        [("minecraft:obsidian", 4), ("actuallyadditions:empowered_void_crystal", 4),
         ("minecraft:stick", 1)],
        [
            ("minecraft:obsidian", [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
            ("actuallyadditions:empowered_void_crystal",
             [GRID["tm"], GRID["ml"], GRID["mr"], GRID["bm"]]),
            ("minecraft:stick", [GRID["mm"]]),
        ],
    )

    # Slice 77 (0.2.77): the Heat Collector, `IRI/AEA/ICI` (I = `minecraft:iron_bars`,
    # R = `minecraft:repeater`, A = `advanced_coil`, E = `enori_crystal`,
    # C = `iron_casing`). All shipped, so it unlocks and crafts; the control puts a stick
    # in the enori cell.
    heat_unlock = run("command", "recipe give @s actuallyadditions:heat_collector")
    say(f"  recipe give actuallyadditions:heat_collector -> {json.dumps(heat_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(heat_unlock.get("chat", [])):
        failures.append("actuallyadditions:heat_collector is not in the recipe book")
    craft(
        "heat collector ( I R I / A E A / I C I )",
        [("minecraft:iron_bars", 4), ("minecraft:repeater", 1),
         ("actuallyadditions:advanced_coil", 2), ("actuallyadditions:enori_crystal", 1),
         ("actuallyadditions:iron_casing", 1)],
        [
            ("minecraft:iron_bars", [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
            ("minecraft:repeater", [GRID["tm"]]),
            ("actuallyadditions:advanced_coil", [GRID["ml"], GRID["mr"]]),
            ("actuallyadditions:enori_crystal", [GRID["mm"]]),
            ("actuallyadditions:iron_casing", [GRID["bm"]]),
        ],
        {"minecraft:iron_bars": 0, "minecraft:repeater": 0,
         "actuallyadditions:advanced_coil": 0, "actuallyadditions:enori_crystal": 0,
         "actuallyadditions:iron_casing": 0, "actuallyadditions:heat_collector": 1},
        result_item="actuallyadditions:heat_collector",
    )
    empty_control(
        "control: a stick where the enori crystal goes in the heat collector grid",
        [("minecraft:iron_bars", 4), ("minecraft:repeater", 1),
         ("actuallyadditions:advanced_coil", 2), ("minecraft:stick", 1),
         ("actuallyadditions:iron_casing", 1)],
        [
            ("minecraft:iron_bars", [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
            ("minecraft:repeater", [GRID["tm"]]),
            ("actuallyadditions:advanced_coil", [GRID["ml"], GRID["mr"]]),
            ("minecraft:stick", [GRID["mm"]]),
            ("actuallyadditions:iron_casing", [GRID["bm"]]),
        ],
    )

    # Slice 78 (0.2.78): the Leaf Generator, `CIC/ELE/CAC` (C = `enori_crystal`,
    # I = `iron_casing`, E = `empowered_restonia_crystal_block`, L = `#minecraft:leaves`
    # as an oak leaf, A = `advanced_coil`). All shipped, so it unlocks and crafts; the
    # control puts a stick in the leaf cell.
    leaf_unlock = run("command", "recipe give @s actuallyadditions:leaf_generator")
    say(f"  recipe give actuallyadditions:leaf_generator -> {json.dumps(leaf_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(leaf_unlock.get("chat", [])):
        failures.append("actuallyadditions:leaf_generator is not in the recipe book")
    craft(
        "leaf generator ( C I C / E L E / C A C )",
        [("actuallyadditions:enori_crystal", 4), ("actuallyadditions:iron_casing", 1),
         ("actuallyadditions:empowered_restonia_crystal_block", 2),
         ("minecraft:oak_leaves", 1), ("actuallyadditions:advanced_coil", 1)],
        [
            ("actuallyadditions:enori_crystal",
             [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
            ("actuallyadditions:iron_casing", [GRID["tm"]]),
            ("actuallyadditions:empowered_restonia_crystal_block",
             [GRID["ml"], GRID["mr"]]),
            ("minecraft:oak_leaves", [GRID["mm"]]),
            ("actuallyadditions:advanced_coil", [GRID["bm"]]),
        ],
        {"actuallyadditions:enori_crystal": 0, "actuallyadditions:iron_casing": 0,
         "actuallyadditions:empowered_restonia_crystal_block": 0,
         "minecraft:oak_leaves": 0, "actuallyadditions:advanced_coil": 0,
         "actuallyadditions:leaf_generator": 1},
        result_item="actuallyadditions:leaf_generator",
    )
    empty_control(
        "control: a stick where the leaf goes in the leaf generator grid",
        [("actuallyadditions:enori_crystal", 4), ("actuallyadditions:iron_casing", 1),
         ("actuallyadditions:empowered_restonia_crystal_block", 2),
         ("minecraft:stick", 1), ("actuallyadditions:advanced_coil", 1)],
        [
            ("actuallyadditions:enori_crystal",
             [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
            ("actuallyadditions:iron_casing", [GRID["tm"]]),
            ("actuallyadditions:empowered_restonia_crystal_block",
             [GRID["ml"], GRID["mr"]]),
            ("minecraft:stick", [GRID["mm"]]),
            ("actuallyadditions:advanced_coil", [GRID["bm"]]),
        ],
    )

    # Slice 79 (0.2.79): the Bio Reactor, `EIE/ESE/EIE` (E = `empowered_enori_crystal` in the
    # four corners and the two side middles, I = `iron_casing` top and bottom, S =
    # `#minecraft:saplings` as an oak sapling in the centre). All shipped, so it unlocks and
    # crafts; the control puts a stick in the sapling cell.
    bio_unlock = run("command", "recipe give @s actuallyadditions:bio_reactor")
    say(f"  recipe give actuallyadditions:bio_reactor -> {json.dumps(bio_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(bio_unlock.get("chat", [])):
        failures.append("actuallyadditions:bio_reactor is not in the recipe book")
    craft(
        "bio reactor ( E I E / E S E / E I E )",
        [("actuallyadditions:empowered_enori_crystal", 6), ("actuallyadditions:iron_casing", 2),
         ("minecraft:oak_sapling", 1)],
        [
            ("actuallyadditions:empowered_enori_crystal",
             [GRID["tl"], GRID["tr"], GRID["ml"], GRID["mr"], GRID["bl"], GRID["br"]]),
            ("actuallyadditions:iron_casing", [GRID["tm"], GRID["bm"]]),
            ("minecraft:oak_sapling", [GRID["mm"]]),
        ],
        {"actuallyadditions:empowered_enori_crystal": 0, "actuallyadditions:iron_casing": 0,
         "minecraft:oak_sapling": 0, "actuallyadditions:bio_reactor": 1},
        result_item="actuallyadditions:bio_reactor",
    )
    empty_control(
        "control: a stick where the sapling goes in the bio reactor grid",
        [("actuallyadditions:empowered_enori_crystal", 6), ("actuallyadditions:iron_casing", 2),
         ("minecraft:stick", 1)],
        [
            ("actuallyadditions:empowered_enori_crystal",
             [GRID["tl"], GRID["tr"], GRID["ml"], GRID["mr"], GRID["bl"], GRID["br"]]),
            ("actuallyadditions:iron_casing", [GRID["tm"], GRID["bm"]]),
            ("minecraft:stick", [GRID["mm"]]),
        ],
    )

    # Slice 80 (0.2.80): the Firework Box, `GFG/SAS/CCC` (G = `#c:gunpowders` as gunpowder in
    # the two top corners, F = `minecraft:firework_rocket` top centre, S = `#c:rods/wooden` as
    # sticks in the two side middles, A = `actuallyadditions:iron_casing` centre, C =
    # `actuallyadditions:enori_crystal` in the whole bottom row). All shipped, so it unlocks
    # and crafts; the control puts a stick in one gunpowder cell.
    firework_unlock = run("command", "recipe give @s actuallyadditions:firework_box")
    say(f"  recipe give actuallyadditions:firework_box -> {json.dumps(firework_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(firework_unlock.get("chat", [])):
        failures.append("actuallyadditions:firework_box is not in the recipe book")
    craft(
        "firework box ( G F G / S A S / C C C )",
        [("minecraft:gunpowder", 2), ("minecraft:firework_rocket", 1),
         ("minecraft:stick", 2), ("actuallyadditions:iron_casing", 1),
         ("actuallyadditions:enori_crystal", 3)],
        [
            ("minecraft:gunpowder", [GRID["tl"], GRID["tr"]]),
            ("minecraft:firework_rocket", [GRID["tm"]]),
            ("minecraft:stick", [GRID["ml"], GRID["mr"]]),
            ("actuallyadditions:iron_casing", [GRID["mm"]]),
            ("actuallyadditions:enori_crystal", [GRID["bl"], GRID["bm"], GRID["br"]]),
        ],
        {"minecraft:gunpowder": 0, "minecraft:firework_rocket": 0, "minecraft:stick": 0,
         "actuallyadditions:iron_casing": 0, "actuallyadditions:enori_crystal": 0,
         "actuallyadditions:firework_box": 1},
        result_item="actuallyadditions:firework_box",
    )
    empty_control(
        "control: a stick where a gunpowder goes in the firework box grid",
        [("minecraft:stick", 3), ("minecraft:firework_rocket", 1),
         ("actuallyadditions:iron_casing", 1), ("actuallyadditions:enori_crystal", 3)],
        [
            ("minecraft:stick", [GRID["tl"], GRID["tr"], GRID["ml"], GRID["mr"]]),
            ("minecraft:firework_rocket", [GRID["tm"]]),
            ("actuallyadditions:iron_casing", [GRID["mm"]]),
            ("actuallyadditions:enori_crystal", [GRID["bl"], GRID["bm"], GRID["br"]]),
        ],
    )

    # Slice 81 (0.2.81): the sixteen colored lamps, `GCG/DBD/GCG` (G = glowstone in the four
    # corners, C = palis_crystal top and bottom middle, D = the colour's dye left and right
    # middle, B = black_quartz centre), each unlocks and crafts 6 of its own lamp with all nine
    # consumed; and the Lamp Controller, `RRR/RLR/RRR` (R = restonia_crystal in the eight ring
    # cells, L = a lamp from the `#actuallyadditions:lamps` tag in the centre), unlocks and crafts
    # 4. Controls: a stick in the white lamp's dye cell and a stick in the controller's centre
    # cell stay empty.
    for color in ("white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
                  "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"):
        lamp = f"actuallyadditions:lamp_{color}"
        lamp_unlock = run("command", f"recipe give @s {lamp}")
        if "Unlocked 1 recipe" not in " ".join(lamp_unlock.get("chat", [])):
            failures.append(f"{lamp} is not in the recipe book: {json.dumps(lamp_unlock)}")
        dye = f"minecraft:{color}_dye"
        craft(
            f"{color} lamp ( G C G / D B D / G C G )",
            [("minecraft:glowstone", 4), ("actuallyadditions:palis_crystal", 2), (dye, 2),
             ("actuallyadditions:black_quartz", 1)],
            [
                ("minecraft:glowstone", [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
                ("actuallyadditions:palis_crystal", [GRID["tm"], GRID["bm"]]),
                (dye, [GRID["ml"], GRID["mr"]]),
                ("actuallyadditions:black_quartz", [GRID["mm"]]),
            ],
            {"minecraft:glowstone": 0, "actuallyadditions:palis_crystal": 0, dye: 0,
             "actuallyadditions:black_quartz": 0, lamp: 6},
            result_item=lamp,
            result_count=6,
        )
    empty_control(
        "control: a stick where a dye goes in the white lamp grid",
        [("minecraft:glowstone", 4), ("actuallyadditions:palis_crystal", 2),
         ("minecraft:white_dye", 1), ("minecraft:stick", 1),
         ("actuallyadditions:black_quartz", 1)],
        [
            ("minecraft:glowstone", [GRID["tl"], GRID["tr"], GRID["bl"], GRID["br"]]),
            ("actuallyadditions:palis_crystal", [GRID["tm"], GRID["bm"]]),
            ("minecraft:white_dye", [GRID["ml"]]),
            ("minecraft:stick", [GRID["mr"]]),
            ("actuallyadditions:black_quartz", [GRID["mm"]]),
        ],
    )
    controller_unlock = run("command", "recipe give @s actuallyadditions:lamp_controller")
    say(f"  recipe give actuallyadditions:lamp_controller -> {json.dumps(controller_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(controller_unlock.get("chat", [])):
        failures.append("actuallyadditions:lamp_controller is not in the recipe book")
    craft(
        "lamp controller ( R R R / R L R / R R R )",
        [("actuallyadditions:restonia_crystal", 8), ("actuallyadditions:lamp_white", 1)],
        [
            ("actuallyadditions:restonia_crystal", EIGHT_CELLS),
            ("actuallyadditions:lamp_white", [CENTRE]),
        ],
        {"actuallyadditions:restonia_crystal": 0, "actuallyadditions:lamp_white": 0,
         "actuallyadditions:lamp_controller": 4},
        result_item="actuallyadditions:lamp_controller",
        result_count=4,
    )
    empty_control(
        "control: a stick where the lamp tag goes in the lamp controller grid",
        [("actuallyadditions:restonia_crystal", 8), ("minecraft:stick", 1)],
        [
            ("actuallyadditions:restonia_crystal", EIGHT_CELLS),
            ("minecraft:stick", [CENTRE]),
        ],
    )

    # Q (0.2.48): the jar's rice_seeds, shapeless one rice -> one seed. The stick
    # control runs first (its own setup clears the inventory); the seeds craft is
    # the last phase, so the crafted seeds stay in the inventory for tools/e2e.sh.
    empty_control(
        "control: a stick in the seeds grid (the recipe wants rice)",
        [("minecraft:stick", 2)],
        [("minecraft:stick", [GRID["mm"]])],
    )
    seeds_unlock = run("command", "recipe give @s actuallyadditions:rice_seeds")
    say(f"  recipe give actuallyadditions:rice_seeds -> {json.dumps(seeds_unlock)}")
    if "Unlocked 1 recipe" not in " ".join(seeds_unlock.get("chat", [])):
        failures.append("actuallyadditions:rice_seeds is not in the recipe book")
    craft(
        "rice seeds (1 rice, shapeless)",
        [("actuallyadditions:rice", 2)],
        [("actuallyadditions:rice", [GRID["mm"]])],
        {"actuallyadditions:rice": 1, "actuallyadditions:rice_seeds": 1},
        result_item="actuallyadditions:rice_seeds",
    )

    try:
        run("close")
    except SystemExit:
        pass
    wait(3)

    for failure in failures:
        print(f"FAIL: {failure}", file=sys.stderr)
    if failures:
        return 1
    print("recipe PASS: the Coal Generator's own recipe unlocks and crafts one machine from six "
          "cobblestone, two iron casings and a coal (all consumed, empty grid), also crafts from a "
          "mossy cobblestone tag member, and stays empty for iron ingots in the casing cells and "
          "for stone in the cobblestone cells; the Iron Casing's own recipe unlocks and crafts one "
          "casing from four iron ingots (#c:ingots/iron), four sticks (#c:rods/wooden) and one "
          "black quartz, all nine consumed, and stays empty for gold ingots in the ingot cells and "
          "coal in the rod cells; the Crusher's recipe — blocked on restonia_crystal until the "
          "0.2.6 beam could make one — now unlocks and crafts one machine from two restonia "
          "crystals, two flint, two cobblestone, two basic coils and one iron casing, all nine "
          "consumed; and the Atomic Reconstructor's own recipe unlocks and crafts one machine from "
          "four iron ingots, four redstone (#c:dusts/redstone) and one iron casing, all nine "
          "consumed, staying empty for gold ingots in the iron cells and glowstone dust in the "
          "redstone cells; and the lens (`GGG/GBG/GGG`) crafts from eight glass (a "
          "`c:glass_blocks` member) and one Black Quartz, all nine consumed, while stone in the "
          "glass cells stays empty; and the Oil Generator's own recipe (`CIC/CAC/CIC`) unlocks "
          "and crafts one machine from six cobblestone, two iron casings and one canola, all "
          "nine consumed, while a stick in the centre stays empty; and the Fluid "
          "Collector's and Fluid Placer's own recipes (`BFB`/`BPB`) unlock and craft one "
          "machine each from two buckets and the Auto-Breaker/Auto-Placer (all consumed), "
          "while a stick in the middle stays empty; and the rice products: a shapeless "
          "three rice crafts two rice dough (three consumed; two rice stays empty), and the "
          "two slimeball crosses (four dough around a water bucket or a potion) craft one "
          "rice slimeball each, the water bucket returning one empty bucket, while a stick "
          "in a dough cell stays empty; and the rice paper/seeds: a diagonal three rice "
          "crafts 3 paper (three consumed; rice off the diagonal still crafts dough, so the "
          "paper preference is the pattern), and a "
          "shapeless one rice crafts one rice_seeds (the rice consumed; a stick in its "
          "grid stays empty); and the Shock Suppressor crafts from four crying obsidian "
          "(#c:obsidians), four Empowered Void Crystals and one Advanced Coil (all consumed; "
          "a stick in the coil cell stays empty); and the Heat Collector crafts from four iron "
          "bars, one repeater, two Advanced Coils, one Enori Crystal and one Iron Casing (all "
          "consumed; a stick in the enori cell stays empty); and the Leaf Generator crafts from "
          "four Enori Crystals, one Iron Casing, two Empowered Restonia Crystal Blocks, one oak "
          "leaf (#minecraft:leaves) and one Advanced Coil (all consumed; a stick in the leaf "
          "cell stays empty); and the Bio Reactor crafts from six Empowered Enori Crystals, "
          "two Iron Casings and one oak sapling (#minecraft:saplings) (all consumed; a stick "
          "in the sapling cell stays empty); and the Firework Box crafts from two gunpowder "
          "(#c:gunpowders), one firework rocket, two sticks (#c:rods/wooden), one Iron Casing "
          "and three Enori Crystals (all consumed; a stick in a gunpowder cell stays empty); "
          "and the sixteen colored lamps each unlock and craft six of their own lamp from four "
          "glowstone, two Palis Crystals, two of the colour's dye and one Black Quartz (all "
          "consumed; a stick in a white-lamp dye cell stays empty), and the Lamp Controller "
          "crafts four from eight Restonia Crystals around any lamp (#actuallyadditions:lamps) "
          "(all consumed; a stick in the centre stays empty); "
          "and the Empowerer chain: the Advanced Coil crafts from eight "
          "gold nuggets around a Basic Coil (all consumed; a stick in the ring stays empty), "
          "and the three machines whose recipes named the chain items craft - the Canola "
          "Press from six cobblestone, one enori crystal, one canola and one Advanced Coil, "
          "the Double Crusher from four cobblestone, two Advanced Coils, two crushers and "
          "one iron casing, and the Powered Furnace from two enori crystals, two Basic "
          "Coils, two cobblestone, two furnaces and one iron casing (every ingredient "
          "consumed), while a stick in the press's enori cell stays empty; and the Energizer, the "
          "Enervator and the single battery each unlock and craft from their nine keys, "
          "every ingredient consumed, while a stick in the energizer's casing cell and "
          "one in the battery's coil cell stay empty; and the Energy Laser Relay network: "
          "the basic relay crafts four from the obsidian and redstone-block tags, two "
          "Restonia crystals and an Advanced Coil (all consumed; a stick in the coil cell "
          "stays empty), the advanced and extreme relays each upgrade one relay with two "
          "of their own crystals, and the Laser Wrench crafts from an Advanced Coil and "
          "two Enori crystals; and the range upgrade crafts two from four Restonia "
          "crystals, three Advanced Coils and two compasses (all consumed), while a stick "
          "in the compass cells stays empty")
    return 0


if __name__ == "__main__":
    sys.exit(main())
