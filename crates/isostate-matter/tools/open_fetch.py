#!/usr/bin/env python3
"""Fetch open data to check matter's tables against, and trim it into data/open/.

Python's standard library only. The raw downloads go to a folder given on the command line, which
should lie outside the repository; the trimmed snapshots are written to the crate's data/open/ and
nowhere else. Run it again with --no-fetch to trim the raw files once more without the network.

    python tools/open_fetch.py --raw <folder outside the repository>
    python tools/open_fetch.py --raw <folder> --no-fetch
    python tools/open_fetch.py --raw <folder> --only wikidata

The sources (docs/designs/matter-sources.md, "The second check: open data, run by anyone" says more):
  Wikidata, through its query service (CC0): the elements' and minerals' properties.
  NIST's open release of the NBS tables of chemical thermodynamic properties (mds2-2124): the
    compounds' enthalpies of formation and entropies, and the elements' entropies.
  USGS Data Series 140, historical statistics for mineral and material commodities: 1900's prices.
  USGS Open-File Report 93-280, digital grade and tonnage data for 50 types of mineral deposits:
    the deposits' median tonnages and grades.

Every match from one of matter's names to a source's line is made here, before any check is run,
from names, formulas and phases only: this script reads matter's tables for their names, formulas and
phases and never for their values. The rule that picks one value where a source gives several is
fixed here too, and is never "the nearest to matter's".

Each snapshot opens with '#' lines whose keys the crate's test reads: source, licence, address,
fetched and changed (and query, match and units where they apply). Rows are sorted and written in
UTF-8 with LF line endings, so that a fetch run again shows in a diff only what changed. No field
holds a comma: the crate's reader takes none (src/csv.rs), so commas inside a source's text are
replaced by ';' and the head says so.

A pattern of words that must not appear in the repository can be passed with --drop; a row it
matches is dropped and counted in the head under matter's name for it, never with the matched text.
"""

import argparse
import csv
import io
import json
import os
import re
import statistics
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
import zipfile
import zlib
from datetime import date

AGENT = "open-data-check/1.0 (Python urllib; reads a few public tables a year)"
WDQS = "https://query.wikidata.org/sparql"
WDAPI = "https://www.wikidata.org/w/api.php"
NBS_CSV = "https://data.nist.gov/od/ds/mds2-2124/NBS_Tables_with_ErratumValues.csv"
NBS_RECORD = "https://data.nist.gov/od/id/mds2-2124"
DS140_BASE = "https://d9-wret.s3.us-west-2.amazonaws.com/assets/palladium/production/s3fs-public/media/files/"
DS140_PAGE = "https://www.usgs.gov/centers/national-minerals-information-center/historical-statistics-mineral-and-material-commodities"
OFR_PDF = "https://pubs.usgs.gov/of/1993/ofr-93-0280/of93-0280.pdf"
PAUSE_S = 6.0  # between two queries to Wikidata
TRIES = 4

HERE = os.path.dirname(os.path.abspath(__file__))
CRATE = os.path.dirname(HERE)
DATA = os.path.join(CRATE, "data")
OPEN = os.path.join(DATA, "open")

# The Wikidata properties read for the elements, by the table's column. Confirmed by their labels on
# Wikidata the day this was written: P2067 mass, P2101 melting point, P2102 boiling point, P2054
# density, P2068 thermal conductivity, P2116 molar enthalpy of vaporization, P3071 standard molar
# entropy, P5679 electrical resistivity, P2113 sublimation temperature.
EL_PROPS = [
    ("mass", "P2067"), ("melt_c", "P2101"), ("boil_c", "P2102"), ("density", "P2054"),
    ("k_w_mk", "P2068"), ("h_vap", "P2116"), ("s298", "P3071"), ("rho_nohm_m", "P5679"),
    ("sublimation", "P2113"),
]
# for the minerals: P274 chemical formula, P2054 density, P1088 Mohs' hardness
MIN_SPECIES = "Q12089225"  # mineral species
MINERAL = "Q7946"  # mineral

# DS 140's workbooks: matter's symbol, the commodity, the workbook, the sheet
DS140 = [
    ("Fe", "pig iron", "ds140-iron-steel-2021.xlsx", "Pig Iron"),
    ("Cu", "copper", "ds140-copper-2020.xlsx", "Copper"),
    ("Sn", "tin", "ds140-tin-2021.xlsx", "Tin"),
    ("Ag", "silver", "ds140-silver-2021.xlsx", "Silver"),
    ("Au", "gold", "ds140-gold-2022.xlsx", "Gold"),
]

