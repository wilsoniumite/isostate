"""Make the showcase island's built-in map (crates/isostate-viewer/assets/showcase.txt).

usage: python crates/isostate-viewer/assets/showcase_map.py [--check] [--out PATH]

The map is plain text, one character to a node of the simulation's grid (500 m, four to a cell),
and can be drawn on by hand; this script is how the built-in one was drawn, so that it can be
changed by changing a number here rather than a hundred lines of characters. Every part of the
island is set below, in nodes (x across, y down), with what it is for:

  the fair's ground (D)      FAIR, where everything is set out (showcase/fair.rs lays it out; the
                             fair test says if it no longer fits, and by how much)
  the island's body          BODY, an ellipse with a ragged coast round the fair
  the water bay              COAST, the straight south coast west of BAY_EAST, and the creeks cut
                             into it north of it, each a case of narrow water, named; at its east
                             end a tideway with saltmarsh at its mouth and above it a river through
                             a lake (TIDEWAY), a stream joining it and fen along it; a beach with a
                             lagoon behind it; and islands off the coast (ISLAND, ROCK)
  hills and mountains        HILLS, MOUNTAINS, in the east
  the towns                  TOWNS: Showhaven on the east coast, Fairfield inland
  a lake and a river         LAKE among the hills, RIVER from the mountains to the south coast
  the land of biomes (g)     BIOMES, an island of its own south of the bay, level ground that
                             showcase/biomes.rs sets out in a district for each of the globe's
                             biomes, with a beach round it

Run it and the map is written again; --check only says whether the map in the repository is
what the script makes (so a map drawn on by hand since is not written over unawares: carry the
drawing into the script first). --out writes the map somewhere else. Then build the viewer, or
copy the map beside the game and press F5 in the showcase, and `--showcase --list` says where
everything has come to stand.
"""
import math
import sys
from pathlib import Path

MAP = Path(__file__).resolve().parent / "showcase.txt"

# the map's size, in nodes (a multiple of four each way: whole cells)
W, H = 212, 240
# the fair's ground: x0, y0, x1, y1 (32 by 16 cells)
FAIR = (20, 20, 148, 84)
# the island's body: middle, half-widths, and how ragged its coast is
BODY = dict(cx=104, cy=74, rx=96, ry=66, ragged=0.05)
# the water bay: its straight south coast's row, from x = 12 to BAY_EAST, the sea below it
COAST, BAY_WEST, BAY_EAST = 148, 12, 150
# hills and mountains: middle and half-widths of each, in nodes, and how ragged
MOUNTAINS = dict(cx=178, cy=34, rx=17, ry=13, ragged=0.18)
HILLS = dict(cx=170, cy=70, rx=16, ry=24, ragged=0.15)
# the towns: each a box of `T`; the sea is let in east of Showhaven for its harbour
TOWNS = [("Showhaven", (188, 56, 196, 64)), ("Fairfield", (168, 104, 176, 112))]
HARBOUR = (196, 56, W, 64)
# a lake among the hills: middle, and the squares of its half-widths
LAKE = dict(cx=190, cy=76, rx2=40, ry2=25)
# a river: where it starts, running south to the sea, a step aside every six nodes
RIVER = (156, 34)
# the tideway at the bay's east end: its x, and above it the lake the river runs through (middle,
# and the squares of its half-widths)
TIDEWAY = 134
TIDEWAY_LAKE = dict(cx=134, cy=116, rx2=40, ry2=12)
# an island off the coast (middle, half-widths) and a rock of one node
ISLAND = dict(cx=58, cy=158, rx=7, ry=3)
ROCK = (80, 156)
# the land of biomes: its ground's box, x0, y0, x1, y1 (20 by 8 cells: two rows of five districts
# four cells a side, showcase/biomes.rs), with a beach a node wide round it (no wider: a cell that is
# half beach is land, and would be farmed)
BIOMES = (24, 192, 104, 224)

