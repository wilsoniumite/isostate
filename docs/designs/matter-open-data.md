# Matter's tables against open data: a check anyone can run again

Written on 14 December 2026. Matter's tables (`crates/isostate-matter/data`) were written from
handbooks as they were remembered, and a first reading of a sample of their rows against open sources
is on `matter-sources.md`. This page is the second witness: a script that fetches open data, keeps
small snapshots of it in the crate, and a check that sets every row those snapshots cover beside
matter's value, offline, whenever a table changes.

**Checked against open data on 14 December 2026.** Snapshots were fetched that day from Wikidata, from
NIST's open release of the NBS tables, from USGS Data Series 140 and from USGS Open-File Report 93-280.
Of the five tables in scope, 582 of 710 rows are covered (all 92 elements, 290 of 317 compounds, 179
of 232 minerals, all 5 prices, 16 of 64 deposit types). Of their 2,064 cells (a cell is one property
of one row), 1,465 could be compared: **1,161 agree within 1 per cent (79 per cent), 1,335 within 5
(91 per cent), and 130 differ by more.** By table, within 1 and within 5 per cent of the cells compared:
elements 79 and 93, compounds 94 and 97, minerals 55 and 81, the 1900 prices 0 and 0 (four of four
beyond, for a reason found below), deposits 3 and 19. The mismatches are leads for a second reading,
not verdicts: several of the worst are the open source's errors.

## What was built

- `crates/isostate-matter/tools/open_fetch.py`, in Python's standard library only. It fetches each
  source, keeps the raw downloads in a folder given on its command line outside the repository, and
  writes trimmed snapshots to `crates/isostate-matter/data/open/` and nowhere else. Run with
  `--no-fetch` it trims the raw files again without the network. Every match from matter's names to a
  source's lines is made here, from names, formulas and phases only, before the check reads a value.
- `crates/isostate-matter/examples/open_check.rs`, the check. It reads matter's tables as they stand,
  by column name, and the snapshots, and prints the agreement by table and property, by source code
  and by read mark, then the cells that disagree. `--out` writes the text and the disagreeing cells as
  CSV; `--shots` draws one picture. With neither it writes nothing.
- `crates/isostate-matter/tests/open_check.rs`, which runs the check on the committed snapshots in a
  fiftieth of a second. It fails only if a file will not parse, a snapshot lacks its source, licence
  or date line, or a row of the five tables is neither compared nor counted as not covered; never on
  a disagreement.

The order shows in git log: the script and the snapshots were committed first, then the check with
every rule of comparison written in its head, and only then was it run.

## The sources, and their terms as read on 14 December 2026

| snapshot | size | source | terms |
|---|---|---|---|
| `wd_elements.csv` | 38.6 KB | Wikidata, one query to its query service for the 92 elements' mass, melting and boiling points, density, thermal conductivity, heat of vaporisation, standard entropy, resistivity and sublimation temperature (properties P2067, P2101, P2102, P2054, P2068, P2116, P3071, P5679 and P2113, each confirmed by its label that day) | Structured data in the public domain under CC0 (Wikidata's licensing page). Named here with the query date, 14 December 2026. |
| `wd_minerals.csv` | 26.3 KB | Wikidata, two queries: the items whose English label or alias is one of matter's mineral names, then their formula (P274), density and Mohs hardness (P1088) | As above. |
| `nbs.csv` | 23.0 KB | The NBS Tables of Chemical Thermodynamic Properties (1982), with the erratum values: NIST's open release mds2-2124, doi:10.18434/M32124 | NIST's open licence, as the release's record names it. **Data from the National Institute of Standards and Technology, acknowledged as the source. The data were changed:** trimmed to the lines matter's compounds and elements match and to six of the file's columns, with commas inside names replaced; no value was changed. |
| `ds140.csv` | 1.6 KB | U.S. Geological Survey, Data Series 140, historical statistics for mineral and material commodities in the United States (Kelly and Matos, compilers): the 1900 unit values of pig iron, copper, tin, silver and gold | Public domain, a work of the United States government. Credit: U.S. Geological Survey. |
| `ofr93_280.csv` | 5.0 KB | Singer, Mosier and Menzie (1993), Digital grade and tonnage data for 50 types of mineral deposits, USGS Open-File Report 93-280: the deposits behind the grade and tonnage models of USGS Bulletin 1693 (Cox and Singer, eds., 1986) | Public domain. Credit: U.S. Geological Survey. |

