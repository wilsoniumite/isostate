"""Reconcile each monthly ledger and score matched shocks without dependencies."""
import argparse
import csv
from itertools import product
from math import isfinite
from pathlib import Path
from statistics import median, fmean

PLACES = range(12)
RULES = "Flexible Memory NoPantry FixedOrders FixedMenu Pooled FixedFeed FixedBrew".split()
SHOCKS = "Normal Harvest25 Harvest50 Blockade Pay Transfer Boom GrainOnly".split()
FOODS = ["grain", "potato", "meat", "dairy"]
STEPS = (50, 100, 200, 400)


def require(ok, label):
    if not ok:
        raise ValueError(label)


def read(path):
    book = {key: [] for key in product(PLACES, RULES, SHOCKS)}
    with path.open() as f:
        for i, row in enumerate(csv.DictReader(f), 2):
            key = int(row.pop("place")), row.pop("rule"), row.pop("scenario")
            m = {k: float(v) for k, v in row.items()}
            previous = book[key]
            require(m["month"] == len(previous) + 1 and all(map(isfinite, m.values())), (i, key))
            require(max(m["stock_error"], m["cash_error"]) < 1e-8, (i, "ledger"))
            if previous:
                require(abs(m["start_stock"] - previous[-1]["end_stock"]) < 1e-8, (i, "carry"))
                require(abs(m["meat_from_feed"] - previous[-1]["feed"] / 3) < 1e-8, (i, "feed lag"))
            m["crop"] = m["grain_in"] + m["potato_in"]
            m["processing"] = m["feed"] + m["brew"]
            m["waste"] = m["shop_loss"] + m["home_loss"]
            m["draw"] = m["start_stock"] - m["end_stock"]
            calories = m["crop"] + m["pasture"] + m["meat_from_feed"] + m["draw"]
            require(abs(calories - m["processing"] - m["waste"] - m["rations"]) < 1e-8, (i, "energy"))
            require(abs(m["food_cost"] + m["beer_price"] * m["beer"] + m["other"]
                        - m["income"]) < 1e-8, (i, "cash"))
            groups = [m[f"q{k}"] for k in range(1, 6)]
            require(abs(fmean(groups) - m["rations"]) < 1e-8, (i, "groups"))
            require(abs(fmean(q < .82 - 1e-10 for q in groups) - m["hunger"]) < 1e-8, (i, "threshold"))
            m["staple_share"] = (m["grain"] + m["potato"]) / m["rations"]
            previous.append(m)
    for (place, rule, shock), months in book.items():
        ref = book[place, rule, "Normal"]
        require(len(months) == 36 and months[0]["start_stock"] == ref[0]["start_stock"],
                (place, rule, shock, "incomplete or unequal start"))
        for t, (m, base) in enumerate(zip(months, ref)):
            if shock == "Transfer":
                require(m["income"] == base["income"], "redistribution changed total income")
            if shock == "Transfer" and rule == "Pooled":
                require(m == base, "pooled income changed under redistribution")
            if rule in ("FixedOrders", "FixedFeed"):
                require(m["feed_order"] == base["feed_order"], "fixed feed order moved")
            if rule in ("FixedOrders", "FixedBrew"):
                require(m["brew_order"] == base["brew_order"], "fixed brewing order moved")
            if t >= 12:
                for k in ("income", "grain_in", "potato_in", "pasture"):
                    require(m[k] == base[k], ("input did not recover", k))
    return book


def paired(rows, normal):
    def gap(a, b, keys):
        return fmean(sum(abs(m[k] - n[k]) for k in keys)
                     for m, n in zip(rows[a:b], normal[a:b]))

    def avg(history, key):
        return fmean(m[key] for m in history[:12])

    result = {k: avg(rows, k) for k in
              ("income", "food_share", "rations", "shortfall", "hunger", "amid_plenty", "pantry",
               "waste", "feed", "brew", "grain_price", "variety", "staple_share", "q1", "q5")}
    result["rations_pct"] = 100 * (result["rations"] / avg(normal, "rations") - 1)
    for k in ("rations", "hunger", "shortfall", "amid_plenty", "waste", "processing", "staple_share",
              "pantry", "q1", "q5", "feed", "brew", "meat_from_feed", "crop", "draw",
              "grain", "potato", "meat", "dairy", "home_loss", "shop_loss"):
        result["delta_" + k] = avg(rows, k) - avg(normal, k)
    result["recovery_6"] = gap(12, 18, ["rations"])
    result["diet_6"] = gap(12, 18, FOODS)
    result["recovery_last"] = gap(30, 36, ["rations"])
    return result


