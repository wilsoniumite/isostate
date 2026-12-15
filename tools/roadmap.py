"""The roadmap's picture: the milestones to 1.0 in order, each with what it waits on, and no dates.

usage: python tools/roadmap.py OUT.svg

docs/ROADMAP.md shows the picture this writes (docs/roadmap.svg). The milestones, their sizes in pieces and what
each waits on are the table below, copied by hand from the page: when the page's road changes, change the table
and run this again. It draws an order, not a calendar. An arrow runs from a milestone to one that waits on it; a
dashed arrow means the later one waits on a part of the earlier only (a stage, or the look of 2050). The long
chain is drawn darker. Plain Python, no packages; written on 15 December 2026, when the road lost its weeks.
"""
import sys

# The three groups' colours, as the picture of 10 December had them.
CORE, LAND, GAME = "#257de0", "#f47230", "#00b894"
INK, MUTED, RULE = "#191919", "#666666", "#c9c9c9"

# key: (name, size in pieces, group, column, row). Columns 0 to 3 are the main road; a column of -1 or 4 is a
# bar beside the road from row 0 to row 4 (work that waits on nothing in the road and runs beside it), with the
# lines of BESIDE under its name.
MILESTONES = {
    "M0": ("Clear the ground", "10", CORE, 1, 0),
    "M1": ("Knowledge and the clock (step 4)", "28", CORE, 1, 1),
    "M2": ("Ways whole (step 3)", "about 30", LAND, 0, 2),
    "M3": ("The first century from causes", "about 15", CORE, 1, 2),
    "M6": ("The compiled content: matter's 30 goods", "about 20", CORE, 2, 2),
    "M4": ("The land reads its climate", "about 15", LAND, 3, 2),
    "M5": ("One history on every machine", "3 to 4", CORE, 0, 3),
    "M8": ("Capital as a market (step 5)", "20 to 27", CORE, 1, 3),
    "M9": ("To 2050", "about 35", CORE, 1, 4),
    "M11": ("Release candidate, then 1.0", "about 25", GAME, 1, 5),
    "M7": ("Prospecting, the game's own", "5 to 8", LAND, -1, 0),
    "M10": ("The sandbox whole", "about 40", GAME, 4, 0),
}

# (from, to, kind): "all" waits on the whole of it, "part" on a part only.
EDGES = [
    ("M0", "M1", "all"),
    ("M1", "M2", "part"),
    ("M1", "M3", "all"),
    ("M1", "M6", "all"),
    ("M1", "M4", "part"),
    ("M2", "M5", "part"),
    ("M2", "M8", "part"),
    ("M3", "M8", "all"),
    ("M6", "M8", "all"),
    ("M8", "M9", "all"),
    ("M4", "M9", "part"),
    ("M5", "M11", "all"),
    ("M9", "M11", "all"),
    ("M7", "M11", "all"),
    ("M10", "M11", "all"),
]

BESIDE = {
    "M7": ["Beside the road.", "Waits on its design, and nothing of the compile's.",
           "Deposits as fields, from matter's content, come after 1.0."],
    "M10": ["Beside the road.", "Waits on nothing to begin.", "The look of 2050 waits on M8 and M9.",
            "Lists and cards made for many goods."],
}

LONG_CHAIN = ["M1", "M3", "M8", "M9", "M11"]

# Geometry, in the SVG's own pixels.
W = 920
TOP = 104
BOX_W, BOX_H, ROW_GAP = 150, 62, 30
BAR_W = 116
X0 = 16 + BAR_W + 18
COL_GAP = (W - 2 * X0 - 4 * BOX_W) / 3
H = TOP + 6 * BOX_H + 5 * ROW_GAP + 52
CHAR = {12: 6.1, 11: 5.6}  # a rough width of a character of the font at each size, for wrapping


def esc(s):
    return s.replace("&", "&amp;").replace("<", "&lt;").replace(">", "&gt;")


def wrap(text, width, size):
    words, lines, line = text.split(), [], ""
    for w in words:
        trial = (line + " " + w).strip()
        if len(trial) * CHAR[size] > width and line:
            lines.append(line)
            line = w
        else:
            line = trial
    lines.append(line)
    return lines


def box(key):
    """The milestone's rectangle: x, y, width, height."""
    _, _, _, col, row = MILESTONES[key]
    if col == -1:
        return 16, TOP, BAR_W, 5 * BOX_H + 4 * ROW_GAP
    if col == 4:
        return W - 16 - BAR_W, TOP, BAR_W, 5 * BOX_H + 4 * ROW_GAP
    x = X0 + col * (BOX_W + COL_GAP)
    y = TOP + row * (BOX_H + ROW_GAP)
    if key == "M11":  # the release spans the whole road
        return X0, y, 4 * BOX_W + 3 * COL_GAP, BOX_H
    return x, y, BOX_W, BOX_H


