"""Generate one self-contained interactive report from the checked trial."""
import argparse
import json
from pathlib import Path

from build import HERE
from score import CASES, OUT, RULES, SWITCHES, rows

FIELDS = "pop output hands price shops hungry bottom top eaten extra closing gap basics town".split()


def data(folder, results):
    samples = {}
    for case in CASES:
        key = "-".join(case)
        samples[key] = {}
        for rule in (*RULES, *SWITCHES):
            paths = {}
            for cut in (0, 25, 50):
                path = rows(folder / key / rule / f"{cut}.csv")
                if not cut and rule not in SWITCHES:
                    path = path[96:180]
                paths[cut] = [[float(f"{float(r[k]):.8g}") for k in FIELDS] for r in path]
            samples[key][rule] = paths
    periods = {}
    for r in rows(results / "histories.csv"):
        key, rule, period = (r.pop(k) for k in ("case", "rule", "period"))
        periods.setdefault(key, {}).setdefault(rule, {})[period] = {k: float(v) for k, v in r.items()}
    return dict(keys=FIELDS, samples=samples, periods=periods, population=rows(results / "population.csv"))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=OUT / "runs")
    parser.add_argument("--results", type=Path, default=OUT / "results")
    parser.add_argument("--html", type=Path, default=OUT / "farm-trial.html")
    args = parser.parse_args()
    template = (HERE / "explore.html").read_text(encoding="utf-8")
    report = json.dumps(data(args.out, args.results), separators=(",", ":"), allow_nan=False)
    args.html.write_text(template.replace("/*DATA*/", report), encoding="utf-8")
