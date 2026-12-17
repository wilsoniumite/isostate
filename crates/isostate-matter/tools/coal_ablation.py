"""The ablation of coal's price (docs/designs/matter-coal-price.md at v0.6.0): reads the coal-<tag>.csv files that
examples/coal_price.rs writes, one for each set of switches, and prints the tables: each measure by decade for every
run, what each switch adds on alone (its run less every switch off) and what it adds to all on (all on less all on
but it), and, with --svg FILE, a picture of the pit's and the furnace's hours by decade, all off, each alone and all on.

    python crates/isostate-matter/tools/coal_ablation.py DIR [--svg FILE] [--title TEXT] [--extra DIR2]

--extra DIR2 draws DIR2's run "all" on the furnace's panel as a dashed line (a sensitivity).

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


def svg(runs, path, title, extra=None):
    """Two panels side by side, the pit row's hours a tonne and the furnace's coal in hours a GJ, on a log scale."""
    W, H, m = 400, 300, 34
    lines = [("none", "#888888", "all off"), ("all", "#000000", "all on"), ("only-tasks", "#d1495b", "tasks alone"), ("only-hand", "#edae49", "hand alone"),
             ("only-carting", "#30638e", "carting alone"), ("no-tasks-hand-on", "#66a182", "all on, tasks off (hand on)")]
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
        # history's hours a tonne at the pit turned into hours a GJ at the ore's heat (28.82 MJ a kg), on the furnace's panel
        per = 1.0 if key == "row_h_t" else 1.0 / 28.82
        if key == "fuel_h_gj":
            pts = [(fx(y), fy(min(max(val(runs, "all", y, "ore_h_gj"), lo), hi))) for y in sorted(runs.get("all", {}))]
            out.append('<polyline fill="none" stroke="#000" stroke-dasharray="2,3" stroke-width="1.5" points="' + " ".join(f"{a:.1f},{b:.1f}" for a, b in pts) + '"/>')
            if extra:
                pts = [(fx(y), fy(min(max(val(extra, "all", y, "fuel_h_gj"), lo), hi))) for y in sorted(extra.get("all", {}))]
                out.append('<polyline fill="none" stroke="#d1495b" stroke-dasharray="6,3" stroke-width="1.5" points="' + " ".join(f"{a:.1f},{b:.1f}" for a, b in pts) + '"/>')
            for y, x, name in rulers["row_h_t"]:
                out.append(f'<circle cx="{fx(y):.1f}" cy="{fy(x * per):.1f}" r="3" fill="none" stroke="#c00"/>')
        if True:
            for (y, t, h, _) in BRITAIN:
                out.append(f'<rect x="{fx(y) - 2.5:.1f}" y="{fy(h / t * per) - 2.5:.1f}" width="5" height="5" fill="#1f5fa8"/>')
            if key == "row_h_t":
                out.append(f'<text x="{fx(1914) + 6:.1f}" y="{fy(8.0 / (20.32 * 0.050802)) - 6:.1f}" fill="#1f5fa8">Britain, Hansard (a shift)</text>')
        for y, x, name in rulers.get(key, []):
            out.append(f'<circle cx="{fx(y):.1f}" cy="{fy(x):.1f}" r="3" fill="none" stroke="#c00"/>')
            if name:
                out.append(f'<text x="{fx(y) + 4:.1f}" y="{fy(x) - 3:.1f}" fill="#c00">{name}</text>')
    legend = list(lines) + [(None, "#000", "all on, as mined (dotted)")] + ([(None, "#d1495b", "all on, dressing at stated hours (dashed)")] if extra else [])
    legend += [(None, "#c00", "rulers.toml (circles)"), (None, "#1f5fa8", "Britain, Hansard (squares)")]
    for i, (tag, col, name) in enumerate(legend):
        lx, ly = m + 8 + (i // 6) * 170, H - m - 76 + (i % 6) * 11
        out.append(f'<rect x="{lx}" y="{ly}" width="10" height="3" fill="{col}"/><text x="{lx + 14}" y="{ly + 4}">{name}</text>')
    out.append(f'<text x="{W + m + 4}" y="{H - m - 4}" fill="#555">history at the pit over 28.82 MJ a kg, the ore\'s heat</text>')
    out.append("</svg>")
    with open(path, "w") as fh:
        fh.write("\n".join(out))


# Britain's output a man-shift, all workers at coal mines, from Hansard's written answers (read 15 December 2026): long
# hundredweights (50.802 kg) to 1976, tonnes after; each turned into hours a tonne at the underground shift of its
# years (8 h under the Act of 1908 and from 1926, 7 h from 1919, 7.5 h from 1930), which is estimated, because the
# Acts were not opened in this sitting.
BRITAIN = [  # (year, output a man-shift in tonnes, the shift's hours, the source)
    (1914, 20.32 * 0.050802, 8.0, "HC Deb 16 Feb 1933 vol 274 c1189W (June 1914)"),
    (1920, 14.54 * 0.050802, 7.0, "HC Deb 16 Feb 1933 vol 274 c1190W"),
    (1924, 17.59 * 0.050802, 7.0, "HC Deb 16 Feb 1933 vol 274 c1190W"),
    (1928, 21.29 * 0.050802, 8.0, "HC Deb 16 Feb 1933 vol 274 c1190W"),
    (1932, 21.97 * 0.050802, 7.5, "HC Deb 16 Feb 1933 vol 274 c1190W (provisional)"),
    (1938, 23.0 * 0.050802, 7.5, "HC Deb 20 May 1965 vol 712 c292W"),
    (1947, 21.5 * 0.050802, 7.5, "HC Deb 22 Feb 1977 vol 926 c567W"),
    (1950, 24.2 * 0.050802, 7.5, "HC Deb 22 Feb 1977 vol 926 c567W"),
    (1960, 28.0 * 0.050802, 7.5, "HC Deb 22 Feb 1977 vol 926 c567W"),
    (1970, 44.1 * 0.050802, 7.5, "HC Deb 22 Feb 1977 vol 926 c567W"),
    (1976, 43.8 * 0.050802, 7.5, "HC Deb 22 Feb 1977 vol 926 c567W"),
    (1985, 2.49, 7.5, "HC Deb 11 Mar 1993 vol 220 c635W (deep mines)"),
    (1990, 4.53, 7.5, "HC Deb 11 Mar 1993 vol 220 c635W (deep mines)"),
    (1992, 6.01, 7.5, "HC Deb 11 Mar 1993 vol 220 c635W (deep mines, provisional)"),
]
# data/rulers.toml's coal lines, h/t, as examples/rulers.rs compares them
RULERS = [(1745, 4.178, "north-east England, a floor (clark-jacks-2006)"), (1805, 4.552, "north-east England, a floor"), (1855, 3.842, "Britain, a floor"),
          (1900, 8.88, "UK, all employment, estimated (uk-coal-1853)"), (1900, 2.959, "US bituminous (nma-bituminous)"), (1949, 1.371, "US bituminous"),
          (1949, 1.621, "US deep mines east (eia-acr-es2)"), (2000, 0.2656, "US deep mines east"), (2000, 0.1577, "US all mines")]


def decades(runs, tag):
    """The pit row's hours a tonne and the washed coal's hours a GJ by decade, beside Britain's and the rulers."""
    print(f"\n== by decade, run {tag}: the pit row h/t, coal as mined h/GJ, the furnace's washed coal h/GJ; history's nearest")
    for y in sorted(runs[tag]):
        if y % 10:
            continue
        near = [f"Britain {b[0]} {b[2] / b[1]:.2f} h/t ({b[1]:.2f} t a shift)" for b in BRITAIN if abs(b[0] - y) <= 4]
        near += [f"{r[2]} {r[0]} {r[1]:.2f}" for r in RULERS if abs(r[0] - y) <= 5]
        print(f"  {y}: {val(runs, tag, y, 'row_h_t'):.3f} h/t; {val(runs, tag, y, 'ore_h_gj'):.3f}; {val(runs, tag, y, 'fuel_h_gj'):.3f} h/GJ   " + "; ".join(near))


def main():
    a = sys.argv[1:]
    d = a[0]
    runs = load(d)
    for key, title in MEASURES:
        table(runs, key, title)
    for tag in ("all", "only-tasks"):
        if tag in runs:
            decades(runs, tag)
    if "--svg" in a:
        title = a[a.index("--title") + 1] if "--title" in a else "coal's hours by the era's switches"
        extra = load(a[a.index("--extra") + 1]) if "--extra" in a else None
        svg(runs, a[a.index("--svg") + 1], title, extra)


if __name__ == "__main__":
    main()
