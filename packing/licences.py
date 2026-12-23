"""Writes the licences of everything a copy of the game holds, and its credits.

    python3 packing/licences.py FOLDER [TARGET]

FOLDER gets LICENCES.txt (every library that is linked into the program, with its licence as its
authors ship it, and the letters) and CREDITS.txt (the page of credits, as the game shows it).
TARGET is what the program is built for, such as x86_64-pc-windows-msvc; without it, this computer.
Some libraries name a licence and do not ship its words. They are told of as such, by their authors
and with the usual words of the MIT or the Apache licence. The script ends with an error if one
names no licence, or only one whose words are not here, so that no copy goes out without them.
"""
import json, os, re, subprocess, sys
from pathlib import Path

root = Path(__file__).resolve().parent.parent
to = Path(sys.argv[1])
ask = ["cargo", "metadata", "--format-version", "1", "--locked"]
target = sys.argv[2] if len(sys.argv) > 2 else re.search(r"host: (\S+)", subprocess.run(["rustc", "-vV"], capture_output=True, text=True, check=True).stdout).group(1)
ask += ["--filter-platform", target]
data = json.loads(subprocess.run(ask, capture_output=True, text=True, encoding="utf-8", check=True, cwd=root).stdout)

packages = {p["id"]: p for p in data["packages"]}
nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
own = set(data["workspace_members"])

# What ends up in the program: from `app` along everything but what only builds or tests it.
seen, todo = set(), [i for i in own if packages[i]["name"] == "app"]
while todo:
    at = todo.pop()
    if at in seen: continue
    seen.add(at)
    todo += [d["pkg"] for d in nodes[at]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
libraries = sorted((packages[i] for i in seen - own), key=lambda p: (p["name"], p["version"]))

texts, holders, without, bare = {}, {}, [], []
for p in libraries:
    folder = Path(p["manifest_path"]).parent
    files = sorted(f for f in folder.iterdir() if f.is_file() and re.match(r"(licen[sc]e|copying|notice|unlicense)", f.name, re.I))
    if p.get("license_file"): files.append(folder / p["license_file"])
    if not files:
        if re.search(r"\b(MIT|Apache-2\.0)\b", p["license"] or ""): bare.append(p)
        else: without.append(f"{p['name']} {p['version']} ({p['license'] or 'none named'})")
    for f in files:
        text = "\n".join(line.rstrip() for line in f.read_text(encoding="utf-8", errors="replace").strip().splitlines())
        # Many ship the very same words: they are printed once, with everybody they belong to.
        key = re.sub(r"\s+", " ", text)
        texts.setdefault(key, text)
        who = f"{p['name']} {p['version']}"
        if who not in holders.setdefault(key, []): holders[key].append(who)
if without: sys.exit("the words of the licence are missing for: " + ", ".join(without))

line = "=" * 78
out = ["Isolated State holds the work of others. This file names each library in the program with its",
       "licence, and then gives every licence as its authors ship it. A few ship none: they stand at the",
       "end, with the words that the licence they name usually has.", "", line, "The libraries", line, ""]
out += [f"{p['name']} {p['version']}  ({p['license'] or 'see its licence below'})  {p['repository'] or ''}".rstrip() for p in libraries]
out += ["", line, "The letters: Fredoka", line, "", (root / "fonts" / "OFL-Fredoka.txt").read_text(encoding="utf-8").strip()]
for name in sorted((root / "crates" / "drawn").glob("LICENSE*")):
    out += ["", line, f"The shapes of houses, works and trains, from the earlier version of the game: {name.name}", line, "", name.read_text(encoding="utf-8").strip()]
for key in sorted(texts, key=lambda k: (-len(holders[k]), holders[k][0])):
    out += ["", line, ", ".join(holders[key]), line, "", texts[key]]
if bare:
    # The two licences lie in this project already, for what is drawn. The first line of the one
    # names its own authors, and here come those of each library.
    drawn = root / "crates" / "drawn"
    mit = (drawn / "LICENSE-MIT").read_text(encoding="utf-8").strip()
    words = mit[mit.index("Permission is hereby granted"):]
    named = [(p, "MIT" in (p["license"] or "")) for p in bare]
    out += ["", line, "Libraries that name their licence and ship no text of it", line]
    for is_mit in (True, False):
        some = [p for p, m in named if m == is_mit]
        if not some: continue
        out += ["", "Under the MIT licence:" if is_mit else "Under the Apache licence 2.0:", ""]
        out += [f"{p['name']} {p['version']}, copyright (c) {', '.join(re.sub(r' *<[^>]*>', '', a) for a in p['authors']) or 'the authors of ' + p['name']}" + (f", {p['repository']}" if p["repository"] else "") for p in some]
        out += ["", words if is_mit else (drawn / "LICENSE-APACHE").read_text(encoding="utf-8").strip()]
to.mkdir(parents=True, exist_ok=True)
(to / "LICENCES.txt").write_text("\n".join(out) + "\n", encoding="utf-8")

# The page of credits stands in the words of the game and nowhere else.
words = dict(re.findall(r'^"(credits\.[\w.]+)" = "(.*)"$', (root / "words" / "en" / "screens.toml").read_text(encoding="utf-8"), re.M))
order = re.search(r"const PARTS: \[&str; \d+\] = \[(.*?)\];", (root / "crates/screens/src/pages/credits.rs").read_text(encoding="utf-8")).group(1)
page = ["Isolated State", ""]
for part in re.findall(r'"(\w+)"', order):
    if f"credits.{part}" not in words: continue
    page += [words[f"credits.{part}"], ""]
    n = 1
    while f"credits.{part}.{n}" in words:
        page += [words[f"credits.{part}.{n}"].replace('\\"', '"'), ""]
        n += 1
(to / "CREDITS.txt").write_text("\n".join(page) + "\n", encoding="utf-8")
print(f"{len(libraries)} libraries, {len(texts)} different licences, {len(bare)} libraries that ship none")
