"""Separate the effects of extra deaths and emigration on the five settled starts."""
import argparse
import os
from pathlib import Path
import subprocess

from build import EXE, OUT, ROOT, build
from run import CASES
from score import read, rows, summarize, write


# The prefix says which dearth responses are still in force.
RESPONSES = ("both", "emigration", "mortality", "nodearth")
RULES = ("split", "rich")
NAMES = [f"{response}_{rule}" for response in RESPONSES for rule in RULES]
PLACES = [case for case in CASES if case[0] == "ordinary" and case[2] == "settled"]


def run(folder):
    folder.mkdir(parents=True, exist_ok=False)
    env = dict(os.environ)
    env.setdefault("ISOSTATE_GLOBE_CACHE", str(ROOT / "target/planets"))
    for case in PLACES:
        subprocess.run([EXE, *case, folder / "-".join(case), ",".join(NAMES)],
                       cwd=ROOT, env=env, check=True)


def score(folder):
    results = []
    for case in PLACES:
        key = "-".join(case)
        row = dict(case=key)
        first = {}
        for name in NAMES:
            source = folder / key / name
            path = read(source / "0.csv", 1750, 1769, 0.)
            # All the decisions before the first annual review are common
            # to the four population treatments of any one meal rule.
            _, rule = name.split("_")
            if path[:12] != first.setdefault(rule, path[:12]):
                raise ValueError(f"{key} {name} changed before the annual review")
            if any(r["kind"] == "money_drift" for r in rows(source / "faults-0.csv")):
                raise ValueError(f"{key} {name} money drift")
            row[name] = summarize(path[-24:])["pop"]
        for response in RESPONSES:
            row[response] = row[f"{response}_rich"] / row[f"{response}_split"]
        row["interaction"] = row["nodearth"] - row["mortality"] - row["emigration"] + row["both"]
        results.append(row)
    write(folder / "responses.csv", results)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=OUT / "responses")
    parser.add_argument("--score-only", action="store_true", help="check and score an existing run")
    args = parser.parse_args()
    folder = args.out.resolve()
    if not args.score_only:
        build()
        run(folder)
    score(folder)