# The deposit types' matches to the data of Open-File Report 93-280, fixed before the check was first
# run. The report's tables carry no type's name: each is found by its first deposit, read from the
# report, and its type by that deposit, the countries and the commodities (the report's contents list
# the types alphabetically, but the tables do not follow that order). Each match is matter's type, the
# report's type(s), the first deposit of each table, the chief element's column and the factor that
# turns the column into the element (an oxide's mass fraction of the element), and why.
OFR_TYPES = {
    # report's type: (first deposit's name in its table, the pages of Bulletin 1693 or the work the
    # report names as its model)
    "Porphyry Cu AK-BC": ("Afton", "Menzie and Singer 1993, USGS Open-File Report 93-275"),
    "Kuroko": ("Abeshiro", "Bulletin 1693 p. 190-197"),
    "Sediment-hosted Cu": ("Alaska", "Bulletin 1693 p. 206-208"),
    "Superior-Algoma Fe": ("Altamira-", "Bulletin 1693 p. 228-230"),
    "Komatiitic Ni": ("Scotia", "Bulletin 1693 p. 18-23"),
    "Dunitic Ni": ("Weebo Bore", "Bulletin 1693 p. 24-27"),
    "Synorogenic-synvol Ni": ("Bamble", "Bulletin 1693 p. 28-31"),
    "Lateritic Ni": ("Jacupuenga", "Bulletin 1693 p. 252-254"),
    "Podiform Cr Major": ("Amores", "Bulletin 1693 p. 38-44"),
    "Podiform Cr Minor": ("Ace of Spades", "Bulletin 1693 p. 34-42"),
    "Karst Bauxite": ("Aceitillar", "Bulletin 1693 p. 258-260"),
    "Laterite- bauxite": ("Affoh", "Bulletin 1693 p. 255-257"),
    "Sn vein": ("Pahang", "Bulletin 1693 p. 67-69"),
    "Sedimentary exhalative": ("Balmat", "Bulletin 1693 p. 212-215"),
    "Creede": ("Animas", "Bulletin 1693 p. 146-149"),
    "Comstock": ("Aurora", "Bulletin 1693 p. 151-153"),
    "Climax Mo": ("Big Ben", "Bulletin 1693 p. 73-75"),
    "Porphyry Mo, low-F": ("Adamac", "Bulletin 1693 p. 120-122"),
    "Carbonatite": ("Araxa", "Bulletin 1693 p. 52-53"),
    "Unconformity U": ("Cluff Lake (Claude)", "Bulletin 1693 p. 249-250"),
    "Phosphate-Upwelling": ("Abu Tartur", "Bulletin 1693 p. 234-236"),
    "Phosphate-Warm Current": ("East Florida", "Bulletin 1693 p. 237-238"),
}
# matter's type: (the report's types, pooled where several; the column; the factor; why)
OFR_MATCH = [
    ("porphyry copper", ["Porphyry Cu AK-BC"], "Cu", 1.0,
     "the one porphyry copper set in the data; it holds the deposits of British Columbia and Alaska only"),
    ("volcanogenic massive sulfide", ["Kuroko"], "Zn", 1.0,
     "matter's type is worked for zinc; kuroko is the zinc-rich massive sulfide (Cyprus and Besshi are copper's)"),
    ("sediment-hosted copper", ["Sediment-hosted Cu"], "Cu", 1.0, "the same type by name"),
    ("banded iron formation", ["Superior-Algoma Fe"], "Fe", 1.0,
     "Superior and Algoma iron are the two kinds of banded iron formation"),
    ("magmatic nickel sulfide", ["Komatiitic Ni", "Dunitic Ni", "Synorogenic-synvol Ni"], "Ni", 1.0,
     "matter's type spans the three magmatic nickel-copper sulfide types of the data: pooled"),
    ("nickel laterite", ["Lateritic Ni"], "Ni", 1.0, "the same type by name"),
    ("podiform chromite", ["Podiform Cr Major", "Podiform Cr Minor"], "Cr2O3", 2 * 51.996 / 151.990,
     "matter's type spans the major and the minor podiform chromite of the data: pooled"),
    ("bauxite", ["Karst Bauxite", "Laterite- bauxite"], "Al2O3", 2 * 26.982 / 101.961,
     "matter's type spans karst and laterite bauxite: pooled"),
    ("lode tin", ["Sn vein"], "Sn", 1.0, "matter's lode tin is the vein tin of Cornwall and Malaya"),
    ("sedimentary exhalative lead, zinc and silver", ["Sedimentary exhalative"], "Zn", 1.0,
     "the same type by name"),
    ("silver vein", ["Creede"], "Ag", 1.0, "Creede veins are the silver-rich epithermal veins"),
    ("epithermal gold and silver", ["Comstock"], "Au", 1.0,
     "Comstock veins are the gold and silver quartz-adularia veins, the classic epithermal type"),
    ("molybdenum porphyry", ["Climax Mo", "Porphyry Mo, low-F"], "Mo", 1.0,
     "matter's type spans the two molybdenum porphyry types of the data: pooled"),
    ("carbonatite", ["Carbonatite"], "", 1.0,
     "the same type by name; its grade is the oxides of all the rare earths and matter's chief element is cerium, so the grade is not comparable"),
    ("unconformity uranium", ["Unconformity U"], "U3O8", 3 * 238.029 / 842.082, "the same type by name"),
    ("phosphorite", ["Phosphate-Upwelling", "Phosphate-Warm Current"], "P2O5", 2 * 30.974 / 141.943,
     "matter's type spans upwelling and warm-current phosphorite: pooled"),
]
COMMODITIES = ["Nb2O5", "RE2O5", "P2O5", "Al2O3", "Cr2O3", "U3O8", "Au", "Ag", "Cu", "Zn", "Pb", "Mo",
               "Mn", "Fe", "Sn", "Ni", "Co", "Pd", "Ir", "Pt", "Os", "Rh", "Ru", "P"]


# ---------------------------------------------------------------- fetching

