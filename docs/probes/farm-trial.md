# What keeps farmers growing?

**Keep the idea of diminishing wants. Keep the current household rule in the game for now.** Across twenty island histories, the strongest replacement met our safeguards in just one. The most useful result was that a taste for expensive food could help people through a bad year, even when they gave that taste up completely.

[Reproduce and explore](../../tools/farm_trial/README.md) · [Plan and follow-ups](../../tools/farm_trial/plan.md) · [World averages](../../tools/farm_trial/results/means.csv) · [Paired comparisons](../../tools/farm_trial/results/directions.csv) · [Decisions](../../tools/farm_trial/results/decisions.csv)

The measurements use `aca89ca3`. Since then the game has gained a separate [experimental limit on food demand and accounting for meals](../rules/wants.md). The measured baseline here predates those switches. The results can inform that work, especially the separation of meals from home brewing.

## Give farmers time to respond

Imagine that the island starts eating simpler meals in January, just as a bad harvest arrives. Its shops are still stocked for the old diet. Its farmers hired workers last month expecting to sell to people who ate that diet. Now imagine the same change happened ten years earlier. The island has spent a decade giving farmers less reason to employ those workers and merchants less reason to hold the extra stock.

We played both histories. In the first, households used the game's spending rule with five budgets per town until January 1760, then switched to meals with diminishing value and a limit of 1.12 rations. In the second, they used the meal rule from 1750. Both faced the same reduction in farm productivity for one year.

| When the meal rule began | Grain produced per person before the shock | Farm workers per 100 people | Merchant grain per person | Time below the food line at −25% | At −50% |
|---|---:|---:|---:|---:|---:|
| January 1760 | 1.86 | 10.66 | 3.61 | 15.0% | 55.8% |
| January 1750 | 1.41 | 7.66 | 2.69 | 34.7% | 78.8% |

In **all twenty** histories, earlier adoption left fewer farm workers, less output and less merchant stock per person in 1758–59. When productivity halved, early adoption left people below the line more often in all twenty. At the smaller cut it did so in eighteen, with two ties. The result also holds when we subtract each rule's own undisturbed year. The timing comparison captures everything that changed during the decade, including population, other industries and wages.

One ration is a month's reference food for one person. Time below the line is the fraction of person-months with less than 0.82 rations, measured separately for each income group in each town. A percentage of time does not tell us how many distinct people went hungry.

## Can people give up a luxury that kept farms busy?

