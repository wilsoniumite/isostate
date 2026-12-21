"""Sort what `made_when` wrote: every good never made, or made in a trace and
then not, by its cause traced to the root (docs/designs/made-when.md).

    python -I examples/made_when_sort.py DIR [--idle 1900,1950,2000]

DIR is the folder `made_when` wrote (goods.tsv, ways.tsv, works-YEAR.tsv).
It prints the goods by cause, the roots most goods hang on, and the idle
works of each year asked for. It reads; it changes nothing.
"""
import collections
import csv
import sys

TRACE = 1.0  # units in a decade: less is a trace (picked by hand)


def read(path):
    with open(path, newline="", encoding="utf-8") as f:
        return list(csv.reader(f, delimiter="\t"))


def main():
    d = sys.argv[1]
    idle_years = [1900, 1950, 2000]
    if "--idle" in sys.argv:
        idle_years = [int(y) for y in sys.argv[sys.argv.index("--idle") + 1].split(",")]
    rows = read(f"{d}/goods.tsv")
    head = rows[0]
    col = {k: i for i, k in enumerate(head)}
    goods = collections.OrderedDict()
    for r in rows[1:]:
        g = goods.setdefault(r[0], {"label": r[1], "dec": {}, "idea": "", "first": ""})
        g["dec"][int(r[2])] = r
        g["idea"] = r[col["idea"]]
        g["first"] = r[col["first_works"]]
    decades = sorted({dec for g in goods.values() for dec in g["dec"]})
    last3 = decades[-3:]

    def made(name, decs=None):
        g = goods.get(name)
        if not g:
            return 0.0
        return sum(float(g["dec"][x][col["made"]]) for x in (decs or g["dec"]) if x in g["dec"])

    # the ways
    methods = collections.defaultdict(list)  # good -> methods making it
    sectors = collections.defaultdict(list)
    meth = {}
    sect = {}
    for r in read(f"{d}/ways.tsv"):
        if r[0] == "method":
            outs = [o.split(":")[0] for o in r[2].split(",") if o]
            ins = [x.split(":")[0] for x in r[4].split(",") if x and x != "heat"]
            plant = [x for x in r[5].split(",") if x]
            meth[r[1]] = {"outs": outs, "idea": r[3], "ins": ins, "plant": plant, "ever": int(r[6]), "now": int(r[7]), "made": float(r[8])}
            for o, y in (o.split(":") for o in r[2].split(",") if o):
                if float(y) > 0:
                    methods[o].append(r[1])
        elif r[0] == "sector":
            outs = [o.split(":")[0] for o in r[2].split(",") if o]
            sect[r[1]] = {"outs": outs, "field": r[3], "ground": int(r[4]), "proved": r[5], "worked": r[6], "units": int(r[7]), "made": float(r[8])}
            for o in outs:
                sectors[o].append(r[1])

    def state(name):
        total = made(name)
        late = made(name, last3)
        if total < TRACE:
            return "never"
        if late < TRACE:
            return "trace"
        return "made"

    memo = {}

    def cause(name, seen=()):
        """(cause, roots) for a good not made: roots are the goods at the bottom."""
        if name in memo:
            return memo[name]
        if name in seen:
            return ("loop", [name])
        seen = seen + (name,)
        res = None
        if sectors.get(name):
            ss = [sect[s] for s in sectors[name]]
            if all(s["ground"] == 0 for s in ss):
                res = ("ground has none", [name])
            elif all(s["proved"] not in ("-", "") and int(s["proved"]) == 0 for s in ss if s["ground"] > 0):
                res = ("never proved", [name])
            else:
                res = ("no buyer", [name])
        elif not methods.get(name):
            res = ("no way written", [name])
        else:
            found = [m for m in methods[name] if meth[m]["idea"] not in ("",)]
            if not found:
                res = ("idea never found", [name])
            else:
                # each found method: the inputs and plant never made
                best = None
                for m in found:
                    lack = [x for x in meth[m]["ins"] + meth[m]["plant"] if x != name and state(x) != "made"]
                    if not lack:
                        best = ("no buyer", [name])
                        break
                    sub = [cause(x, seen) for x in lack]
                    roots = sorted({r for c, rs in sub for r in rs})
                    cand = ("input never made", roots)
                    if best is None or len(roots) < len(best[1]):
                        best = cand
                res = best
        memo[name] = res
        return res

    groups = collections.defaultdict(list)
    roots = collections.Counter()
    root_of = {}
    for name in goods:
        s = state(name)
        if s == "made":
            continue
        c, rs = cause(name)
        groups[(c, s)].append(name)
        root_of[name] = rs
        if c == "input never made":
            for r in rs:
                roots[r] += 1
    n_never = sum(len(v) for (c, s), v in groups.items() if s == "never")
    n_trace = sum(len(v) for (c, s), v in groups.items() if s == "trace")
    print(f"{len(goods)} goods: {n_never} never made, {n_trace} made in a trace or only early, {len(goods) - n_never - n_trace} made")
    for (c, s), v in sorted(groups.items(), key=lambda kv: -len(kv[1])):
        print(f"\n[{c} / {s}] {len(v)}")
        for name in v:
            extra = ""
            if c == "input never made":
                extra = " <- " + ",".join(root_of[name])
            elif c in ("ground has none", "never proved", "no buyer") and sectors.get(name):
                extra = " " + "; ".join(f"{s2}: ground {sect[s2]['ground']} proved {sect[s2]['proved']} worked {sect[s2]['worked']}" for s2 in sectors[name])
            elif c == "no buyer" and methods.get(name):
                ms = methods[name]
                extra = " " + "; ".join(f"{m} idea {meth[m]['idea']} works ever {meth[m]['ever']}" for m in ms)
            elif c == "idea never found":
                extra = " " + ",".join(methods[name])
            g = goods[name]
            print(f"  {name} ({g['label']}) idea {g['idea'] or '-'} first works {g['first'] or '-'} made {made(name):.3g}{extra}")
    print("\nroots most goods hang on:")
    for r, n in roots.most_common(25):
        print(f"  {r}: {n} goods ({cause(r)[0]})")

    for y in idle_years:
        try:
            w = read(f"{d}/works-{y}.tsv")
        except FileNotFoundError:
            continue
        h = {k: i for i, k in enumerate(w[0])}
        rows = w[1:]
        idle = [r for r in rows if int(r[h["idle"]]) >= 10]
        print(f"\nworks in {y}: {len(rows)} standing, {len(idle)} made nothing for ten years ({100 * len(idle) / max(1, len(rows)):.1f}%)")
        by = collections.defaultdict(list)
        for r in idle:
            by[r[h["good"]]].append(r)
        for good, rs in sorted(by.items(), key=lambda kv: -len(kv[1]))[:20]:
            lacks = collections.Counter(x for r in rs for x in r[h["lacks"]].split(",") if x)
            kinds = collections.Counter(r[h["kind"]] for r in rs)
            def mean(k):
                return sum(float(r[h[k]]) for r in rs) / len(rs)
            pout = sorted(float(r[h["pout"]]) for r in rs)[len(rs) // 2]
            print(
                f"  {good}: {len(rs)} idle of {sum(1 for r in rows if r[h['good']] == good)}; founded {kinds.most_common(2)}; "
                f"founder's price {pout:.3g} (base {float(rs[0][h['base']]):.3g}, now {mean('price'):.3g}, wage {mean('wage'):.3g}); "
                f"K {mean('K'):.3g} on order {mean('order_K'):.3g} cash {mean('cash'):.3g} hands {mean('hands'):.3g}; "
                f"lacks {lacks.most_common(3)}"
            )


if __name__ == "__main__":
    main()
