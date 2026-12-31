"""The calculator: a page on which any good is followed down to ore, field and hours of work, in any year.

    python tools/calculator.py                  makes it in target/calculator and says how to look at it
    python tools/calculator.py --run FILE       with another iso-run (default target/release/iso-run)
    python tools/calculator.py --facts facts    after a change to the facts, without compiling
    python tools/calculator.py --serve          and opens it at http://localhost:8750

The numbers come from `iso-run matter --calculator`. The page itself stands in tools/calculator:
reckon.js does the sums, chart.js the lay of the chart, page.js the rest. `node tools/calculator/try.js
target/calculator` tries the sums on every good.
"""
import argparse, functools, http.server, json, pathlib, shutil, struct, subprocess, sys, zlib

ROOT = pathlib.Path(__file__).resolve().parent.parent


def png(rgba, wide):
    """Dots as a picture. Python has all it needs for that."""
    high = len(rgba) // 4 // wide
    rows = b"".join(b"\0" + rgba[r * wide * 4:(r + 1) * wide * 4] for r in range(high))
    part = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    return b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", wide, high, 8, 6, 0, 0, 0)) + part(b"IDAT", zlib.compress(rows, 9)) + part(b"IEND", b"")


def tidy(x):
    """1.5e0 becomes 1.5, and 3e0 becomes 3."""
    if isinstance(x, float): return int(x) if x == int(x) and abs(x) < 1e15 else x
    if isinstance(x, list): return [tidy(v) for v in x]
    if isinstance(x, dict): return {k: tidy(v) for k, v in x.items()}
    return x


def written(page):
    """One line for each good, step and build, so that two versions can be laid side by side."""
    say = functools.partial(json.dumps, ensure_ascii=False, separators=(",", ":"))
    lines = lambda v: "[\n" + ",\n".join(say(x) for x in v) + "\n]" if isinstance(v, list) and v and isinstance(v[0], (dict, list)) else say(v)
    return "{\n" + ",\n".join(f"{say(k)}:{lines(v)}" for k, v in page.items()) + "\n}\n"


def main():
    ask = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ask.add_argument("--run", default=str(ROOT / "target/release" / ("iso-run.exe" if sys.platform == "win32" else "iso-run")))
    ask.add_argument("--facts")
    ask.add_argument("--out", default=str(ROOT / "target/calculator"))
    ask.add_argument("--serve", action="store_true")
    told = ask.parse_args()
    out = pathlib.Path(told.out)
    out.mkdir(parents=True, exist_ok=True)
    subprocess.run([told.run, "matter", "--calculator", str(out)] + (["--facts", told.facts] if told.facts else []), check=True)
    page = tidy(json.loads((out / "matter.json").read_text(encoding="utf-8")))
    (out / "matter.json").write_text(written(page), encoding="utf-8")
    raw = out / "icons.rgba"
    (out / "icons.png").write_bytes(png(raw.read_bytes(), page["icons"]["dots"] * page["icons"]["across"]))
    raw.unlink()
    for name in ("index.html", "reckon.js", "chart.js", "page.js"): shutil.copy(ROOT / "tools/calculator" / name, out / name)
    for f in sorted(out.iterdir()): print(f"  {f.name:<14}{f.stat().st_size / 1e6:7.2f} MB")
    if told.serve:
        print("http://localhost:8750")
        http.server.ThreadingHTTPServer(("127.0.0.1", 8750), functools.partial(http.server.SimpleHTTPRequestHandler, directory=str(out))).serve_forever()
    print(f"python -m http.server 8750 --directory {out}")


main()