In the earlier [food experiment](food-trial.md), processors could stop feeding some grain to animals. [Matter's compiled diet](../../crates/isostate-matter/data/diet.toml) combines those foods into a single good called grain. The actual game cannot make that substitution directly.

We tried an explicit stand-in. A household can upgrade up to 0.27 of a ration. Each upgraded portion uses 3.8 times the grain for the same energy. We took the price ratio and taste from the earlier experiment. The extra grain is spent once, as a cost of preparation. In this experiment a household can give up the upgrade immediately, even after a short delivery. Real livestock production would take time and some feed would be inedible.

| What households can buy | Output per person before the shock | Home stock | Merchant stock | Below the line in normal 1760 | At −25% | At −50% |
|---|---:|---:|---:|---:|---:|---:|
| Meals | 1.41 | 0 | 2.69 | 5.4% | 34.7% | 78.8% |
| Meals and a cupboard | 1.42 | 0.42 | 2.73 | 5.3% | 24.2% | 68.4% |
| Also richer meals | 1.73 | 0.39 | 3.37 | 6.0% | 21.4% | 54.4% |
| Richer meals until 1760, then just meals and a cupboard | 1.73 | 0.39 | 3.37 | 3.5% | 15.4% | 50.8% |

Stocks and production are monthly averages per person in 1758–59. The other columns compare branches of the same island during 1760. Each history has equal weight.

The option of buying richer meals increased prior farm output, farm employment and merchant stocks per person in **20 of 20** comparisons against cupboards alone. Extra input fell from 0.343 grain per person per month in the normal year to 0.226 in the smaller shock and 0.091 in the severe one. It fell in all twenty histories in both shocks.

The last row is a follow-up. Compare it with the second row. Households use the **same rule during the emergency**. What differs is the economy they inherited. Having previously bought richer meals reduced severe-year exposure in all twenty cases, by 17.6 percentage points on average. Their cupboards held a little less on average over the preceding two years.

Now compare it with the third row. Households inherit the **same island**. Removing the upgrade lowered severe-year exposure in sixteen cases and raised it in four. It also helped in an ordinary year. This forced switch helps separate past demand from current demand. It is an experiment in timing, with no evidence about the practicality of a real policy.

## Who gets to eat?

We divided each town's spending money across five equally sized groups. Each fifth receives 0.375, 0.525, 0.8, 1.25 or 2.05 times the town average per person. Everyone faces the same local prices and the same rule for filling orders. The distribution is assumed. The game still settles one household purse per town.

The fair comparison for preferences gives the existing [Engel rule](../rules/engel.md) these same budgets. It spends part of each extra shilling on food, with a smaller share as people get richer. The meal rule instead compares the value of the next bite, the next unit stored and the next upgrade with spending elsewhere.

| World and rule | Below line, normal 1760 | At −25% | At −50% | Poorest fifth's rations at −50% | Mean shortfall at −50% |
|---|---:|---:|---:|---:|---:|
| Matter, existing rule with five budgets | 0.1% | 1.7% | 41.6% | 0.784 | 0.165 |
| Matter, richer meals | 0.0% | 7.1% | 39.1% | 0.595 | 0.216 |
| Ordinary, existing rule with five budgets | 20.7% | 34.4% | 72.5% | 0.345 | 0.391 |
| Ordinary, richer meals | 11.9% | 35.7% | 69.7% | 0.402 | 0.396 |

Shortfall is the amount missing from one ration, averaged over everyone. One household's surplus cannot cancel another's deficit. In Matter the severe harvest put slightly fewer people below the line with richer meals, yet the poorest fifth ate substantially less. The mean deficit rose too.

In the ordinary world the new rule helped many poor households in normal times. The poorest fifth ate 0.802 rations instead of 0.692. Average coverage of the four other basic needs fell from 91.2% to 89.3%. The severe shock added 57.8 percentage points of hunger relative to the richer meal rule's own normal year, compared with 51.8 under the existing rule. A lower level in the bad year can coexist with a larger increase from normal.

**A town average can hide this.** In ordinary 1760 with no imposed loss, 20.7% of person-months fell below the line with the five-budget Engel rule. If we give everyone the mean of their town's *same deliveries* first, the reading is zero. In a severe shortage the bias can run the other way. In Matter with richer meals, the town test counted 59.8% below the line against 39.1% measured by group.

## The population warning

The [decision test](../../tools/farm_trial/plan.md) required sixteen passes. Meals and cupboards each passed zero. Richer meals passed one, the ordinary settled start on seed 11. Thirteen histories missed the smaller shock's exposure limit with richer meals. Thirteen missed the severe shock's shortfall limit. The misses overlap. Four ordinary settled starts also lost more than a tenth of late population relative to the five-budget Engel rule **without an imposed harvest failure**.

The game's [dearth calculation](../../crates/isostate-core/src/peopling.rs) reads the town's worst month of the year. Below one ration, [additional deaths](../../crates/isostate-core/src/ages.rs) and departures can begin. A meal of 0.95 rations can be a voluntary choice under the new rule. Meanwhile a much poorer group can disappear into a well-fed town average.

We repeated both normal histories on all five ordinary settled starts, turning off only dearth deaths and dearth emigration after warm-up. With those responses on, the five ratios of mean 1768–69 population under richer meals to population under the existing rule with five budgets ranged from **79.4% to 91.5%**. With both off, the [ratios](../../tools/farm_trial/results/population.csv) ranged from **99.6% to 100.2%**. This isolates a consequential interaction with the demographic rules. It cannot apportion the difference between deaths, migration and the economic changes each causes.

### Which response changes the population?

Repeat those five comparisons on the game at `9dd9c2d9`.
All twenty population figures above agree to the printed
precision. Now switch off just one response at a time after
the warm-up. Leave ordinary deaths and migration between
towns alone. Each entry is population with richer meals as
a percentage of population with the five-budget Engel rule.
Take the mean of the last 24 months for each population.
There is no imposed harvest loss.

| Settled island | Both responses | Only emigration | Only extra deaths | Neither |
|---|---:|---:|---:|---:|
| 7 | 84.26% | 92.39% | 90.50% | 100.04% |
| 5 | 79.41% | 89.05% | 86.50% | 99.60% |
| 11 | 91.50% | 99.77% | 91.50% | 99.77% |
| 17 | 84.01% | 92.29% | 90.37% | 100.21% |
| 39 | 83.81% | 93.10% | 91.25% | 100.02% |

On island 5, removing extra deaths alone raised the ratio by
9.63 percentage points. Removing emigration alone raised it by
7.09. Removing both raised it by 20.18, another 3.46 points
beyond their sum. Each change also affects the later supply of
labour, prices and the next bad month.

Island 11 gives a check on the comparison. A [passage
out](../../crates/isostate-core/src/peopling.rs) needs a
reachable port. A count at each of the twenty annual reviews
found no active coastal town under either diet. No one left
by sea. Switching off that response made no difference.

Both responses can magnify a change of appetite. Before
changing the diet, check who wanted more food than they got
and who ordered a smaller meal. The [separate runs](../../tools/farm_trial/README.md#separate-the-two-population-responses)
and [population figures](../../tools/farm_trial/results/responses.csv)
keep the two effects available for the next comparison.

## Decision and limits

Keep the existing game rule. For the next experiment, distinguish a satisfactory meal from the threshold for physical deprivation, and pass the distribution of shortfalls to the population model. Then try a real competing use for farm output with its own inputs and delay. The evidence supports testing how richer diets sustain production. It gives little reason to introduce learned tastes yet.

The trial used game revision `aca89ca3`, five planets, two starting conditions and two sets of content. These are related cases. We ran the actual game loop with six families, ordinary weather, endogenous farm employment, production, trade and prices. The −25% and −50% interventions changed productivity for 1760. Actual output could fall further. For instance, in Matter under richer meals it fell from 1.965 to 0.869 per person in the severe year. Recovery ran through 1764. Undisturbed histories ran through 1769.

The unmodified game control and the trial control agreed on the monthly observer series for the reference run. All twenty control series also matched the earlier agent trial. The food accounts balanced, replay matched and there were no money drift failures. The [watcher](../../tools/farm_trial/results/warnings.csv) still found negative merchant balances and coal book errors, including in the controls. Meals alone also had one iron ore discrepancy of 2.04 × 10⁻⁹ against a 10⁻⁹ limit. The balances warrant investigation before using these runs to tune the game.