def get(url, data=None, accept=None):
    """One request, with a back-off on a refusal or a server error. Returns bytes, or None."""
    for i in range(TRIES):
        req = urllib.request.Request(url, data=data, headers={"User-Agent": AGENT})
        if accept:
            req.add_header("Accept", accept)
        if data is not None:
            req.add_header("Content-Type", "application/x-www-form-urlencoded")
        try:
            with urllib.request.urlopen(req, timeout=120) as r:
                return r.read()
        except urllib.error.HTTPError as e:
            if e.code == 429 or e.code >= 500:
                wait = e.headers.get("Retry-After")
                wait = float(wait) if wait and wait.isdigit() else 30.0 * (i + 1)
                print(f"  {e.code} from {url[:60]}: waiting {wait:.0f} s", file=sys.stderr)
                time.sleep(wait)
                continue
            print(f"  {e.code} from {url[:60]}: giving up", file=sys.stderr)
            return None
        except (urllib.error.URLError, TimeoutError) as e:
            print(f"  {e} from {url[:60]}: waiting", file=sys.stderr)
            time.sleep(30.0 * (i + 1))
    return None


def sparql(query, raw, name):
    """One query to Wikidata's query service, kept raw as name.json; paced."""
    time.sleep(PAUSE_S)
    body = urllib.parse.urlencode({"query": query, "format": "json"}).encode()
    out = get(WDQS, data=body, accept="application/sparql-results+json")
    if out is None:
        return False
    with open(os.path.join(raw, name + ".json"), "wb") as f:
        f.write(out)
    with open(os.path.join(raw, name + ".rq"), "w", encoding="utf-8", newline="\n") as f:
        f.write(query)
    return True


def download(url, raw, name):
    out = get(url)
    if out is None:
        return False
    with open(os.path.join(raw, name), "wb") as f:
        f.write(out)
    return True


# ---------------------------------------------------------------- matter's names (never values)

def table(path):
    with open(path, encoding="utf-8") as f:
        lines = [l for l in f.read().splitlines() if l.strip() and not l.startswith("#")]
    head = lines[0].split(",")
    return [dict(zip(head, l.split(","))) for l in lines[1:]]


def matter_elements():
    return [(int(r["z"]), r["sym"], r["phase"]) for r in table(os.path.join(DATA, "elements.csv"))]


def matter_compounds():
    return [(r["name"], r["formula"], r["phase"]) for r in table(os.path.join(DATA, "compounds.csv"))]


def matter_minerals():
    return [r["name"] for r in table(os.path.join(DATA, "minerals.csv"))]


# ---------------------------------------------------------------- writing

def fetched(path):
    """The day a raw file was fetched: its time of modification, so that trimming again keeps it."""
    return date.fromtimestamp(os.path.getmtime(path)).isoformat()


def clean(s):
    return re.sub(r"\s+", " ", str(s).replace(",", ";")).strip()


def write(name, head, cols, rows, drop=None, dropkey=None):
    """A snapshot: '#' lines, a header, sorted rows. Rows the --drop pattern matches are dropped."""
    dropped = []
    keep = []
    for r in rows:
        line = ",".join(clean(x) for x in r)
        if drop and re.search(drop, line, re.I):
            dropped.append(str(r[dropkey or 0]))
            continue
        keep.append(line)
    keep.sort()
    out = []
    for k, v in head:
        for part in (v if isinstance(v, list) else [v]):
            out.append(f"# {k}: {part}")
    if dropped:
        out.append(f"# dropped: {len(dropped)} rows matched a privacy pattern: {' '.join(sorted(dropped))}")
    out.append(",".join(cols))
    out += keep
    os.makedirs(OPEN, exist_ok=True)
    path = os.path.join(OPEN, name)
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(out) + "\n")
    print(f"wrote {name}: {len(keep)} rows, {os.path.getsize(path)} bytes")


def unfetched(name, head, why):
    write(name, head + [("unfetched", why)], ["unfetched"], [])


# ---------------------------------------------------------------- Wikidata

def q_elements():
    vals = " ".join(f"wd:{p}" for _, p in EL_PROPS)
    return f"""SELECT ?z ?el ?prop ?amount ?unit ?namount ?nunit ?part ?state ?tempK WHERE {{
  ?el wdt:P31 wd:Q11344 ; wdt:P1086 ?zq .
  BIND(xsd:integer(?zq) AS ?z) FILTER(?z >= 1 && ?z <= 92)
  VALUES ?prop {{ {vals} }}
  ?prop wikibase:claim ?claim ; wikibase:statementValue ?sv ; wikibase:statementValueNormalized ?svn .
  ?el ?claim ?st . ?st a wikibase:BestRank .
  ?st ?sv ?v . ?v wikibase:quantityAmount ?amount ; wikibase:quantityUnit ?unit .
  OPTIONAL {{ ?st ?svn ?vn . ?vn wikibase:quantityAmount ?namount ; wikibase:quantityUnit ?nunit . }}
  OPTIONAL {{ ?st pq:P518 ?part . }}
  OPTIONAL {{ ?st pq:P515 ?state . }}
  OPTIONAL {{ ?st pqn:P2076 ?tn . ?tn wikibase:quantityAmount ?tempK . }}
}}"""


def q_minerals_find(names):
    vals = " ".join(json.dumps(n) + "@en" for n in names)
    return f"""SELECT ?name ?item ?how ?species WHERE {{
  VALUES ?name {{ {vals} }}
  {{ ?item rdfs:label ?name . BIND("label" AS ?how) }} UNION {{ ?item skos:altLabel ?name . BIND("alias" AS ?how) }}
  {{ ?item wdt:P31 wd:{MIN_SPECIES} . BIND(1 AS ?species) }} UNION
  {{ ?item wdt:P31/wdt:P279* wd:{MINERAL} . BIND(0 AS ?species) }}
}}"""


