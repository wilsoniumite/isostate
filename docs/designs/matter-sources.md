# Where matter's numbers come from, and what has been checked

Matter's tables (`crates/isostate-matter/data`) were first written from handbooks as they were remembered, not read from them. Two checks have been made since. Readers opened open sources for a sample of rows and corrected what they found wrong. Then a script fetched open data, and a check sets every row it covers beside matter's value. This page says what the rows now say about having been read, what the two checks found, how to run the second again, and what is left.

The witnesses, their terms and the works behind each code are listed in `crates/isostate-matter/data/SOURCES.md`. This page does not repeat them. The deposits were read again from their sources for the crust (oil, gas, the coals, the iron ores and the types of the 1993 data): that reading is on [matter-crust.md](matter-crust.md), "Readings from their sources".

## What a row says now

Each row of `elements.csv`, `compounds.csv`, `minerals.csv`, `potentials.csv`, `history.csv`, `prices.csv`, `deposits.toml`, `inventions.toml` and `materials.toml` carries a read mark: the last column `read` in a CSV, the field `read` in a TOML entry. The first word is the finding:

- `~` alone: not read. The row is as it was written, from memory.
- `confirmed`: every property read agreed with a witness within the tolerance the reader set for it.
- `corrected`: a property disagreed and was changed to the witness's value. The old value is kept in the row's note, a comment on its line, or `was=`.
- `held`: a correction read and seen again, but not applied because a test breaks with it; `value=` gives the reading. It counts as corrected.
- `source-wrong`: matter's value disagreed with a witness, and a second witness showed that witness wrong. Matter's value stands.
- `unchecked`: read for, and not found in any open source.

Then fields, each `name=value`: `of=` the properties read, `by=` the witnesses' codes (each listed on the file's head), `fixed=` the properties corrected, `wrong=P:W/V` the witness `W` shown wrong on property `P` by `V`, `notfound=` the properties read for and not found, `was=` and `value=` as above, `on=` a date when it is not the head's.

`~` means two things that must not be confused. In a row's source code (`C~`, `~ 1 MW`) it means the number was written as an estimate. As a read mark it means nobody has opened a source for the row. A row can be `confirmed` and still carry `~` in its source code, because the estimate was found right.

Each head ends with a line of counts, `# read 2026-12-11: confirmed N, corrected N, source-wrong N, unchecked N, unread N`. Those lines are the tally of every file today. `tests/invariants.rs` (`the_stage_has_what_it_promised`) asks every row for a known mark, every witness for a line on its head, and every head for counts that match its rows. It never fails on what a reading found.

## The first check: rows read against sources

On 11 December 2026 readers drew 225 rows from eight of the tables, half at random and half from the rows the model leans on most, and opened open sources for each. With one more row corrected through the deposit that uses it (titanomagnetite), 226 rows were read: 122 confirmed, 54 corrected, 15 found right where the witness was wrong, and 35 not found. Every correction was seen again in its source before it was written.

The tables of single properties (elements, compounds, minerals) were confirmed in 60 to 88 per cent of their rows. The tables composed from many judgements (deposits, inventions, materials) were confirmed in 0 to 36 per cent.

What the check changed most was the typical deposits: in the random half 9 of 10 were corrected, mostly toward smaller orebodies. The USGS grade and tonnage models' medians put limestone's typical deposit at 16 Mt where matter had 1,000, the platinum reef at 35 Mt (500) with a third of the platinum, lode tin at 0.24 Mt (5) and silica sand at 15 Mt (100). Zinc in sea water fell fourteenfold (0.0049 to 0.00036 mg/l) and ruthenium in the crust elevenfold. Ten inventions' years moved by one to three years, each to its first practical use as the witness gives it.

### The hit rate

Rows, by file, the random and leaned-on halves apart. "Stands" counts confirmed and source-wrong together: matter's value was right. These are the check's verdicts as drawn.

