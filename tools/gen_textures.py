#!/usr/bin/env python3
"""Paint the port's own replacements for two jar textures that were Minecraft-derived.

The reviewer on PR #4148 blocked 0.2.74 because two textures under
`assets/actuallyadditions/textures/block/` were made from the game's own
textures:

  block/black_quartz_ore.png           was `block/stone.png` with the ore spots
                                       drawn on it (189 of 256 pixels unchanged);
                                       now the ore spots only, on a transparent
                                       background, layered over
                                       `minecraft:block/stone` in the block
                                       model (layer0 stone, layer1 ore spots).
  block/oil_generator_top_animation.png was `block/lava_still.png` frame 0 in
                                       another colour (same mask and bright/dark
                                       spots, brightness correlation 0.995); now
                                       four own-painted olive oil frames with
                                       drifting bubbles.

Both files are written deterministically with the Python standard library only
(zlib + struct); no jar, vanilla resource or old port texture is read.

Usage:
    python3 tools/gen_textures.py            # write the two textures
    python3 tools/gen_textures.py --check    # exit 1 if the tree differs
"""

from __future__ import annotations

import struct
import sys
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TEXTURES = ROOT / "assets/actuallyadditions/textures"

# The Black Quartz Ore's own ore spots (the 67 pixels the upstream artist drew
# over the stone base), on a transparent background.  The original file's
# stone-identical pixels (189 of 256) are gone; the block model layers this
# over minecraft:block/stone.  '.' is transparent.
ORE_PALETTE = {
    "A": (108, 108, 108, 255),
    "B": (53, 66, 79, 255),
    "C": (99, 99, 99, 255),
    "D": (122, 122, 122, 255),
    "E": (25, 27, 38, 255),
    "F": (44, 49, 66, 255),
    "G": (34, 36, 51, 255),
    "H": (89, 89, 89, 255),
    "I": (13, 13, 20, 255),
}
ORE_ROWS = [
    "................",
    "...A............",
    "...BC.....C.....",
    "...D.D....EA....",
    "....BFA..GD.....",
    "....FGFA.C..C...",
    ".....EEGD...BA..",
    "..H...IEIA.BGEA.",
    "..FA...ID.FGEIA.",
    "...GA.DD..GEID..",
    "...A..FH...IA...",
    "......GEA..AD...",
    ".......IC...IC..",
    ".......C....C...",
    "................",
    "................",
]