The five snapshots come to 94 KB. Each opens with `#` lines giving its source, licence, address, the
query or the address it was read from, the day fetched, what was changed and the rules of its match;
the test checks that the source, licence and date lines are there. The script sends a plain client
name and nothing else; it asks Wikidata one query at a time with six seconds between, and backs off
on a refusal (the elements' query met two server errors that day and went through on the third try).

NIST's Chemistry WebBook and the JANAF tables, which have terms of their own, were not used. Nor was
the Handbook of Mineralogy, whose sheets reserve all rights, nor any paid handbook. The report of 1993
is served only as a PDF: the script reads its tables itself, inflating the PDF's text with Python's
zlib, and keeps of them only each matched type's count, medians and the factor below. The descriptive
pages of Bulletin 1693 on the web carry the deposits' names but their medians only in figures, so the
medians here are computed from the 1993 data, which its authors say should not differ much from the
bulletin's summaries.

## How each name was matched, before any value was read

- **Elements** by atomic number, among Wikidata's items that are chemical elements. Of an element's
  statements of a property, those of the best rank; a statement whose state of matter is not the
  table's phase at 25 °C is set aside ("state differs"); of the rest those with no "applies to part"
  qualifier, if any; of those the lower median.
- **Minerals** by matter's name exactly, as an English label before an alias, a mineral species
  before another kind of mineral, then the oldest item. 179 of 232 names found an item (an earlier
  quick search found 168).
- **Compounds** to every line of the NBS file with the same atoms and no solvent, in the state family
  of matter's phase (solid to cr, cr2 and on). Among crystal forms, the one whose name or description
  holds a word in brackets in matter's name; else the plain cr, which the file gives as the form at
  298.15 K. 290 of 317 compounds are in the file; the rest are not covered.
- **The elements' entropies** from the NBS file's reference state of each element: the line with an
  enthalpy and a free energy of formation both nought.
- **Prices** by metal, from the workbook's sheet: pig iron, copper, tin, silver and gold.
- **Deposit types** to the report's types, a judgement written with its reason in the script and in the
  snapshot (column `why`). Sixteen of matter's 64 types have a type in the 1993 data; where matter's type
  spans several of the report's, their deposits are pooled: magmatic nickel sulfide (komatiitic,
  dunitic and synorogenic-synvolcanic), podiform chromite (major and minor), bauxite (karst and
  laterite), molybdenum porphyry (Climax and low-fluorine) and phosphorite (upwelling and warm-current).
  Porphyry copper is matched to the only porphyry copper set in the data, which holds British Columbia's
  and Alaska's deposits only. The report's tables carry no type's name and do not follow its contents'
  order, so each is found by its first deposit, read from the report.

## The rules of comparison

- A compared cell agrees within 1 per cent, within 5 per cent, or not, by its difference over the
  source's value. The two bins are exclusive; the shares "within 5" below count both.
- Near nought a per cent means little: an enthalpy of formation agrees within 1 per cent or 1 kJ/mol,
  within 5 per cent or 5 kJ/mol; an entropy within 1 per cent or 0.1 J/(mol K), within 5 per cent or
  0.5 J/(mol K).
