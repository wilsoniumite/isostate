"""Cross-check shipping on the original planets after running the first trial."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import os
from pathlib import Path
import subprocess

from run import EXE, ROOT, cases, policies, same
from score import score_case, write_results


def run(folder, jobs):
    env = dict(os.environ)
    env.setdefault("ISOSTATE_GLOBE_CACHE", str(ROOT / "target/planets"))

    def play(n, case):
        order = "control,trade" if n % 2 == 0 else "trade,control"
        subprocess.run([EXE, *case, "1769", folder / "-".join(case), order, "--holdout"],
                       cwd=ROOT, env=env, check=True)

    folder.mkdir(parents=True, exist_ok=False)
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        futures = [pool.submit(play, n, case) for n, case in enumerate(cases(False))]
        for future in futures:
            future.result()


def check(folder, original):
    results = []
    for case in cases(False):
        name = "-".join(case)
        for policy in ("control", "trade"):
            if policy in policies(*case, False):
                same(folder / name / policy, original / name / policy, holdout=False)
        results.extend(score_case(folder, case, ("control", "trade"), holdout=True))
    write_results(folder, results)
    print("All 12 controls and both previous trade histories match.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("original", type=Path, help="directory from the original run.py run")
    parser.add_argument("--score-only", action="store_true", help="reuse the shipping histories")
    parser.add_argument("--out", type=Path, required=True)
    parser.add_argument("--jobs", type=int, default=4)
    args = parser.parse_args()
    if not args.score_only:
        run(args.out.resolve(), args.jobs)
    check(args.out, args.original)
