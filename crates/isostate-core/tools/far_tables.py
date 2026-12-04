"""The far cost's tables (docs/rules/far-cost.md), from the lines `examples/far_table.rs` writes.

    python crates/isostate-core/tools/far_tables.py FILE.csv [YEAR ...]
    python crates/isostate-core/tools/far_tables.py --spread YEAR FILE.csv FILE.csv ...

For each year: `c` at 5, 10, 20 and 40 path units (bands 4-6, 8-12, 17-23 and 35-45) on wooded and
open squares, town ground left out; `c`'s parts at those distances (the carting of each good that
matters, and the re-mix); and the land's bid over the wild's by band of distance, without and with the
far cost applied here, by hand, and not in the core:

- a hand on the square does 1/(1 + c) of a hand's work, so a sector's bid, which goes as the wage to the
  power -(1 - a)/a (land.rs, `sector_bids`), is multiplied by (1 + c)^(-(1 - a)/a);
- the wild's bid, `land_fixed_cost` times the wage, is a cost in hands and is multiplied by 1 + c;
- so the bid over the wild's falls by (1 + c)^(-1/a): a farm's alpha is 0.28, so by (1 + c)^-3.6;
- the land rule shares a square among its bidders and the wild by bid^(1/theta), theta 3, and a share
  under 0.01 is nothing ("worked" is the share not wild, "gone" the squares under 0.01 worked);
- hands on a worked hectare go as (1 + c)^(-(1 - a)/a) ("hands x", the farm's).

With --spread, `c` at the four distances (medians, wooded and open) for each file, and their least,
middle and most.
"""
import csv
import math
import statistics as stt
import sys

ALPHA = {"farm": 0.28, "pasture": 0.4, "forestry": 0.3, "quarry": 0.25, "claypit": 0.25, "ironmine": 0.3, "coalmine": 0.3}
THETA = 3.0
POINTS = [(5, 4, 6), (10, 8, 12), (20, 17, 23), (40, 35, 45)]
BANDS = [(0, 5), (5, 10), (10, 20), (20, 40), (40, 1e9)]


def load(path):
    with open(path) as f:
        return [{k: float(v) for k, v in row.items()} for row in csv.DictReader(f)]


def q(xs, p):
    if not xs:
        return float("nan")
    xs = sorted(xs)
    k = (len(xs) - 1) * p
    lo, hi = math.floor(k), math.ceil(k)
    return xs[lo] + (xs[hi] - xs[lo]) * (k - lo)


def worked(bids, wild):
    """The share of a square worked (not wild) by the land rule's logit."""
    z = sum(b ** (1 / THETA) for b in bids.values() if b > 0)
    zw = wild ** (1 / THETA)
    return z / (z + zw)


def labelled_wild(bids, wild):
    """Whether the wild would be the square's largest share, so that the map labels it wild."""
    return wild >= max(bids.values())


def at_points(R):
    """{(units, wooded): [c, ...]}: every square in the band, read as wooded and as open."""
    out = {}
    for (u, lo, hi) in POINTS:
        for wd in (1, 0):
            out[(u, wd)] = [r["c_wooded" if wd else "c_open"] for r in R if lo <= r["d"] < hi]
    return out


def bands(R):
    """One row a band of distance: n, median c, bid over the wild's (median) without and with c,
    worked share (mean) without and with, squares gone wild without and with, hands x, hands a worked square."""
    rows = []
    for lo, hi in BANDS:
        S = [r for r in R if lo <= r["d"] < hi]
        if not S:
            continue
        ratio, ratio_c, sh, sh_c, thin = [], [], [], [], []
        gone = gone_c = wl = wl_c = 0
        for r in S:
            c = r["c"]
            bids = {s: r["bid_" + s] for s in ALPHA}
            wild = r["bid_wild"]
            bids_c = {s: b * (1 + c) ** (-(1 - ALPHA[s]) / ALPHA[s]) for s, b in bids.items()}
            wild_c = wild * (1 + c)
            ratio.append(max(bids.values()) / wild)
            ratio_c.append(max(bids_c.values()) / wild_c)
            a, b = worked(bids, wild), worked(bids_c, wild_c)
            sh.append(a)
            sh_c.append(b)
            gone += a < 0.01
            gone_c += b < 0.01
            wl += labelled_wild(bids, wild)
            wl_c += labelled_wild(bids_c, wild_c)
            thin.append((1 + c) ** (-(1 - ALPHA["farm"]) / ALPHA["farm"]))
        W = [r for r in S if r["use"] >= 2]
        hands = stt.mean(r["hands"] for r in W) if W else float("nan")
        band = f"{lo:g}-{hi:g}" if hi < 1e8 else f"{lo:g}+"
        rows.append((band, len(S), q([r["c"] for r in S], 0.5), q(ratio, 0.5), q(ratio_c, 0.5), stt.mean(sh), stt.mean(sh_c), gone, gone_c, q(thin, 0.5), hands, wl, wl_c))
    return rows


