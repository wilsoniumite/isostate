"""Build the stand-alone Rust market, run its tests and reproduce the tables."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import shutil
import subprocess
import sys

from explore import bundle
from score import STEPS, score

HERE = Path(__file__).resolve().parent
EXT = ".exe" if sys.platform == "win32" else ""


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, default=HERE.parents[1] / "target/food-trial")
    parser.add_argument("--jobs", type=int, default=2)
    args = parser.parse_args()
    folder = args.out.resolve()
    folder.mkdir(exist_ok=False, parents=True)
    binary = folder / ("market" + EXT)
    tests = folder / ("tests" + EXT)
    rustc = ["rustc", "--edition=2024", "-O", HERE / "trial.rs"]
    subprocess.run([*rustc, "--test", "-o", tests], cwd=HERE, check=True)
    subprocess.run([tests], check=True)
    subprocess.run([*rustc, "-o", binary], cwd=HERE, check=True)

    def simulate(n):
        with (folder / f"raw-{n}.csv").open("wb") as out:
            subprocess.run([binary, str(n)], stdout=out, check=True)
        for mode in ("counter", "history"):
            with (folder / f"{mode}-{n}.csv").open("wb") as out:
                subprocess.run([binary, str(n), mode], stdout=out, check=True)

    with ThreadPoolExecutor(max_workers=args.jobs) as pool:
        list(pool.map(simulate, reversed(STEPS)))
    score(folder)
    for mode in ("counter", "history"):
        shutil.copyfile(folder / f"{mode}-400.csv", folder / f"{mode}.csv")
    bundle(folder)
    print("Results in", folder)


if __name__ == "__main__":
    main()