def q_minerals_props(items):
    vals = " ".join("wd:" + q for q in items)
    return f"""SELECT ?item ?label ?prop ?formula ?amount ?lower ?upper ?unit ?namount ?nunit WHERE {{
  VALUES ?item {{ {vals} }}
  OPTIONAL {{ ?item rdfs:label ?label . FILTER(LANG(?label) = "en") }}
  {{ ?item p:P274 ?st . ?st a wikibase:BestRank ; ps:P274 ?formula . BIND("formula" AS ?prop) }}
  UNION
  {{ ?item p:P2054 ?st . ?st a wikibase:BestRank ; psv:P2054 ?v .
     ?v wikibase:quantityAmount ?amount ; wikibase:quantityUnit ?unit .
     OPTIONAL {{ ?st psn:P2054 ?vn . ?vn wikibase:quantityAmount ?namount ; wikibase:quantityUnit ?nunit . }}
     BIND("density" AS ?prop) }}
  UNION
  {{ ?item p:P1088 ?st . ?st a wikibase:BestRank ; psv:P1088 ?v . ?v wikibase:quantityAmount ?amount .
     OPTIONAL {{ ?v wikibase:quantityLowerBound ?lower . }} OPTIONAL {{ ?v wikibase:quantityUpperBound ?upper . }}
     BIND("mohs" AS ?prop) }}
}}"""


def qid(uri):
    return uri.rsplit("/", 1)[-1] if uri else ""


def bindings(raw, name):
    path = os.path.join(raw, name + ".json")
    if not os.path.exists(path):
        return None
    with open(path, encoding="utf-8") as f:
        d = json.load(f)
    return [{k: v["value"] for k, v in b.items()} for b in d["results"]["bindings"]]


def unit_labels(raw, qids, fetch):
    """English labels of unit items, through Wikidata's API (kept raw as wd_units.json)."""
    path = os.path.join(raw, "wd_units.json")
    qids = sorted(q for q in qids if q.startswith("Q"))
    if fetch and qids:
        time.sleep(PAUSE_S)
        url = WDAPI + "?" + urllib.parse.urlencode(
            {"action": "wbgetentities", "ids": "|".join(qids[:50]), "props": "labels", "languages": "en", "format": "json"})
        out = get(url)
        if out:
            with open(path, "wb") as f:
                f.write(out)
    if not os.path.exists(path):
        return {}
    with open(path, encoding="utf-8") as f:
        d = json.load(f)
    return {k: v.get("labels", {}).get("en", {}).get("value", "") for k, v in d.get("entities", {}).items()}


def wd_elements(raw, fetch, drop):
    name = "wd_elements.csv"
    head = [
        ("source", "Wikidata (https://www.wikidata.org), through its query service (https://query.wikidata.org)"),
        ("licence", "CC0 1.0: Wikidata's structured data are in the public domain (https://www.wikidata.org/wiki/Wikidata:Licensing); no attribution is required, and Wikidata is named here with the date"),
        ("address", WDQS),
    ]
    q = q_elements()
    if fetch and not sparql(q, raw, "wd_elements"):
        return unfetched(name, head, "the query service refused or failed " + str(TRIES) + " times")
    b = bindings(raw, "wd_elements")
    if b is None:
        return unfetched(name, head, "no raw file to trim")
    syms = {z: s for z, s, _ in matter_elements()}
    col = {p: c for c, p in EL_PROPS}
    units = unit_labels(raw, {qid(x.get("unit")) for x in b} | {qid(x.get("nunit")) for x in b}, fetch)
    rows = []
    for x in b:
        z = int(x["z"])
        rows.append([f"{z:02d}", syms.get(z, ""), col[qid(x["prop"])], qid(x["prop"]), x.get("namount", x["amount"]),
                     qid(x.get("nunit", x["unit"])), x["amount"], qid(x["unit"]), x.get("part", "") and qid(x["part"]),
                     x.get("state", "") and qid(x["state"]), x.get("tempK", "")])
    used = sorted({r[5] for r in rows} | {r[7] for r in rows})
    head += [
        ("query", "one SPARQL query, kept beside the raw answer as wd_elements.rq: the chemical elements (P31 Q11344) with atomic number (P1086) 1 to 92; for each property below its statements of the best rank (preferred where there are any, else normal), each with its value and unit, Wikidata's value normalised to SI units where it gives one, and the qualifiers applies to part (P518), state of matter (P515) and temperature (P2076, normalised to kelvin)"),
        ("query", "properties: " + " ".join(f"{p}={c}" for c, p in EL_PROPS)),
        ("fetched", fetched(os.path.join(raw, "wd_elements.json"))),
        ("changed", "trimmed to the columns below, one row a statement; z written with two digits so the rows sort by it; items and units written as their Q-numbers; values as the service gave them, unconverted"),
        ("units", " ".join(f"{u}={clean(units.get(u, '?'))}" for u in used if u and u != "1")),
        ("pick", "the check (examples/open_check.rs) reads each value in its own unit, value and unit, and converts it (value_si is kept as the service gave it, and the service writes nought for a mass normalised to kilograms, so it is not read). Of an element's statements of a property: a statement whose state of matter (Q11438 solid, Q11435 liquid, Q11432 gas) is not the table's phase at 25 C is set aside as 'state differs'; of the rest those with no applies-to-part qualifier, if any; of those the lower median value. Fixed before the check was run"),
    ]
    write(name, head, ["z", "sym", "col", "prop", "value_si", "unit_si", "value", "unit", "part", "state", "temp_k"], rows, drop, 1)


