# A shared decision rule in the monthly economy

See [the decision and evidence](../../docs/probes/agent-trial.md), the
[plan written before measuring](plan.md), the [first results](results.csv),
the [follow-up results](holdout.csv) and the [shipping cross-check](trade.csv).

## Reproduce

The [report](../../docs/probes/agent-trial.md) measures the game
at `aca89ca3`. The contributed branch also checked it at
`c0daec1b`. To use the measured game and the original trial
from a later checkout, run on Linux with both revisions available.

```sh
study=$(mktemp -d)
git archive aca89ca3 Cargo.toml Cargo.lock rust-toolchain.toml crates data | tar -x -C "$study"
git archive 720cc99a tools/agent_trial | tar -x -C "$study"
cd "$study"
```

The processor time column (`cpu`) varies between runs. Check
the other columns by world, seed, start and policy. Use Python
3.13 for the comparison with the printed results. Summing the
same sales in an older interpreter can change the last places
of the percentage unmet.

The current experiment also works with the game's later
household budgets. The trial starts with the room and meal
rules off, as in the measurements. The control continues to
use the game's own spending decision. A policy that replaces
it takes the money available for goods and the household's
or landlord's own allowances. A comparison that adds rent
would need to account for the money paid for rooms and the
change in the basket separately.

From the repository root on Linux with Python 3.11+, GNU patch, the pinned Rust
toolchain and the normal core build prerequisites, run

```sh
python3 tools/agent_trial/run.py --out target/my-trial --jobs 4
python3 tools/agent_trial/score.py target/my-trial
```

To run the follow-up on planets 17 and 39 with both harvest losses, use

```sh
python3 tools/agent_trial/run.py --holdout --out target/my-holdout --jobs 4
python3 tools/agent_trial/score.py --holdout target/my-holdout
```

The final shipping cross-check reuses the built trial and compares its
repeated histories against the first run. It runs both harvest losses
on the original planets. After the first two commands above, run

```sh
python3 tools/agent_trial/trade.py target/my-trial --out target/my-trade --jobs 4
```

To rescore that directory with the same command add `--score-only`.
Each scoring command writes `results.csv` in the output directory.
Choose a fresh output directory. First use may take several minutes per
planet. The planets are kept under `target/planets` unless
`ISOSTATE_GLOBE_CACHE` is set. Use fewer jobs on smaller machines.
No viewer or third-party Python packages are needed.

[build.py](build.py) copies the workspace manifests, data and crates under
`target/agent-trial`, applies [core.patch](core.patch) only there, tests
the example and builds it with its own Cargo target directory. The patch
is relative to the copied core crate. No runtime switch is added to the
checkout. If the patch no longer applies, compare the affected decisions
with the month in `econ.rs` before updating it. To run just the tests and
build, use `python3 tools/agent_trial/build.py`. Use `--built` on
`run.py` to reuse that binary without checking for source changes.

[trial.rs](trial.rs) starts one game per combination of world, planet
and start. Policies run on clones after the common warm-up. Every run
splits again just before January 1760, keeping both the state and random
streams. The shocked branch halves the farm sector's productivity through
the end of 1760. Prices, hiring, town formation, births, migration and
industry can all respond. Grain production need not fall by exactly half.
A policy can change subsequent random draws by changing the number of
decisions. Seed matching controls the start, not the divergence that follows.

The result folder contains one directory per case, then policy. The Rust
driver also accepts a comma-separated subset of policies. For example, from
the repository root after building, with the same planet cache selected,

```sh
target/agent-trial/build/work/examples/agent_trial matter 7 landfall 1769 target/single control,shared,matched,bridge
```

## Interpretation

[decision.rs](decision.rs) implements a single decreasing marginal value
curve. Given activity level `q`, the next unit is worth

```text
value / (offset + q / scale) ^ (1 / elasticity)
```

Each unit costs `cost` and uses `units` of a scarce resource. Set the
expression equal to `cost + units × resource_price`, invert and clamp to
zero and the physical limit. The calculation returns the quantity and
its slope for the wage search. It has no actor switch. A resource price
can be a wage or the value of keeping the last shilling or unit of stock.
For competing unit-elastic bids, `clear` bisects that price until all
bids together fit. It takes the feasible side, even at the last bit.

