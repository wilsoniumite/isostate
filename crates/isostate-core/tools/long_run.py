"""A long run read by the century: python tools/long_run.py SWEEP_DIR [SWEEP_DIR ...] [--every 100]

Reads each sweep's annual.csv (isostate-core sweep) and prints, for each run, a
row every `--every` years: people, the share in towns, the real wage, the money
wage, the price of grain, money, works alive and towns, and the people's growth
a year over the step. Then the places taken in the works' table at the run's end
(the fact `works_slots_used`) of the table's size (`F_max` in the run's own
parameters), both read from the sweep's facts.json. It ends with what may have
gone wrong: a value not finite, the people fallen below a tenth of their peak,
the works' table full, or money grown past a billion times its start.
Plain functions, no classes, so that a cell of a notebook can take any of them.
"""
import csv
import json
import math
import os
import sys
from collections import defaultdict

COLS = ["pop", "urban_share", "real_wage", "wage", "price_grain", "money", "firms", "towns"]


def read_annual(path):
    """Rows of annual.csv grouped by (sweep's run label, seed), each a list sorted by year."""
    runs = defaultdict(list)
    for r in csv.DictReader(open(path)):
        runs[(r.get("run", ""), r["seed"])].append(r)
    for k in runs:
        runs[k].sort(key=lambda r: int(r["year"]))
    return runs


def num(x):
    try:
        return float(x)
    except (TypeError, ValueError):
        return math.nan


def fmt(v):
    if math.isnan(v):
        return "nan"
    if abs(v) >= 1e6:
        return f"{v:.3g}"
    if abs(v) >= 100:
        return f"{v:,.0f}"
    return f"{v:.3g}"


def table(rows, every):
    """The rows a run has at every `every` years from its first, and its last."""
    first = int(rows[0]["year"])
    picked = [r for r in rows if (int(r["year"]) - first) % every == 0]
    if picked[-1] is not rows[-1]:
        picked.append(rows[-1])
    return picked


def read_table(path):
    """The works' table of each run of a sweep, from its facts.json: run id -> (places
    taken at the end, the table's size, the year it filled or None). The places are
    the fact works_slots_used; the size is F_max in the parameters of the run's
    setting. A value the file does not have is None (a sweep older than either)."""
    if not os.path.exists(path):
        return {}
    d = json.load(open(path))
    size = {s["label"]: s.get("params", {}).get("F_max") for s in d.get("settings", [])}
    out = {}
    for r in d.get("runs", []):
        facts = r.get("facts") or {}
        out[str(r["run"])] = (facts.get("works_slots_used"), size.get(r.get("setting")), facts.get("works_table_full"))
    return out


def table_line(table):
    """The works' table as a line, and whether it is full."""
    used, size, full_year = table
    if used is None or size is None:
        missing = " and ".join(w for w, v in [("works_slots_used", used), ("the table's size (F_max)", size)] if v is None)
        return f"works' table: {missing} not in facts.json", False
    full = used >= size
    when = f", full from {full_year:.0f}" if full and full_year is not None else ""
    return f"works' table: {used:,.0f} of its {size:,} places taken ({used / size:.0%}){when}", full


def troubles(rows):
    """What may have gone wrong in a run, as lines."""
    out = []
    for c in COLS:
        bad = [int(r["year"]) for r in rows if c in r and not math.isfinite(num(r[c]))]
        if bad:
            out.append(f"{c} not finite from {bad[0]} ({len(bad)} years)")
    pops = [num(r["pop"]) for r in rows]
    peak = max(pops)
    low = [int(r["year"]) for r, p in zip(rows, pops) if p < peak / 10]
    if low:
        out.append(f"people below a tenth of their peak ({peak:,.0f}) from {low[0]}")
    m0 = num(rows[0]["money"])
    big = [int(r["year"]) for r in rows if num(r["money"]) > 1e9 * m0]
    if big:
        out.append(f"money past a billion times its start from {big[0]}")
    return out


def report(path, every=100):
    """A sweep's annual.csv read by the century, with the works' table from the
    facts.json beside it."""
    tables = read_table(os.path.join(os.path.dirname(path), "facts.json"))
    for (label, seed), rows in read_annual(path).items():
        print(f"\n{path}  {label}  seed {seed}: {rows[0]['year']} to {rows[-1]['year']}")
        print("  year " + "".join(f"{c:>13}" for c in COLS) + "   pop/yr")
        prev = None
        for r in table(rows, every):
            growth = ""
            if prev is not None:
                years = int(r["year"]) - int(prev["year"])
                a, b = num(prev["pop"]), num(r["pop"])
                if years > 0 and a > 0 and b > 0:
                    growth = f"{(b / a) ** (1 / years) - 1:+.2%}"
            print(f"  {r['year']} " + "".join(f"{fmt(num(r.get(c))):>13}" for c in COLS) + f"   {growth}")
            prev = r
        line, full = table_line(tables.get(label, (None, None, None)))
        print("  " + line)
        found = troubles(rows)
        if full:
            found.append("the works' table is full: no works could be founded after it filled")
        for t in found:
            print("  !", t)


if __name__ == "__main__":
    args = sys.argv[1:]
    every = 100
    if "--every" in args:
        i = args.index("--every")
        every = int(args[i + 1])
        del args[i:i + 2]
    for d in args:
        report(f"{d}/annual.csv", every)
