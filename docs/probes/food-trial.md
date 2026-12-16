# Who tightens their belt?

**Try a common preference rule for households in a small part of Isostate. Give different incomes to buyers in the same town. Leave learned expectations optional.** The strongest evidence for resilience came from the uses competing for grain. How much a person wanted a meal explained only part of who got one.

In this separate market a poor harvest made grain dearer. Moving income from poorer households to richer ones made grain cheaper. Both put about a fifth of the population below the food line on average. A price alone would have given the wrong impression in the second case.

[Predictions and follow-up](../../tools/food_trial/plan.md) · [Run the experiment](../../tools/food_trial/README.md) · [Year averages](../../tools/food_trial/results/year.csv) · [Food accounts](../../tools/food_trial/results/flows.csv) · [Sensitivity](../../tools/food_trial/results/sensitivity.csv)

## One shopper, five budgets

A meal supplies energy and also has a taste. The value of more energy falls steeply once the shopper has eaten enough. The pleasure of meat can still justify paying extra to replace some potatoes. Grain in the cupboard competes with the next meal, beer and spending elsewhere. Each want loses value as it is met. Everyone uses the same curves.

Give one shopper a steady take-home budget for five years at the same prices, with full shelves. Look at month 60. The [counter experiment](../../tools/food_trial/results/counter.csv) gives these results without memory.

| Budget | Spent on food | Rations eaten | Different foods, adjusted for portions | Grain in reserve |
|---:|---:|---:|---:|---:|
| 1.50 | 53.9% | 0.858 | 1.96 | 0.00 |
| 2.10 | 44.0% | 0.928 | 2.14 | 0.23 |
| 3.20 | 40.1% | 1.010 | 2.77 | 0.37 |
| 5.00 | 32.6% | 1.078 | 3.27 | 0.48 |
| 8.20 | 22.6% | 1.120 | 3.48 | 0.55 |

The lowest budget bought grain and potatoes. The highest bought all four foods. Variety equals four if each food supplies a quarter of the calories, one if all come from a single food. The food share includes grain put away and excludes beer.

The falling share is an example of Engel's law. We supplied no rich or poor budget shares. **We did supply the ingredients for saturation** through diminishing wants, a stomach limit of 1.12 rations and an alternative use for money. The spending pattern is an outcome of those choices. There is no independent evidence here that the numerical tastes are right.

## Five shoppers in one market

Each group is a fifth of the population. Compare twelve markets after three years of ordinary trade. Each event lasts a year, followed by two years of recovery. The table averages across the twelve cases and the twelve event months, using the finest portions. Each percentage change compares the two means. One ration is a reference month's energy. Hunger is time below 82% of a ration, giving each person-month equal weight.

| Event | Food eaten vs normal | Time below the line | Poorest group's rations | Richest group's rations | Grain price vs normal |
|---|---:|---:|---:|---:|---:|
| Normal conditions | — | 2.1% | 0.87 | 1.11 | — |
| Domestic crops down 25% | −9.7% | 23.5% | 0.72 | 1.07 | +76% |
| Domestic crops down 50% | −24.0% | 47.1% | 0.51 | 0.98 | +201% |
| No grain imports | −7.1% | 17.2% | 0.77 | 1.09 | +57% |
| Half pay for the bottom two groups | −4.1% | 21.7% | 0.73 | 1.12 | −14% |
| Same loss paid to the richest group | −4.1% | 22.2% | 0.73 | 1.12 | −13% |
| Domestic crops up 50% | +5.5% | 0.3% | 0.97 | 1.12 | −36% |

**Hunger amid plenty.** In the redistribution experiment total income and farm deliveries stayed unchanged. Poorer buyers lost purchasing power. Richer buyers had little room for more calories. The poorest group's mean cupboard fell from 0.118 rations to 0.002, while the richest group's rose from 0.559 to 0.583. More grain went to livestock in all twelve cases. Shop spoilage rose in all twelve. Every group-month below the line coincided with shops opening with at least a ration per person in aggregate. Some of that food was expensive. This measure establishes physical availability before competing orders, not universal access.

Hunger increased in eleven of twelve cases at the finest resolution. When we first pooled everyone's money, the redistribution became entirely invisible. That is a mathematical consequence of averaging incomes before making choices. In the actual game the [household budget](../../crates/isostate-core/src/econ.rs) is calculated per person in each town. A town average can hide this sort of deprivation.

**Recovery took time without any learned expectations.** In the quarter-loss experiment, 43.3% were below the line in the last bad month and 43.3% in the first month of restored deliveries. Prices were still high and cupboards low. A year after the event ended, exposure was down to 1.7%. By contrast, restoring the poorer groups' pay in the redistribution experiment brought first-month exposure to zero. They could buy again at the low prices the previous year had left behind.

## Where the missing grain went

The domestic harvest fell by a quarter. Imports, dairy and pasture meat continued. Per 100 people per month, the change in the balance was