def one(path, years):
    rows = load(path)
    years = years or sorted({int(r["year"]) for r in rows})
    goods = [k[6:] for k in rows[0] if k.startswith("cartw_")]
    name = path.replace("\\", "/").split("/")[-1]
    for y in years:
        R = [r for r in rows if int(r["year"]) == y and r["urban"] == 0]
        nw = sum(r["wooded"] for r in R)
        print(f"\n=== {name}, {y}: {len(R)} land squares worked from a town, not town ground; {nw:.0f} of them wooded ===")
        print("c by path units (median, and the 10th and 90th centiles), every square in the band read as wooded and as open:")
        print(f"{'units':>6} {'n':>5} | {'wooded':>7} {'p10':>6} {'p90':>6} | {'open':>7} {'p10':>6} {'p90':>6} | {'as it is':>8}")
        pts = at_points(R)
        for (u, lo, hi) in POINTS:
            a, b = pts[(u, 1)], pts[(u, 0)]
            now = [r["c"] for r in R if lo <= r["d"] < hi]
            print(f"{u:>6} {len(a):>5} | {q(a, 0.5):7.3f} {q(a, 0.1):6.3f} {q(a, 0.9):6.3f} | {q(b, 0.5):7.3f} {q(b, 0.1):6.3f} {q(b, 0.9):6.3f} | {q(now, 0.5):8.3f}")
        print("c's parts there (means over the squares): the carting of each good that matters, and the re-mix:")
        for wd in (1, 0):
            k = "w" if wd else "o"
            for (u, lo, hi) in POINTS:
                S = [r for r in R if lo <= r["d"] < hi]
                if not S:
                    continue
                means = {g: stt.mean(r[f"cart{k}_" + g] for r in S) for g in goods}
                big = sorted(means.items(), key=lambda kv: -abs(kv[1]))[:6]
                rm = stt.mean(r["remix" + k] for r in S)
                c = stt.mean(r["c_wooded" if wd else "c_open"] for r in S)
                terms = " + ".join(f"{g} {v:.3f}" for g, v in big if abs(v) >= 0.002)
                print(f"  {'wooded' if wd else 'open  '} {u:>3}: c {c:.3f} = {terms}; re-mix {rm:+.3f}")
        print("The land's bid over the wild's by band (the best sector's, median), and what the land rule makes of it:")
        print(f"{'band':>8} {'n':>5} {'c med':>6} | {'bid/wild':>9} {'with c':>8} | {'worked':>7} {'with c':>7} | {'gone':>5} {'with c':>7} | {'wild-led':>8} {'with c':>7} | {'hands x':>7} | {'hands/sq':>8}")
        for b in bands(R):
            print(f"{b[0]:>8} {b[1]:>5} {b[2]:6.3f} | {b[3]:9.3f} {b[4]:8.3f} | {b[5]:7.3f} {b[6]:7.3f} | {b[7]:>5} {b[8]:>7} | {b[11]:>8} {b[12]:>7} | {b[9]:7.3f} | {b[10]:8.3f}")