# the names of the water bay's places, by the marks they stand at on the map: the digits, and
# then capital letters the legend has no use for (not T or D)
NAMES = [
    ("1", "The L-bend"),
    ("2", "A creek's end at a bend"),
    ("3", "Up a square and down again"),
    ("4", "Up, along and down"),
    ("5", "A slanting creek"),
    ("6", "A strait between two waters"),
    ("7", "Cliffs"),
    ("8", "A flat beach"),
    ("9", "A river's mouth"),
    ("A", "Water meeting at a corner"),
    ("B", "A creek two nodes wide"),
    ("C", "A tideway, with saltmarsh at its mouth"),
    ("E", "A river through a lake, with an island"),
    ("F", "A stream joining a river"),
    ("G", "Fen along a river"),
    ("H", "A lagoon behind a beach"),
    ("I", "An island off the coast"),
    ("J", "A rock: an island of one node"),
]

HEADER = """# The showcase island's map (crates/isostate-viewer/assets/showcase.txt).
#
# One character to a node of the simulation's grid: 500 m, four to a cell.
# A copy named showcase.txt beside the game (or in the folder it is started
# from) is read in this one's place, so a pattern can be drawn and seen
# without building the game again: F5 in the showcase reads it again.
# This one is made by showcase_map.py beside it, where each part is set;
# `isostate-viewer --showcase --list` says where everything stands.
#
#   o sea              x lowland           w wood
#   b low flat shore   c cliff             h hills
#   m mountains        ~ lake              r river (to the sea or a lake)
#   f marsh            T a town's ground   D the fair's ground (everything
#                                            is set out on it)
#   g the land of biomes: level ground, set out in a district for each of
#     the globe's biomes (showcase/biomes.rs)
#
# A river that leaves a lake rises in it, and a branch off a river is a
# stream that joins it. Marsh is a fen inland and a saltmarsh by the sea.
# A digit, or a capital letter other than T and D, names the place it
# stands on (it is ground of the kind to its left); its name is given on a
# line like the ones below.
"""


def noise(x, y, s):
    return math.sin(x * 0.21 + s) * 0.5 + math.sin(y * 0.17 + 2 * s) * 0.5 + math.sin((x + y) * 0.09 + 3 * s) * 0.6


