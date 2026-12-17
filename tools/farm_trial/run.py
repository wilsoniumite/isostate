"""Play paired histories, check replay, and compare to the unmodified CLI."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from itertools import product
import os
from pathlib import Path
import subprocess

from build import EXE, OUT, ROOT, build

RULES = ("game", "counted", "split", "meals", "pantry", "rich", "pooled")
DIAGNOSTIC = ("nodearth_split", "nodearth_rich")
CASES = list(product(("matter", "ordinary"), ("7", "5", "11", "17", "39"), ("settled", "landfall")))


def run(folder, jobs):
    env = dict(os.environ)
    env.setdefault("ISOSTATE_GLOBE_CACHE", str(ROOT / "target/planets"))

    def play(case):
        tests = DIAGNOSTIC if case[0] == "ordinary" and case[2] == "settled" else ()
        subprocess.run([EXE, *case, folder / "-".join(case), ",".join(RULES + tests)],
                       cwd=ROOT, env=env, check=True)

    def verify():
        # Different process, different order. Check actual game series separately.
        case = CASES[0]
        subprocess.run([EXE, *case, folder / "replay", "rich,split,game"],
                       cwd=ROOT, env=env, check=True)
        subprocess.run(["cargo", "run", "--locked", "--profile", "work", "-p", "isostate-core",
                        "--bin", "isostate-core", "--", "run", "--seed", case[1], "--rules", "game",
                        "--families", "6", "--start", case[2], "--end-year", "1769",
                        "--params", "data/worlds/matter/params.toml", "--lite",
                        "--out", folder / "reference"], cwd=ROOT, env=env, check=True)

    with ThreadPoolExecutor(max_workers=jobs) as pool:
        futures = [pool.submit(play, case) for case in CASES]
        futures.append(pool.submit(verify))
        for future in futures:
            future.result()
    check(folder)


def check(folder):
    first = folder / "-".join(CASES[0])
    for policy in ("game", "split", "late", "rich", "simple"):
        for stem in ("0", "25", "50", "faults-0", "faults-25", "faults-50"):
            rel = Path(policy) / (stem + ".csv")
            if (first / rel).read_bytes() != (folder / "replay" / rel).read_bytes():
                raise ValueError(f"replay differs on {rel}")
    if (first / "game/series.csv").read_bytes() != (folder / "reference/series_monthly.csv").read_bytes():
        raise ValueError("unmodified CLI and trial control differ")
    print("Different-order replay and unmodified game series match.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=OUT / "runs")
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--built", action="store_true", help="reuse the existing trial binary")
    args = parser.parse_args()
    if not args.built:
        build()
    dest = args.out.resolve()
    dest.mkdir(parents=True, exist_ok=False)
    run(dest, args.jobs)
