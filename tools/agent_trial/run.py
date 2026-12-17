"""Reproduce the paired histories and check replay. Python 3.11+, patch, Cargo."""
from concurrent.futures import ThreadPoolExecutor
from itertools import product
from pathlib import Path
import argparse
import os
import subprocess

from build import OUT, ROOT, build

EXE = OUT / "build/work/examples/agent_trial"
MAIN = ("control", "shared", "matched", "bridge")
SINGLES = ("works", "trade", "consumption")
HOLDOUT = ("control", "shared", "bridge", "trade", "replica")


def cases(holdout):
    seeds = ("17", "39") if holdout else ("7", "5", "11")
    return list(product(("matter", "ordinary"), seeds, ("settled", "landfall")))


def policies(world, seed, start, holdout):
    if holdout:
        return HOLDOUT
    if (world, seed) == ("matter", "7"):
        return MAIN + SINGLES + ("surplus",) + (("replica",) if start == "settled" else ())
    return MAIN


def run(folder, jobs, holdout):
    env = dict(os.environ)
    env.setdefault("ISOSTATE_GLOBE_CACHE", str(ROOT / "target/planets"))
    batch = cases(holdout)
    common = HOLDOUT if holdout else MAIN

    def play(case, name, order):
        subprocess.run([EXE, *case, "1769", folder / name, ",".join(order),
                        *(["--holdout"] if holdout else [])], cwd=ROOT, env=env, check=True)

    def verify():
        # A second process with policies reversed, and the original CLI.
        order = HOLDOUT if holdout else MAIN[:2]
        play(batch[0], "replay", reversed(order))
        subprocess.run(["cargo", "run", "--locked", "--profile", "work", "-p", "isostate-core",
                        "--bin", "isostate-core", "--", "run", "--seed", batch[0][1], "--rules", "game",
                        "--families", "6", "--start", "settled", "--end-year", "1769",
                        "--params", "data/worlds/matter/params.toml", "--lite",
                        "--out", folder / "reference"], cwd=ROOT, env=env, check=True)

    with ThreadPoolExecutor(max_workers=jobs) as pool:
        futures = []
        for n, case in enumerate(batch):
            # Rotate the common policies to avoid always timing control first.
            i = n % len(common)
            order = common[i:] + common[:i] + policies(*case, holdout)[len(common):]
            futures.append(pool.submit(play, case, "-".join(case), order))
        futures.append(pool.submit(verify))
        for future in futures:
            future.result()


def same(a, b, holdout):
    branches = ["", "shock"] + (["mild"] if holdout else [])
    files = [Path(branch) / name for branch in branches
             for name in ("monthly.csv", "audit.csv", "violations.csv")] + [Path("series.csv")]
    for name in files:
        if (a / name).read_bytes() != (b / name).read_bytes():
            raise ValueError(f"{name} differs between {a} and {b}")


def verify_files(folder, holdout):
    batch = cases(holdout)
    first = folder / "-".join(batch[0])
    for policy in (HOLDOUT if holdout else MAIN[:2]):
        same(first / policy, folder / "replay" / policy, holdout)
    for case in batch:
        if "replica" in policies(*case, holdout):
            path = folder / "-".join(case)
            same(path / "control", path / "replica", holdout)
    if (first / "control/series.csv").read_bytes() != (folder / "reference/series_monthly.csv").read_bytes():
        raise ValueError("control differs from the original core")
    print("Reverse-order replay, preference replica and unmodified core series match.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=OUT / "runs")
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--built", action="store_true", help="reuse previously built trial binary")
    parser.add_argument("--holdout", action="store_true", help="new planets and both harvest failures")
    args = parser.parse_args()
    if not args.built:
        build()
    dest = args.out.resolve()
    dest.mkdir(parents=True, exist_ok=False)
    run(dest, args.jobs, args.holdout)
    verify_files(dest, args.holdout)
