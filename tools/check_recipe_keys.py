#!/usr/bin/env python3
"""Check that every carried crafting recipe's ingredients actually resolve.

A recipe is dead data when one of its keys names an item or a ``#tag`` no
registry has. Two measured shapes at this pin:

* a missing **tag** is fatal to the file — the loader logs ``recipes: invalid
  ingredient (unresolved tag or malformed input): "#c:cobblestones"`` and drops
  the whole recipe (that is how this port shipped a Coal Generator recipe nobody
  could craft for three versions);
* an unknown **item id** leaves the recipe registered but that key can never be
  satisfied, so the recipe is in the book and never crafts (0.2.4 measured
  exactly that for the Crusher, whose ``restonia_crystal`` is not in this slice:
  ``recipe give`` unlocked it, the grid stayed empty).

Neither ``cargo horizon-mod check`` nor a green unit test notices either: both run
before the game resolves tags.

The rule this tool enforces:

* an ingredient resolves when it is a vanilla item (26.3's ``items.json``), an
  item or block item this package declares, or a ``#tag`` this package declares
  with at least one member, or a tag the game itself ships (its members are read
  from the prepared root's own ``data/<ns>/tags/item`` files);
* every declared ``tags/item`` file must be non-empty, because the loader drops
  a tag with no values (the ``c:cobblestones`` trap);
* a recipe that *cannot* resolve yet must be named in ``tools/recipe-blockers.json``
  with the gap symbol it waits on, and a blocker that has become craftable is an
  error too — the record cannot rot into a lie.

The custom types' files live in their own folders. ``recipe/laser/*.json`` (0.2.6) are
checked too, including their **result**: a laser recipe whose result id the game does
not know is a beam that fires into nothing, which no unit test and no package check
would see. ``recipe/mininglens/*.json`` (0.2.11) are checked the same way — the miner lens reads
that table at runtime, and a result the game does not know makes the beam place nothing.
The ``crushing/`` files are the oldest carry and are covered by the in-game
legs instead (the crusher's own matcher, with ``rice`` the one their blocker records).

    python3 ports/actuallyadditions/tools/check_recipe_keys.py
    python3 .../check_recipe_keys.py --resources /path/to/26.3   # offline root

Exit 0 when every recipe is either craftable or explicitly blocked.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
from pathlib import Path

PORT = Path(__file__).resolve().parents[1]
MOD = "actuallyadditions"
# The miner lens's custom recipe folder (`data/actuallyadditions/recipe/mininglens/*.json`).
MINING_DIR = "mininglens"
DEFAULT_RESOURCES = Path(
    os.environ.get(
        "HORIZON_RES",
        "/home/adlf/Desktop/horizon/.local/horizon-client/26.3",
    )
)

# The item registry of the target game: `items.json` in the prepared resources.
# A missing file is an error, never "assume it resolves".


def read_json(path: Path) -> object:
    return json.loads(path.read_text())


def declared_items(port: Path) -> dict[str, str]:
    """Item ids this package declares, mapped to where they come from."""
    out: dict[str, str] = {}
    for path in sorted((port / "data" / MOD / "horizon" / "item").glob("*.json")):
        out[f"{MOD}:{path.stem}"] = f"horizon/item/{path.name}"
    for path in sorted((port / "data" / MOD / "horizon" / "block").glob("*.json")):
        declaration = read_json(path)
        # The engine gives a block its item unless the declaration says item:false
        # (content_declarations: "a block that leaves item out has its block item").
        if isinstance(declaration, dict) and declaration.get("item") is not False:
            out[f"{MOD}:{path.stem}"] = f"horizon/block/{path.name} (item)"
    return out


def declared_tags(port: Path) -> tuple[dict[str, list[str]], list[str]]:
    """Every `tags/item` file this package carries, and the empty ones."""
    tags: dict[str, list[str]] = {}
    empty: list[str] = []
    for path in sorted((port / "data").glob("*/tags/item/**/*.json")):
        data = read_json(path)
        values = data.get("values", []) if isinstance(data, dict) else []
        if not values:
            empty.append(str(path.relative_to(port)))
        relative = path.relative_to(port / "data").with_suffix("")
        # data/<ns>/tags/item/<path>.json is the tag <ns>:<path>
        parts = relative.parts
        namespace = parts[0]
        tag_path = "/".join(parts[3:])
        tags[f"{namespace}:{tag_path}"] = [str(v) for v in values]
    return tags, empty


def expand_tag(tag: str, tags: dict[str, list[str]], seen: set[str]) -> set[str]:
    """The item ids a tag (transitively) names, for the message only."""
    if tag in seen or tag not in tags:
        return set()
    seen.add(tag)
    out: set[str] = set()
    for value in tags[tag]:
        if value.startswith("#"):
            out |= expand_tag(value[1:], tags, seen)
        else:
            out.add(value)
    return out


def tag_exists(tag: str, tags: dict[str, list[str]]) -> bool:
    return tag in tags


def vanilla_tag_members(resources: Path, tag: str, seen: set[str] | None = None) -> set[str]:
    """The item ids a tag the game ships names (transitively), read from the prepared root."""
    if seen is None:
        seen = set()
    if tag in seen:
        return set()
    seen.add(tag)
    namespace, _, path = tag.partition(":")
    file = resources / "data" / namespace / "tags" / "item" / f"{path}.json"
    if not file.is_file():
        return set()
    try:
        values = read_json(file).get("values", [])
    except Exception:
        return set()
    out: set[str] = set()
    for value in values:
        name = str(value)
        if name.startswith("#"):
            out |= vanilla_tag_members(resources, name[1:], seen)
        else:
            out.add(name)
    return out


def resolved_members(tag: str, tags: dict[str, list[str]], resources: Path) -> set[str]:
    """A tag's members: this package's declaration plus the game's own tag, if any."""
    return expand_tag(tag, tags, set()) | vanilla_tag_members(resources, tag)