- Units are mended to the table's: temperatures compared in kelvin (Wikidata gives them in kelvin,
  degrees Celsius or Fahrenheit, each converted); densities in g/cm³; heats of vaporisation in kJ/mol;
  resistivity in nano-ohm metres. Masses are read from Wikidata's value in daltons: the query service's
  value normalised to kilograms is written as nought (an atom weighs of the order of 10⁻²⁶ kg), the trap an earlier quick
  check fell into, and is not read.
- Entropy is per mole of atoms in matter's table: the NBS line of an element's reference state is
  divided by the atoms in its formula (oxygen's 205.138 for O₂ becomes 102.569), and Wikidata's entropy
  of a diatomic element is halved.
- A gas's density is compared only where the states agree: a density above 0.1 g/cm³ for an element
  the table holds a gas (or below it for a solid or a liquid) is "not comparable: state differs".
- Carbon and arsenic sublime: the table's boiling point is set against the source's sublimation
  temperature where it files one (Wikidata does for arsenic, not for carbon), else its boiling point.
- A Mohs value inside the source's range counts as within 1 per cent.
- A mineral's formula is compared by its major elements (0.1 moles or more in one formula unit of
  matter's formula, against every element the source's formula names), same or not, and is never in a
  rate.
- A price is compared as a multiple of pig iron's, both in the same dollars a tonne. Iron's own row is
  the unit and is not comparable; the 1750 column is not covered.
- A deposit's tonnage is set against the median tonnage of its matched deposits; its grade is computed
  from its valuable minerals' weight fractions and formulas (the gangue left out) and set against the
  median grade of the chief element's column, over the deposits that report one, an oxide's grade
  turned into the element's by its mass fraction (Cr in Cr₂O₃ 0.684, Al in Al₂O₃ 0.529, U in U₃O₈ 0.848,
  P in P₂O₅ 0.436). Carbonatite's grade is of all the rare earths' oxides and matter's chief element is
  cerium: not comparable.
- A corrected row is compared on its old value too (kept in the note, the mark or a comment), and a
  held row on the held reading.

**One mend after the first run, for a reason of state.** Wikidata's standard entropy on the items of
hydrogen, nitrogen, oxygen and fluorine, each qualified as a gas, is the entropy of the monatomic gas:
114.717, 153.301, 161.059 and 158.751 J/(mol K), the very values the NBS release gives for the atoms in
the gas (114.713, 153.298, 161.055, 158.754), not the molecules'. Halved, they are not matter's quantity,
so those four cells are now "not comparable". It moved four cells out of "beyond": Wikidata's entropy
went from 86 to 95 per cent of its compared cells within 1 per cent, and the five tables' cells beyond
5 per cent from 134 to 130. The check prints the mend with its rates before and after.

## The rates

Printed by

    cargo run --profile work -p isostate-matter --example open_check

(the shares are of the cells compared; "1 to 5" counts the cells between 1 and 5 per cent, and its
share is of those within 5):

| table, property | cells | covered | within 1% (share) | 1 to 5% (share within 5%) | beyond 5% | not comparable | not covered |
|---|---|---|---|---|---|---|---|
| elements boil_c | 92 | 89 | 59 (66%) | 20 (89%) | 10 | 0 | 3 |
| elements density | 92 | 86 | 49 (61%) | 23 (90%) | 8 | 6 | 6 |
| elements h_vap | 92 | 80 | 41 (51%) | 20 (76%) | 19 | 0 | 12 |
| elements k_w_mk | 92 | 91 | 57 (63%) | 27 (92%) | 7 | 0 | 1 |
| elements mass | 92 | 92 | 92 (100%) | 0 (100%) | 0 | 0 | 0 |
| elements melt_c | 92 | 90 | 81 (91%) | 6 (98%) | 2 | 1 | 2 |
| elements rho_nohm_m | 92 | 41 | 40 (98%) | 1 (100%) | 0 | 0 | 51 |
| elements s298 (NBS) | 92 | 92 | 86 (98%) | 2 (100%) | 0 | 4 | 0 |
| elements s298 (Wikidata) | 92 | 50 | 38 (95%) | 0 (95%) | 2 | 10 | 42 |
| compounds dhf | 317 | 290 | 273 (94%) | 8 (97%) | 8 | 1 | 27 |
| compounds s | 317 | 290 | 231 (94%) | 9 (97%) | 7 | 43 | 27 |
| minerals density | 232 | 117 | 54 (46%) | 49 (88%) | 14 | 0 | 115 |
| minerals mohs | 232 | 87 | 59 (68%) | 4 (72%) | 24 | 0 | 145 |
| prices p1750 | 5 | 0 | | | | | 5 |
| prices p1900 | 5 | 5 | 0 (0%) | 0 (0%) | 4 | 1 | 0 |
| deposits grade | 64 | 16 | 0 (0%) | 2 (13%) | 13 | 1 | 48 |
| deposits tonnage_mt | 64 | 16 | 1 (6%) | 3 (25%) | 12 | 0 | 48 |