def wd_minerals(raw, fetch, drop):
    name = "wd_minerals.csv"
    head = [
        ("source", "Wikidata (https://www.wikidata.org), through its query service (https://query.wikidata.org)"),
        ("licence", "CC0 1.0: Wikidata's structured data are in the public domain (https://www.wikidata.org/wiki/Wikidata:Licensing); no attribution is required, and Wikidata is named here with the date"),
        ("address", WDQS),
    ]
    names = matter_minerals()
    if fetch and not sparql(q_minerals_find(names), raw, "wd_minerals_find"):
        return unfetched(name, head, "the query service refused or failed the search by name")
    found = bindings(raw, "wd_minerals_find")
    if found is None:
        return unfetched(name, head, "no raw file to trim")
    # the match: a label before an alias, a mineral species before another kind of mineral, then the
    # lowest Q-number (the oldest item)
    best = {}
    for x in found:
        key = (0 if x["how"] == "label" else 1, -int(x["species"]), int(qid(x["item"])[1:]))
        n = x["name"]
        if n not in best or key < best[n][0]:
            best[n] = (key, qid(x["item"]), x["how"], int(x["species"]))
    items = sorted({v[1] for v in best.values()}, key=lambda q: int(q[1:]))
    if fetch and items and not sparql(q_minerals_props(items), raw, "wd_minerals_props"):
        return unfetched(name, head, "the query service refused or failed the query of properties")
    props = bindings(raw, "wd_minerals_props") or []
    by_item = {}
    for x in props:
        by_item.setdefault(qid(x["item"]), []).append(x)
    rows = []
    for n, (_, q, how, sp) in best.items():
        label = ""
        for x in by_item.get(q, []):
            label = x.get("label", label)
        kind = "species" if sp else "mineral"
        for x in by_item.get(q, []):
            if x["prop"] == "formula":
                f = x["formula"].replace(",", "|")
                rows.append([n, q, label, how, kind, "formula", f, "", "", ""])
            elif x["prop"] == "density":
                rows.append([n, q, label, how, kind, "density", x.get("namount", x["amount"]), qid(x.get("nunit", x.get("unit"))), "", ""])
            elif x["prop"] == "mohs":
                rows.append([n, q, label, how, kind, "mohs", x["amount"], "", x.get("lower", ""), x.get("upper", "")])
        if not by_item.get(q):
            rows.append([n, q, label, how, kind, "", "", "", "", ""])
    rows = [list(r) for r in {tuple(r) for r in rows}]
    head += [
        ("query", "two SPARQL queries, kept beside their raw answers as wd_minerals_find.rq and wd_minerals_props.rq: first every item whose English label or alias is one of matter's mineral names exactly and which is an instance of mineral species (Q12089225) or of a kind of mineral (P31/P279* Q7946); then for the items chosen their formula (P274), density (P2054, normalised to kg/m3) and Mohs hardness (P1088, with its bounds), statements of the best rank"),
        ("match", "matter's name to one item, fixed before the check was run: a label before an alias; a mineral species before another kind of mineral; then the lowest Q-number. A name no item answers is not covered"),
        ("match", f"{len(best)} of {len(names)} names found"),
        ("fetched", fetched(os.path.join(raw, "wd_minerals_props.json"))),
        ("changed", "trimmed to the columns below, one row a statement; a formula's commas replaced by '|' (so (Mg,Fe)2SiO4 is written (Mg|Fe)2SiO4); a Mohs range kept as its value and its bounds; values unconverted"),
        ("units", "density in the unit unit_si names (Q844211 = kilogram per cubic metre)"),
        ("pick", "where an item has several statements of a property: the lower median value (for a formula: the first in sorted order). Fixed before the check was run"),
    ]
    write(name, head, ["matter", "item", "label", "how", "kind", "prop", "value", "unit_si", "lower", "upper"], rows, drop, 0)


# ---------------------------------------------------------------- the NBS tables

ELEMENT_SYMS = None


def composition(f):
    """A formula's atoms, by symbol; a middle dot or a character the file could not decode is a hydrate's dot."""
    f = re.sub(r"<[^>]+>", "", f)
    total = {}
    for i, part in enumerate(re.split("[\u00b7*\ufffd]", f) if re.search(r"[A-Z]", f) else []):
        if not part:
            continue
        m = re.match(r"^(\d+(?:\.\d+)?)?(.*)$", part)
        mult = float(m.group(1)) if (i > 0 and m.group(1)) else 1.0
        body = m.group(2) if i > 0 else part
        atoms, pos = seq(body, 0)
        if atoms is None or pos != len(body):
            return None
        for k, v in atoms.items():
            total[k] = total.get(k, 0.0) + mult * v
    return {k: round(v, 6) for k, v in total.items() if v} or None


def seq(s, pos):
    out = {}
    while pos < len(s):
        c = s[pos]
        if c in "([":
            inner, pos = seq(s, pos + 1)
            if inner is None or pos >= len(s) or s[pos] not in ")]":
                return None, pos
            pos += 1
            atoms = inner
        elif c.isupper():
            sym = c
            pos += 1
            while pos < len(s) and s[pos].islower():
                sym += s[pos]
                pos += 1
            if sym not in ELEMENT_SYMS:
                return None, pos
            atoms = {sym: 1.0}
        elif c in ")]":
            break
        else:
            return None, pos
        m = re.match(r"\d+(?:\.\d+)?", s[pos:])
        k = float(m.group()) if m else 1.0
        if m:
            pos += len(m.group())
        for a, v in atoms.items():
            out[a] = out.get(a, 0.0) + k * v
    return out, pos


