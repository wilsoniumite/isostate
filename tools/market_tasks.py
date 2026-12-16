"""Refresh the extra workshops' tasks from Matter, or verify them with --check."""
import argparse
import csv
from pathlib import Path
import subprocess
import tomllib

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / "data/matter"


def table():
    with (DATA / "markets.csv").open(newline="", encoding="utf-8-sig") as f:
        rows = list(csv.DictReader(f))
    names = {r["id"]: "craft_" + r["id"].removeprefix("m") for r in rows}
    cards = tomllib.loads((DATA / "content.toml").read_text(encoding="utf-8"))
    fields = {s["good"]: s["name"] for s in cards["sector"] if s.get("good") in names}
    actual = {m["output"]: m["name"] for m in cards["method"] if m["name"].startswith("craft_")}
    if len(names) != len(rows) or fields.keys() & actual.keys() or names != actual | {g: names[g] for g in fields}:
        raise ValueError("Check workshop identities in markets.csv against content.toml")
    request = "".join("\t".join(r[k] for k in ("id", "row", "matter", "method")) + "\n" for r in rows)
    run = subprocess.run(
        ["cargo", "run", "--locked", "--profile", "work", "-p", "isostate-matter", "--example", "market_tasks"],
        input=request, stdout=subprocess.PIPE, encoding="utf-8", cwd=ROOT, check=True,
    )
    lines = [line.split("\t") for line in run.stdout.splitlines()]
    if [key for key, _ in lines] != list(names):
        raise ValueError("The task table must account for each market exactly once")
    result = ["# Written by tools/market_tasks.py from markets.csv and Matter's direct hours.",
              "# Shares in order of haul, tend, clerk, judge and presence.", ""]
    for key, value in lines:
        if key in fields:
            result.append(f"# {key} grown on land (sector {fields[key]})")
            continue
        if value in ("keyed", "no hours"):
            result.append(f"# {names[key]} kept as written ({value})")
            continue
        result.extend(("[[kind]]", f'name = "{names[key]}"', f"tasks = {value}",
                       f'methods = ["{names[key]}"]', ""))
    return "\n".join(result).rstrip() + "\n"


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    path = DATA / "market_tasks.toml"
    if parser.parse_args().check:
        if path.read_text(encoding="utf-8") != table():
            raise SystemExit("Workshop tasks changed. Run python tools/market_tasks.py to refresh them.")
    else:
        path.write_text(table(), encoding="utf-8", newline="\n")