Minerals' formulas, apart: 178 compared, 167 with the same major elements and 11 not. Of the 11, nine
are solid solutions written with fixed proportions by design (native gold with a fifth silver,
pentlandite, skutterudite with nickel, braggite, siderite with manganese, pollucite with sodium) or
clays and chlorites Wikidata writes as a range (chrysocolla, montmorillonite, chamosite); eudialyte and
coffinite leave out minor parts.

**By source code** (a row with several codes counts under each; a code with ~ in front, an estimate,
kept apart), within 1 and within 5 per cent of the cells compared: elements C (the CRC Handbook) 79 and
93 of 681 cells compared, U 77 and 93, S 79 and 94, M 78 and 93, ~M 75 and 93; compounds N (the NBS
tables as reprinted) 94 and 97 of 471, R (USGS Bulletin 2131) 97 and 97 of 34, ~N (estimated) 87 and 94
of 31; minerals H (the Handbook of Mineralogy) 55 and 81 of 203, T 54 and 77 of 26; the minerals' C and
P rows (gases, brines, fuels) are not covered; deposits G 3 and 19 of 31, ~G not covered.

**By read mark**, the sceptics' sample of 11 December set against a second witness: rows marked
confirmed agree within 1 per cent in 83 per cent of their compared cells and within 5 in 96 (12 cells
beyond); corrected 72 and 86; source-wrong 70 and 72; unchecked 67 and 100 (three cells); unread (~) 79
and 91. Confirmed rows do best, as they should. Source-wrong rows do worst, and that too is expected:
the witness the sceptics found wrong was often this very open source (Wikidata's boiling points of
silicon and silver, DS 140's price of pig iron). Of the 16 corrected cells with an old value, the table's
value now agrees within 5 per cent in 8 and the old value in 6; four corrected cells of three compounds disagree
with the NBS release by design, because they were corrected to USGS Bulletin 2131's newer values (arsenic
sulfide's and cadmium sulfide's enthalpies, the notes say, were the NBS tables' of 1964 and 1967).
The two held rows, lignite's formula and the ironstone's siderite, are not covered by any snapshot:
lignite is not a mineral item on Wikidata, and the 1993 data hold no ironstone of the coal measures.

## The disagreements

130 cells differ by more than 5 per cent; `--out` writes them all, worst first, with matter's value,
the source's, the row's read mark and the snapshot's line. The five worst:

| table | row | property | matter | source | read mark |
|---|---|---|---|---|---|
| deposits | podiform chromite | tonnage, Mt | 1 | 0.000325 | unread |
| deposits | volcanogenic massive sulfide | tonnage, Mt | 15 | 1.72 | unread |
| deposits | magmatic nickel sulfide | tonnage, Mt | 30 | 3.5 | unread |
| deposits | banded iron formation | tonnage, Mt | 1,000 | 173 | unread |
| compounds | Mn₃C | enthalpy of formation, kJ/mol | −15.1 | +4.6 | unread |

What they say, in short:

- **Deposits are the weakest table**, as the sceptics found: 12 of 16 tonnages and 13 of 15 grades
  differ by more than 5 per cent, mostly toward larger orebodies in matter. The rows the sceptics
  corrected on 14 December now sit near the medians (sediment-hosted copper 22 Mt against 21.8, silver
  vein 1.4 against 1.38, epithermal gold 0.77 against 0.76); the unread ones do not. Podiform chromite's
  pooled median is set by the small deposits of the "minor" set, 436 of the 609 and most of them
Californian, and says
  as much about the pooling as about matter's one million tonnes.
- **The 1900 prices** all differ by 9 to 20 per cent, for one cause: matter's prices are multiples of
  pig iron at 19 dollars a long ton (Mineral Resources of the United States, 1900), while Data Series
  140's cell for pig iron in 1900 is 20.8 dollars a metric ton, about 11 per cent higher, as
  `history.csv`'s head already says. Set beside each other, the head's own 1900 dollar figures and Data
  Series 140's agree for copper (357.1 against 357 dollars a tonne), tin (659.2 against 659) and silver
  (19,934 against 20,000), and differ for pig iron (18.7 against 20.8) and gold (664,556 against
  609,000, the official price of 20.67 dollars an ounce against Data Series 140's unit value).
- **Wikidata's own errors** are among the elements' worst: its boiling point of silicon is 2,355 °C
  where matter has 3,265, of zirconium 3,577 °C where matter has 4,409, and of silver 961.78 °C, which
  is silver's melting point; matter's rows of silicon and silver are marked source-wrong already. Its
  melting point of arsenic is the sublimation point, and its heat of vaporisation of hydrogen, 0.452
  kJ/mol, is half of H₂'s. These are the open source in error, read from this run.
- **Heats of vaporisation** agree least among the elements (51 and 76 per cent); many of the
  disagreeing heats are the rare earths' and the platinum metals', which the next reading should take up.
- **Minerals' Mohs hardness** differs by more than 5 per cent in 24 of 87, mostly by a quarter or half a
  step.

## What is not covered, and why

- `potentials.csv` (66 rows): the electrode potentials. They could be derived from the ions in the same
  NBS release; that is another piece.
- `history.csv`'s years (73 rows), `inventions.toml` (216 entries) and `materials.toml` (114): no open
  table holds them in a form a script can read.
- In the five tables: the elements' crustal and sea-water abundances, heats of fusion, strengths and
  hardness (no snapshot keeps them); 27 compounds the NBS file does not hold in matter's phase; 53
  minerals with no Wikidata item by that name (the fuels, gases, brines and named mixtures among them);
  the 1750 prices; and 48 of 64 deposit types with no type in the 1993 data (placers, skarns, the
  coals, oil and gas, the industrial rocks and others).

## How to fetch and check again

    python crates/isostate-matter/tools/open_fetch.py --raw <a folder outside the repository>
    cargo run --profile work -p isostate-matter --example open_check -- --out <folder> --shots <folder>
    cargo test --profile work -p isostate-matter --test open_check -- --nocapture

The first fetches and trims (about five minutes, most of it Wikidata's pacing); add `--no-fetch` to trim
the kept raw files again, or `--only wikidata` (or `nbs`, `ds140`, `ofr`) for one source. Rows are
sorted and written with plain line endings, so a second fetch's diff shows only what the sources
changed. The check needs no network and reads the tables as they stand, so it can be run after every
change to a table.

## What it means

The check is a report, never a gate: a row that disagrees is a lead for a second reading, which the
matter session runs, and an open source can be the one in error. The single properties of the elements
and compounds stand on firm ground (94 per cent of the compounds within 1 per cent of the NBS release).
The deposits, which the compile will lean on for the cost of ore, are the table to read next. This
check must run, and its disagreements be read, before any of matter's numbers move the game.
