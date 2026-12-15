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

## What the route asks that is not checked by code

(Written after the first run, below.)