def ingredients(recipe: dict) -> list[tuple[str, str]]:
    """(kind, id) for every ingredient a shaped, shapeless or cooking recipe names."""
    entries: list[object] = []
    key = recipe.get("key")
    if isinstance(key, dict):
        entries.extend(key.values())
    # A cooking recipe (`smelting`, `blasting`, ...) names one `ingredient`; the plural
    # `ingredients` is a shapeless one's list.
    single = recipe.get("ingredient")
    if isinstance(single, (str, dict)):
        entries.append(single)
    ingredients = recipe.get("ingredients")
    if isinstance(ingredients, list):
        for entry in ingredients:
            if isinstance(entry, list):  # shapeless alternatives
                entries.extend(entry)
            else:
                entries.append(entry)
    out: list[tuple[str, str]] = []
    for entry in entries:
        if isinstance(entry, str):
            out.append(("tag" if entry.startswith("#") else "item", entry.lstrip("#")))
        elif isinstance(entry, dict):
            if "tag" in entry:
                out.append(("tag", str(entry["tag"])))
            elif "item" in entry:
                out.append(("item", str(entry["item"])))
    return out


def blockers(port: Path) -> dict[str, dict[str, str]]:
    path = port / "tools" / "recipe-blockers.json"
    if not path.is_file():
        return {}
    return read_json(path)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__,
                                     formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--port", type=Path, default=PORT)
    parser.add_argument("--resources", type=Path, default=DEFAULT_RESOURCES)
    args = parser.parse_args()

    items_json = args.resources / "items.json"
    if not items_json.is_file():
        print(f"cannot read the target item registry: {items_json}", file=sys.stderr)
        return 2
    vanilla = set(read_json(items_json))
    own = declared_items(args.port)
    tags, empty_tags = declared_tags(args.port)
    blocked = blockers(args.port)

    failures: list[str] = []
    for path in empty_tags:
        failures.append(
            f"{path}: a tag with no values is dropped at load; declare its members"
        )
    for tag, values in tags.items():
        for value in values:
            name = value.lstrip("#")
            if value.startswith("#"):
                if not tag_exists(name, tags) and not _vanilla_tag(args.resources, name):
                    failures.append(f"tag {tag}: names missing tag {value}")
            elif name not in vanilla and name not in own:
                failures.append(f"tag {tag}: names unknown item {value}")

    recipes = sorted((args.port / "data" / MOD / "recipe").glob("*.json"))
    if not recipes:
        failures.append("no crafting recipes found: this would pass vacuously")
    craftable: set[str] = set()
    for path in recipes:
        recipe = read_json(path)
        recipe_id = f"{MOD}:{path.stem}"
        unresolved: list[str] = []
        for kind, name in ingredients(recipe):
            if kind == "tag":
                members = resolved_members(name, tags, args.resources)
                if not members:
                    unresolved.append(f"#{name}")
                elif not any(m in vanilla or m in own for m in members):
                    unresolved.append(f"#{name}")
            elif name not in vanilla and name not in own:
                unresolved.append(name)
        if not unresolved:
            craftable.add(recipe_id)
            print(f"ok       {recipe_id}: every ingredient resolves")
            continue
        symbol = blocked.get(recipe_id, {}).get("blocked")
        if symbol:
            print(f"blocked  {recipe_id}: {symbol} — {', '.join(unresolved)}")
        else:
            failures.append(
                f"{recipe_id}: unresolved {', '.join(unresolved)}"
                " (a missing tag drops the recipe at load, an unknown item leaves it"
                " uncraftable; declare the item/tag or add a blocker)"
            )

    # A custom type's recipes live in their own folder (`recipe/laser/<result>.json`,
    # `recipe/crushing/<input>.json`). The laser recipes are checked here because the machine
    # reads them at runtime: an unresolved *ingredient* makes a conversion that never fires,
    # and a result id the game does not know makes one that fires into nothing — neither is
    # visible to `cargo horizon-mod check`. The crushing files are the port's oldest carry and
    # are covered by the in-game legs; `rice` is the one their own blocker records.
    laser_dir = args.port / "data" / MOD / "recipe" / "laser"
    lasers = sorted(laser_dir.glob("*.json")) if laser_dir.is_dir() else []
    extra_known: set[str] = set()
    for path in lasers:
        recipe = read_json(path)
        recipe_id = f"{MOD}:laser/{path.stem}"
        extra_known.add(recipe_id)
        unresolved = []
        energy = recipe.get("energy")
        if not isinstance(energy, int) or isinstance(energy, bool) or energy < 0:
            failures.append(f"{recipe_id}: 'energy' must be a non-negative integer, got {energy!r}")
        for kind, name in ingredients(recipe):
            if kind == "tag":
                members = resolved_members(name, tags, args.resources)
                if not members:
                    unresolved.append(f"#{name}")
                elif not any(m in vanilla or m in own for m in members):
                    unresolved.append(f"#{name}")
            elif name not in vanilla and name not in own:
                unresolved.append(name)
        result = recipe.get("result") if isinstance(recipe.get("result"), dict) else {}
        result_id = result.get("id")
        if not isinstance(result_id, str):
            unresolved.append("a result without an id")
        elif result_id not in vanilla and result_id not in own:
            unresolved.append(f"result {result_id}")
        if not unresolved:
            craftable.add(recipe_id)
            print(f"ok       {recipe_id}: every ingredient and its result resolve (laser)")
            continue
        symbol = blocked.get(recipe_id, {}).get("blocked")
        if symbol:
            print(f"blocked  {recipe_id}: {symbol} — {', '.join(unresolved)}")
        else:
            failures.append(
                f"{recipe_id}: unresolved {', '.join(unresolved)}"
                " (the beam would fire into nothing; declare the item/tag or add a blocker)"
            )

    # The miner lens's `actuallyadditions:mining_lens` table is read by the beam's own matcher at
    # runtime (`LensMining.invoke` → `MiningLensRecipe`). Like the laser table it is not a vanilla
    # shaped recipe, so no loader check covers it: an unresolved ingredient makes a recipe that can
    # never match, and a result this world does not know makes the beam place nothing. The weight
    # must be a non-negative integer or `WeightedRandom` cannot use the table at all.
    mining_dir = args.port / "data" / MOD / "recipe" / MINING_DIR
    mining = sorted(mining_dir.glob("*.json")) if mining_dir.is_dir() else []
    for path in mining:
        recipe = read_json(path)
        recipe_id = f"{MOD}:{MINING_DIR}/{path.stem}"
        extra_known.add(recipe_id)
        unresolved = []
        weight = recipe.get("weight")
        if not isinstance(weight, int) or isinstance(weight, bool) or weight < 0:
            failures.append(f"{recipe_id}: 'weight' must be a non-negative integer, got {weight!r}")
        for kind, name in ingredients(recipe):
            if kind == "tag":
                members = resolved_members(name, tags, args.resources)
                if not members:
                    unresolved.append(f"#{name}")
                elif not any(m in vanilla or m in own for m in members):
                    unresolved.append(f"#{name}")
            elif name not in vanilla and name not in own:
                unresolved.append(name)
        result = recipe.get("result") if isinstance(recipe.get("result"), dict) else {}
        result_id = result.get("id")
        if not isinstance(result_id, str):
            unresolved.append("a result without an id")
        elif result_id not in vanilla and result_id not in own:
            unresolved.append(f"result {result_id}")
        if not unresolved:
            craftable.add(recipe_id)
            print(f"ok       {recipe_id}: every ingredient and its result resolve (mining_lens)")
            continue
        symbol = blocked.get(recipe_id, {}).get("blocked")
        if symbol:
            print(f"blocked  {recipe_id}: {symbol} — {', '.join(unresolved)}")
        else:
            failures.append(
                f"{recipe_id}: unresolved {', '.join(unresolved)}"
                " (the beam would swap into nothing; declare the item/tag or add a blocker)"
            )

    # The Fermenting Barrel's `actuallyadditions:fermenting` table is read by the barrel's own
    # matcher at runtime (`recipe/fermenting/*.json`, fluid -> fluid). Like the laser table it
    # is not a vanilla recipe, so no loader check covers it: an unresolved fluid id makes a
    # recipe that can never match, and a non-positive amount or time makes one that can never
    # finish. Both fluids are tank-only keys declared in code (press.rs / barrel.rs), and
    # `minecraft:water`/`minecraft:lava` are the vanilla pair.
    fermenting_dir = args.port / "data" / MOD / "recipe" / "fermenting"
    fermenting = sorted(fermenting_dir.glob("*.json")) if fermenting_dir.is_dir() else []
    known_fluids = {
        "minecraft:water", "minecraft:lava",
        "actuallyadditions:canola_oil", "actuallyadditions:refined_canola_oil",
        "actuallyadditions:crystallized_oil", "actuallyadditions:empowered_oil",
    }
    for path in fermenting:
        recipe = read_json(path)
        recipe_id = f"{MOD}:fermenting/{path.stem}"
        extra_known.add(recipe_id)
        unresolved = []
        for side in ("ingredient", "result"):
            spec = recipe.get(side) if isinstance(recipe.get(side), dict) else {}
            fluid_id = spec.get("id")
            if not isinstance(fluid_id, str):
                unresolved.append(f"a {side} without an id")
            elif fluid_id not in known_fluids and fluid_id not in vanilla:
                unresolved.append(f"{side} {fluid_id}")
            amount = spec.get("amount")
            if not isinstance(amount, int) or isinstance(amount, bool) or amount <= 0:
                failures.append(f"{recipe_id}: {side} 'amount' must be a positive integer, got {amount!r}")
        time = recipe.get("time")
        if not isinstance(time, int) or isinstance(time, bool) or time <= 0:
            failures.append(f"{recipe_id}: 'time' must be a positive integer, got {time!r}")
        if not unresolved:
            craftable.add(recipe_id)
            print(f"ok       {recipe_id}: every fluid resolves (fermenting)")
            continue
        symbol = blocked.get(recipe_id, {}).get("blocked")
        if symbol:
            print(f"blocked  {recipe_id}: {symbol} — {', '.join(unresolved)}")
        else:
            failures.append(
                f"{recipe_id}: unresolved {', '.join(unresolved)}"
                " (the barrel would never match; declare the fluid or add a blocker)"
            )

    # The Oil Generator's `actuallyadditions:liquid_fuel` table is read by the generator's own
    # matcher at runtime (`recipe/liquid_fuel/*.json`: a fuel fluid, its charge amount, the
    # burn ticks and the total energy). An unresolved fluid id makes a recipe that can never
    # load, and a non-positive amount/burn time makes one that can never burn. All four fluids
    # are tank-only keys declared in code (press.rs / barrel.rs / oil.rs).
    liquid_fuel_dir = args.port / "data" / MOD / "recipe" / "liquid_fuel"
    liquid_fuels = sorted(liquid_fuel_dir.glob("*.json")) if liquid_fuel_dir.is_dir() else []
    for path in liquid_fuels:
        recipe = read_json(path)
        recipe_id = f"{MOD}:liquid_fuel/{path.stem}"
        extra_known.add(recipe_id)
        unresolved = []
        spec = recipe.get("fuel") if isinstance(recipe.get("fuel"), dict) else {}
        fluid_id = spec.get("id")
        if not isinstance(fluid_id, str):
            unresolved.append("a fuel without an id")
        elif fluid_id not in known_fluids and fluid_id not in vanilla:
            unresolved.append(f"fuel {fluid_id}")
        amount = spec.get("amount")
        if not isinstance(amount, int) or isinstance(amount, bool) or amount <= 0:
            failures.append(f"{recipe_id}: fuel 'amount' must be a positive integer, got {amount!r}")
        for key in ("burn_time",):
            value = recipe.get(key)
            if not isinstance(value, int) or isinstance(value, bool) or value <= 0:
                failures.append(f"{recipe_id}: '{key}' must be a positive integer, got {value!r}")
        total = recipe.get("total_energy")
        if not isinstance(total, int) or isinstance(total, bool) or total < 0:
            failures.append(f"{recipe_id}: 'total_energy' must be a non-negative integer, got {total!r}")
        if not unresolved:
            craftable.add(recipe_id)
            print(f"ok       {recipe_id}: every fluid resolves (liquid_fuel)")
            continue
        symbol = blocked.get(recipe_id, {}).get("blocked")
        if symbol:
            print(f"blocked  {recipe_id}: {symbol} — {', '.join(unresolved)}")
        else:
            failures.append(
                f"{recipe_id}: unresolved {', '.join(unresolved)}"
                " (the generator would never load it; declare the fluid or add a blocker)"
            )

    for recipe_id, record in blocked.items():
        if recipe_id in craftable:
            failures.append(
                f"{recipe_id}: blocked({record.get('blocked')}) is stale — the recipe resolves now;"
                " remove the blocker and prove it in game"
            )
        elif not any(path.stem == recipe_id.split(":", 1)[1].split("/")[-1] for path in recipes) \
                and recipe_id not in extra_known:
            failures.append(
                f"{recipe_id}: blocked({record.get('blocked')}) names no recipe in this package"
            )

    for failure in failures:
        print(f"FAIL     {failure}", file=sys.stderr)
    print(f"{len(recipes)} recipe(s), {len(craftable)} craftable, "
          f"{len(blocked)} blocked, {len(failures)} failure(s)")
    return 1 if failures else 0


def _vanilla_tag(resources: Path, tag: str) -> bool:
    """A tag the game itself ships (data/<ns>/tags/item/<path>.json)."""
    namespace, _, path = tag.partition(":")
    return (resources / "data" / namespace / "tags" / "item" / f"{path}.json").is_file()


if __name__ == "__main__":
    sys.exit(main())