def spread(year, paths):
    print(f"c at {year} by island (medians), wooded / open:")
    cols = {}
    for p in paths:
        R = [r for r in load(p) if int(r["year"]) == year and r["urban"] == 0]
        pts = at_points(R)
        line = p.replace("\\", "/").split("/")[-1].ljust(14)
        for (u, _, _) in POINTS:
            for wd in (1, 0):
                v = q(pts[(u, wd)], 0.5)
                cols.setdefault((u, wd), []).append(v)
                line += f" {v:6.3f}"
        print(line)
    print("least / middle / most:")
    for (u, _, _) in POINTS:
        for wd in (1, 0):
            vs = [v for v in cols[(u, wd)] if not math.isnan(v)]
            print(f"  {u:>3} {'wooded' if wd else 'open  '}: {min(vs):.3f} / {stt.median(vs):.3f} / {max(vs):.3f}")
    print(f"by band, each island: squares, worked share without and with c, squares gone wild without and with, hands x:")
    for p in paths:
        R = [r for r in load(p) if int(r["year"]) == year and r["urban"] == 0]
        line = p.replace("\\", "/").split("/")[-1].ljust(10)
        for b in bands(R):
            line += f" | {b[0]} {b[1]} {b[5]:.3f}>{b[6]:.3f} {b[7]}>{b[8]} w{b[11]}>{b[12]} x{b[9]:.2f}"
        print(line)


SLOTS = ["#2a78d6", "#eb6834", "#1baf7a", "#eda100", "#e87ba4", "#008300"]


