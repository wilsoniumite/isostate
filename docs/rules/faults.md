# Faults and the labour report: a watcher in the sweep

Added on 15 December 2026. `sweep --faults` turns on a watcher (`src/faults.rs`) that reads every run of the
sweep as it goes and lists what is wrong with it by rules written down here: money that drifts or a purse
below nought, mass made from nothing, a town's output or price falling tenfold in a year, a good wanted and
not on offer for five years, and prices apart by more than carriage. Beside the faults it writes a labour
report: who is paid what share of income, how much of each class of work machines do, where the hands are,
and what a machine costs against a wage.

It is not a rule. It has no field in `Params`, nothing in a run reads it, and without the flag the sweep
writes the same bytes it wrote before (the times aside). With the flag every file the sweep wrote before is
the same too, but for a section added at the end of `summary.txt`, and two files are new: `faults.csv` and
`labour.csv`. Its name is "faults" because `tests/checks.rs` already has "checks": those are the guards that
stop a run, and these are findings that do not.

```bash
isostate-core sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 --faults --out DIR --quiet
```

The route to matter as the game's core asks for both at the move (`docs/designs/matter-route.md`, "At the
move"): the labour report beside main on the same seeds, and the list of faults checked by code. It was
built first and run first on the game as it is, so that a fault a new world shows can be told from one the
game has always had.

## What counts as a fault

Every bound, floor and column below was written and committed before the watcher first read a run of the
game's content. After a run, a bound may change only to mend a rule that read the wrong thing, and then the
change is listed here with the run that showed it; never to make the game's count smaller.

Each fault found is one row of `faults.csv`. A row is one fault in one place in one year (a purse in a town,
a good in a town, a pair of towns and a good, a method), so a fault that lasts ten years is ten rows, but a
purse below nought for six months of one year is one row, with the deepest month's value. A good wanted and
not on offer is the exception: it is one row for each spell of five years or more, at its first year, with
the spell's length.

*Changed after the first run, 15 December 2026, in how the rows are written and in nothing they count:* the
prices apart are written one row for each spell too (a pair of towns and a good apart in years running), at
its first year, with the worst year's gap over the carriage, and every row says the years it covers (a
column, `years`). One island to 1850 had 35,146 rows of prices apart, a file of some hundreds of megabytes
for the gate's sixteen runs to 2050. The count of fault-years, the count the rule above defines, is kept
and reported beside the rows; no bound moved.

### 1. Money

- **The month's drift** (`money_drift`). Each month, the island's money against what it started with, what
  was issued and what the hand made or unmade, as a share of the money stock: `|money_now - (money_start +
  issued + hand)| / money_now`, the very number `sim::check_money` stops a run on at 1e-6. The run's largest
  is kept and always reported. A fault is a drift above **1e-9**: a thousand times under the stop, and a
  thousand times over the rounding of a sum of some thousands of purses in double precision. The stop at
  1e-6 stays as it is.
- **A purse below nought at a month's end** (`purse`). The purses `econ::money_total` counts, at the end of
  each month: each town's households, each town's merchants, the common fund, the treasury, each railway or
  canal project's cash, and each town's hauliers' till. A fault is a purse below nought by more than 1e-9 of
  the island's money (less is rounding). The households' purse is one a town and not one a class: pay by
  class is reckoned and not paid ([pay.md](pay.md)), so there is no class's purse to read. Three purses may
  borrow under the rules, and are not read:
  - **the works**: a works runs on in debt until it owes more than six months of its costs or four tenths
    of its plant, and only then is closed as insolvent (`firms.rs`, the line `let insolvent = st.f_cash[fid]
    < -(6.0 * st.f_cost_m[fid]).max(0.4 * capval) - 1.0`; and a young works in debt is backed by its family,
    [works.md](works.md));
  - **the landlords**: "Landlords can go below nothing. In a bad year the rent of marginal land is negative
    and the gentry of a poor district pay the wage bill from their purse" ([harvest.md](harvest.md), "What
    worries me"; [accounts.md](accounts.md), "What does not balance");
  - **the families**: "With families the same falls on the family that owns the land" (the same line of
    [harvest.md](harvest.md)).