def make():
    g = [["o"] * W for _ in range(H)]

    def put(x, y, c):
        if 0 <= x < W and 0 <= y < H:
            g[y][x] = c

    def rect(box, c):
        x0, y0, x1, y1 = box
        for y in range(y0, y1):
            for x in range(x0, x1):
                put(x, y, c)

    fx0, fy0, fx1, fy1 = FAIR
    # the island's body: an irregular coast round the fair, the hills and the towns
    for y in range(H):
        for x in range(W):
            cx, cy = (x - BODY["cx"]) / BODY["rx"], (y - BODY["cy"]) / BODY["ry"]
            r = math.hypot(cx * 0.95, cy)
            if r < 1.0 + BODY["ragged"] * noise(x, y, 1.3) and 8 <= x < W - 10 and 8 <= y < H - 10:
                g[y][x] = "x"
    # the south coast straight for the water bay
    for x in range(BAY_WEST, BAY_EAST):
        for y in range(fy1, H):
            g[y][x] = "x" if y < COAST else "o"
    rect(FAIR, "D")
    # mountains and hills, in the east
    for y in range(H):
        for x in range(W):
            if g[y][x] != "x":
                continue
            m, h = MOUNTAINS, HILLS
            dm = math.hypot((x - m["cx"]) / m["rx"], (y - m["cy"]) / m["ry"]) + m["ragged"] * noise(x, y, 4.2)
            dh = math.hypot((x - h["cx"]) / h["rx"], (y - h["cy"]) / h["ry"]) + h["ragged"] * noise(x, y, 2.1)
            if dm < 1.0:
                g[y][x] = "m"
            elif dh < 1.0:
                g[y][x] = "h"
    # cliffs on the north coast
    for y in range(H):
        for x in range(30, 150):
            if g[y][x] == "x" and y < fy0:
                near = any(g[y + dy][x + dx] == "o" for dy in (-2, -1, 0, 1, 2) for dx in (-2, -1, 0, 1, 2) if 0 <= y + dy < H and 0 <= x + dx < W)
                if near:
                    g[y][x] = "c"
    # woods: west of the fair, and between it and the bay
    for y in range(H):
        for x in range(W):
            if g[y][x] == "x" and ((x < fx0 and 30 < y < fy1 + 10 and noise(x, y, 7.7) > -0.2) or (fy1 + 2 < y < fy1 + 10 and noise(x, y, 5.5) > 0.5)):
                g[y][x] = "w"
    # the towns, and the sea let in for Showhaven's harbour
    rect(TOWNS[0][1], "T")
    rect(HARBOUR, "o")
    for _, box in TOWNS[1:]:
        rect(box, "T")
    # a lake among the hills
    for y in range(H):
        for x in range(W):
            if (x - LAKE["cx"]) ** 2 / LAKE["rx2"] + (y - LAKE["cy"]) ** 2 / LAKE["ry2"] < 1 and g[y][x] != "o":
                g[y][x] = "~"
    # a river from the hills to the south coast, east of the bay
    x, y = RIVER
    path = []
    while y < H - 1:
        path.append((x, y))
        y += 1
        if y % 6 == 0:
            x += 1 if (y // 6) % 2 else -1
        if g[y][x] == "o":
            break
    for x, y in path:
        g[y][x] = "r"
    mouth = path[-1]
    # a flat beach along the bay's east end, and a lagoon behind it with a bar of beach two nodes
    # wide between it and the sea
    for x in range(141, BAY_EAST):
        for y in range(COAST - 4, COAST):
            g[y][x] = "b"
    rect((143, COAST - 6, 149, COAST - 2), "~")

    # the water bay: creeks cut into the land north of the coast, each a case
    def creek(cells):
        for x, y in cells:
            put(x, y, "o")

    b = COAST - 1
    # 1 the L-bend
    creek([(20, y) for y in range(b - 11, COAST)] + [(x, b - 11) for x in range(20, 28)])
    # 2 a creek's end at a bend
    creek([(36, y) for y in range(b - 9, COAST)] + [(37, b - 9), (38, b - 9), (39, b - 9), (39, b - 10), (36, b - 10)])
    # 3 up a square and down again
    creek([(48, y) for y in range(b - 7, COAST)] + [(49, b - 8), (50, b - 9), (51, b - 8), (52, b - 7), (53, b - 7), (54, b - 7), (55, b - 8), (56, b - 9), (57, b - 8), (58, b - 7)])
    # 4 up, along and down
    creek([(66, y) for y in range(b - 7, COAST)] + [(67, b - 8), (68, b - 9), (69, b - 9), (70, b - 8), (71, b - 7), (72, b - 6), (73, b - 6), (74, b - 7), (75, b - 8), (76, b - 8), (77, b - 7)])
    # 5 a slanting creek
    xx, yy = 84, b
    for i in range(14):
        put(xx, yy, "o")
        if i % 2 == 0:
            yy -= 1
        else:
            xx += 1
    # 6 a strait between two waters
    rect((100, b - 16, 108, b - 10), "o")
    creek([(104, y) for y in range(b - 10, COAST)])
    # 7 cliffs on the bay's west end
    for y in range(fy1 + 6, COAST):
        for x in range(12, 16):
            put(x, y, "c")
    # A water meeting at a corner: a creek going up and across a node at each step, each node of it
    # touching the next only at a corner
    creek([(113 + i, b - i) for i in range(8)])
    # B a creek two nodes wide
    rect((125, b - 9, 127, COAST), "o")
    # C a tideway: the sea up a river's valley, one node wide, with saltmarsh at its mouth widening
    # toward the bay; E above it a river through a lake with an island in it; F a stream joining the
    # river between the lake and the tideway; G fen along the river above the lake
    t = TIDEWAY
    creek([(t, y) for y in range(b - 10, COAST)])
    for y in range(b - 8, COAST):
        for x in range(t - 7, t + 8):
            if g[y][x] == "x" and abs(x - t) <= 1 + (y - (b - 8)) * 0.6:
                g[y][x] = "f"
    lk = TIDEWAY_LAKE
    for y in range(H):
        for x in range(W):
            if (x - lk["cx"]) ** 2 / lk["rx2"] + (y - lk["cy"]) ** 2 / lk["ry2"] < 1 and g[y][x] == "x":
                g[y][x] = "~"
    rect((lk["cx"] + 2, lk["cy"] - 1, lk["cx"] + 4, lk["cy"] + 1), "x")
    lake_top = min(y for y in range(H) if g[y][t] == "~")
    lake_bottom = max(y for y in range(H) if g[y][t] == "~")
    for y in range(lake_bottom + 1, b - 10):
        put(t, y, "r")
    above = [(t + (1 if (y // 5) % 2 else 0), y) for y in range(fy1 + 13, lake_top)]
    for x, y in above:
        put(x, y, "r")
    # the fen's edges ragged, not ruled: how far it reaches either side, row by row
    reach = [(2, 3), (3, 3), (3, 4), (4, 3), (3, 2), (2, 3), (3, 4), (4, 4), (3, 3), (2, 2)]
    for i, (x, y) in enumerate(above[4:-3]):
        left, right = reach[i % len(reach)]
        for dx in range(-left, right + 1):
            if dx and g[y][x + dx] == "x":
                g[y][x + dx] = "f"
    # (the stream comes in aslant, runs straight a little and bends aslant again to meet the river)
    stream = [(t + 11 - i, lake_bottom + 2 + i) for i in range(5)] + [(t + 7, lake_bottom + 7), (t + 7, lake_bottom + 8)]
    stream += [(t + 6 - i, lake_bottom + 9 + i) for i in range(6)]
    for x, y in stream:
        put(x, y, "r")
    # I an island off the coast, and J a rock of one node
    for y in range(H):
        for x in range(W):
            if ((x - ISLAND["cx"]) / ISLAND["rx"]) ** 2 + ((y - ISLAND["cy"]) / ISLAND["ry"]) ** 2 < 1 and g[y][x] == "o":
                g[y][x] = "x"
    put(*ROCK, "x")
    # the land of biomes, an island of its own: its ground, and a beach round it
    bx0, by0, bx1, by1 = BIOMES
    rect((bx0 - 1, by0 - 1, bx1 + 1, by1 + 1), "b")
    rect(BIOMES, "g")
    # the places' marks, each on the ground it names
    marks = [(21, b - 6), (37, b - 4), (49, b - 3), (67, b - 3), (86, b - 3), (105, b - 6), (14, b - 8), (147, COAST - 1), (mouth[0] - 3, mouth[1] - 4),
             (117, b - 3), (128, b - 4), (t - 3, b - 6), (lk["cx"] - 4, lk["cy"]), (t + 3, lake_bottom + 11), (t - 3, above[8][1]), (146, COAST - 5),
             (ISLAND["cx"], ISLAND["cy"]), (ROCK[0], ROCK[1] + 1)]
    for (mark, _), (x, y) in zip(NAMES, marks):
        put(x, y, mark)

    lines = HEADER.splitlines() + [""] + [f"{mark} = {name}" for mark, name in NAMES] + [""]
    lines += ["".join(row).rstrip("o") or "o" for row in g]
    return "\n".join(lines) + "\n"


def main(argv):
    text = make()
    if "--check" in argv:
        if MAP.read_text() == text:
            print(f"{MAP} is what showcase_map.py makes")
            return 0
        print(f"{MAP} is not what showcase_map.py makes: drawn on by hand since, or the script changed")
        return 1
    out = Path(argv[argv.index("--out") + 1]) if "--out" in argv else MAP
    out.write_text(text)
    print(f"wrote {out}: {W} by {H} nodes, {W // 4} by {H // 4} cells")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
