# Food, reserves and the value of the next purchase

[Findings](../../docs/probes/food-trial.md) · [Plan and subsequent checks](plan.md) · [Recorded tables](results/)

This standalone experiment uses Rust and Python's standard library. The
game neither builds it nor reads its results. From the repository root,
with the pinned Rust compiler and Python 3.11 or later, run

```sh
python3 tools/food_trial/run.py --out target/my-food-trial --jobs 3
```

Choose a fresh output folder. The command builds and tests the market,
plays four resolutions and opens no windows. Open `food-trial.html` in
that folder for the interactive comparison. The raw monthly CSV files
take about 80 MB. To recheck the balances and regenerate the tables and
lesson from existing recordings, use

```sh
python3 tools/food_trial/score.py target/my-food-trial
python3 tools/food_trial/explore.py target/my-food-trial
```

The counter and history tables come from the Rust binary, with the
arguments `400 counter` and `400 history`. The two Python commands use
those files as recorded. For the focused checks alone use

```sh
mkdir -p target
rustc --edition=2024 -O --test tools/food_trial/trial.rs -o target/food-tests
target/food-tests
```

## What is assumed

The [decision rule](choice.rs) is a small model of diminishing marginal
value. Each use has a starting value and a quantity at which it is
satisfied. Its next unit has value

```text
peak × max(0, 1 − quantity / end)
```

One ration is a month's reference energy. Every edible portion supplies
both energy and the pleasure of a particular food. Add their values and
charge the price once. The common energy benefit is the sum of two
curves with (peak, end) of (24, 0.87) and (4, 1.12). Total intake has a
hard cap of 1.12. This gives strong priority to avoiding hunger and
allows it to compete with other needs. The 0.82 line is used only when
measuring outcomes. It is the game's food threshold applied to each
income group. It has no role in the shopper's choices.

| Use | Peak | End | Opening price | Monthly loss from shop stocks |
|---|---:|---:|---:|---:|
| Grain | 0.28 | 1.12 | 1.00 | 3% |
| Potato | 0.25 | 0.60 | 0.90 | 12% |
| Meat | 2.30 | 0.27 | 3.80 | 38% |
| Dairy | 1.05 | 0.30 | 1.90 | 52% |
| Beer | 1.40 | 0.18 | 1.80 | 6% |
| Closing home grain stock | 1.35 | 0.65 | Current grain price | 3% at home |

Beer gives enjoyment and no counted nutrition. Money left buys other
goods with utility equal to the logarithm of that spending. Storage
itself has value. The household does not forecast a future harvest or
optimise a lifetime. It may keep or eat its old stocks but cannot resell
them. A stored unit cannot also be eaten. Loss applies after the decision.

In the memory version, each food's taste, beer and the reserve each have
a reference quantity, initially zero. A unit below it has 1.65 times its
ordinary marginal value. After purchases the reference moves a fraction
`1 − 0.5^(1/6)` toward the quantity experienced, before spoilage. Energy
needs do not adapt. This is one possible asymmetric preference, uncalibrated
against human behaviour.

Given a trial value for a unit of money, the shopper takes successive
food portions in order of greatest net marginal benefit. Grain from home
costs the value of the reserve given up when it cannot be replaced. The
shopper also picks a reserve and beer by equating their next unit's
value to price times the value of money, within quotas. Bisection finds
a feasible budget, with the remainder going to other goods. Food comes
in finite portions and this is an approximation. Buying and reserve
quantities for grain can be fractional. The fixed-menu comparison moves
all four foods together in the previous year's proportions.

## A month in the market

[Market code](market.rs) · [Recording and forks](trial.rs) · [Checks](tests.rs)

Five equally sized groups get 1.50, 2.10, 3.20, 5.00 and 8.20 units of
disposable income per person per month. Each has the same tastes.
A pay cut is a proxy for lost employment income. There is no labour
market, income feedback, borrowing or money carried between months.

1. Add domestic grain and potatoes, imported grain, pasture meat, dairy
   and last month's processed goods to shop stocks. Normal deliveries
   per head are 0.76, 0.22, 0.19, 0.045 and 0.14 respectively before
   variation. Only domestic crops have the yield and season multipliers.
   Farm products also vary with a fixed weather sequence.
2. Buyers see posted prices. Livestock producers and brewers use the
   same decreasing marginal curve for expected revenue. Marginal revenue
   falls from 115% to 65% of the current output price across capacity.
   A unit of output costs 3 or 1.2 units of grain respectively plus
   0.32 outside cost. Maximum outputs are 0.10 meat and 0.13 beer.
   Processors take the price as given and can finance their inputs.
3. If demand exceeds stock, cap each shopper and processor by the same
   proportion of its order. Shoppers can choose again at the same prices,
   applying all caps. Repeat for newly scarce goods. A quota left unused
   stays in the shop. Only final purchases cost money. A fixed processor
   keeps placing orders from its normal trajectory, even during recovery.
   It can still receive less than it orders.
4. Subtract sales and decay the remainder. For each good next month's
   log price moves by the response speed times the sum of the relative
   inventory gap `(target − stock)/(target + stock)` and the unfillable
   fraction of initial orders. The floor is 45% of the opening price.
   Monthly target stocks are 0.24, 0.12, 0.045, 0.052 and 0.14 in table
   order. Orders to producers are endogenous. Farm deliveries are imposed.

These are illustrative parameters. Grain and beer decay and the early
brewhouse's grain coefficient come from [the game](../../data/content.toml).
No claim is made for three edible calories of feed per calorie of meat,
a one-month production lag or the proportion of livestock using edible
grain. The separate pasture flow cannot turn into grain. This is an open
market model. The ledger conserves goods and each shopper's budget.
There is no economy-wide circular flow of money.

## Reading the evidence

Twelve cases cross crop factors 0.93 and 1.07, monthly price response
0.16 and 0.30 and three weather sequences. Each combination of case
and rule warms for 36 months. Each of eight paths then plays from
the same state for 36 months. Inputs change only in months 1–12. The
normal path also supplies the frozen order schedules. The fixed menu
is set once after warm-up for both normal and disturbed paths.

* `raw-N.csv` records 27,648 market-months for each resolution, excluding
  warm-up. `q1` through `q5` are actual rations eaten per person in each
  group. The line applies to those five outcomes before averaging.
  `amid_plenty` counts the fraction below the line only when gross
  edible shop stocks at opening cover a ration for everyone.
* [year.csv](results/year.csv) gives first-year means at 400 portions
  per ration. Its percentage changes compare aggregate means. The
  HTML uses those conventions. [flows.csv](results/flows.csv) accounts
  for changes per person per month. Multiply by 100 for the report.
* [summary.csv](results/summary.csv) gives medians of the twelve case
  results at 50 and 400 portions. The `delta_` columns subtract each
  matched normal case first. `vs_flexible_` also subtracts the matching
  flexible rule's delta. Shares are fractions, except `_pct` columns.
  `cases-N.csv` in the run folder gives the underlying case rows.
* [sensitivity.csv](results/sensitivity.csv) compares four resolutions.
  The advantage columns subtract the flexible rule's change in rations
  from each replacement rule's change, then take the median. Negative
  values mean a larger loss under the replacement rule.
* [counter.csv](results/counter.csv) gives month 60 at fixed prices.
  [history.csv](results/history.csv) gives month 61 with the same middle
  budget and an empty pantry, preserving any learned preferences.
  Variety is one divided by the sum of squared calorie shares.
