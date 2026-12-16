# Matter's tables, read against their sources

Written on 14 December 2026. The tables of the matter crate (`crates/isostate-matter/data`) were
written from handbooks as they were remembered, not read from them, and their heads said so. On 11
December readers drew 225 rows from eight of them, half at random and half from the rows the model
leans on most, and opened open sources for each. This page records what they found, what was changed
because of it, and what every row of the tables now says about having been read. The witnesses, their
terms and the works behind them are in `crates/isostate-matter/data/SOURCES.md`.

**Checked against sources on 11 December 2026, and applied on 14 December.** Of 226 rows read (the
225 drawn and one more, titanomagnetite, corrected through the deposit that uses it), **122 were
confirmed, 54 corrected, 15 found right where the witness was wrong, and 35 not found** in any open
source. Every correction was seen again in its source before it was written, and two of them were held
until the solver was mended on 14 December (below). The other 910 rows of the nine tables are marked unread. In the random half, 60 of 114 rows
were confirmed: 0.53, with a 95 per cent interval of 0.43 to 0.62 (Clopper and Pearson's). Matter's
value stood, confirmed or with the witness wrong, in 66 of 114: 0.58 (0.48 to 0.67). The leaned-on
half did slightly better, 0.57 and 0.65. The tables of single properties (elements, compounds,
minerals) were confirmed in 60 to 88 per cent of their rows; the tables composed from many judgements
(deposits, inventions, materials) in 0 to 36 per cent.

**What the check changed most.** The typical deposits: in the random half 9 of 10 were corrected,
mostly toward smaller orebodies. The USGS grade and tonnage models' medians put limestone's typical
deposit at 16 Mt where matter had 1,000, the platinum reef at 35 Mt (500) with a third of the platinum,
lode tin at 0.24 Mt (5) and silica sand at 15 Mt (100). Platinum came out three and a half times
dearer to make. Tin came out a third cheaper, because lode tin's grade went up. Zinc in sea water fell
fourteenfold (0.0049 to 0.00036 mg/l) and ruthenium in the crust elevenfold. The undersea cable's
kilometre is 1866's, 850 kg where it was 2,100. The turbine station is 1915's, 11 per cent from heat
where it was 22. Gold was first worked in 4600 BC (Varna), not 6000. Ten inventions' years moved by a
year to three, each to its first practical use as the witness gives it.

## What a row says now

Each row of `elements.csv`, `compounds.csv`, `minerals.csv`, `potentials.csv`, `history.csv`,
`prices.csv`, `deposits.toml`, `inventions.toml` and `materials.toml` carries a read mark: the last
column `read` in a CSV, the field `read` in a TOML entry. The first word is the finding:

- `~` alone: not read. The row is as it was written, from memory.
- `confirmed`: every property read agreed with a witness within the tolerance the reader set for it.
- `corrected`: a property disagreed and was changed to the witness's value; the old value is kept in
  the row's note, a comment on its line, or `was=`.
- `held`: a correction read and seen again, but not applied because a test breaks with it; `value=`
  gives the reading. It counts as corrected.
- `source-wrong`: matter's value disagreed with a witness, and a second witness showed that witness
  wrong; matter's value stands.
- `unchecked`: read for, and not found in any open source.

Then fields, each `name=value`: `of=` the properties read, `by=` the witnesses' codes (each listed on
the file's head), `fixed=` the properties corrected, `wrong=P:W/V` the witness `W` shown wrong on
property `P` by `V`, `notfound=` the properties read for and not found, `was=` and `value=` as above.
`on=` gives a date when it is not the head's.

So `~` means two things that should not be confused. In a row's source code (`C~`, `~ 1 MW`) it means
the number was written as an estimate. As a read mark it means nobody has opened a source for the row.
A row can be `confirmed` and still carry `~` in its source code, because the estimate was found right.

Each head ends with a line of counts in a fixed form, `# read 2026-12-11: confirmed N, corrected N,
source-wrong N, unchecked N, unread N`, and `tests/invariants.rs` asks every row for a known mark and
every head for counts that match its rows.

| file | rows | confirmed | corrected | source-wrong | unchecked | unread |
|---|---|---|---|---|---|---|
| elements.csv | 92 | 27 | 8 | 5 | 0 | 52 |
| compounds.csv | 317 | 41 | 4 | 1 | 4 | 267 |
| minerals.csv | 232 | 30 | 6 (one held, applied 14 December) | 4 | 1 | 191 |
| potentials.csv | 66 | 0 | 0 | 0 | 0 | 66 |
| history.csv | 73 | 4 | 1 | 0 | 1 | 67 |
| prices.csv | 5 | 0 | 0 | 4 | 0 | 1 |
| deposits.toml | 64 | 1 | 12 (one held, applied 14 December) | 0 | 7 | 44 |
| inventions.toml | 216 | 12 | 14 | 0 | 14 | 176 |
| materials.toml | 71 | 7 | 9 | 1 | 8 | 46 |
| all | 1,136 | 122 | 54 | 15 | 35 | 910 |

These differ from the check's own tally in three places, each on purpose. Lead's annealed strength
was corrected through the materials table's lead (18 to 14 MPa), but the number lives on lead's line
in `elements.csv`, so that row is marked corrected there (elements 27 and 8, where the check counted 28
and 7). Titanomagnetite was not drawn, but the vanadium of the titaniferous magnetite deposit could
only be corrected through it, its one user (minerals 6 corrected, not 5). The natural gas field's
helium was a median the reader computed from a USGS data release that could not be opened again, so
it is marked unchecked, not corrected (deposits 12 and 7, not 13 and 6).

## The hit rate

Rows, by file, with the random and leaned-on halves apart. "Stands" counts confirmed and source-wrong
together: matter's value was right.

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

These are the check's verdicts as drawn (the three differences above are not in them). The random
half's shares, with Clopper and Pearson's exact 95 per cent interval:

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

The single checks (a property of a row), where the reader said whether the witness agreed within 1
and within 5 per cent:

| file | half | checks | within 1 % | within 5 % |
|---|---|---|---|---|
| compounds.csv | random | 56 | 0.84 | 0.93 |
| compounds.csv | leaned-on | 60 | 0.93 | 0.97 |
| deposits.toml | random | 22 | 0.00 | 0.09 |
| deposits.toml | leaned-on | 8 | 0.00 | 0.12 |
| elements.csv | random | 174 | 0.76 | 0.93 |
| elements.csv | leaned-on | 188 | 0.73 | 0.91 |
| history.csv | random | 11 | 0.55 | 0.82 |
| history.csv | leaned-on | 5 | 0.00 | 0.40 |
| inventions.toml | random | 34 | 0.18 | 0.21 |
| inventions.toml | leaned-on | 41 | 0.29 | 0.44 |
| materials.toml | random | 52 | 0.37 | 0.56 |
| materials.toml | leaned-on | 34 | 0.35 | 0.65 |
| minerals.csv | random | 59 | 0.32 | 0.92 |
| minerals.csv | leaned-on | 55 | 0.36 | 0.89 |
| prices.csv | random | 3 | 0.00 | 0.33 |
| prices.csv | leaned-on | 9 | 0.00 | 0.56 |
| all | random | 411 | 0.56 | 0.77 |
| all | leaned-on | 400 | 0.59 | 0.81 |

Minerals agree within 5 per cent far more often than within 1 because their compositions are ideal
formulas, which a real mineral's analysis is near but never equal to.

By the row's source code: each row is counted once under each of its codes that sourced a property
read, with its worst finding on those properties (confirmed / corrected / source-wrong / unchecked).
A code with `~` is that source written roughly. The inventions' hours are all estimates marked `~`,
and none was found in an open source.

| file | code | random | leaned-on |
|---|---|---|---|
| compounds.csv | N | 17 / 3 / 0 / 0 | 22 / 1 / 1 / 0 |
| compounds.csv | N~ | 2 / 0 / 0 / 1 | 1 / 0 / 0 / 0 |
| compounds.csv | R | 2 / 0 / 0 / 0 | - |
| deposits.toml | G | 0 / 6 / 0 / 0 | 0 / 1 / 0 / 1 |
| deposits.toml | G~ | 0 / 3 / 0 / 1 | 1 / 3 / 0 / 4 |
| elements.csv | A | - | 2 / 0 / 0 / 0 |
| elements.csv | C | 16 / 1 / 2 / 0 | 13 / 3 / 4 / 0 |
| elements.csv | C~ | 1 / 0 / 0 / 0 | - |
| elements.csv | K~ | - | 0 / 1 / 0 / 0 |
| elements.csv | M | 2 / 0 / 0 / 1 | 2 / 0 / 0 / 1 |
| elements.csv | M~ | 1 / 0 / 0 / 0 | 2 / 0 / 0 / 0 |
| elements.csv | S | 5 / 0 / 0 / 0 | 7 / 1 / 0 / 0 |
| elements.csv | U | 1 / 1 / 0 / 1 | 0 / 0 / 0 / 1 |
| history.csv | Y | 3 / 0 / 0 / 1 | 1 / 1 / 0 / 0 |
| inventions.toml | A | 0 / 1 / 0 / 0 | 2 / 0 / 0 / 0 |
| inventions.toml | M | 2 / 1 / 0 / 3 | 2 / 0 / 0 / 4 |
| inventions.toml | Y | 6 / 6 / 0 / 0 | 4 / 3 / 0 / 0 |
| inventions.toml | ~ | 1 / 2 / 0 / 4 | 5 / 1 / 0 / 4 |
| inventions.toml | ~ (hours) | 0 / 0 / 0 / 20 | 0 / 0 / 0 / 20 |
| materials.toml | (none) | - | 1 / 0 / 0 / 0 |
| materials.toml | B | 1 / 0 / 0 / 0 | 1 / 0 / 0 / 0 |
| materials.toml | E | 1 / 0 / 0 / 0 | 4 / 1 / 0 / 0 |
| materials.toml | G | 0 / 3 / 0 / 0 | - |
| materials.toml | H | 2 / 4 / 0 / 0 | 2 / 0 / 1 / 0 |
| materials.toml | P | 0 / 1 / 0 / 0 | - |
| materials.toml | Q | 1 / 0 / 0 / 0 | - |
| materials.toml | T | 1 / 0 / 0 / 0 | 1 / 0 / 0 / 0 |
| minerals.csv | C | 1 / 0 / 0 / 0 | 7 / 0 / 0 / 0 |
| minerals.csv | H | 12 / 2 / 2 / 1 | 9 / 0 / 1 / 0 |
| minerals.csv | H~ | 0 / 0 / 1 / 0 | - |
| minerals.csv | P | 1 / 0 / 0 / 0 | 2 / 1 / 0 / 0 |
| minerals.csv | T | 1 / 0 / 0 / 0 | 1 / 2 / 0 / 0 |
| prices.csv | P1750 | 1 / 0 / 0 / 0 | 3 / 0 / 0 / 0 |
| prices.csv | P1900 | 0 / 0 / 1 / 0 | 0 / 0 / 3 / 0 |

The 15 source-wrong rows are worth a line, because twelve of them are the faults of two witnesses.
Wikidata is wrong in eight: the boiling or melting points of aluminium, silver, silicon, arsenic and
actinium, the density of rutile and sassolite, and stibnite's hardness. Data Series 140 is wrong in
four, all through one cell, pig iron in 1900. That cell takes 1900's price of 19 dollars a long ton as
a short ton's, so every price of 1900 measured against iron was 12 per cent off in the check's
arithmetic. Mineral Resources of the United States for 1900 (p. 14) gives the long ton, and
`history.csv`'s head now cites it for pig iron. The other three: eudialyte's formula on its Handbook
of Mineralogy sheet against the IMA list, tin dioxide's entropy in the NBS tables against Bulletin
2131, and aluminium's strength on Wikipedia against an NBS paper.

## Held, and then applied

Two corrections were read, seen again, and at first not applied, because a test broke with them:

- Lignite's hydrogen: 0.86 atoms to a carbon in The Data of Geochemistry (USGS Bulletin 770, 1924),
  where matter had 1.0.
- The coal-measure ironstone's siderite: 0.69 of the ore for 30 per cent iron, where matter had 0.55.

With either one, the linear programme for a metre of 30 m viaduct at 1750 (`tests/principles.rs`,
the books test) still reported optimal, but its prices failed the books. With lignite's hydrogen it
reported 4.9e16 hours, against the recursion's 81. With the ironstone it reported 73.9 hours with 36
negative prices, where there should be none. The physics did not make the viaduct a hundred trillion
times dearer: the solver lost its way on this menu.

On 14 December the solver was mended (`docs/designs/matter-solver.md`): it now calls an answer optimal
only when the answer passes a check against the problem, and asks its second simplex when the first
fails. Both readings are applied, their marks read `corrected`, and the programme gives 75.43 hours
with no price below nought (`tests/lp.rs`).

## What moved

Before and after prints of `menu`, `core_bridge`, `core_card`, `ages` and `history -- run`, at the
same commit of the code:

- `menu` and `core_bridge`: nothing moved.
- `core_card`: a 67 m rock cutting, 9.99 to 10.00 hand-months a metre.
- `ages`, the hours a kg of the first step to make each element (and the steps after):
  - Platinum: 14,410 to 49,710, from the reef's platinum cut to 0.29 of what it was.
  - Gold: 69,700 to 55,960, from the epithermal deposit's richer gold. Its first year is -4600.
  - Tin: 3.88 to 2.41, from lode tin's grade 1.6 times higher. Against iron's hours, tin falls from
    41 to 25 (history's 1750 price says 4) and, with electricity, from 11.0 to 7.0 (1900's says 35).
  - Selenium: 521 to 747, from chalcopyrite's selenium cut by a third.
  - Vanadium: 1.99 to 3.36, from titanomagnetite's vanadium nearly halved.
  - Rubidium: 115 to 165, and caesium 34.8 to 36.4, from the pegmatite's corrected mix (its
    lepidolite cut to 0.7 of what it was).
  - Palladium: 3,880 to 4,150, from the reef.
  - Sodium: 3.96 to 3.30, and potassium 1.69 to 1.51, both by the condensers. Sylvite's and
    cryolite's hardness were corrected (2.25 to 2, 2.75 to 2.5); this was not traced further.
  - Tellurium: by chemistry 1,270 to 1,019. Beryllium: by electricity 34.3 to 33.8. Neither was
    traced.
  - The share of the 56 metals and metalloids: 0.777 to 0.776.
  - Among the ablations: potassium without electricity is x5.1 dearer (was x5.7); without flotation
    beryllium is x14.9 (x15.2), rubidium x4.5 (x4.3) and caesium x4.8 (x4.6).