# The Oil Generator's top animation: four 16x16 frames (16x64 vertical strip,
# the existing .mcmeta's frametime 10 / interpolate true).  Our own dark olive
# oil palette and diagonal wave bands, with three bubbles drifting each frame.
OIL_PALETTE = {
    "a": (44, 37, 18, 255),
    "b": (56, 47, 23, 255),
    "c": (68, 57, 28, 255),
    "d": (36, 30, 15, 255),
    "e": (82, 69, 34, 255),
    "f": (98, 83, 41, 255),
    "g": (62, 52, 26, 255),
    "h": (74, 62, 31, 255),
}
OIL_FRAMES = [
    [
        "dabgcchabgbchdaa",
        "bgcchdafbghdaabg",
        "cghdabfdedaabgch",
        "cdabbgceadabchhd",
        "ababchddabghcdab",
        "abghddabgcchfbgb",
        "gcdhabgcchdfdegh",
        "hhdabcghdabbecda",
        "dabggcdabbgchada",
        "bggchababchddabg",
        "bchdfabghddabgcc",
        "hdaffecdhabgcchd",
        "aaffdeedabcghdab",
        "abceeeabggcdabbg",
        "ghcdebggchababch",
        "chabgbchdaabghdd",
    ],
    [
        "abgcchdabbghdaab",
        "bcghdabbgcdaabgc",
        "gcdabbgchadabchh",
        "hababchddafghcda",
        "aabghddabfdehabg",
        "bgcdhabgccedabbg",
        "chhdabcghdabbgcd",
        "hdabggcdabbgchad",
        "abggchabfbfhddab",
        "gbchdaafffdeabgc",
        "ghdaabffdeebgcch",
        "daabgcheeebcghda",
        "dabchhdaeggcdabb",
        "bghcdabggchababc",
        "cchabgbchdaabghd",
        "hdabbghdaabgcdha",
    ],
    [
        "abcghdabbgcdaabg",
        "ggcdabbgchadabch",
        "chababchddabghcd",
        "daabghddabgcchab",
        "abgcdhabgcchdabb",
        "gchhdabcghdabfgc",
        "hhdabggcdabbfdea",
        "dabggchababffeda",
        "bgbchdaabgffdeeg",
        "bghdaabgcdheeecc",
        "cdaabgchhdabeghd",
        "adabchhdfbggcdab",
        "abghcdafdechabab",
        "gcchabgbehdaabgh",
        "chdabbghdaabgcdh",
        "dabbgcdaabgchhda",
    ],
    [
        "bggcdabbgchadabc",
        "gchababchddabghc",
        "hdaabghddabgccha",
        "aabgcdhabgcchdab",
        "bgchhfabcghdabbg",
        "chhdfffgcdabbgch",
        "cdafffdeababchdd",
        "abgbeeeafbghddab",
        "bbghdeafdedhabgc",
        "gcdaabgcehdabcgh",
        "hadabchhdabggcda",
        "dabghcdabggchaba",
        "bgcchabgbchdaabg",
        "cchdabbghdaabgcd",
        "hdabbgcdaabgchhd",
        "abbgchadabchhdab",
    ],
]


def png(width: int, height: int, raw: bytes) -> bytes:
    def chunk(kind: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + kind
            + data
            + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
        )

    header = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", header)
        + chunk(b"IDAT", zlib.compress(raw, 9))
        + chunk(b"IEND", b"")
    )


def paint(
    rows: list[str],
    palette: dict[str, tuple[int, int, int, int]],
    transparent: str | None = None,
) -> bytes:
    width = len(rows[0])
    height = len(rows)
    raw = bytearray()
    for row in rows:
        if len(row) != width:
            raise SystemExit(f"ragged texture row: {row!r}")
        raw.append(0)  # PNG filter type 0
        for key in row:
            if transparent is not None and key == transparent:
                raw.extend((0, 0, 0, 0))
            else:
                raw.extend(palette[key])
    return png(width, height, bytes(raw))


def ore_overlay() -> bytes:
    if len(ORE_ROWS) != 16 or any(len(row) != 16 for row in ORE_ROWS):
        raise SystemExit("ore overlay rows must be 16x16")
    return paint(ORE_ROWS, ORE_PALETTE, transparent=".")


def oil_animation() -> bytes:
    if len(OIL_FRAMES) != 4:
        raise SystemExit("oil animation must have 4 frames")
    rows = [row for frame in OIL_FRAMES for row in frame]
    if len(rows) != 64 or any(len(row) != 16 for row in rows):
        raise SystemExit("oil animation frames must be 16x16")
    return paint(rows, OIL_PALETTE)


FILES = {
    "block/black_quartz_ore.png": ore_overlay,
    "block/oil_generator_top_animation.png": oil_animation,
}


def write_all() -> None:
    for relative, build in FILES.items():
        path = TEXTURES / relative
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(build())
        print(f"wrote {path.relative_to(ROOT)}")


def check() -> int:
    status = 0
    for relative, build in FILES.items():
        path = TEXTURES / relative
        want = build()
        if not path.exists():
            print(f"MISSING {path.relative_to(ROOT)}")
            status = 1
        elif path.read_bytes() != want:
            print(f"DIFFERS {path.relative_to(ROOT)}")
            status = 1
        else:
            print(f"OK {path.relative_to(ROOT)}")
    return status


def main() -> int:
    if "--check" in sys.argv[1:]:
        return check()
    write_all()
    return 0


if __name__ == "__main__":
    sys.exit(main())
