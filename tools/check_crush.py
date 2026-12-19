#!/usr/bin/env python3
"""Sweep-coverage rule for the carried ``actuallyadditions:crushing`` table.

Every carried crushing recipe is read by the Crusher, but a recipe that is
never crafted is dead data (AGENTS.md, the parity rule). ``tools/crush-sweep.tsv``
is the coverage record the in-game sweep reads: one row per carried recipe,
with the input and the expected output(s) written independently of the tree
(from the jar's own files), and a ``covered_by`` column naming the leg that
exercises it (the sweep, or an earlier slice's machine leg).

The rule this tool enforces:

* every ``data/actuallyadditions/recipe/crushing/*.json`` has exactly one row,
  and no row names a recipe the tree does not carry (coverage cannot rot);
* each row's input, guaranteed result and chance result (id, count, chance)
  equal the carried JSON's -- a row that disagrees would make the in-game
  sweep assert something the machine does not do;
* every row's input id resolves: a vanilla item in 26.3's ``items.json``, or an
  item this package declares (the same resolution rule as
  ``check_recipe_keys.py``);
* ``covered_by`` is a known leg, and at least one row is ``sweep`` (the e2e's
  table-driven loop may never silently have nothing to run).

    python3 ports/actuallyadditions/tools/check_crush.py
    python3 .../check_crush.py --resources /path/to/26.3   # offline root

Exit 0 when the table is complete and agrees with the tree.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

PORT = Path(__file__).resolve().parents[1]
MOD = "actuallyadditions"
CRUSHING = PORT / "data" / MOD / "recipe" / "crushing"
SWEEP = PORT / "tools" / "crush-sweep.tsv"
KNOWN_LEGS = {"sweep", "e2e-slice1", "e2e-0.2.5", "e2e-0.2.47"}
DEFAULT_RESOURCES = Path(
    os.environ.get(
        "HORIZON_RES",
        "/home/adlf/Desktop/horizon/.local/horizon-client/26.3",
    )
)

failures: list[str] = []


def read_json(path: Path):
    return json.loads(path.read_text())


def declared_items(port: Path) -> set[str]:
    """Item ids this package declares (the check_recipe_keys.py rule)."""
    out: set[str] = set()
    for path in sorted((port / "data" / MOD / "horizon" / "item").glob("*.json")):
        out.add(f"{MOD}:{path.stem}")
    for path in sorted((port / "data" / MOD / "horizon" / "block").glob("*.json")):
        declaration = read_json(path)
        if isinstance(declaration, dict) and declaration.get("item") is True:
            out.add(f"{MOD}:{path.stem}")
    return out


def stack(entry: dict) -> tuple[str, int]:
    result = entry.get("result") or {}
    return str(result.get("id")), int(result.get("count") or 1)


def from_recipe(name: str, recipe: dict) -> dict[str, str]:
    """One carried crushing recipe as the TSV's fields."""
    ingredient = recipe.get("ingredient") or {}
    results = recipe.get("result") or []
    out0 = stack(results[0]) if results else ("", 0)
    row = {"recipe": name, "input": str(ingredient.get("item")), "out0": f"{out0[0]} x{out0[1]}"}
    if len(results) > 1:
        bonus = stack(results[1])
        chance = float(results[1].get("chance", 1.0))
        row["bonus"] = f"{bonus[0]} x{bonus[1]}@{chance}"
    else:
        row["bonus"] = "-"
    return row


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--resources", type=Path, default=DEFAULT_RESOURCES)
    args = parser.parse_args()

    if not SWEEP.exists():
        print(f"FAIL {SWEEP.relative_to(PORT)}: missing (the sweep's coverage record)")
        print("1 failure(s)")
        return 1
    rows: dict[str, dict[str, str]] = {}
    for number, line in enumerate(SWEEP.read_text().splitlines(), 1):
        if not line or line.startswith("#"):
            continue
        fields = line.split("\t")
        if len(fields) != 5:
            failures.append(f"crush-sweep.tsv:{number}: {len(fields)} field(s), want 5 (recipe input out0 bonus covered_by)")
            continue
        recipe, input_id, out0, bonus, covered = fields
        if recipe in rows:
            failures.append(f"crush-sweep.tsv:{number}: {recipe} listed twice")
            continue
        rows[recipe] = {"input": input_id, "out0": out0, "bonus": bonus, "covered_by": covered}

    carried: dict[str, dict[str, str]] = {}
    for path in sorted(CRUSHING.glob("*.json")):
        carried[path.stem] = from_recipe(path.stem, read_json(path))

    for name in sorted(set(rows) - set(carried)):
        failures.append(f"{name}: a sweep row for a recipe the tree does not carry")
    for name in sorted(set(carried) - set(rows)):
        failures.append(f"{name}: carried crushing recipe with no sweep row (a recipe never crafted is dead data)")

    items_path = args.resources / "items.json"
    vanilla: set[str] = set()
    if items_path.exists():
        vanilla = set(read_json(items_path))
    else:
        failures.append(f"{items_path}: missing item registry (pass --resources; never assume an id resolves)")
    declared = declared_items(PORT)

    for name in sorted(set(rows) & set(carried)):
        row, want = rows[name], carried[name]
        for field in ("input", "out0", "bonus"):
            if row[field] != want[field]:
                failures.append(f"{name}: {field} is {row[field]!r}, the carried recipe says {want[field]!r}")
        if row["covered_by"] not in KNOWN_LEGS:
            failures.append(f"{name}: covered_by {row['covered_by']!r} is not one of {sorted(KNOWN_LEGS)}")
        if vanilla and row["input"] not in vanilla and row["input"] not in declared:
            failures.append(f"{name}: input {row['input']} resolves to no item (vanilla registry + this package)")

    if not any(row["covered_by"] == "sweep" for row in rows.values()):
        failures.append("no row is covered_by sweep: the in-game sweep would run nothing")

    if failures:
        for failure in failures:
            print(f"FAIL {failure}")
        print(f"{len(failures)} failure(s)")
        return 1
    swept = sum(1 for row in rows.values() if row["covered_by"] == "sweep")
    print(f"ok crushing sweep: {len(rows)} carried recipe(s), {swept} swept in game now, "
          f"{len(rows) - swept} covered by an earlier leg, every row agrees with the tree")
    return 0


if __name__ == "__main__":
    sys.exit(main())
