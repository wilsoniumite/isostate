"""The ablation of coal's price (docs/designs/matter-coal-price.md): reads the coal-<tag>.csv files that
examples/coal_price.rs writes, one for each set of switches, and prints the tables: each measure by decade for every
run, what each switch adds on alone (its run less every switch off) and what it adds to all on (all on less all on
but it), and, with --svg FILE, a picture of the pit's and the furnace's hours by decade, all off, each alone and all on.

    python crates/isostate-matter/tools/coal_ablation.py DIR [--svg FILE] [--title TEXT]

The runs' tags are those of the ablation: none, all, only-<switch>, no-<switch> (and no-tasks-hand-on).
"""
import csv
import math
import os
import sys

SWITCHES = ["hand", "tasks", "plant", "carting", "back", "reach", "drilling", "farms", "warmth"]
MEASURES = [
    ("row_h_t", "the pit row's own hours a tonne"),
    ("ore_price_h_t", "coal as mined, its price, hours a tonne"),
    ("ore_h_gj", "coal as mined, hours a GJ"),
    ("fuel_h_gj", "the furnace's coal (washed), hours a GJ"),
    ("heat1200_h_gj", "heat at 1,200 C from coal, hours a GJ of heat"),
    ("coal_share_hist", "coal's share of energy as history counts it"),
]
YEARS = [1750, 1800, 1850, 1870, 1900, 1920, 1950, 1980, 2000, 2050]


def load(d):
    runs = {}
    for f in sorted(os.listdir(d)):
        if f.startswith("coal-") and f.endswith(".csv"):
            with open(os.path.join(d, f), newline="") as fh:
                rows = list(csv.DictReader(fh))
            runs[f[5:-4]] = {int(r["year"]): r for r in rows}
    return runs


def val(runs, tag, y, k):
    try:
        x = float(runs[tag][y][k])
        return x if math.isfinite(x) else float("nan")
    except (KeyError, ValueError):
        return float("nan")


def fmt(x, w=7):
    return f"{x:{w}.3f}" if math.isfinite(x) else " " * (w - 1) + "-"


def table(runs, key, title):
    order = ["none"] + [f"only-{s}" for s in SWITCHES] + ["all"] + [f"no-{s}" for s in SWITCHES[1:]] + ["no-tasks-hand-on"]
    order = [t for t in order if t in runs]
    print(f"\n== {title} ({key})")
    print(f"  {'run':<18}" + "".join(f"{y:>8}" for y in YEARS))
    for t in order:
        print(f"  {t:<18}" + "".join(" " + fmt(val(runs, t, y, key)) for y in YEARS))
    print(f"  what each switch adds alone (only-X less none) | to all on (all less no-X):")
    for s in SWITCHES:
        a = [val(runs, f"only-{s}", y, key) - val(runs, "none", y, key) for y in YEARS]
        b = [val(runs, "all", y, key) - val(runs, f"no-{s}", y, key) for y in YEARS] if s != "hand" else [val(runs, "no-tasks-hand-on", y, key) - val(runs, "no-tasks", y, key) for y in YEARS]
        print(f"  {s:<9} alone " + "".join(" " + fmt(x) for x in a))
        print(f"  {'':<9} in all" + "".join(" " + fmt(x) for x in b))


def svg(runs, path, title):
    """Two panels side by side, the pit row's hours a tonne and the furnace's coal in hours a GJ, on a log scale."""
    W, H, m = 400, 300, 34
    lines = [("none", "#888888", "all off"), ("all", "#000000", "all on"), ("only-tasks", "#d1495b", "tasks alone"), ("only-hand", "#edae49", "hand alone"),
             ("only-plant", "#00798c", "plant alone"), ("only-carting", "#30638e", "carting alone"), ("only-back", "#66a182", "back alone"), ("only-reach", "#8d6a9f", "reach alone")]
    # data/rulers.toml's coal lines as the rulers example compares them, h/t (and the same over 28.82 MJ a kg, the ore's
    # heat, for the furnace's panel: the pit's price a GJ, no washing in it)
    rulers = {"row_h_t": [(1745, 4.178, "NE England (a floor)"), (1805, 4.552, None), (1855, 3.842, None), (1900, 2.959, "US bituminous"), (1949, 1.371, None),
                          (2000, 0.2656, "US deep mines, east"), (1949, 1.621, None)]}
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{2 * W}" height="{H}" font-family="Segoe UI, sans-serif" font-size="9">', f'<rect width="{2 * W}" height="{H}" fill="white"/>',
           f'<text x="{W}" y="12" text-anchor="middle" font-size="11">{title}</text>']
    for pi, (key, label, lo, hi) in enumerate([("row_h_t", "the pit row, hours a tonne", 0.1, 30.0), ("fuel_h_gj", "the furnace's coal, hours a GJ", 0.03, 3.0)]):
        x0 = pi * W + m
        fx = lambda y: x0 + (y - 1750) / 300.0 * (W - m - 10)
        fy = lambda v: H - m - (math.log10(v) - math.log10(lo)) / (math.log10(hi) - math.log10(lo)) * (H - 2 * m)
        out.append(f'<text x="{x0}" y="26">{label} (log scale)</text>')
        out.append(f'<line x1="{x0}" y1="{H - m}" x2="{pi * W + W - 10}" y2="{H - m}" stroke="#444"/><line x1="{x0}" y1="{m}" x2="{x0}" y2="{H - m}" stroke="#444"/>')
        for y in range(1750, 2051, 50):
            out.append(f'<text x="{fx(y)}" y="{H - m + 12}" text-anchor="middle">{y}</text>')
        v = lo
        while v <= hi * 1.001:
            out.append(f'<line x1="{x0}" y1="{fy(v)}" x2="{pi * W + W - 10}" y2="{fy(v)}" stroke="#eee"/><text x="{x0 - 3}" y="{fy(v) + 3}" text-anchor="end">{v:g}</text>')
            v *= 10
        for tag, col, name in lines:
            if tag not in runs:
                continue
            pts = [(y, val(runs, tag, y, key)) for y in sorted(runs[tag])]
            pts = [(fx(y), fy(min(max(x, lo), hi))) for y, x in pts if math.isfinite(x) and x > 0]
            if pts:
                out.append(f'<polyline fill="none" stroke="{col}" stroke-width="{2 if tag in ("all", "none") else 1.2}" points="' + " ".join(f"{a:.1f},{b:.1f}" for a, b in pts) + '"/>')
        for y, x, name in rulers.get(key, []):
            out.append(f'<circle cx="{fx(y):.1f}" cy="{fy(x):.1f}" r="3" fill="none" stroke="#c00"/>')
            if name:
                out.append(f'<text x="{fx(y) + 4:.1f}" y="{fy(x) - 3:.1f}" fill="#c00">{name}</text>')
    for i, (tag, col, name) in enumerate(lines):
        out.append(f'<rect x="{W + m + 200}" y="{40 + i * 11}" width="10" height="3" fill="{col}"/><text x="{W + m + 214}" y="{44 + i * 11}">{name}</text>')
    out.append("</svg>")
    with open(path, "w") as fh:
        fh.write("\n".join(out))


def main():
    a = sys.argv[1:]
    d = a[0]
    runs = load(d)
    for key, title in MEASURES:
        table(runs, key, title)
    if "--svg" in a:
        title = a[a.index("--title") + 1] if "--title" in a else "coal's hours by the era's switches"
        svg(runs, a[a.index("--svg") + 1], title)


if __name__ == "__main__":
    main()