def chart(year, path, out):
    """An SVG of one island's year: c against path units (every square as it is, and the medians read
    wooded and open), and c's parts at 5, 10, 20 and 40 units; with the bands' hands beneath."""
    R = [r for r in load(path) if int(r["year"]) == year and r["urban"] == 0]
    W, H = 1000, 680
    s = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" font-family="Segoe UI, Arial, sans-serif">',
         f'<rect width="{W}" height="{H}" fill="#fcfcfb"/>']
    name = path.replace("\\", "/").split("/")[-1].replace(".csv", "")
    s.append(f'<text x="24" y="34" font-size="20" fill="#0b0b0b" font-weight="600">The far cost c, {name} in {year}</text>')
    s.append('<text x="24" y="56" font-size="13" fill="#52514e">How much dearer the household basket is on a land square than in its town, by path units to the town</text>')
    # panel A
    x0, y0, pw, ph, xmax, ymax = 70, 90, 470, 400, 60.0, 1.0
    X = lambda d: x0 + pw * min(d, xmax) / xmax
    Y = lambda c: y0 + ph * (1 - min(c, ymax) / ymax)
    for k in range(0, 11, 2):
        v = k / 10
        s.append(f'<line x1="{x0}" x2="{x0 + pw}" y1="{Y(v):.1f}" y2="{Y(v):.1f}" stroke="#e4e3df" stroke-width="1"/>')
        s.append(f'<text x="{x0 - 8}" y="{Y(v) + 4:.1f}" font-size="12" fill="#52514e" text-anchor="end">{v:.1f}</text>')
    for d in range(0, 61, 10):
        s.append(f'<text x="{X(d):.1f}" y="{y0 + ph + 18}" font-size="12" fill="#52514e" text-anchor="middle">{d}</text>')
    s.append(f'<text x="{x0 + pw / 2}" y="{y0 + ph + 38}" font-size="13" fill="#52514e" text-anchor="middle">path units to the town (2 km of open lowland each)</text>')
    s.append(f'<text x="{x0}" y="{y0 - 10}" font-size="13" fill="#52514e">c (0.2 = the basket a fifth dearer)</text>')
    for r in R:
        s.append(f'<circle cx="{X(r["d"]):.1f}" cy="{Y(r["c"]):.1f}" r="1.6" fill="#a9a8a2" fill-opacity="0.35"/>')
    for key, col, label in (("c_wooded", SLOTS[0], "every square read as wooded"), ("c_open", SLOTS[1], "every square read as open")):
        pts = []
        for b in range(0, 60, 2):
            v = [r[key] for r in R if b <= r["d"] < b + 2]
            if len(v) >= 5:
                pts.append((X(b + 1), Y(q(v, 0.5))))
        s.append('<polyline fill="none" stroke="%s" stroke-width="2.5" points="%s"/>' % (col, " ".join(f"{a:.1f},{b:.1f}" for a, b in pts)))
        if key == "c_open":
            lx, ly = pts[min(10, len(pts) - 1)]
            s.append(f'<text x="{lx - 6:.1f}" y="{ly - 12:.1f}" font-size="12" fill="#0b0b0b" text-anchor="end">{label}</text>')
        else:
            lx, ly = pts[min(12, len(pts) - 1)]
            s.append(f'<text x="{lx + 4:.1f}" y="{ly + 34:.1f}" font-size="12" fill="#0b0b0b">{label}</text>')
    s.append(f'<circle cx="{x0 + 10}" cy="{y0 + 12}" r="3" fill="#a9a8a2"/><text x="{x0 + 20}" y="{y0 + 16}" font-size="12" fill="#52514e">each square as it is ({len(R)})</text>')
    # panel B: parts
    bx, bw = 600, 370
    s.append(f'<text x="{bx}" y="{y0 - 10}" font-size="13" fill="#52514e">What c is made of (means), wooded | open</text>')
    groups = [("coal", ["coal"]), ("timber", ["timber"]), ("grain", ["grain"]), ("building work", ["building"]), ("other goods", None), ("re-mix", "remix")]
    goods = [k[6:] for k in R[0] if k.startswith("cartw_")]
    Yb = lambda c: y0 + ph * (1 - c / 0.6)
    for k in range(0, 7):
        v = k / 10
        s.append(f'<line x1="{bx}" x2="{bx + bw}" y1="{Yb(v):.1f}" y2="{Yb(v):.1f}" stroke="#e4e3df" stroke-width="1"/>')
        s.append(f'<text x="{bx - 8}" y="{Yb(v) + 4:.1f}" font-size="12" fill="#52514e" text-anchor="end">{v:.1f}</text>')
    slot = 0
    for (u, lo, hi) in POINTS:
        S = [r for r in R if lo <= r["d"] < hi]
        for wd in (1, 0):
            k = "w" if wd else "o"
            x = bx + 12 + slot * 44 + (slot // 2) * 10
            slot += 1
            base = 0.0
            for gi, (label, gs) in enumerate(groups):
                if gs == "remix":
                    v = stt.mean(r["remix" + k] for r in S)
                elif gs is None:
                    named = {"coal", "timber", "grain", "building"}
                    v = stt.mean(sum(r[f"cart{k}_" + g] for g in goods if g not in named) for r in S)
                else:
                    v = stt.mean(r[f"cart{k}_" + gs[0]] for r in S)
                if v <= 0:
                    continue
                top = base + v
                s.append(f'<rect x="{x}" y="{Yb(top):.1f}" width="34" height="{max(Yb(base) - Yb(top) - 2, 0.5):.1f}" fill="{SLOTS[gi]}"/>')
                base = top
            s.append(f'<text x="{x + 17}" y="{Yb(base) - 6:.1f}" font-size="11" fill="#0b0b0b" text-anchor="middle">{base:.2f}</text>')
            s.append(f'<text x="{x + 17}" y="{y0 + ph + 16}" font-size="11" fill="#52514e" text-anchor="middle">{"wood" if wd else "open"}</text>')
        s.append(f'<text x="{x - 12}" y="{y0 + ph + 34}" font-size="12" fill="#52514e" text-anchor="middle">{u} units</text>')
    for gi, (label, _) in enumerate(groups):
        lx = bx + (gi % 3) * 125
        ly = y0 + 10 + (gi // 3) * 18
        s.append(f'<rect x="{lx}" y="{ly - 9}" width="10" height="10" fill="{SLOTS[gi]}"/><text x="{lx + 15}" y="{ly}" font-size="12" fill="#0b0b0b">{label}</text>')
    # beneath: the bands
    yb = y0 + ph + 70
    s.append(f'<text x="24" y="{yb}" font-size="13" fill="#0b0b0b" font-weight="600">Applied by hand to the land rule (bids and the wild\'s, hands do 1/(1+c) of the work):</text>')
    for i, b in enumerate(bands(R)):
        line = f"{b[0]} units ({b[1]} squares, c {b[2]:.2f}): share worked {b[5]:.2f} to {b[6]:.2f}; squares gone wild {b[7]} to {b[8]}; wild the largest share on {b[11]} to {b[12]}; hands a worked square x {b[9]:.2f}"
        s.append(f'<text x="24" y="{yb + 22 + 18 * i}" font-size="12" fill="#52514e">{line}</text>')
    s.append("</svg>")
    with open(out, "w") as f:
        f.write("\n".join(s))


if __name__ == "__main__":
    if sys.argv[1] == "--chart":
        chart(int(sys.argv[2]), sys.argv[3], sys.argv[4])
    elif sys.argv[1] == "--spread":
        spread(int(sys.argv[2]), sys.argv[3:])
    else:
        one(sys.argv[1], [int(y) for y in sys.argv[2:]])