def compare(rows, rule, shock, key):
    return [rows[place, rule, shock][key] - rows[place, "Flexible", shock][key] for place in PLACES]


def scores(book):
    return {key: paired(v, book[key[0], key[1], "Normal"]) for key, v in book.items()}


def sensitivity(rows, step):
    def series(shock, key):
        return [rows[i, "Flexible", shock][key] for i in PLACES]

    out = dict(portions=step)
    out["calorie_cases"] = sum(x > -10 for x in series("Harvest25", "rations_pct"))
    out["calorie_pct"] = median(series("Harvest25", "rations_pct"))
    out["more_hunger_transfer"] = sum(x > 0 for x in series("Transfer", "delta_hunger"))
    for name in ("waste", "processing", "staple_share"):
        v = series("Harvest25", "delta_" + name)
        out["rises_" + name] = sum(x > 0 for x in v)
        out["falls_" + name] = sum(x < 0 for x in v)
    for key in ("recovery_6", "diet_6", "recovery_last"):
        v = compare(rows, "Memory", "Pay", key)
        out[key + "_memory_gap"] = median(v)
        out[key + "_slower"] = sum(x >= 0.01 - 1e-10 for x in v)
    for rule in RULES[1:]:
        v = compare(rows, rule, "Harvest25", "delta_rations")
        out[rule + "_advantage"] = median(v)
        out[rule + "_worse"] = sum(x < -1e-10 for x in v)
    return out


def write(path, records):
    with path.open("w", newline="") as out:
        w = csv.DictWriter(out, fieldnames=records[0].keys(), lineterminator="\n")
        w.writeheader()
        for row in records:
            w.writerow({k: format(v, ".9g") if isinstance(v, float) else v for k, v in row.items()})


def year_means(book):
    # The report and the interactive view use population-weighted levels.
    # All groups and all places are the same size.
    fields = ("income", "food_share", "rations", "shortfall", "hunger", "amid_plenty",
              "q1", "q2", "q3", "q4", "q5", "grain_price", "pantry", "pantry1", "pantry5",
              "grain", "potato", "meat", "dairy", "beer", "feed", "brew", "home_loss", "shop_loss")
    for rule in RULES:
        levels = {}
        for shock in SHOCKS:
            months = [m for p in PLACES for m in book[p, rule, shock][:12]]
            levels[shock] = {k: fmean(m[k] for m in months) for k in fields}
            changes = {k + "_pct": 100 * (levels[shock][k] / levels["Normal"][k] - 1)
                       for k in ("rations", "grain_price")}
            yield dict(rule=rule, scenario=shock, **levels[shock], **changes)


def score(folder):
    precision = []
    summaries = []
    for step in STEPS:
        book = read(folder / f"raw-{step}.csv")
        if step == 400:
            write(folder / "year.csv", list(year_means(book)))
        rows = scores(book)
        del book
        precision.append(sensitivity(rows, step))
        ordered = [dict(place=p, rule=r, scenario=s, **data) for (p, r, s), data in rows.items()]
        write(folder / f"cases-{step}.csv", ordered)
        if step not in (50, 400):
            continue
        for rule, shock in product(RULES, SHOCKS):
            sample = [rows[p, rule, shock] for p in PLACES]
            stats = {k: median(m[k] for m in sample) for k in sample[0]}
            for metric in ("delta_rations", "delta_hunger"):
                stats["vs_flexible_" + metric] = median(compare(rows, rule, shock, metric))
            summaries.append(dict(portions=step, rule=rule, scenario=shock, **stats))
    write(folder / "sensitivity.csv", precision)
    write(folder / "summary.csv", summaries)
    # Means, so contributions to net calorie changes add up across places.
    flows = []
    for shock in SHOCKS[1:]:
        v = [rows[p, "Flexible", shock] for p in PLACES]
        def delta(k):
            return fmean(x["delta_" + k] for x in v)
        flows.append(dict(scenario=shock, crops=delta("crop"), less_feed=-delta("feed"),
                          less_brewing=-delta("brew"), meat_arriving=delta("meat_from_feed"),
                          less_waste=-delta("waste"), stock_draw=delta("draw"), eaten=delta("rations")))
    write(folder / "flows.csv", flows)
    print("All monthly balances and paired histories passed.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("folder", type=Path)
    score(parser.parse_args().folder)