| file | half | rows | confirmed | corrected | source-wrong | unchecked | confirmed | stands |
|---|---|---|---|---|---|---|---|---|
| compounds.csv | random | 25 | 19 | 3 | 0 | 3 | 0.76 | 0.76 |
| compounds.csv | leaned-on | 25 | 22 | 1 | 1 | 1 | 0.88 | 0.92 |
| deposits.toml | random | 10 | 0 | 9 | 0 | 1 | 0.00 | 0.00 |
| deposits.toml | leaned-on | 10 | 1 | 4 | 0 | 5 | 0.10 | 0.10 |
| elements.csv | random | 20 | 16 | 2 | 2 | 0 | 0.80 | 0.90 |
| elements.csv | leaned-on | 20 | 12 | 5 | 3 | 0 | 0.60 | 0.75 |
| history.csv | random | 4 | 3 | 0 | 0 | 1 | 0.75 | 0.75 |
| history.csv | leaned-on | 2 | 1 | 1 | 0 | 0 | 0.50 | 0.50 |
| inventions.toml | random | 20 | 5 | 10 | 0 | 5 | 0.25 | 0.25 |
| inventions.toml | leaned-on | 20 | 7 | 4 | 0 | 9 | 0.35 | 0.35 |
| materials.toml | random | 14 | 3 | 8 | 0 | 3 | 0.21 | 0.21 |
| materials.toml | leaned-on | 11 | 4 | 1 | 1 | 5 | 0.36 | 0.45 |
| minerals.csv | random | 20 | 14 | 2 | 3 | 1 | 0.70 | 0.85 |
| minerals.csv | leaned-on | 20 | 16 | 3 | 1 | 0 | 0.80 | 0.85 |
| prices.csv | random | 1 | 0 | 0 | 1 | 0 | 0.00 | 1.00 |
| prices.csv | leaned-on | 3 | 0 | 0 | 3 | 0 | 0.00 | 1.00 |
| all | random | 114 | 60 | 34 | 6 | 14 | 0.53 | 0.58 |
| all | leaned-on | 111 | 63 | 19 | 9 | 20 | 0.57 | 0.65 |

The random half, with Clopper and Pearson's exact 95 per cent interval:

| file | confirmed | interval | stands | interval |
|---|---|---|---|---|
| compounds.csv | 19 of 25 | 0.55 to 0.91 | 19 of 25 | 0.55 to 0.91 |
| deposits.toml | 0 of 10 | 0.00 to 0.31 | 0 of 10 | 0.00 to 0.31 |
| elements.csv | 16 of 20 | 0.56 to 0.94 | 18 of 20 | 0.68 to 0.99 |
| history.csv | 3 of 4 | 0.19 to 0.99 | 3 of 4 | 0.19 to 0.99 |
| inventions.toml | 5 of 20 | 0.09 to 0.49 | 5 of 20 | 0.09 to 0.49 |
| materials.toml | 3 of 14 | 0.05 to 0.51 | 3 of 14 | 0.05 to 0.51 |
| minerals.csv | 14 of 20 | 0.46 to 0.88 | 17 of 20 | 0.62 to 0.97 |
| prices.csv | 0 of 1 | 0.00 to 0.98 | 1 of 1 | 0.02 to 1.00 |
| all | 60 of 114 | 0.43 to 0.62 | 66 of 114 | 0.48 to 0.67 |

The single checks (one property of a row), where the reader said whether the witness agreed within 1 and within 5 per cent, random half and leaned-on half:

| file | checks | within 1 % | within 5 % | checks | within 1 % | within 5 % |
|---|---|---|---|---|---|---|
| compounds.csv | 56 | 0.84 | 0.93 | 60 | 0.93 | 0.97 |
| deposits.toml | 22 | 0.00 | 0.09 | 8 | 0.00 | 0.12 |
| elements.csv | 174 | 0.76 | 0.93 | 188 | 0.73 | 0.91 |
| history.csv | 11 | 0.55 | 0.82 | 5 | 0.00 | 0.40 |
| inventions.toml | 34 | 0.18 | 0.21 | 41 | 0.29 | 0.44 |
| materials.toml | 52 | 0.37 | 0.56 | 34 | 0.35 | 0.65 |
| minerals.csv | 59 | 0.32 | 0.92 | 55 | 0.36 | 0.89 |
| prices.csv | 3 | 0.00 | 0.33 | 9 | 0.00 | 0.56 |
| all | 411 | 0.56 | 0.77 | 400 | 0.59 | 0.81 |

