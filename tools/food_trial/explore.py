"""Bundle the recorded paths into one offline interactive lesson."""
import csv
import json
from pathlib import Path
from statistics import fmean

from score import RULES, SHOCKS, PLACES, read

FIELDS = """rations hunger grain_price pantry q1 q2 q3 q4 q5
crop feed brew meat_from_feed waste draw grain potato meat dairy amid_plenty""".split()


def bundle(folder):
    book = read(folder / "raw-400.csv")
    data = {}
    for rule in RULES:
        data[rule] = {}
        for shock in SHOCKS:
            traces = []
            for p in [None, *PLACES]:
                sample = [book[i, rule, shock] for i in PLACES if p is None or i == p]
                points = [{k: fmean(m[k] for m in months) for k in FIELDS}
                          for months in zip(*sample)]
                averages = {k: round(fmean(m[k] for m in points[:12]), 7) for k in FIELDS}
                for k in ("rations", "hunger", "grain_price", "pantry"):
                    averages[k + "_path"] = [round(m[k], 5) for m in points]
                traces.append(averages)
            data[rule][shock] = traces
    for name in ("history", "counter"):
        with (folder / f"{name}.csv").open() as f:
            data[name] = list(csv.DictReader(f))
    template = Path(__file__).with_name("lesson.html").read_text(encoding="utf-8")
    raw = json.dumps(data, separators=(",", ":"), allow_nan=False).replace("<", r"\u003c")
    (folder / "food-trial.html").write_text(template.replace("/*DATA*/null", raw), encoding="utf-8")


if __name__ == "__main__":
    import sys
    bundle(Path(sys.argv[1]))