| Activity | Where its numbers come from | What the game still does |
|---|---|---|
| Buy services | Meet subsistence first, scaled down if necessary. Shared then maximises weighted log total services, using the existing high-income weights for households and landlord weights for landlords. The subsistence already bought is the offset. | Set budgets and rent, mix goods within needs, ration and pay. |
| Ship goods | Each destination values the first unit at its quoted price. The source price and carriage enter cost. Scale is the existing trade response and offset is one. Compete for the source's exportable stock. | Set freight, update stocks, settle deliveries and mark prices. Only the default trade switches are supported. |
| Operate works | Value is revenue after the target margin. Cost is materials and heat. Units are labour per run. At the target margin utilisation is half, capped at one. Matched sets elasticity to `(1 − target) / (4 × band)` to match the old slope there. | Price the recipe, adjust hiring gradually, apply expected input fill and merchant take, clear wages, execute and pay. |
| Hire on the land | The existing production function gives elasticity `1 / alpha`. Its site coefficients already factor out of the wage search. The bid evaluates the remaining cost raised to the negative elasticity. | Keep cell coefficients, special task costs, ceilings and the fast town and sector aggregation. This is an algebra check, not a new agricultural model. |

The primary policies are `control`, `shared` and `matched`. On Matter 7
the three single changes are `consumption` (includes landlords), `works`
and `trade`. Three **exploratory** variants followed the first trial.

* `surplus` keeps Matched but values purchases above subsistence alone.
  Its offset is zero. It still uses high-income weights at every income.
* `bridge` additionally restores the game's income-dependent Engel weights.
  With zero offset, the weights in money already sum to the discretionary
  budget. The resource price in those units is one and needs no search.
* `replica` uses that last household calculation and the equivalent land
  calculation, keeping the original rules for works and shipments. Its
  job is to detect changes introduced by representation alone. The first
  trial includes it on settled Matter 7 and the follow-up on every case.

[checks.rs](checks.rs) includes a separate lender example. It tests a
portfolio of divisible lines and compares it with an enumeration of whole
projects. It does not simulate a banking system.

## Reading the files

* `monthly.csv` contains 240 observations, and `shock/monthly.csv` 60 more.
  The follow-up also has `mild/monthly.csv` for the same dates with a
  25% productivity loss. Both branches start from the same saved state.
  `series.csv` is the game's ordinary export for the undisturbed history.
* `audit.csv` gives counts and worst values from the game's faults watcher.
  `violations.csv` details money, annual balances and negative purses.
  The shock audit inherits 1750–59. The comparison counts those years once.
  A new balance violation means a new branch, year and account combination.
  The watcher reports the worst goods discrepancy per year, so this check
  cannot establish that every smaller discrepancy agrees.
* `results.csv` includes means for 1765–69, grain orders unmet in percent,
  and volatility as 100 times the population standard deviation of monthly
  log changes in the national grain price. Hunger is a percentage of
  person-months. Shock and recovery subtract the corresponding period of
  the policy's own ordinary history. Paired population and income are
  ratios to control. Other paired figures are percentage point differences.
  On the follow-up, `shock` and `recovery` retain the 50% cut, while `mild`
  and `mild_recovery` measure the 25% cut. A miss in either branch counts
  once against the case. Each policy has just one unshocked history.
  The CPU column is Linux scenario-thread seconds for 20 years including
  observation, excluding setup, cloning, the shock and writing files.
  It is zero where the counter is unavailable. Timings vary across runs.
* `run.py` and `score.py` check a second execution of Matter 7 settled,
  with the first two policies reversed, and compare the ordinary control
  series with the unmodified CLI. The follow-up checks all five policies
  in reverse order on settled Matter 17 and compares its control with the
  unmodified CLI. Both checks cover the full unshocked series and compare
  replays of the monthly observations, audit and violations on every branch.
  The scores reject missing months.
  The replay check covers the measured outputs, not the entire simulation
  state. The original CLI export uses six significant digits.