def nbs(raw, fetch, drop):
    global ELEMENT_SYMS
    name = "nbs.csv"
    head = [
        ("source", "The NBS Tables of Chemical Thermodynamic Properties: Selected Values for Inorganic and C1 and C2 Organic Substances in SI Units (1982), with the erratum values; National Institute of Standards and Technology (NIST), open release mds2-2124, doi:10.18434/M32124, record " + NBS_RECORD),
        ("licence", "NIST's open licence (https://www.nist.gov/open/license), as the release's record names it. Data from the National Institute of Standards and Technology, acknowledged here as the source. NOTICE: these data were changed: trimmed to the lines below and the columns below, commas replaced, nothing else. Provided by NIST as is"),
        ("address", NBS_CSV),
    ]
    if fetch and not download(NBS_CSV, raw, "NBS_Tables_with_ErratumValues.csv"):
        return unfetched(name, head, "the download failed")
    path = os.path.join(raw, "NBS_Tables_with_ErratumValues.csv")
    if not os.path.exists(path):
        return unfetched(name, head, "no raw file to trim")
    els = matter_elements()
    ELEMENT_SYMS = {s for _, s, _ in els}
    with open(path, "rb") as f:
        text = f.read().decode("utf-8-sig", errors="replace")
    lines = list(csv.reader(io.StringIO(text)))
    # columns of the file: formula, solvent, name, state description, state, molar mass, dHf(0 K),
    # dHf(298.15 K), dGf(298.15 K), H-H0, S(298.15 K), Cp
    recs = []
    for i, r in enumerate(lines):
        if len(r) < 12 or r[1].strip() or not r[4].strip():
            continue
        comp = composition(r[0])
        if comp is None:
            continue
        recs.append({"line": i + 1, "formula": r[0], "name": r[2], "desc": r[3], "state": r[4],
                     "dhf": r[7], "dgf": r[8], "s": r[10], "comp": comp})
    fam = {"s": "cr", "l": "l", "g": "g"}
    rows = []
    covered = 0
    for mname, formula, phase in matter_compounds():
        comp = composition(formula)
        cands = [x for x in recs if x["comp"] == comp and re.fullmatch(fam[phase] + r"\d*", x["state"])]
        if not cands:
            continue
        covered += 1
        named = re.findall(r"\(([a-z][a-z ]+)\)", mname)
        pick = None
        for word in named:
            for x in cands:
                if word in (x["name"] + " " + x["desc"]).lower():
                    pick = pick or x
        if pick is None:
            plain = [x for x in cands if x["state"] == fam[phase]]
            pick = plain[0] if plain else sorted(cands, key=lambda x: (len(x["state"]), x["state"]))[0]
        for x in cands:
            rows.append(["compound", mname, x["formula"], x["state"], x["name"], x["desc"], x["dhf"], x["s"],
                         "yes" if x is pick else "alt", x["line"]])
    el_cov = 0
    for z, sym, phase in els:
        cands = [x for x in recs if set(x["comp"]) == {sym} and x["dhf"].strip() in ("0", "0.0", "0.00", "0.000")
                 and x["dgf"].strip() in ("0", "0.0", "0.00", "0.000") and re.fullmatch(r"(cr|l|g)\d*", x["state"])]
        if not cands:
            continue
        el_cov += 1
        for x in cands:
            rows.append(["element", sym, x["formula"], x["state"], x["name"], x["desc"], x["dhf"], x["s"],
                         "yes" if x is cands[0] else "alt", x["line"]])
    head += [
        ("fetched", fetched(path)),
        ("changed", "kept only the lines matter's compounds and elements match (below), and of their columns the formula, state, name, state description, the enthalpy of formation and the entropy at 298.15 K and 0.1 MPa, with the line's number in the file; commas inside a name replaced by ';'; values as the file gives them (kJ/mol and J/(mol K)), a '-' where it has none"),
        ("match", "a compound of matter's to every line of the file with the same atoms (by composition, so the order of a formula's elements does not matter) and no solvent, in the state family of matter's phase: s to cr, cr2, cr3 and on; l to l, l2; g to g, g2. Among several, the one whose name or description holds a word matter's name gives in brackets; else the plain cr (or l or g), which the file gives as the form at 298.15 K; else the lowest number. pick=yes marks it, alt the others"),
        ("match", "an element to its reference state in the file: the line of the element alone (or its molecule, O2, Br2) with an enthalpy and a free energy of formation both nought, in state cr, l or g"),
        ("match", f"{covered} of {len(matter_compounds())} compounds and {el_cov} of {len(els)} elements found; fixed before the check was run"),
    ]
    write(name, head, ["kind", "matter", "formula", "state", "name", "desc", "dhf", "s", "pick", "line"], rows, drop, 1)


# ---------------------------------------------------------------- DS 140's workbooks

NS = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}