| Contribution to calories people could eat | Rations |
|---|---:|
| Fewer crops arriving | −24.40 |
| Less grain fed to animals | +10.86 |
| Less grain brewed | +2.57 |
| Less meat from earlier feed | −3.17 |
| Less spoilage | +3.21 |
| Extra draw from shop and household stocks | +1.24 |
| **Change in food eaten** | **−9.68** |

Rounding affects the sum. About 60% of the lost inflow was offset over the year. Reduced spoilage contributed mostly in shops. The stock draw cannot continue forever.

The accounts tell us where the food went. A second experiment asks how much the *ability to change orders* mattered. Each row below replaces one part of the flexible market and compares with its own normal run.

| Rule under the 25% cut | Fall in calories eaten | Time below the line |
|---|---:|---:|
| Flexible choices | 9.7% | 23.5% |
| Remove household storage | 10.8% | 24.6% |
| Fix brewing orders to their normal path | 11.5% | 26.8% |
| Fix feed orders | 15.1% | 34.4% |
| Fix both orders | 18.5% | 40.0% |
| Require each group's past meal proportions | 16.7% | 43.3% |
| Add learned expectations | 11.1% | 26.7% |

Fixing orders still allows physical rationing. Fixing meal proportions is a severe restriction because a single scarce ingredient can limit an entire meal. Treat this as a stress test. The effects interact and cannot be added.

**The predicted switch to staples mostly failed.** Grain and potatoes together gained calorie share in only four of twelve cases. Both crops were scarce, while dairy deliveries continued. People ate less meat and more dairy on average. When only grain failed, potato consumption rose in nine cases, but falls elsewhere were large enough to leave the mean slightly lower. The main release of grain came from processors changing what they bought. The experiment does not establish that a change in shoppers' taste for meat caused it.

## What memory buys

The memory rule puts 65% more value on keeping a familiar purchase. The reference moves halfway to experienced quantities in six months. To isolate that rule, give two shoppers five years on the lowest and highest budgets respectively. Empty both cupboards, give both 3.20 and show them identical prices.

| Previous budget | Rations eaten | Meat in rations | Grain put away after spoilage | Spending elsewhere, excluding beer |
|---|---:|---:|---:|---:|
| Low | 0.995 | 0.045 | 0.342 | 1.62 |
| High | 0.965 | 0.100 | 0.412 | 1.30 |

Without memory they buy identical baskets. With it, the formerly richer shopper gives up a few calories and other purchases to keep more meat, dairy and reserves. This [history check](../../tools/food_trial/results/history.csv) demonstrates a mechanism. We have no observations to distinguish it from other explanations of persistence.

## The predictions that survived

We set the tests before measuring and kept the first run. The twelve cases share assumptions and weather sequences. They are sensitivity checks, not independent samples.

| Prediction | Required | First run, 50 portions per ration | Finer runs, 100 / 200 / 400 |
|---|---:|---:|---:|
| Calorie loss below 10% under a quarter crop loss | 8 | 7 | 7 / 6 / 6 |
| More hunger after redistribution | 8 | 9 | 11 / 11 / 11 |
| Memory slows recovery after the pay cut | 8 | 9 | 6 / 7 / 7 |

Recovery here is the first six months' average absolute difference in town rations from the undisturbed path. The memory test requires that difference to increase by at least 0.01 ration. Its initial pass did not survive smaller portions. By the last six months only one case cleared that bar at the finest resolution. Even in the first six months the result depends on what we measure. Adding absolute differences for each food separately instead of comparing their total gave five cases at the finest resolution.

In all twelve cases and at every resolution both processing and spoilage fell during the quarter loss. The loss of calories was larger when both processors kept their normal orders, when households had no pantry, when menus were fixed and when memory was enabled. The last effect cautions against treating reluctance to give up past comforts as a general source of resilience.

## What to try in Isostate

Keep the existing market and the original [Engel rule](../rules/engel.md) as a control. First split each town's ordinary households into a few income groups that together account for exactly the original population, cash and income. Measure meals eaten, orders, home stocks and spoilage separately. Give grain to brewing and eating only once. The existing [food and home brewing properties](../../data/content.toml) make physical use worth checking before relying on the food ratio.

Then try a second staple with its own land and yields. [Matter's diet](../../crates/isostate-matter/data/diet.toml) keeps different foods in its sources, but the [compiled world](../worlds/matter.md) prices them together as grain. Replacing some of that basket requires taking out the corresponding inputs and land before adding a distinct good. A second label on the same harvest would overstate what the economy can substitute.

The previous agent trial let agriculture shrink after a change of preferences. Farm deliveries in this trial are imposed. A new game trial needs to test **whether farms still find it worthwhile to produce the food that can be redirected in a crisis**. Keep the harvest year and the recovery as separate checks. The present results support testing the smaller change. They cannot establish how real famines arise, how much feed is human-edible, or whether the full island economy would be more resilient.

**Follow-up.** [What keeps farmers growing?](farm-trial.md) runs the comparison in the game with farmers choosing how much labour to hire. It also checks how the population rules react to households that choose smaller meals.