Minerals agree within 5 per cent far more often than within 1 because their compositions are ideal formulas, which a real mineral's analysis is near but never equal to. None of the inventions' hours, all estimates marked `~`, was found in an open source.

### Where the witness was wrong

Twelve of the 15 source-wrong rows are the faults of two witnesses. Wikidata is wrong in eight: the boiling or melting points of aluminium, silver, silicon, arsenic and actinium, the density of rutile and sassolite, and stibnite's hardness. Data Series 140 is wrong in four, all through one cell, pig iron in 1900: it takes 1900's price of 19 dollars a long ton as a short ton's, so every price of 1900 measured against iron came out 12 per cent off. Mineral Resources of the United States for 1900 (p. 14) gives the long ton, and `history.csv`'s head cites it for pig iron. The other three: eudialyte's formula on its Handbook of Mineralogy sheet against the IMA list, tin dioxide's entropy in the NBS tables against USGS Bulletin 2131, and aluminium's strength on Wikipedia against an NBS paper.

## The second check: open data, run by anyone

A script fetches open data and keeps small snapshots of it in the crate. A check, offline, sets every row those snapshots cover beside matter's value, whenever a table changes.

- `crates/isostate-matter/tools/open_fetch.py`, Python's standard library only, fetches each source, keeps the raw downloads in a folder outside the repository, and writes trimmed snapshots to `crates/isostate-matter/data/open/`: `wd_elements.csv` and `wd_minerals.csv` (Wikidata), `nbs.csv` (NIST's open release of the NBS tables, mds2-2124), `ds140.csv` (USGS Data Series 140) and `ofr93_280.csv` (USGS Open-File Report 93-280, the grade and tonnage data behind USGS Bulletin 1693). Every match from matter's names to a source's lines is made here, from names, formulas and phases only, before any value is read; the rule of each match is written in the script and in the snapshot's head. Each snapshot opens with lines giving its source, licence, address, date fetched and what was changed.
- `crates/isostate-matter/examples/open_check.rs` reads the five tables in scope (elements, compounds, minerals, prices, deposits) by column name, and the snapshots. Its head holds every rule of comparison, fixed before it was first run: the bins of 1 and 5 per cent, the absolute bands near nought, the units, entropy per mole of atoms, and when a cell is not comparable. It prints the agreement by table and property, by source code and by read mark, then the cells that disagree.
- `crates/isostate-matter/tests/open_check.rs` runs it on the committed snapshots. It fails only if a file will not parse, a snapshot lacks its source, licence or date line, or a row in scope is neither compared nor counted as not covered. Never on a disagreement.

NIST's Chemistry WebBook and the JANAF tables, which have terms of their own, were not used, nor the Handbook of Mineralogy's sheets, nor any paid handbook.

### How to run it again

    python crates/isostate-matter/tools/open_fetch.py --raw <a folder outside the repository>
    cargo run --profile work -p isostate-matter --example open_check -- --out <folder> --shots <folder>
    cargo test --profile work -p isostate-matter --test open_check -- --nocapture

The fetch takes about five minutes, most of it Wikidata's pacing; `--no-fetch` trims the kept raw files again, and `--only wikidata` (or `nbs`, `ds140`, `ofr`) fetches one source. Rows are sorted and written with plain line endings, so a second fetch's diff shows only what the sources changed. The check needs no network. With neither `--out` nor `--shots` it writes nothing; `--out` writes the text and every disagreeing cell, worst first, as CSV.

