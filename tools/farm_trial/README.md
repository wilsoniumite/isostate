# The market for a bigger harvest

[Findings](../../docs/probes/farm-trial.md) · [Plan and follow-up](plan.md) · [Tables](results/)

Run the game with an alternative rule for household food orders. The
[patch](core.patch) adds a field to the simulation state and two calls
in the monthly economy in a disposable copy. The trial uses the game's
own farmers, content, six families, towns, hiring, trade, accounts and
calendar. There is no new game setting or save format.

## Reproduce

The measurements use the game code and content at `aca89ca3`, also used
in the first agent trial. The trial reads both the code and the data of
the checkout it runs in. To reproduce the recorded comparison from a
later branch with that revision available, prepare a separate directory
from the repository root on Linux.

```sh
study=$(mktemp -d)
git archive aca89ca3 Cargo.toml Cargo.lock rust-toolchain.toml crates data | tar -x -C "$study"
git archive HEAD tools/farm_trial | tar -x -C "$study"
cd "$study"
```

For a new comparison on the current checkout, skip the export and
stay at the repository root. Leave the separate [room and meal
experiment](../../docs/rules/wants.md) off. The adapter assumes the
usual after-rent budget and one food. Keep the two sets of results
separate. Use Python 3.11+, GNU patch, Cargo and the repository's pinned
Rust compiler. Run

```sh
python3 tools/farm_trial/run.py --jobs 4
python3 tools/farm_trial/score.py
python3 tools/farm_trial/explore.py
```

The first command builds and tests the trial, creates a fresh directory
`target/farm-trial/runs`, runs the histories and checks a different-order
replay and a control against the unmodified game CLI. The first run may
need to generate the five planets. Set `ISOSTATE_GLOBE_CACHE` to reuse
planets elsewhere. The default is `target/planets`. Use fewer jobs on
smaller machines. Use `--built` to reuse the trial executable after the
first build. All three commands accept `--out PATH` for the raw run
directory. Use a new directory for another run.

The second command checks the monthly series and writes CSVs in
`target/farm-trial/results`. The last writes a standalone local file
`target/farm-trial/farm-trial.html`. Use `--results PATH` on both to
choose another directory for the tables and `--html PATH` on the last
to choose another filename. The HTML embeds observations from 1758–64
and period averages. The sliders and selectors need no server.

### Separate the two population responses

