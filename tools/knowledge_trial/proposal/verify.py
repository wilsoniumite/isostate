"""Compare the proposed game binary with the experiment's monthly histories."""
import argparse
import csv
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def check(binary, case, temp):
    world, seed, start, rule = case["world"], case["seed"], case["start"], case["rule"]
    name = f"{world}-{seed}-{start}-{rule}"
    folder = temp / name
    cmd = [binary, "run", "--rules", "game", "--start", start, "--seed", seed,
           "--families", "6", "--end-year", "1779", "--lite", "--out", folder]
    settings = ""
    if world == "matter":
        settings = (ROOT / "data/worlds/matter/params.toml").read_text(encoding="utf-8")
    if rule == "previous":
        settings += "\n[market_news]\nenabled=false\n"
    if settings:
        params = temp / (name + ".toml")
        params.write_text(settings, encoding="utf-8")
        cmd.extend(["--params", params])
    subprocess.run(cmd, cwd=ROOT, check=True)
    enabled = json.loads((folder / "params.json").read_bytes()).get("market_news", {}).get("enabled", False)
    if enabled != (rule == "default"):
        raise ValueError(f"{name} loaded the wrong rule")
    series = (folder / "series_monthly.csv").read_bytes()
    actual = sha256(series).hexdigest()
    if len(series.splitlines()) != 361 or actual != case["sha256"]:
        raise ValueError(f"{name} disagrees with the reference. Got {actual}")
    print(f"{name} matched all 360 months", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="path to the core CLI built with both patches")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as temp, (HERE / "references.csv").open(newline="") as f:
        for case in csv.DictReader(f):
            check(args.binary.resolve(), case, Path(temp))