def sheets(path):
    z = zipfile.ZipFile(path)
    ss = []
    if "xl/sharedStrings.xml" in z.namelist():
        for si in ET.fromstring(z.read("xl/sharedStrings.xml")).findall("m:si", NS):
            ss.append("".join(t.text or "" for t in si.iter("{%s}t" % NS["m"])))
    wb = ET.fromstring(z.read("xl/workbook.xml"))
    rels = ET.fromstring(z.read("xl/_rels/workbook.xml.rels"))
    target = {r.get("Id"): r.get("Target") for r in rels}
    out = {}
    for s in wb.find("m:sheets", NS):
        rid = s.get("{http://schemas.openxmlformats.org/officeDocument/2006/relationships}id")
        p = "xl/" + target[rid].lstrip("/").replace("xl/", "")
        rows = []
        for r in ET.fromstring(z.read(p)).iter("{%s}row" % NS["m"]):
            row = {}
            for c in r.findall("m:c", NS):
                col = re.match(r"[A-Z]+", c.get("r")).group()
                v = c.find("m:v", NS)
                if v is None:
                    isv = c.find("m:is", NS)
                    row[col] = "".join(x.text or "" for x in isv.iter("{%s}t" % NS["m"])) if isv is not None else ""
                else:
                    row[col] = ss[int(v.text)] if c.get("t") == "s" else v.text
            rows.append(row)
        out[s.get("name")] = rows
    return out


def ds140(raw, fetch, drop):
    name = "ds140.csv"
    head = [
        ("source", "U.S. Geological Survey, Data Series 140: Historical statistics for mineral and material commodities in the United States (Kelly and Matos, compilers), the workbooks named below. Credit: U.S. Geological Survey"),
        ("licence", "public domain: a work of the United States government; USGS asks that it be credited as the source (https://www.usgs.gov/information-policies-and-instructions/copyrights-and-credits)"),
        ("address", DS140_PAGE + " ; workbooks at " + DS140_BASE + "<workbook>"),
    ]
    rows = []
    for sym, commodity, book, sheet in DS140:
        if fetch:
            download(DS140_BASE + book, raw, book)
        path = os.path.join(raw, book)
        if not os.path.exists(path):
            rows.append([sym, commodity, book, sheet, "1900", "", "", "unfetched"])
            continue
        sh = sheets(path)[sheet]
        modified = next((v for r in sh for v in r.values() if v and v.startswith("Last modification")), "")
        hdr = next(r for r in sh if r.get("A") == "Year")
        col = next(k for k, v in hdr.items() if v and re.sub(r"\s+", " ", v).startswith("Unit value ($/t)"))
        r1900 = next((r for r in sh if r.get("A") == "1900"), None)
        val = r1900.get(col, "") if r1900 else ""
        rows.append([sym, commodity, book, sheet, "1900", val if val not in ("NA", "") else "", re.sub(r"\s+", " ", hdr[col]),
                     modified.replace("Last modification:", "").strip()])
    head += [
        ("fetched", fetched(os.path.join(raw, DS140[0][2]))),
        ("changed", "kept, from each workbook's sheet named below, the year 1900's unit value in current dollars a metric ton ($/t), and the sheet's date of last modification; nothing converted (every workbook gives its unit values in dollars a metric ton, so the factor to tonnes is 1)"),
        ("units", "unit_value: US dollars of the year a metric ton (1 t = 1,000 kg; for reference a long ton is 1.0160469 t, a pound 0.45359237 kg, a troy ounce 31.1034768 g)"),
    ]
    write(name, head, ["sym", "commodity", "workbook", "sheet", "year", "unit_value", "column", "modified"], rows, drop, 0)


# ---------------------------------------------------------------- Open-File Report 93-280

def pdf_rows(path):
    """The rows of the report's tables: each a run of text drawn between BT and ET, its cells
    split where the text moves by a wide gap. Standard library only: the streams are inflated with
    zlib and the text operators read by pattern."""
    with open(path, "rb") as f:
        d = f.read()
    out = []
    for m in re.finditer(rb"stream\r?\n", d):
        try:
            t = zlib.decompressobj().decompress(d[m.end():])
        except zlib.error:
            continue
        if b"BT" not in t:
            continue
        s = t.decode("latin1")
        for b in re.findall(r"BT(.*?)ET", s, re.S):
            cells = []
            for tok in re.finditer(r"\[((?:\\.|[^\]])*)\]\s*TJ|\(((?:\\.|[^)\\])*)\)\s*Tj", b):
                if tok.group(1) is not None:
                    cur = ""
                    for p in re.finditer(r"\(((?:\\.|[^)\\])*)\)|(-?[\d.]+)", tok.group(1)):
                        if p.group(1) is not None:
                            cur += re.sub(r"\\([()\\])", r"\1", p.group(1))
                        elif float(p.group(2)) < -1000:
                            cells.append(cur)
                            cur = ""
                    cells.append(cur)
                else:
                    cells.append(re.sub(r"\\([()\\])", r"\1", tok.group(2)))
            out.append([c.strip() for c in cells if c.strip()])
    return out


def num(s):
    try:
        return float(s)
    except ValueError:
        return None


