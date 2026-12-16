"""Audit each path and compute the contrasts defined in plan.md."""
import argparse
import csv
from math import isclose, isfinite
from pathlib import Path
from statistics import mean

from run import CASES, DIAGNOSTIC, OUT, RULES, check


def rows(path):
    with path.open() as f:
        return list(csv.DictReader(f))


def write(path, data):
    with path.open("w", newline="") as f:
        w = csv.DictWriter(f, fieldnames=data[0], lineterminator="\n")
        w.writeheader()
        for row in data:
            w.writerow({k: f"{v:.9g}" if isinstance(v, float) else v for k, v in row.items()})


def read(path, first, last, opening):
    data = [{k: float(v) for k, v in r.items()} for r in rows(path)]
    dates = [(y, m) for y in range(first, last + 1) for m in range(1, 13)]
    if [(r["year"], r["month"]) for r in data] != dates:
        raise ValueError(f"{path} missing months")
    for r in data:
        if not (all(isfinite(x) and x >= 0 for x in r.values()) and r["pop"] > 0 and
                max(r["hungry"], r["gap"], r["bottom_hungry"], r["town"]) <= r["pop"] * (1 + 1e-9)):
            raise ValueError(f"{path} invalid values")
        if not (isclose(opening, r["opening"], abs_tol=1e-7) and
                isclose(opening + r["delivered"], r["eaten"] + r["extra"] + r["rot"] + r["closing"],
                        abs_tol=1e-7) and r["delivered"] <= r["asked"] * (1 + 1e-9)):
            raise ValueError(f"{path} broken food account")
        opening = r["closing"]
    return data


def summarize(data):
    people = sum(r["pop"] for r in data)
    return {k: sum(r[k] for r in data) / (len(data) if k in ("pop", "income", "price") else people)
            for k in data[0] if k not in ("year", "month")}


SWITCHES = {"late": "split", "simple": "rich"}


def periods(folder, rule, warnings):
    late = rule in SWITCHES
    inherited = 0.
    if late:
        parent = folder.parent / SWITCHES[rule] / "0.csv"
        inherited = float(rows(parent)[119]["closing"])
    paths = read(folder / "0.csv", 1760 if late else 1750, 1764 if late else 1769, inherited)
    ans = {}
    if not late:
        ans["pre"] = summarize(paths[96:120])
        ans["end"] = summarize(paths[-24:])
        paths = paths[120:180]
    for cut in ((0,) if rule in DIAGNOSTIC else (0, 25, 50)):
        data = read(folder / f"{cut}.csv", 1760, 1764, paths[0]["opening"]) if cut else paths
        ans[f"event{cut}"] = summarize(data[:12])
        ans[f"after{cut}"] = summarize(data[12:])
        for r in rows(folder / f"faults-{cut}.csv"):
            if (cut or late) and int(r["year"]) < 1760:
                continue  # the inherited history, recorded on the source path
            key = (folder.parent.name, rule, cut, r["kind"], r["account"])
            if r["kind"] == "money_drift":
                raise ValueError(f"{key} money drift")
            count, worst = warnings.get(key, (0, 0.))
            warnings[key] = (count + 1, max(worst, abs(float(r["value"]))))
    return ans


def compare(case, rule, a, b):
    out = dict(case=case, rule=rule)
    out.update({k: a["end"][k] / b["end"][k] for k in ("pop", "income")})
    for x in ("pre", "event25", "event50", "after25", "after50"):
        out[x] = 100 * (a[x]["hungry"] - b[x]["hungry"])
    for x in ("event25", "event50"):
        out["gap_" + x] = a[x]["gap"] - b[x]["gap"]
    ok = (min(out["pop"], out["income"]) >= 0.9 and
          max(out[x] for x in ("pre", "event25", "event50", "after25", "after50")) <= 1. and
          max(out["gap_event25"], out["gap_event50"]) <= 0.02)
    return dict(out, passed=int(ok))


def directions(histories):
    """Count strict improvements within the same starts. Include ties."""
    comparisons = [
        ("output", "meals", "split", "pre", "pre"),
        ("hands", "meals", "split", "pre", "pre"),
        ("shops", "meals", "split", "pre", "pre"),
        ("output", "pantry", "rich", "pre", "pre"),
        ("hands", "pantry", "rich", "pre", "pre"),
        ("shops", "pantry", "rich", "pre", "pre"),
    ]
    for p in ("event25", "event50"):
        comparisons.append(("extra", "rich", "rich", p, "event0"))
        for a, b in [("late", "meals"), ("pantry", "meals"), ("rich", "pantry"),
                     ("rich", "split"), ("simple", "pantry"), ("simple", "rich")]:
            comparisons.append(("hungry", a, b, p, p))
    for world in ("matter", "ordinary", "both"):
        for metric, a, b, pa, pb in comparisons:
            changes = [h[a][pa][metric] - h[b][pb][metric] for case, h in histories.items()
                       if world == "both" or case.startswith(world + "-")]
            lower = sum(x < -1e-10 for x in changes)
            higher = sum(x > 1e-10 for x in changes)
            yield dict(world=world, metric=metric, a=a, period_a=pa, b=b, period_b=pb,
                       lower=lower, tied=len(changes) - lower - higher, higher=higher,
                       mean_difference=mean(changes))


def score(folder, dest):
    check(folder)
    dest.mkdir(parents=True, exist_ok=True)
    records, decisions, warnings = [], [], {}
    histories, populations = {}, []
    for case in CASES:
        key = "-".join(case)
        all_rules = {r: periods(folder / key / r, r, warnings) for r in (*RULES, *SWITCHES)}
        if case[0] == "ordinary" and case[2] == "settled":
            pop = {r: all_rules[r]["end"]["pop"] for r in ("split", "rich")}
            for r in DIAGNOSTIC:
                pop[r] = periods(folder / key / r, r, warnings)["end"]["pop"]
            populations.append(dict(case=key, **pop, ratio=pop["rich"] / pop["split"],
                                    nodearth_ratio=pop["nodearth_rich"] / pop["nodearth_split"]))
        histories[key] = all_rules
        for rule, hist in all_rules.items():
            for period, row in hist.items():
                records.append(dict(case=key, rule=rule, period=period, **row))
            if rule in ("meals", "pantry", "rich"):
                decisions.append(compare(key, rule, hist, all_rules["split"]))
    write(dest / "population.csv", populations)
    write(dest / "directions.csv", list(directions(histories)))
    write(dest / "decisions.csv", decisions)
    write(dest / "histories.csv", records)
    if warnings:
        write(dest / "warnings.csv", [
            dict(case=k[0], rule=k[1], cut=k[2], kind=k[3], account=k[4], count=count, worst=worst)
            for k, (count, worst) in sorted(warnings.items())])
    averages = []
    for world in ("matter", "ordinary", "both"):
        for rule in (*RULES, *SWITCHES):
            for period in dict.fromkeys(r["period"] for r in records if r["rule"] == rule):
                subset = [r for r in records if r["rule"] == rule and r["period"] == period and
                          (world == "both" or r["case"].startswith(world + "-"))]
                values = {k: mean(r[k] for r in subset) for k in list(records[0])[3:]}
                averages.append(dict(world=world, rule=rule, period=period, **values))
    write(dest / "means.csv", averages)
    for rule in ("meals", "pantry", "rich"):
        print(rule, sum(d["passed"] for d in decisions if d["rule"] == rule), "of", len(CASES))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=OUT / "runs")
    parser.add_argument("--results", type=Path, default=OUT / "results")
    args = parser.parse_args()
    score(args.out, args.results)