### What it found, on the tables of 14 December 2026

Of 710 rows in scope, 582 were covered: all 92 elements, 290 of 317 compounds, 179 of 232 minerals, all 5 prices, 16 of 64 deposit types. Of 1,465 cells that could be compared, 1,161 agreed within 1 per cent (79 per cent), 1,335 within 5 (91 per cent), and 130 differed by more. Within 1 and within 5 per cent, by table: elements 79 and 93, compounds 94 and 97, minerals 55 and 81, the 1900 prices 0 and 0, deposits 3 and 19. The deposits have been read again since ([matter-crust.md](matter-crust.md), "Readings from their sources"), so the command prints today's figures, by property too.

By read mark, against this second witness: confirmed rows agree within 1 per cent in 83 per cent of their compared cells and within 5 in 96; corrected 72 and 86; source-wrong 70 and 72; unread 79 and 91. Source-wrong rows do worst, as expected, since the witness found wrong was often this very open source.

What the disagreements say:

- **Deposits are the weakest table.** Matter's unread types are mostly larger orebodies than the medians. Podiform chromite's pooled median is set by the many small Californian deposits of the "minor" set and says as much about the pooling as about matter.
- **The 1900 prices** all differ for one cause: matter's are multiples of pig iron at 19 dollars a long ton, while Data Series 140's pig iron is 20.8 dollars a metric ton. Copper, tin and silver in dollars agree.
- **Wikidata's own errors** are among the elements' worst: silicon's and zirconium's boiling points, silver's boiling point (which is its melting point), arsenic's melting point (its sublimation point), hydrogen's heat of vaporisation (half of H₂'s). Wikidata's standard entropy of hydrogen, nitrogen, oxygen and fluorine is the monatomic gas's, so those four cells are not comparable.
- **Heats of vaporisation** agree least among the elements, mostly the rare earths' and the platinum metals'. Minerals' Mohs hardness differs by more than 5 per cent in 24 of 87, mostly by a quarter or half a step.

## What must stay true

- The open check is a report, never a gate. A row that disagrees is a lead for a second reading, and an open source can be the one in error.
- A match from a name to a source is fixed before any value is read, and never by nearness to matter's value.
- A linear programme that says "optimal" can be wrong. Two corrections (lignite's hydrogen, the coal-measure ironstone's siderite) were held because the books test failed with them; the fault was the solver's, which lost its way to rounding, and they were applied once `lp.rs` read each answer against the problem (`check`). A number that moves a price by a hundred trillion times is a fault of the solver before it is a fault of the physics.
- This check must run, and its disagreements be read, before any of matter's numbers move the game ([goods.md](goods.md), piece 3).

## What is left

- **The unread rows**, as each file's head counts them. All of `potentials.csv` is unread. Compounds have most of the rest, and their agreement says they are the cheapest to confirm.
- **Not covered by the open check:** `potentials.csv` (it could be derived from the ions in the same NBS release), the years of `history.csv`, `inventions.toml` and `materials.toml` (no open table holds them in a form a script can read), the elements' abundances, heats of fusion, strengths and hardness, 27 compounds, 53 minerals with no Wikidata item by that name, the 1750 prices, and 48 of 64 deposit types.
- **The platinum reef's palladium.** With platinum corrected, palladium falls to 0.27 g/t where the witness gives 1.48. The row has no mineral that carries palladium without platinum, so one would have to be added.
- **The natural gas field's helium**, unread since its data release could not be opened again.
- **The materials whose readers flagged more than they corrected:** steel's yield against its strength, reinforced concrete's tension, wrought iron at 190 MPa, and the titanium alloy's conductivity.
- **The turbine station's share of its plant** (`inventions.toml`, "a turbine station"): worked out from the row's figures it is about 2.5e-11 a MJ, and the row carries 2.2e-14. That is a fault of arithmetic, older than the check.
- **The inventions' hours.** None of the 40 drawn was found in an open source, and they stay estimates.