- `history -- run`, the island from 1750 to 2050:
  - The balance's worst shortfall: 6.3e-3 to 3.6e-3.
  - The solver's rounds a decade: up to 15 either way (2000: 47 to 62, 2050: 42 to 28).
  - Energy a head: by 0.1 GJ at most (1770 18.9 to 18.8).
  - Water's share of energy in 1950: 0.76 to 0.75; nuclear's in 2010: 0.85 to 0.86.
  - Materials built in, kg a head: aluminium 1910 2.03 to 2.14 and 1950 2.89 to 3.04; glass 1910
    0.29 to 0.06 and 1890 0.02 to 0.00. The glass was not traced to one correction: glass's breaking
    strength (45 to 41 MPa) and brick's density (1,800 to 2,000) are both near it.
  - The mines at work: 1 to 7 fewer sites in most decades after 1890 (1990: 68 to 61), one more in
    1970.
  - The rulers beside the run: steel used in the United States in 1900, 9.16 to 9.18 kg a head;
    aluminium in 1950, 2.76 to 2.89. Every other ruler moved by under 1 per cent.
  - The run took 19.6 s, against 24.4 s before, on one machine (wall clock, so noisy).

`tests/bench.rs` pins one trace of the old market rule on `s1-4types`. Chalcopyrite's selenium moved
it in the sixth figure, and it is pinned again with a comment saying why.

## What is left

- **The 910 unread rows.** All of `potentials.csv` is unread. Compounds have most of the rest, and
  their 84 to 93 per cent agreement says they are the cheapest to confirm.
- **The two held corrections**: applied on 14 December, once the solver was mended.
- **The platinum reef's palladium.** With platinum corrected to 1.9 g/t, palladium falls to 0.27
  where the witness gives 1.48. The row has no mineral that carries palladium without platinum
  (braggite is two platinum to one palladium), so a palladium mineral would have to be added.
- **The natural gas field's helium**, unchecked until its data release can be opened again.
- **The materials whose readers flagged more than they corrected:** steel's yield against its
  strength, reinforced concrete's tension, wrought iron at 190 MPa, and the titanium alloy's
  conductivity.
- **The turbine station's share.** The check worked out the station's capital a MJ, at the row's old
  figures, as about 2.5e-11, against the 1.3e-14 it carried. The row now carries 2.2e-14, scaled only
  for the corrected load. That is a fault of arithmetic, older than the check and not a reading, so
  it is left for the inventions' next pass.
- **The inventions' hours.** None of the 40 drawn was found in an open source, and they stay estimates.
