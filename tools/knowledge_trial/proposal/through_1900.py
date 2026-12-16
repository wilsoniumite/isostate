"""Run both starts with and without monthly news on three ordinary islands."""
import argparse
import csv
from hashlib import sha256
import json
from pathlib import Path
from statistics import mean
import subprocess

ROOT = Path(__file__).resolve().parents[3]
SEEDS = (7, 5, 39)
STARTS = ("settled", "landfall")
RULES = ("previous", "new")


def measure(folder, seed, start, rule):
    params = json.loads((folder / "params.json").read_bytes())
    enabled = params.get("market_news", {}).get("enabled", False)
    if enabled != (rule == "new"):
        raise ValueError(f"{folder} loaded the wrong rule")
    series = folder / "series_monthly.csv"
    with series.open(newline="") as f:
        rows = list(csv.DictReader(f))
    dates = [(int(r["year"]), int(r["month"])) for r in rows]
    if dates != [(y, m) for y in range(1750, 1901) for m in range(1, 13)]:
        raise ValueError(f"{folder} has missing or unordered months")
    result = dict(seed=seed, start=start, rule=rule)
    for k in ("pop", "towns", "rail_km"):
        result[k + "_dec_1900"] = rows[-1][k]
    for k in ("gdp_pc", "real_wage", "out_coal", "out_iron_ore"):
        result[k + "_1891_1900"] = f"{mean(float(r[k]) for r in rows[-120:]):.6f}"
    result["sha256"] = sha256(series.read_bytes()).hexdigest()
    return result


def write(results, file):
    with file.open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(results[0]), lineterminator="\n")
        writer.writeheader()
        writer.writerows(results)


def run(binary, dest):
    dest.mkdir(parents=True, exist_ok=False)
    previous = dest / "previous.toml"
    previous.write_text("[market_news]\nenabled=false\n")
    results = []
    for seed in SEEDS:
        for start in STARTS:
            for rule in RULES:
                folder = dest / f"{seed}-{start}-{rule}"
                cmd = [binary, "run", "--rules", "game", "--start", start, "--seed", str(seed),
                       "--families", "6", "--end-year", "1900", "--lite", "--out", folder]
                if rule == "previous":
                    cmd.extend(["--params", previous])
                subprocess.run(cmd, check=True, cwd=ROOT)
                results.append(measure(folder, seed, start, rule))
    write(results, dest / "through_1900.csv")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path, help="path to the core CLI built with both patches")
    parser.add_argument("--out", type=Path, default=ROOT / "target/knowledge-trial/through-1900")
    args = parser.parse_args()
    run(args.binary.resolve(), args.out.resolve())
