"""Score paired histories. Missing or partial runs fail rather than disappearing."""
import csv
from math import isfinite, log
from statistics import mean, median, pstdev
from pathlib import Path
import argparse

from run import HOLDOUT, MAIN, OUT, cases, policies, verify_files


def read(folder, start, end):
    with (folder / "monthly.csv").open() as f:
        rows = [{k: float(v) for k, v in r.items()} for r in csv.DictReader(f)]
    dates = [(y, m) for y in range(start, end + 1) for m in range(1, 13)]
    if [(r["year"], r["month"]) for r in rows] != dates:
        raise ValueError(f"{folder} incomplete history")
    if not all(all(map(isfinite, r.values())) and r["pop"] > 0 and r["price"] > 0
               and 0 <= r["exposed"] <= r["pop"] for r in rows):
        raise ValueError(f"{folder} invalid observations")
    return rows


def exposure(rows):
    return 100 * sum(r["exposed"] for r in rows) / sum(r["pop"] for r in rows)


def metrics(folder, holdout):
    hist = read(folder, 1750, 1769)
    late = hist[-60:]
    same = hist[120:180]
    stats = {k: mean(r[k] for r in late) for k in
             ("pop", "income", "grain", "cloth", "lumber", "iron", "trade", "ag", "works", "towns")}
    with (folder / "series.csv").open() as f:
        pre = list(csv.DictReader(f))[108:120]
    stats["food_pct_1759"] = 100 * mean(float(r["budget_food"]) for r in pre)
    stats["grain_pc_1759"] = mean(r["grain"] / r["pop"] for r in hist[108:120])
    stats["hunger"] = exposure(late)
    stats["whole_hunger"] = exposure(hist)
    stats["unmet"] = 100 * (1 - sum(r["sold"] for r in late) / sum(r["asked"] for r in late))
    stats["volatility"] = 100 * pstdev(log(r["price"] / p["price"]) for r, p in zip(late, hist[-61:-1]))
    for sub, prefix in branches(folder, holdout):
        if prefix:
            bad = read(sub, 1760, 1764)
            stats[sub.name] = exposure(bad[:12]) - exposure(same[:12])
            recovery = "recovery" if sub.name == "shock" else "mild_recovery"
            stats[recovery] = exposure(bad[12:]) - exposure(same[12:])
            stats[prefix+"grain_pct"] = 100 * (
                sum(r["grain"] for r in bad[:12]) / sum(r["grain"] for r in same[:12]) - 1
            )
    for sub, prefix in branches(folder, holdout):
        with (sub / "audit.csv").open() as f:
            audit = {r["kind"]: r for r in csv.DictReader(f)}
        for k in ("books", "money_drift", "purse", "wanted", "apart", "fall_output"):
            stats[prefix+k] = int(audit[k]["count"])
        for k in ("money_drift", "books", "purse"):
            stats[prefix+k+"_worst"] = float(audit[k]["worst"])
    stats["cpu"] = float((folder / "seconds").read_text().split()[0])
    if not all(map(isfinite, stats.values())):
        raise ValueError(f"{folder} invalid results")
    return stats


def branches(folder, holdout):
    yield folder, ""
    yield folder / "shock", "shock_"
    if holdout:
        yield folder / "mild", "mild_"


def compare(test, base):
    diff = {k: test[k] / base[k] for k in ("pop", "income")}
    diff.update({k: test[k] - base[k] for k in ("hunger", "shock", "recovery")})
    if "mild" in base:
        diff.update({k: test[k] - base[k] for k in ("mild", "mild_recovery")})
    fail = [k for k in ("pop", "income") if diff[k] < 0.9]
    fail += [k for k in ("hunger", "recovery", "mild_recovery") if diff.get(k, 0) > 1]

    return diff, fail


def violations(folder, holdout):
    # The shock inherits the watcher's first ten years. Count those only once.
    events = set()
    for sub, prefix in branches(folder, holdout):
        with (sub / "violations.csv").open() as f:
            for r in csv.DictReader(f):
                if prefix and int(r["year"]) < 1760:
                    continue
                if r["kind"] in ("books", "money_drift"):
                    events.add((prefix+r["kind"], r["year"], r["account"]))
    return events


def score_case(folder, case, choices, holdout):
    results = []
    path = folder / "-".join(case)
    control_events = violations(path / "control", holdout)
    for policy in choices:
        stats = metrics(path / policy, holdout)
        if policy == "control":
            base = stats
        diff, fail = compare(stats, base)
        new = violations(path / policy, holdout) - control_events
        fail.extend(sorted({event[0] for event in new}))
        row = dict(world=case[0], seed=case[1], start=case[2], policy=policy,
                   **stats, **{"paired_"+k: v for k, v in diff.items()}, misses="+".join(fail))
        results.append(row)
    return results


def score(folder, holdout):
    return [row for case in cases(holdout)
            for row in score_case(folder, case, policies(*case, holdout), holdout)]


def overview(results, holdout):
    fields = ["hunger", "unmet", "volatility", "shock", "recovery", "cpu"]
    if holdout:
        fields.extend(["mild", "mild_recovery"])
    for policy in (HOLDOUT if holdout else MAIN):
        rows = [r for r in results if r["policy"] == policy]
        print(policy, len(rows), "cases", sum(bool(r["misses"]) for r in rows), "outside limits")
        for field in fields:
            print(f"  median {field} {median(r[field] for r in rows):.5f}")
        for r in rows:
            if r["misses"]:
                print(" ", r["world"], r["seed"], r["start"], r["misses"])


def write_results(folder, results):
    with (folder / "results.csv").open("w", newline="") as out:
        writer = csv.DictWriter(out, fieldnames=results[0].keys(), lineterminator="\n")
        writer.writeheader()
        for row in results:
            writer.writerow({k: format(v, ".10g") if isinstance(v, float) else v for k, v in row.items()})


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path, nargs="?", default=OUT / "runs")
    parser.add_argument("--holdout", action="store_true", help="score new planets and both harvest failures")
    args = parser.parse_args()
    folder = args.folder
    verify_files(folder, args.holdout)
    results = score(folder, args.holdout)
    overview(results, args.holdout)
    write_results(folder, results)
