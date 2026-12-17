"""Coal's preparation measured (docs/designs/matter-coal-prep.md at v0.6.0): reads the coal-<tag>.csv files that
examples/coal_price.rs writes for main's build (BEFORE: tags none and all) and for this piece's (AFTER: tags none,
coalprep, all and all+coalprep), and prints by decade the furnace's coal in hours a GJ, the pit row's hours a tonne,
coal's, oil's and gas's shares of energy as history counts it, energy a head, and the share of the coal washed and the
way that washes it; with --svg FILE, a picture of the furnace's coal and of coal's and oil's shares beside history's.

    python crates/isostate-matter/tools/coal_prep.py BEFORE AFTER [--svg FILE] [--title TEXT]
"""
import csv
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from coal_ablation import BRITAIN  # noqa: E402  Hansard's output a man-shift

RUNS = [("main", "none", "main off"), ("this", "none", "off"), ("this", "coalprep", "prep"), ("main", "all", "main 8"), ("this", "all", "8"),
        ("this", "all+coalprep", "8+prep")]
# the runs: main's build all off and with mended's eight; this build all off (the wash's yield mended), coalprep alone,
# the eight, and the eight with coalprep. The picture's legend spells them out
WORDS = {"off": "all off", "prep": "coalprep alone", "8": "mended's eight", "8+prep": "mended's eight and coalprep"}
COLS = [("fuel_h_gj", "the furnace's coal, h/GJ"), ("row_h_t", "the pit row, h/t"), ("coal_share_hist", "coal's share"), ("oil_share_hist", "oil's share"),
        ("gas_share_hist", "gas's share"), ("energy_hist_gj", "energy a head, GJ"), ("washed_share", "share of the coal washed for the coke oven"),
        ("screened_share", "share of the coal screened for a home's hearth")]
# data/rulers.toml: England and Wales (warde-2007), energy as history counts it
WARDE_COAL = [(1750, 0.588), (1800, 0.770), (1850, 0.914), (1870, 0.939), (1900, 0.952), (1950, 0.855), (1970, 0.470), (2000, 0.104)]
WARDE_OIL = [(1870, 0.00037), (1950, 0.116), (1970, 0.461), (2000, 0.420)]
WARDE_GJ = [(1750, 35.3), (1800, 50.8), (1850, 91.3), (1870, 122.4), (1900, 151.7), (1950, 140.4), (2000, 208.0)]
# the United States' bituminous coal at the pit, h/t (data/rulers.toml: nma-bituminous 1900 and 1949; eia-acr-es2 2000, all mines)
US_PIT = [(1900, 2.959), (1949, 1.371), (2000, 0.1577)]
# the share of US bituminous coal mechanically cleaned (Minerals Yearbook 1964, vol. 2, table 46; 1912 Lincoln 1913, p. 8)
US_CLEANED = [(1912, 0.044), (1927, 0.053), (1940, 0.222), (1950, 0.385), (1960, 0.657)]
HV = 28.82  # MJ a kg, bituminous coal as mined in matter (the ore's heat), to put history's hours a tonne in hours a GJ


def load(d):
    runs = {}
    for f in sorted(os.listdir(d)):
        if f.startswith("coal-") and f.endswith(".csv"):
            with open(os.path.join(d, f), newline="") as fh:
                runs[f[5:-4]] = {int(r["year"]): r for r in csv.DictReader(fh)}
    return runs


def val(runs, tag, y, k):
    try:
        x = float(runs[tag][y][k])
        return x if math.isfinite(x) else float("nan")
    except (KeyError, ValueError):
        return float("nan")


def fmt(x, w=7, p=3):
    return f"{x:{w}.{p}f}" if math.isfinite(x) else " " * (w - 1) + "-"


def tables(src):
    years = [y for y in range(1750, 2051, 10)]
    for k, title in COLS:
        print(f"\n== {title} ({k})")
        print(f"  {'year':<6}" + "".join(f"{lab:>9}" for _, _, lab in RUNS))
        for y in years:
            print(f"  {y:<6}" + "".join(f"{fmt(val(src[s], t, y, k), 9, 2 if k == 'energy_hist_gj' else 3)}" for s, t, _ in RUNS))
    for s, t, lab in RUNS:
        if s == "this" and "coalprep" in t:
            print(f"\n== the way coal is washed for the coke oven, {WORDS[lab]}")
            last = None
            for y in years:
                w = src[s].get(t, {}).get(y, {}).get("washed_way", "-")
                if w != last:
                    print(f"  from {y}: {w} ({fmt(val(src[s], t, y, 'washed_h_t'))} h/t)")
                    last = w