- **The books' three balances** (`books`). The books ([accounts.md](accounts.md)) keep each year's worst
  town and good (`balance_goods`, a share of what passed through), the worst month's incomes paid against
  received (`balance_income`) and income against spending (`balance_spending`). The run's worst of each is
  kept and always reported. A fault is a year in which any is above **1e-9**, the bound `tests/accounts.rs`
  holds them to.

### 2. Mass

Mass is read in the tonnes a unit of each good weighs (`unit_t`, [units.md](../designs/units.md)). A good
with no mass (`no_mass`: services, building work, gas, electricity and care) is no material: its unit is
work or energy. So a method is read when its output has a mass, and its materials are those of its inputs
that have one. A method with no material input (the services' first method) is not read.

- **At the card** (`mass_card`). For every method of the content as played, the mass of its output a run
  (each output's yield times its mass) against the mass of its materials a run, at three points:
  - **at the card**: its inputs as written;
  - **as a new works of the usual size and skill uses them**: the inputs times 1.1 over A0^0.35
    (`econ::firm_coefficients` at K = K0, with the skill at the method's own A0);
  - **fully learnt**: the inputs times 1.1 over the cap^0.35, the cap being the learning cap
    (`longrun::learn_cap`, 4 in the game, where a works uses 0.68 of the card's inputs).
  A fault is an output heavier than its materials by more than **2 per cent**, since `unit_t` carries three
  figures. It is one row for each method and point, with the output's mass over the materials' as its
  value. Materials heavier than the output are waste (slag, ash, water driven off, the bark), and no fault.
  (A works in a crowd of its kind, or in a city after 1900, may use less again, since agglomeration and the
  city's scale lift its skill past the cap: the run's check below sees that.)

  **Excepted, as taking mass from air or water**, by name and why:
  - `brewhouse` and `steam_brewery`: beer is nine parts in ten water, drawn from the well and not on the
    card;
  - `nitrogen_works`: the nitrogen of fertiliser is taken from the air (the Haber process), and the
    hydrogen from water or coal; the card lists only its coal.
- **In the run** (`mass_run`). Each year, for each method that worked: the mass it made (the books' runs of
  the method, `METHOD_FIELDS`' `out`, times its output's mass a run) against the mass of the materials its
  works used (the books' uses by town, method and good, `used`, times each good's mass), over every town.
  The excepted methods are excepted here too. The run's worst method-year is kept and always reported. A
  fault is a method-year whose output is heavier than its materials by more than 2 per cent; one row each.

### 3. A tenfold fall

Per town and good, from the books' year (`GOODS_FIELDS`):

- **Output** (`fall_output`): a year's `made` under a tenth of the year before's, where the year before's
  was at least 1 per cent of the island's make of the good that year, and at least 12 units (a unit a
  month).
- **Price** (`fall_price`): a year's mean price (`price`, the mean of the twelve month-end prices) under a
  tenth of the year before's, where the town made or bought the good in both years. What a town bought is
  the books' buyers' lines added up: households, landlords, families, works' materials and fuel, the land,
  building and projects.
- **Excepted:** a town's first year (the year before a town was founded, and its founding year, are not set
  against the next), and a good's first year of make on the island (the year before its first make is not
  set against the next). A town that has gone is not read.

The value is the year's figure over the year before's, the bound 0.1.

### 4. Wanted, and not on offer, for five years (`wanted`)

Per town and good: five years running or more in which the town's buyers asked for the good (the books'
`asked`, everything buyers asked for, at least **12 units a year**, a unit a month) and bought none (the
buyers' lines above add up to no more than a billionth of what was asked), while the good could be had:
some method that makes it is known on the island (known from the start, found, or come by sea:
`tech::parent_known`), or some square of the town's district could yield it (a land sector makes it, and
some cell whose market is the town has that sector's field above nought: `land::sector_fields`). One row
for each spell, at its first year; its value is the spell's length in years, the bound 5. A spell still
running when the run ends is counted with the years it has.

### 5. Prices apart by more than carriage (`apart`)

Per good that can be traded (not `traded = false`), and for each pair of towns between which the trade
carried anything that year:

- the year's mean price in the dearer town, less the cheaper town's, is above the cost of carrying a unit
  of the good from the cheaper to the dearer by more than **a tenth** of that cost;
- while the cheaper town held stock of the good at the end of every month of the year (the books' months
  of the last complete year, `MONTH_FIELDS`' `stock`, above nought).

The carriage is the one the core's trade reads, never a new estimate. Each month `econ::step_month` sets
the cost of carrying a unit of good g from town i to town j as `freight_at(i) * weight[g] * town_cost[i,
j] + handling * price[i, g]`, and the books keep what each flow paid of it (`Flow::carting`), with its
quantity and its value at the sender's price. So for a pair the watcher takes the carriage of a unit of
weight over the path, `freight_at(i) * town_cost[i, j]`, from the year's flows from i to j as the books
have them: what they paid in carriage less the handling on their value, over their quantity times each
good's weight. The carriage of a unit of g is then that times g's weight, plus the handling on the cheaper
town's mean price. Where nothing went from the cheaper town to the dearer that year, the flows the other
way are read instead. The value is the gap over the carriage, the bound 1.1.

The trade between towns moves a share of the cheaper town's stock each month, and no more than `trade_cap`
of it; so a gap held open while the cheaper town has stock all year is the trade failing to close it.

### 6. The labour report (`labour.csv`)

A row for each run and each tenth year from the first (1750, 1760 and so on to 2050; 1900, 1970 and 2050
among them), and the run's last year. Where the core does not count a figure the watcher reads it from the
state, and says so here.

- **`share_work`**: work's share of the island's income, the books' `share_work` ([accounts.md](accounts.md)).
- **`machines_CLASS`**, for each class of task (`haul`, `tend`, `clerk`, `judge`, `presence`): the part of
  the class's hours that machines in place did, over the island, weighted by hours: the works' `held` over
  their `work`, the land's (every sector) and the carting's added in (the lorries hold the carting's
  hauling, `cart_held`, of `cart_work` hours at the carters' share of hauling), from the tasks' record of
  the year (`TasksYear`, [tasks.md](tasks.md)). Empty where a class had no work.
- **The hands**, each the mean of the year's twelve months, read from the state month by month after each
  month (the books keep some of these and not others, so all are read from one place, and their sum is the
  island's employment, `month_stats.employment`):
  - `hands_land`: on the farms, the pastures and in the woods (the land sectors that do not dig);
  - `hands_pits`: in the quarries, clay pits, iron mines and collieries, without the sinkers;
  - `hands_works`: in the works, but for the services';
  - `hands_services`: in the works whose output is services or care (the methods `services`, `emporium`,
    `offices` and `care_homes` in the game's content);
  - `hands_carting`: the carters;
  - `hands_ways`: the sinkers of new workings (`mines::crew`), the canals' navvies and the roads' menders;
  - `hands_state`: the teachers and the university's staff;
  - `hands_all`: the island's employment, all of the above.
- **Pay by class** (from 1900; nothing is reckoned before): for each of hauling, tending, clerking and
  judging, `pay_hands_CLASS` (the hands), `pay_CLASS` (pay over the mean) and `pay_real_CLASS` (real pay,
  on the linked measure, [measures.md](measures.md)), the year's means of the series of [pay.md](pay.md),
  read at the run's end, since the reckoning writes every year's figures again at each year's end.
- **`cost_USE`**, for each machine for tasks: a unit's cost over the town's wage at the year's end
  (`TasksState::cost` over the wage), the median over the towns where it is known. The state keeps it only
  for the month; the watcher reads December's.
- **`real_wage_linked`**: the year's mean of the linked real wage (1750 = 1, [measures.md](measures.md)).

## What it writes

- **`faults.csv`**: a row for each fault found: `setting`, `seed`, `start`, `kind`, `year` (empty for the
  card; a spell's first year), `town` (for `apart`, the cheaper town to the dearer), `what` (the good, the
  method, the purse), `value`, `bound`, and `years`, the years the row covers (1 but for a spell).
- **`labour.csv`**: `setting`, `seed`, `start`, `year`, then the columns of section 6.
- **"Faults and labour"**, at the end of `summary.txt` (and printed): by setting, the count of each kind (rows,
  and the years they cover) and the runs with any; the worst case of each kind (run, year, town, what, its value against the bound); the
  labour report's table in 1900, 1970 and 2050, the median across runs; each machine's cost a unit in 1950
  and 2000; and with `--compare`, the compared sweep's counts beside, where it has a `faults.csv`.

With the books off (`accounts.enabled = false`), the faults that read them (the books' balances, mass in
the run, the falls, the wanted, the prices apart, work's share) say "not read: the books are off".

## Measured on the game

The game as it stood on 15 December 2026, the gate's eight areas, both starts, to 2050:

```bash
isostate-core sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 \
    --standing --faults --quiet --out DIR
```

**It only reads.** Set beside the same sweep without the flag, "of the 4850 facts both have, the seconds
aside, 0 differ" on the settled island, and 0 of 4857 from landfall. **What it costs:** the runs' own
processor time, summed, was 2,356 s without the watcher and 2,421 s with it, the two sweeps run one after
the other on one binary: 1.03 times (1.00 on the settled island, 1.05 from landfall). The first build of it
took 1.16 times, nearly all of it in looking for land that could yield a good nobody sells, cell by cell for
each town and good; it now finds what each town's district could yield in one pass over the cells a year.

### The count of each kind

Each start is eight runs of 301 years. "Rows" are the rows of `faults.csv`; "years" the years they cover
(a good wanted, or prices apart, is a row for each spell).

| kind | settled: rows | years | runs with any | landfall: rows | years | runs with any |
|---|---|---|---|---|---|---|
| `money_drift` | 0 | 0 | 0 of 8 | 0 | 0 | 0 of 8 |
| `purse` | 7,157 | 7,157 | 8 | 11,134 | 11,134 | 8 |
| `books` | 4 | 4 | 4 | 3 | 3 | 3 |
| `mass_card` | 32 a run | | 8 | 32 a run | | 8 |
| `mass_run` | 12,290 | 12,290 | 8 | 14,398 | 14,398 | 8 |
| `fall_output` | 1,638 | 1,638 | 8 | 1,067 | 1,067 | 8 |
| `fall_price` | 4 | 4 | 4 | 9 | 9 | 5 |
| `wanted` | 75 | 716 | 7 | 58 | 525 | 7 |
| `apart` | 213,535 | 2,200,770 | 8 | 235,372 | 2,395,379 | 8 |

### The worst of each, and the likely cause

- **Money** holds. The largest drift of any month in any run is 7.7e-14 of the money on the settled island
  and 1.0e-13 from landfall, four orders under the bound.
- **Purses.** Every purse found below nought is a town's **merchants'**: no household, fund, treasury,
  project or hauliers' till goes below nought in any month of any run. They are few before 1900 on the
  settled island (185 to 319 town-years in each half-century) and many after (2,417 in 1950 to 1999, 3,059
  in 2000 to 2049); from landfall they rise all through. The deepest is Sandham's merchants on area 11 in
  2050, 112 million below nought, about a fifth of the island's money (3.5 million on area 39 from landfall,
  a sixth). This is the merchants' debt [prices.md](prices.md) measured to 1900 ("Goods that spoil"): towns
  that make few services, bring them in and lose on them as they spoil; after 1900 services are most of what
  is bought, and the debt grows with them.
- **The books** balance but for seven years: the worst town and good's balance passes 1e-9 in four years
  on the settled island and three from landfall, at most 3.5e-8 (charcoal at Wrenstow, area 11, 2028).
  [accounts.md](accounts.md) measured its balances to 1900 under 1e-9; these are small, single years, most
  after 1900, and look like rounding on towns and goods grown large, but were not traced.
- **Mass at the card.** Fourteen of the content's methods make more mass than their materials at one point
  or more, the same 32 method-points in every run (output's mass over the materials'):

  | method | at the card | a new works | fully learnt |
  |---|---|---|---|
  | `paper_mill` | 8.34 | 7.58 | 12.31 |
  | `machine_paper` | 4.77 | 3.62 | 7.04 |
  | `steel_rolling` | 3.73 | 2.83 | 5.50 |
  | `ammonia_soda` | 2.40 | 2.18 | 3.54 |
  | `engineering_works` | 1.91 | 1.73 | 2.81 |
  | `tool_factory` | 1.82 | 1.66 | 2.69 |
  | `electrical_works` | 1.28 | 1.17 | 1.90 |
  | `edge_tool_works` | 1.22 | 1.06 | 1.80 |
  | `rolling_mill` | 1.19 | | 1.75 |
  | `forge_rails` | 1.04 | | 1.54 |
  | `bessemer` | | | 1.28 |
  | `smithy` | | | 1.08 |
  | `machine_shop` | | | 1.04 |
  | `cement_works` | | | 1.03 |

  Two causes. Some cards leave out a material: paper from a fifth of a unit of cloth and no pulp, soda ash
  from lime with no salt, a rail weighing more than the iron it is rolled from. And every works' materials
  fall with its skill (`firm_coefficients`), so a card that balances when new makes mass from nothing when
  learnt, the finding `docs/designs/matter-compile.md` names. The cards are written in units of value, not
  of mass; this is what it costs when mass is read.
- **Mass in the run** is the same faults seen in the books: 12,290 method-years on the settled island and
  14,398 from landfall, most in the rolling mill, the paper machine, the Bessemer works and the tool
  factory, the worst the paper machine at 9.3 times (area 5, 2009) and 9.6 from landfall. No method that
  balances at its card makes mass in a run.
- **A tenfold fall in make**, 1,638 town-goods on the settled island and 1,067 from landfall, two in five
  of them to nothing at all (657 and 382). Town gas leads (551 and 210), then bricks, lumber, iron ore, rails
  and charcoal; most fall between 1800 and 1900. Gas is made where it is burnt and not carried, so when a
  town's one gasworks closes its make goes with it; the rest look like the same lumpiness, a town's one or
  two works of a kind closing in a year. Not traced works by works.
- **A tenfold fall in price** is rare: 4 and 9, electricity, town gas and once building work, the goods not
  carried between towns, most likely when a town's first works of the kind opens under a price that had
  nothing to hold it down (the worst, gas at Hartthorpe from landfall in 1827, to 0.04 of the year before).
- **Wanted and not on offer** is electricity, nearly every time (75 of 75 spells on the settled island, 49 of
  58 from landfall; care 5 and oil 4 the rest). Electricity is not carried between towns, so a town with no
  power station of its own asks for it year after year and goes without, while other towns make it: spells
  of 9.5 years on the mean, the longest 30 (Garsea, area 3, from 1995).
- **Prices apart by more than carriage** is the commonest fault by far: on the mean, some 910 pairs of towns
  and goods in a year on the settled island and 990 from landfall. Half the spells are two years or less, a tenth 22 or more; a spell's
  worst year has the gap at 2.2 times the carriage on the median spell (2.4 from landfall) and 13 times at
  the ninetieth (17). The worst is rails from Thornside to Kenrigg, area 39, 1876, at 2,821 times, and from
  landfall lumber from Leaheath to Longwick at 8,262 times, apart for 116 years. The trade between towns
  moves each month a share of the cheaper town's stock in proportion to the gap (`trade_k`, 0.6) and never
  more than three tenths of it (`trade_cap`), so where the stock is small beside what the dearer town
  wants, the gap stays open for years, though the cheaper town has stock all year. That is how the
  trade is written, read by a rule that asks it to clear.

The faults by kind and decade, and the labour report's hands and machines, were drawn as pictures, which
are not kept in the repository.

### The labour report

The median of the eight areas (`labour.csv` has every run and decade):

| | settled 1900 | 1970 | 2050 | landfall 1900 | 1970 | 2050 |
|---|---|---|---|---|---|---|
| work's share of income | 0.660 | 0.702 | 0.694 | 0.617 | 0.630 | 0.651 |
| machines' share of hauling | 0 | 0.412 | 0.682 | 0 | 0.611 | 0.695 |
| of tending | 0 | 0.0003 | 0.091 | 0 | 0.079 | 0.116 |
| of clerking | 0 | 0.265 | 0.748 | 0 | 0.280 | 0.792 |
| of judging | 0 | 0 | 0.394 | 0 | 0 | 0.413 |
| hands on the land | 52,247 | 48,361 | 23,591 | 85,084 | 134,994 | 88,936 |
| in the pits | 28,169 | 37,204 | 26,376 | 40,966 | 113,988 | 88,848 |
| in the works | 54,067 | 91,065 | 59,565 | 67,285 | 245,936 | 145,422 |
| in services and care | 59,443 | 167,458 | 124,181 | 79,123 | 421,968 | 326,314 |
| carting | 12,806 | 13,929 | 5,114 | 13,409 | 24,522 | 12,317 |
| building the ways | 40 | 0 | 0 | 48 | 40 | 20 |
| the state's | 0 | 12,044 | 8,332 | 0 | 33,576 | 21,670 |
| all hands | 204,286 | 380,143 | 246,594 | 292,078 | 999,487 | 688,064 |
| hauling's pay over the mean | 1 | 0.615 | 0.966 | 1 | 0.583 | 1.042 |
| tending's | 1 | 1.077 | 1.153 | 1 | 1.027 | 1.166 |
| clerking's | 1 | 1.104 | 0.638 | 1 | 1.162 | 0.612 |
| judging's | 1 | 1.094 | 0.717 | 1 | 1.135 | 0.698 |
| the real wage, linked (1750 = 1) | 5.79 | 15.3 | 20.6 | 2.91 | 7.87 | 10.1 |

(The medians of each row are taken on their own, so the groups of hands need not add up to the median of
all hands. The reckoning of pay begins in 1900, where every class is at the mean by its rule.) Machines
take hauling first, from 1910, and clerking with it; tending little (a tenth by 2050), and judging not at
all until the 2020s, when it goes to two fifths by 2050. Hands in services and care are the
largest group from about 1900 and half of all hands by 2050; the land's fall from a quarter to a tenth on
the settled island. Building the ways counts the mines' sinkers, the canals' navvies and the roads'
menders: the railways' navvies are paid wages from the projects but are not among the hands the island
counts at work (`month_stats.employment`; `count_navvies` counts the canals'), so the group is nearly
empty after the canals.

Each machine's cost a unit over the wage, the median over the towns and then over the areas:

| machine | settled 1950 | 2000 | landfall 1950 | 2000 |
|---|---|---|---|---|
| electric drive | 0.134 | 0.067 | 0.138 | 0.050 |
| tractor | 0.307 | 0.105 | 0.188 | 0.081 |
| cutter | 0.483 | 0.161 | 0.433 | 0.107 |
| combine | 0.126 | 0.031 | 0.140 | 0.028 |
| office machines | 0.082 | 0.074 | 0.084 | 0.065 |
| office computing | | 0.031 | | 0.017 |
| lorry | 0.263 | 0.052 | 0.054 | 0.016 |

(The hoist, models, the moving line, the automatic machine, the robot and the lights-out line have no
value in either year: the state keeps a cost only for a machine found on the island and allowed by its
switch, and these were not, in December of 1950 or 2000.)

## What the route asks that is not checked by code

- **The labour report is beside main, not set against it.** The route asks for the report "beside main, on
  the same seeds"; the watcher writes each sweep's own, and `--compare` sets only the counts of faults
  beside an earlier sweep's. Setting two `labour.csv` side by side is left to the reader of the verdict.
- **"Each machine's cost a unit"** is read as its cost over the town's wage in December, the state's own
  figure for the month; the year's mean is not kept anywhere.
- **Mass at the land.** The farms, pastures, woods and pits make goods from the land, which has no mass in
  the books, so no mass is checked there; nor in the goods that spoil, which leave the island's mass
  without a trace.
- **Hands by class are reckoned, not paid**, so there is no purse of a class to check below nought, and the
  pay by class is the reckoning's ([pay.md](pay.md)).