To repeat the [follow-up](../../docs/probes/farm-trial.md#which-response-changes-the-population)
on the current game, use this command at the root.

```sh
python3 tools/farm_trial/population.py
```

This runs the five ordinary settled starts. Each island has a
single warm-up. For both the five-budget rule and the richer
meals rule, play each combination of two responses to a dearth.
The prefix on each directory names what remains on. These are
`both`, `emigration`, `mortality` and `nodearth`. Ordinary deaths
and moves within the island continue. No harvest loss is imposed.

The file `target/farm-trial/responses/responses.csv` gives the
mean monthly population in 1768–69 for each run, followed by
four ratios of population with richer meals to population with
five budgets. The last column is the change in the ratio from
removing both responses less the sum of the changes from
removing each separately. Each change starts at `both`.

Use `--out PATH` for another directory or `--score-only` to
repeat the checks on existing runs. The scorer checks that
the four histories for each diet agree through December
1750 before the first annual review. It checks every month's
food account and stops on a money discrepancy. See the
`faults-0.csv` files for all the other warnings.

## What changes

[The driver](trial.rs) clones the game after its ordinary warm-up.
Every full history runs from 1750 to 1769. Copies taken before January
1760 change the farm sector's productivity for one year, restore it at
the start of 1761, and run through December 1764. This productivity
change is visible at hiring. The game's own weather still acts. Farmers
can hire more or fewer workers. The cut is never applied to deliveries.

| Directory | Household rule | Budgets per town |
|---|---|---:|
| game | Unchanged game, with food measured separately for this report | 1 |
| counted | Only food orders count towards the town food ratio | 1 |
| split | Same as counted, applying the game's Engel curve to each group | 5 |
| meals | Diminishing value of food versus spending elsewhere | 5 |
| pantry | Meals plus the option to store grain | 5 |
| rich | Pantry plus the option to use more grain per meal | 5 |
| pooled | Same as rich with one representative buyer | 1 |
| late | Split until 1760, then meals | 5 |
| simple | Rich until 1760, then pantry | 5 |

[The household adapter](households.rs) splits the after-rent spending
allowance across five equally sized groups. The multipliers are 0.375,
0.525, 0.8, 1.25 and 2.05. Each town keeps a single household purse.
These ratios are imposed each month. They do not model persistent
individual wealth. The amounts average to the exact original budget.
The adapter preserves the relative mix of nonfood orders given by
each group's original Engel calculation. It rescales them to spend
the budget left after ordering food, even for poor households.
Each group can sacrifice basic needs in doing so. The merged order
goes to the same market as before. Each group receives the market's
actual fill for each good. Unspent money stays in the town purse.

[Choice](choice.rs) solves the one-food case of the earlier food
experiment without rounding meals into portions. Let `d(q, a, b)`
mean `a × max(0, 1 − q/b)`, the value of the next unit. Values are

* `d(eaten, 24, 0.87) + d(eaten, 4.28, 1.12)` for a meal, including the
  0.28 grain taste added to the second nutrition slope.
* `d(stored, 1.35, 0.65)` for stock.
* `d(upgraded, 2.30, 0.27)` for upgrading part of a meal at an extra 2.8
  grain per upgraded ration. This borrows the earlier trial's relative
  cost of meat (3.8 versus 1). The extra grain is physically used up.
  Its amount and immediate availability are assumptions.
* One over spending elsewhere for the next unit of that spending,
  measured in units of grain at today's local price.

Choose the order that equates marginal values per unit of grain,
allowing for stock. After delivery, choose uses again given actual
grain on hand. No second trip to market. Stock stays with its town and
group in absolute units, so a change of population cannot create food.
Three percent of what is stored spoils monthly. The game accounts see
a final household sale on delivery. A separate account reconciles
opening stock plus receipts with meals, extra input, decay and closing
stock. Home brewing is a different order. The trial checks both orders
against the ledger and asserts that grain is the only food. The game
keeps using town averages for demographic effects. Only the observer
sees each group's exposure.

## Read the files

Each case contains one directory per rule. The files `0.csv`,
`25.csv` and `50.csv` give the ordinary, quarter-cut and half-cut paths.
The last two and the switches start in 1760. Each corresponding
`faults-*.csv` includes the parent history seen by the game's fault
watcher. The scores count those inherited years only once per parent.
The original game directory also contains its complete observer series.

* In raw files `output` is monthly farm grain production, `hands` is
  actual farm labour, `shops` is closing merchant grain stock and
  `sold` is grain sales to all buyers. Household `asked` and `delivered`
  are for food alone. `brewed` is the household grain delivery for
  home brewing. `extra` is input over and above calories eaten.
* Most columns are totals. The sum for `bottom`, `bottom_hungry` and
  `top` is scaled to the full population so dividing by population gives
  the within-group mean. A pooled path repeats its single group's value.
  `hungry` counts people below 0.82 and `town` counts people in towns
  with means below 0.82. `gap` sums each group's deficit from one ration
  without offsetting surpluses. `basics` sums each person's mean share
  of the four other subsistence needs delivered, each capped at one.
* In `histories.csv` all of these are per person-month in each period.
  Exceptions are population, real goods budget in subsistence bundles
  (`income`) and the island grain price, averaged over months. `pre` is
  1758–59, `event` is 1760, `after` is 1761–64 and `end` is 1768–69.
  `means.csv` gives each history the same weight within a world.
* In `decisions.csv` population and budget are ratios to split Engel.
  Exposure differences are percentage points and gap differences are
  rations per person. Positive differences indicate additional hardship.
  `warnings.csv` records counts and worst absolute violations of the
  purse and book checks by path. Money drift aborts scoring.
* `directions.csv` counts histories where A is lower, tied or higher
  than B. Each comparison gives its two rules, periods and measure.
  Differences are A minus B in the units of `histories.csv`. The
  tolerance for a tie is 1e−10.
* For the five ordinary settled starts, `nodearth_split` and
  `nodearth_rich` repeat the normal paths with the dearth rates of
  mortality and emigration set to zero after warm-up. `population.csv`
  reports the mean 1768–69 populations and the ratio of rich to split,
  with and without those channels. These runs are separate from the
  main comparisons.