def svg(src, path, title):
    W, H, m = 400, 300, 36
    cols = {"none": "#888888", "coalprep": "#d1495b", "all": "#000000", "all+coalprep": "#30638e"}
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{2 * W}" height="{H}" font-family="Segoe UI, sans-serif" font-size="9">', f'<rect width="{2 * W}" height="{H}" fill="white"/>',
           f'<text x="{W}" y="12" text-anchor="middle" font-size="11">{title}</text>']
    panels = [("fuel_h_gj", "the furnace's coal, hours a GJ (log scale)", 0.01, 3.0, True), ("coal_share_hist", "coal's share of energy (solid) and oil's (thin)", 0.0, 1.0, False)]
    for pi, (key, label, lo, hi, log) in enumerate(panels):
        x0 = pi * W + m
        fx = lambda y: x0 + (y - 1750) / 300.0 * (W - m - 10)
        if log:
            fy = lambda v: H - m - (math.log10(min(max(v, lo), hi)) - math.log10(lo)) / (math.log10(hi) - math.log10(lo)) * (H - 2 * m)
        else:
            fy = lambda v: H - m - (min(max(v, lo), hi) - lo) / (hi - lo) * (H - 2 * m)
        out.append(f'<text x="{x0}" y="27">{label}</text>')
        out.append(f'<line x1="{x0}" y1="{H - m}" x2="{pi * W + W - 10}" y2="{H - m}" stroke="#444"/><line x1="{x0}" y1="{m}" x2="{x0}" y2="{H - m}" stroke="#444"/>')
        for y in range(1750, 2051, 50):
            out.append(f'<text x="{fx(y)}" y="{H - m + 12}" text-anchor="middle">{y}</text>')
        ticks = [0.01, 0.03, 0.1, 0.3, 1.0, 3.0] if log else [0.0, 0.25, 0.5, 0.75, 1.0]
        for v in ticks:
            out.append(f'<line x1="{x0}" y1="{fy(v):.1f}" x2="{pi * W + W - 10}" y2="{fy(v):.1f}" stroke="#eee"/><text x="{x0 - 3}" y="{fy(v) + 3:.1f}" text-anchor="end">{v:g}</text>')
        keys = [key] if log else [key, "oil_share_hist"]
        for s, t, lab in RUNS:
            if s == "main":
                continue
            for k in keys:
                pts = [(fx(y), fy(val(src[s], t, y, k))) for y in sorted(src[s].get(t, {})) if math.isfinite(val(src[s], t, y, k)) and (not log or val(src[s], t, y, k) > 0)]
                if pts:
                    wdt = 2.0 if k == key else 1.0
                    dash = ' stroke-dasharray="4,2"' if k != key else ""
                    out.append(f'<polyline fill="none" stroke="{cols[t]}" stroke-width="{wdt}"{dash} points="' + " ".join(f"{a:.1f},{b:.1f}" for a, b in pts) + '"/>')
        if log:
            for (y, t, h, _) in BRITAIN:
                out.append(f'<rect x="{fx(y) - 2.5:.1f}" y="{fy(h / t / HV) - 2.5:.1f}" width="5" height="5" fill="#1f5fa8"/>')
            for y, h in US_PIT:
                out.append(f'<circle cx="{fx(y):.1f}" cy="{fy(h / HV):.1f}" r="3" fill="none" stroke="#c00"/>')
            out.append(f'<text x="{x0 + 4}" y="{H - m - 4}" fill="#555">history: the pit\'s hours a tonne over {HV} MJ a kg</text>')
        else:
            for y, v in WARDE_COAL:
                out.append(f'<rect x="{fx(y) - 2.5:.1f}" y="{fy(v) - 2.5:.1f}" width="5" height="5" fill="#1f5fa8"/>')
            for y, v in WARDE_OIL:
                out.append(f'<rect x="{fx(y) - 2:.1f}" y="{fy(v) - 2:.1f}" width="4" height="4" fill="none" stroke="#1f5fa8"/>')
    legend = [(cols[t], WORDS[lab]) for s, t, lab in RUNS if s == "this"] + [("#1f5fa8", "Britain: Hansard's pit (left), England and Wales, Warde 2007 (right)"), ("#c00", "US bituminous at the pit (circles)")]
    for i, (col, name) in enumerate(legend):
        lx, ly = W + m + 150, m + 6 + i * 11
        if i < 4:
            lx = m + 210
            ly = m + 6 + i * 11
        else:
            lx, ly = m + 8, H - m - 40 + (i - 4) * 11
        out.append(f'<rect x="{lx}" y="{ly}" width="10" height="3" fill="{col}"/><text x="{lx + 14}" y="{ly + 4}">{name}</text>')
    out.append("</svg>")
    with open(path, "w") as fh:
        fh.write("\n".join(out))


def main():
    a = sys.argv[1:]
    src = {"main": load(a[0]), "this": load(a[1])}
    tables(src)
    if "--svg" in a:
        title = a[a.index("--title") + 1] if "--title" in a else "coal's preparation: the furnace's coal and the energy mix"
        svg(src, a[a.index("--svg") + 1], title)


if __name__ == "__main__":
    main()
