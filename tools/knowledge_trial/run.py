"""Run the paired histories. All output lives below target by default."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import csv
from math import isclose
import os
from pathlib import Path
import subprocess

from build import EXE, OUT, ROOT, build

SEEDS = (7, 5, 11, 17, 39)
RULES = ("carrier", "wire", "post", "skills", "prices", "reports", "local", "reread", "upgrade", "game")
CASES = {f"matter-{s}-settled": RULES + (("mirror",) if s == 7 else ()) for s in SEEDS}
CASES.update({f"matter-{s}-landfall": ("carrier", "post", "wire") for s in (7, 39)})
CASES.update({f"ordinary-{s}-settled": ("carrier", "wire") for s in SEEDS})
FIRST = next(iter(CASES))
REPLAY = ("wire", "carrier")


def read(path):
    with path.open(encoding="utf-8", newline="") as f:
        return list(csv.DictReader(f))


def same(a, b):
    if a.read_bytes() != b.read_bytes():
        raise ValueError(f"{a} and {b} disagree")


def check(folder):
    for case, rules in CASES.items():
        here = folder / case
        for rule in rules:
            rows = read(here / rule / "annual.csv")
            assert [int(r["year"]) for r in rows] == list(range(1750, 1780))
            assert all(float(r["wrong"]) <= float(r["trade"]) for r in rows)
            previous_dug = previous_lease = 0
            proved = 0
            for r in rows:
                proved += int(r["found_coal"]) + int(r["found_ore"])
                assert int(r["leased"]) <= proved
                # A deposit must be under lease before output can be attributed to it.
                assert previous_dug <= int(r["dug"]) <= previous_dug + previous_lease
                previous_dug, previous_lease = int(r["dug"]), int(r["leased"])
                assert int(r["gained"]) + int(r["missed"]) <= int(r["redirected"])
                assert int(r["redirected"]) <= int(r["tests"])
                if rule == "post":
                    assert isclose(float(r["age_value"]), float(r["trade"]), rel_tol=1e-12)
            if rule in ("wire", "prices", "game", "mirror", "upgrade"):
                since = 10 if rule == "upgrade" else 0
                assert all(float(r["wrong"]) == float(r["age_value"]) == 0 for r in rows[since:])
            if rule == "upgrade":
                assert rows[:10] == read(here / "carrier/annual.csv")[:10]
            if rule == "local":
                assert all(int(r["redirected"]) == 0 for r in rows)
            if rule not in ("game", "mirror"):
                assert sum(int(r["tests"]) for r in rows) > 0
    first = folder / FIRST
    for name in ("annual.csv", "methods.csv", "faults.csv"):
        for policy in REPLAY:
            same(first / policy / name, folder / "replay" / policy / name)
        same(first / "game" / name, first / "mirror" / name)
    for rule in ("game", "mirror"):
        same(first / rule / "series.csv", folder / "reference/series_monthly.csv")
    print("Paired checks, replay, instant mirror and unmodified game series passed.")


def run(folder, jobs):
    env = dict(os.environ)
    env.setdefault("ISOSTATE_GLOBE_CACHE", str(ROOT / "target/planets"))

    def play(case, rules, dest):
        subprocess.run([EXE, *case.split("-"), folder / dest, ",".join(rules)],
                       cwd=ROOT, env=env, check=True)

    def verify():
        play(FIRST, REPLAY, "replay")
        subprocess.run(["cargo", "run", "--locked", "--profile", "work", "-p", "isostate-core",
                        "--bin", "isostate-core", "--", "run", "--seed", "7", "--rules", "game",
                        "--families", "6", "--start", "settled", "--end-year", "1779",
                        "--params", "data/worlds/matter/params.toml", "--lite",
                        "--out", folder / "reference"], cwd=ROOT, env=env, check=True)

    with ThreadPoolExecutor(max_workers=jobs) as pool:
        futures = [pool.submit(play, case, rules, case) for case, rules in CASES.items()]
        futures.append(pool.submit(verify))
        for future in futures:
            future.result()
    check(folder)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=OUT / "runs")
    parser.add_argument("--jobs", type=int, default=5)
    parser.add_argument("--built", action="store_true", help="reuse the existing trial binary")
    args = parser.parse_args()
    if not args.built:
        build()
    dest = args.out.resolve()
    dest.mkdir(parents=True, exist_ok=False)
    run(dest, args.jobs)
