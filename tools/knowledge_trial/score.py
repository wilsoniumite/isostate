"""Summarise the annual ledgers and build the offline explorer with Python alone."""
import csv
from collections import Counter
import json
from pathlib import Path
import sys
from statistics import mean

from run import CASES, OUT, check, read

HERE = Path(__file__).resolve().parent


def summary(path):
    rows = [{k: float(v) for k, v in row.items()} for row in read(path / "annual.csv")]
    totals = {k: sum(row[k] for row in rows) for k in rows[0]}
    last = rows[-1]
    faults = Counter(x["kind"] for x in read(path / "faults.csv"))
    return dict(
        towns=last["towns"], population=last["pop"], income=totals["income"]/30,
        gdp_pc=totals["gdp_pc"]/30, trade=totals["trade"], wrong=totals["wrong"],
        age_value=totals["age_value"], discoveries=last["discoveries"],
        eligible_years=totals["eligible"], made_years=totals["made"], eligible=last["eligible"],
        made=last["made"], crossed=totals["crossed"], needed=totals["needed"],
        tests=totals["tests"], redirected=totals["redirected"], hits=totals["hits"],
        gained=totals["gained"], missed=totals["missed"], old_sites=totals["old_sites"],
        coal_finds=totals["found_coal"], ore_finds=totals["found_ore"],
        leased_years=totals["leased"], dug=last["dug"], coal=totals["coal"], ore=totals["ore"],
        books=faults["books"], purse=faults["purse"], money_drift=faults["money_drift"]
    )


def compare(folder, partial=False):
    data = {}
    groups = {}
    for case, rules in CASES.items():
        world, _, start = case.split("-")
        group = f"{world}-{start}"
        for rule in rules:
            path = folder / case / rule
            if partial and not (path / "annual.csv").exists():
                continue
            row = summary(path)
            groups.setdefault((group, rule), []).append(row)
            data[(case, rule)] = row
    fmt = "{:17} {:8} {:2} {:6} {:6} {:6} {:5} {:5} {:5} {:5} {:5} {:5} {:6} {:6} {:5} {:6} {:5} {:6} {:6}"
    print(fmt.format("group", "rule", "n", "bad%", "age", "opt-y", "use-y", "made", "need", "tests", "dir%", "hits", "leases", "dug", "inc", "gdp", "pop-k", "books", "purse"))
    for (group, rule), rows in groups.items():
        def total(k):
            return sum(r[k] for r in rows)

        def pct(k, d):
            return round(100*total(k)/total(d), 2) if total(d) else "-"

        print(fmt.format(group, rule, len(rows), pct("wrong", "trade"),
                         round(total("age_value")/total("trade"), 2) if total("trade") else "-",
                         *(int(total(k)) for k in ("eligible_years", "made_years", "made", "needed", "tests")),
                         pct("redirected", "tests"), *(int(total(k)) for k in ("hits", "leased_years", "dug")),
                         *(round(mean(r[k] for r in rows), 2) for k in ("income", "gdp_pc")),
                         round(total("population")/len(rows)/1000),
                         int(total("books")), int(total("purse"))))
    return data


def matches(folder, case, rule):
    """Match only the same invention from the same origin and year in the same recipient."""
    fields = ("stage", "method", "town", "origin", "discovered")

    def index(r):
        events = read(folder / case / r / "methods.csv")
        keys = [tuple(row[k] for k in fields) for row in events]
        # Never conflate towns that happen to have identical names.
        counts = Counter(keys)
        return {key: int(row["year"]) for key, row in zip(keys, events) if counts[key] == 1}

    before, after = index("carrier"), index(rule)
    for k in sorted(before.keys() & after.keys()):
        yield (case, rule, *k, before[k], after[k], before[k]-after[k])


def write(folder):
    check(folder)
    data = compare(folder)
    with (folder / "summary.csv").open("w", newline="", encoding="utf-8") as f:
        w = csv.DictWriter(f, fieldnames=["case", "rule", *next(iter(data.values()))])
        w.writeheader()
        for (case, rule), values in data.items():
            w.writerow(dict(case=case, rule=rule, **values))
    with (folder / "matched.csv").open("w", newline="", encoding="utf-8") as f:
        writer = csv.writer(f)
        writer.writerow("case,rule,stage,method,town,origin,discovered,carrier,comparison,years_sooner".split(","))
        for case, rule in data:
            if rule not in ("carrier", "mirror"):
                writer.writerows(matches(folder, case, rule))
    pairs = [row for row in read(folder / "matched.csv") if row["stage"] == "made"]
    table = {}
    production = {}
    for case, rule in data:
        if rule == "mirror":
            continue
        path = folder / case / rule
        annual = read(path / "annual.csv")
        methods = read(path / "methods.csv")
        counts = Counter(r["method"] for r in methods if r["stage"] == "made")
        assert sum(counts.values()) == int(annual[-1]["made"])
        production.setdefault(case, {})[rule] = counts
        table.setdefault(case, {})[rule] = {
            k: [round(float(r[k]), 6) for r in annual] for k in annual[0] if k != "year"
        }
    payload = json.dumps(table, separators=(",", ":"), allow_nan=False)
    page = (HERE / "explore.html").read_text(encoding="utf-8").replace("__HISTORIES__", payload)
    page = page.replace("__MATCHED__", json.dumps(pairs, separators=(",", ":")).replace("<", r"\u003c"))
    page = page.replace("__PRODUCTION__", json.dumps(production, separators=(",", ":")).replace("<", r"\u003c"))
    (folder / "knowledge-trial.html").write_text(page, encoding="utf-8")


if __name__ == "__main__":
    write(Path(sys.argv[1]) if len(sys.argv)>1 else OUT / "runs")