def ofr(raw, fetch, drop):
    name = "ofr93_280.csv"
    head = [
        ("source", "Singer, D.A., Mosier, D.L., and Menzie, W.D., 1993, Digital grade and tonnage data for 50 types of mineral deposits: U.S. Geological Survey Open-File Report 93-280; doi:10.3133/ofr93280; the data of the grade and tonnage models of USGS Bulletin 1693 (Cox and Singer, eds., 1986) and its later papers. Credit: U.S. Geological Survey"),
        ("licence", "public domain: a work of the United States government; USGS asks that it be credited as the source (https://www.usgs.gov/information-policies-and-instructions/copyrights-and-credits)"),
        ("address", OFR_PDF),
    ]
    if fetch and not download(OFR_PDF, raw, "of93-0280.pdf"):
        return unfetched(name, head, "the download failed")
    path = os.path.join(raw, "of93-0280.pdf")
    if not os.path.exists(path):
        return unfetched(name, head, "no raw file to trim")
    rows = pdf_rows(path)
    heads = [i for i, c in enumerate(rows) if len(c) > 2 and c[0] in ("Deposit", "Name") and c[1] == "Country"]
    heads.append(len(rows))
    tables = {}
    for a, b in zip(heads, heads[1:]):
        body = rows[a + 1:b]
        if body:
            tables[body[0][0]] = (rows[a], body)
    stats = {}
    for typ, (first, cite) in OFR_TYPES.items():
        key = next((k for k in tables if k.startswith(first)), None)
        if key is None:
            stats[typ] = None
            continue
        hdr, body = tables[key]
        text = " ".join(hdr[2:])
        cols = []
        for tok in re.finditer(r"[A-Z][a-z]?\d*(?:[A-Z][a-z]?\d*)*", text):
            if tok.group() in COMMODITIES and tok.group() not in cols:
                cols.append(tok.group())
        deposits, skipped = [], 0
        for r in body:
            nums = []
            for c in reversed(r):
                v = num(c)
                if v is None:
                    break
                nums.append(v)
            nums.reverse()
            if len(nums) != 1 + len(cols):
                skipped += 1
                continue
            deposits.append((nums[0], dict(zip(cols, nums[1:]))))
        stats[typ] = (cols, deposits, skipped, cite)
    out = []
    for mtype, typs, col, factor, why in OFR_MATCH:
        deps, skipped, cites, missing = [], 0, [], []
        for t in typs:
            st = stats.get(t)
            if st is None:
                missing.append(t)
                continue
            cols, d, sk, cite = st
            deps += [(t, ton, g.get(col)) for ton, g in d]
            skipped += sk
            cites.append(f"{t} ({cite})")
        if missing or not deps:
            out.append([mtype, "+".join(typs), "", "", "", "", "", "", "unfetched: " + " ".join(missing), why])
            continue
        ton = statistics.median([t for _, t, _ in deps])
        grades = [g for _, _, g in deps if g]
        gmed = statistics.median(grades) if (col and grades) else None
        unit = "g/t" if col in ("Au", "Ag") else ("%" if col else "")
        out.append([mtype, "+".join(typs), len(deps), skipped, f"{ton:.6g}", col,
                    "" if gmed is None else f"{gmed:.6g}", unit,
                    "" if gmed is None else f"{factor:.6g}", why + "; " + "; ".join(cites)])
    head += [
        ("fetched", fetched(path)),
        ("changed", "read from the report's PDF (the only form it is served in) by this script, which inflates its text and reads its table rows; kept only each matched type's count of deposits, the rows not read, the median tonnage and the median grade of the chief column, with the factor that turns an oxide's grade into the element's; the deposits themselves are not kept"),
        ("match", "matter's type to the report's type(s), fixed before the check was run and written in tools/open_fetch.py (OFR_MATCH) with the reason in the column why; a type the data hold no type for is not covered; where matter's type spans several of the report's, their deposits are pooled"),
        ("pick", "median tonnage: of every deposit of the type(s), in millions of tonnes; median grade: of the deposits whose chief column is above nought (the report writes nought where a grade is not available); for an even count the mean of the two middle values. Gold and silver in g/t, the rest in per cent by weight"),
        ("units", "tonnage_mt: millions of metric tonnes of ore; grade in the unit named; factor: the mass fraction of the element in the oxide the column gives (Cr in Cr2O3 0.684; Al in Al2O3 0.529; U in U3O8 0.848; P in P2O5 0.436), from the atomic weights"),
    ]
    write(name, head, ["matter", "model", "deposits", "unread", "tonnage_mt", "column", "grade", "unit", "factor", "why"], out, drop, 0)


# ---------------------------------------------------------------- main

def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--raw", required=True, help="a folder outside the repository for the raw downloads")
    ap.add_argument("--no-fetch", action="store_true", help="trim the raw files again without the network")
    ap.add_argument("--only", default="wikidata,nbs,ds140,ofr", help="which sources, comma-separated")
    ap.add_argument("--drop", default=None, help="a pattern: rows it matches are dropped from the snapshots")
    a = ap.parse_args()
    raw = os.path.abspath(a.raw)
    if os.path.commonpath([raw, os.path.abspath(CRATE)]) == os.path.abspath(CRATE):
        sys.exit("--raw must lie outside the crate")
    os.makedirs(raw, exist_ok=True)
    fetch = not a.no_fetch
    global ELEMENT_SYMS
    ELEMENT_SYMS = {s for _, s, _ in matter_elements()}
    only = set(a.only.split(","))
    if "nbs" in only:
        nbs(raw, fetch, a.drop)
    if "ds140" in only:
        ds140(raw, fetch, a.drop)
    if "ofr" in only:
        ofr(raw, fetch, a.drop)
    if "wikidata" in only:
        wd_elements(raw, fetch, a.drop)
        wd_minerals(raw, fetch, a.drop)


if __name__ == "__main__":
    main()