def edge(a, b, kind):
    ax, ay, aw, ah = box(a)
    bx, by, bw, bh = box(b)
    chain = a in LONG_CHAIN and b in LONG_CHAIN
    colour = INK if chain else "#8a8a8a"
    width = 2.2 if chain else 1.3
    dash = ' stroke-dasharray="5 4"' if kind == "part" else ""
    if MILESTONES[a][3] in (-1, 4):  # from a bar beside the road: out of its foot, into the release's side
        sx = ax + aw / 2
        sy = ay + ah
        ex = bx if bx > sx else bx + bw
        ey = by + bh / 2
        d = f"M{sx:.1f},{sy:.1f} C{sx:.1f},{ey:.1f} {sx:.1f},{ey:.1f} {ex + (-8 if ex > sx else 8):.1f},{ey:.1f}"
    elif MILESTONES[b][3] in (-1, 4):  # to a bar: out of the milestone's side, into the bar's
        sx = ax + aw
        sy = ay + ah / 2
        ex = bx - 8
        d = f"M{sx:.1f},{sy:.1f} L{ex:.1f},{sy:.1f}"
    else:  # down from foot to head, each end moved a little toward the other so that arrows do not meet
        sx = ax + aw / 2 + max(-aw / 2 + 20, min(aw / 2 - 20, (bx + bw / 2 - ax - aw / 2) * 0.12))
        sy = ay + ah
        ex = bx + bw / 2 + max(-bw / 2 + 20, min(bw / 2 - 20, (ax + aw / 2 - bx - bw / 2) * 0.3))
        if b == "M11":  # the release takes its arrows along its top edge, under where each comes from
            ex = min(max(sx, bx + 24), bx + bw - 24)
        ey = by - 8
        my = (sy + ey) / 2
        d = f"M{sx:.1f},{sy:.1f} C{sx:.1f},{my:.1f} {ex:.1f},{my:.1f} {ex:.1f},{ey:.1f}"
    marker = "headdark" if chain else "head"
    return f'<path d="{d}" fill="none" stroke="{colour}" stroke-width="{width}"{dash} marker-end="url(#{marker})"/>'


def node(key):
    name, size, colour, col, _ = MILESTONES[key]
    x, y, w, h = box(key)
    out = [f'<rect x="{x:.1f}" y="{y:.1f}" width="{w:.1f}" height="{h:.1f}" rx="7" fill="#ffffff" stroke="{colour}" stroke-width="1.6"/>',
           f'<rect x="{x:.1f}" y="{y:.1f}" width="5" height="{h:.1f}" rx="2" fill="{colour}"/>']
    tx = x + 12
    lines = wrap(name, w - 20, 12)
    ty = y + 18
    tag = key + ("  ●" if key in LONG_CHAIN else "")
    out.append(f'<text x="{tx:.1f}" y="{ty:.1f}" font-size="11" font-weight="600" fill="{colour}">{esc(tag)}</text>')
    for i, line in enumerate(lines):
        out.append(f'<text x="{tx:.1f}" y="{ty + 15 + 14 * i:.1f}" font-size="12" font-weight="600" fill="{INK}">{esc(line)}</text>')
    sy = ty + 15 + 14 * len(lines) + 1
    if col in (-1, 4):
        for para in BESIDE[key]:
            sy += 6
            for line in wrap(para, w - 20, 11):
                out.append(f'<text x="{tx:.1f}" y="{sy:.1f}" font-size="11" fill="{MUTED}">{esc(line)}</text>')
                sy += 14
    out.append(f'<text x="{x + w - 10:.1f}" y="{ty:.1f}" font-size="11" fill="{MUTED}" text-anchor="end">{esc(size)}</text>')
    return "\n".join(out)


def svg():
    o = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H:.0f}" width="{W}" height="{H:.0f}" '
         'font-family="Segoe UI, Helvetica, Arial, sans-serif" role="img" '
         'aria-label="The road to version 1.0 in order: twelve milestones, each with what it waits on and its size in pieces, and no dates">',
         f'<rect width="{W}" height="{H:.0f}" fill="#ffffff"/>',
         '<defs>',
         '<marker id="head" viewBox="0 0 10 10" refX="1" refY="5" markerWidth="7" markerHeight="7" orient="auto"><path d="M0,0 L10,5 L0,10 z" fill="#8a8a8a"/></marker>',
         f'<marker id="headdark" viewBox="0 0 10 10" refX="1" refY="5" markerWidth="6" markerHeight="6" orient="auto"><path d="M0,0 L10,5 L0,10 z" fill="{INK}"/></marker>',
         '</defs>',
         f'<text x="16" y="28" font-size="17" font-weight="600" fill="{INK}">The road to 1.0, in order</text>',
         f'<text x="16" y="48" font-size="12" fill="{MUTED}">An arrow runs to the milestone that waits on it. Sizes are in pieces of three to five hours\' work. No dates.</text>']
    lx = 16
    for label, colour in (("The core", CORE), ("Land and ways", LAND), ("The game and the release", GAME)):
        o.append(f'<rect x="{lx}" y="62" width="14" height="10" rx="3" fill="{colour}"/>')
        o.append(f'<text x="{lx + 19}" y="71" font-size="12" fill="{MUTED}">{label}</text>')
        lx += 19 + len(label) * 6.3 + 22
    o.append(f'<line x1="{lx}" y1="67" x2="{lx + 26}" y2="67" stroke="{INK}" stroke-width="2.2"/>')
    o.append(f'<text x="{lx + 32}" y="71" font-size="12" fill="{MUTED}">● the long chain</text>')
    lx += 32 + 15 * 6.3 + 22
    o.append(f'<line x1="{lx}" y1="67" x2="{lx + 26}" y2="67" stroke="#8a8a8a" stroke-width="1.3" stroke-dasharray="5 4"/>')
    o.append(f'<text x="{lx + 32}" y="71" font-size="12" fill="{MUTED}">waits on a part only</text>')
    for a, b, kind in EDGES:
        o.append(edge(a, b, kind))
    for key in MILESTONES:
        o.append(node(key))
    o.append(f'<text x="16" y="{H - 16:.0f}" font-size="11" fill="{MUTED}">The page that says what each milestone carries and when it is done: docs/ROADMAP.md.</text>')
    o.append('</svg>')
    return "\n".join(o) + "\n"


if __name__ == "__main__":
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    with open(sys.argv[1], "w", encoding="utf-8", newline="\n") as f:
        f.write(svg())
