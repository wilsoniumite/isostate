# Can one decision rule run the economy?

**Keep the game's distinct motives. Share the calculation when two decisions compete for a limited resource.** I would decline a rewrite around one universal agent. I would use the smaller abstraction the next time we need to divide a purse or a stock between competing uses.

The distinction mattered even on an island where nothing looked wrong. On Matter 7 at landfall, changing only consumption raised household purchasing power slightly and left the last five normal years free of hunger. In a bad harvest it put 55% of person-months below the food threshold. The original island had none. Restoring how households valued the next ration, inside the new calculation, brought the number back to zero.

[Plan before measuring](../../tools/agent_trial/plan.md) · [Code and reproduction](../../tools/agent_trial/README.md) · [First 57 histories](../../tools/agent_trial/results.csv) · [Follow-up histories](../../tools/agent_trial/holdout.csv) · [Shipping cross-check](../../tools/agent_trial/trade.csv)

## Where the change would go

Picture a weaver. [Matter's hand loom recipe](../../data/worlds/matter/content.toml) says how much wool and labour go into cloth. The **weaver** decides how hard to run the workshop given the price of cloth, the cost of wool and the wage. The **market** determines how much of an order can be filled. The **ledger** records what was asked for, received and paid. The trial changes the second step, where the weaver decides.

A useful distinction is between who owns something and what they can do with it. Imagine a merchant with 100 sacks of grain who can ship up to 30. A sack costs 1.20 including transport. One town offers 3.00, the other 3.25.

* Today each route asks for as many sacks as the price gap justifies. Both hit the 30-sack ceiling. To fit the stock limit the game scales both down equally, giving **15 and 15**.
* In the trial, the merchant values the next sack on a route less as more goes there. With these prices the two routes offer the same return on the next sack after **12 and 18**. That is where the merchant stops.

The question both merchants and households can ask is **where would one more unit do the most good?** For a merchant it is one more sack. For a household it is one more shilling. The code can compare the answers. It still needs to know what makes a sack profitable or a meal valuable. And the highest bid for grain need not come from the hungriest town.

## What was at stake

The part of [rustyecon's design](https://github.com/wilsoniumite/rustyecon/blob/f6147920979e0c4f826074525028f6ff05a20315/docs/architecture/kernel.md) worth trying was the separation between an owner and an activity. A merchant can serve ten destinations. The merchant owns one stock. Every route can make a good case for the same last sack of grain.

The trial gave each activity a curve for what doing a little more would be worth. An owner raises the price it puts on its scarce resource until the activities together fit. That same calculation can put a price on a shilling of household spending or a sack at the source. When bidding for labour, a works faces the wage the town clears. A farm's diminishing return already fits the curve, so its wage factor gives an exact check on the representation.

This is an experiment in the actual game at `aca89ca3`, using a patched build in a temporary directory. It changes decisions about buying services, using works and shipping goods. It re-expresses part of land hiring. The existing game still makes the towns, prices the recipes, rations shortages, pays everyone, invests, invents and moves people. These choices give a credible baseline and limit the claim. In particular, the experiment does not show that prices would emerge from a different trading institution.

## Test and verdict

Three planets from the gate (7 dry, 5 cold and 11 wet), two starts and two sets of content give twelve cases. Each run has six families. The control and alternatives start from the same warmed-up island in January 1750. For each policy the simulation divides again in January 1760. One history continues normally through 1769. The other halves farm productivity for one year and then runs four years at normal productivity. No one sees the future.

A hungry month for a town means its households receive less than 82% of subsistence food, the game's famine threshold. Exposure weights each town-month by its residents. Excess exposure is the shocked share less that same policy's undisturbed share. The two middle columns below are medians of **within-case differences** in excess exposure against the control, in percentage points.

| Decision rule | Cases inside all case limits | Harvest year | Four years after | Worst normal population relative to control |
|---|---:|---:|---:|---:|
| Shared, same response elasticity for works, trade and consumption | 0/12 | +22.73 | +2.74 | 79.9% |
| Matched, also keep the old slope for works at half use | 2/12 | +21.08 | +2.19 | 78.9% |
| Original preferences inside Matched, exploratory | 12/12 | −0.18 | 0.00 | 91.6% |

The limits concerned money, books, population, household purchasing power, normal hunger and recovery. No case could lose more than a tenth of population or purchasing power in 1765–69 or add more than one percentage point of normal or post-shock hunger. The size of the immediate shock was recorded separately. It did not determine the pass count.

* **Recovery decided most cases.** Shared exceeded the one-point limit in 11 of 12. The remaining case, Matter 7 landfall, retained 89.6% of control purchasing power. Even at a two-point tolerance, seven cases still miss on recovery alone. Both Shared and Matched raised harvest-year excess hunger in all twelve cases.
* **Ordinary years could be misleading.** Shared increased median paired purchasing power by 2.4%. Yet it left Matter 11 landfall with 20.1% fewer people. Purchasing power measures the goods budget in subsistence baskets. It cannot tell us whether the goods arrived.
* **The exploratory version cleared the safeguards but gave little reason to migrate.** It kept the original income response, works sensitivity and trade settings. It shed no distinct behavioural settings. Median normal hunger was zero under both policies. Median unmet grain demand went from 0.00002% to 0.01074%, a small increase from a very low base. Monthly grain price volatility fell from 1.31% to 1.23%. The plan called for either simpler behaviour or a substantial hunger or service improvement. This version achieved neither. On Matter 11 landfall it still added 10.81 points of harvest-year exposure.
* **Speed did not decide it.** Median paired scenario-thread CPU ratios in the final run were 0.89, 0.91 and 1.01, respectively. In the first run the first two ratios were 1.02 and 1.07. Workload changes with the number of firms and towns. These are timings of histories and their measurement, not evidence for a faster solver.

## Why the food share mattered

Shared protected the subsistence bundle first, then valued **total** consumption with the game's rich-household weights. This made a ration already bought count against the desire for another. The old rule values discretionary purchases **above** the floor, with weights that change with income. The new decisions gave agriculture a smaller market. In 1759 all twelve shared economies spent a smaller share on food and produced less grain per resident than their controls. Median monthly output per resident fell from 1.95 to 1.36 units. These are production figures, not a direct measure of stored reserves.

The following changes isolate the mechanism on Matter 7, landfall. Food is the mean monthly share of household spending in 1759. Grain is that year's monthly production per resident. The final column is excess hunger in 1760 against each row's own normal history.

| Change | Food | Grain | Extra hunger |
|---|---:|---:|---:|
| Existing game | 22.6% | 2.80 | 0.0 pp |
| Works alone | 22.9% | 2.78 | 0.0 pp |
| Shipments alone | 22.6% | 2.80 | 0.0 pp |
| Spending alone, including landlords | 10.2% | 1.97 | 55.2 pp |
| Shared | 10.0% | 2.25 | 50.5 pp |
| Matched | 10.2% | 1.98 | 55.2 pp |
| Matched, value only the surplus, still using rich weights | 15.8% | 2.36 | 27.2 pp |
| Matched, also restore income-dependent weights | 22.5% | 2.80 | 0.0 pp |

The last two rows were designed after seeing the first result. On the settled start the same three steps from Matched gave 74.1, 66.1 and 25.8 points, against 26.9 originally. Both the treatment of the floor and the choice of weights mattered. A different set of preferences might do better. The result rules out treating the choice as an innocent simplification.

## Two fresh planets

After seeing the first results, I fixed the alternatives and limits for a [follow-up](../../tools/agent_trial/plan.md). Planet 17 has abundant coal, 39 has high bare ground and almost none. The same two starts and two sets of content gave eight cases. I forked each history twice in January 1760, reducing farm productivity by a quarter and by half. To pass, a case had to stay inside the limits under both shocks. The immediate effects below are the median differences against the control, paired within cases. Each final column gives the median level in normal years.

| Rule | Cases inside limits | Quarter lost, 1760 | Half lost, 1760 | Unmet grain orders | Grain price volatility |
|---|---:|---:|---:|---:|---:|
| Current game | 8/8 | baseline | baseline | 0.08795% | 1.89% |
| Shared | 2/8 | +16.28 pp | +9.05 pp | 0.28386% | 2.82% |
| Original preferences inside Matched (Bridge) | 8/8 | 0.00 pp | +0.07 pp | 0.09054% | 2.06% |
| Shipping alone (Trade) | 8/8 | 0.00 pp | +0.08 pp | 0.05365% | 1.85% |

**The broad change still fails.** On Matter 39 at landfall both the control and Shared had zero exposure in the last five normal years. A quarter lost caused no exposure in 1760 either. With half lost, every resident in Shared was in a town below the food threshold from April through November. The control had no such months. On settled Matter 17 even the milder cut raised exposure from 4.2% under control to 42.5% under Shared. The larger median difference for the milder shock is possible because the control itself often struggled in the severe one.

**Sharing code can be safe.** Rewriting just the household and landlord calculation and part of land hiring while preserving the original preferences (Replica) reproduced every recorded monthly observation, audit and violation in all eight cases, across all three branches. Bridge, which also changed works and routes, passed the safeguards but again offered no clear gain in simplicity, hunger or filling orders.

**Shipping alone met the follow-up criterion.** The median shortfall fell by 39% relative, or 0.034 percentage points. Three cases improved, three were unchanged and two worsened. The median of the eight paired changes was zero. In settled Matter 17, unmet grain demand rose from 0.17% to 0.73%. In that same case changing shipping eliminated exposure during the milder shock but added four points during the severe one.

## Does the shipping gain travel?

I then ran [shipping alone](../../tools/agent_trial/trade.py) across the original twelve cases with both harvest losses. The twelve repeated controls and both earlier shipping runs matched their normal and severe histories byte for byte. Ten of the shipping comparisons were new.

**The gain did not repeat.** Shipping stayed inside the safeguards in 12/12 cases, yet median unfilled grain orders rose from 0.0000155% to 0.01717%. Six cases worsened, three were unchanged and three improved, one by less than a billionth of a percentage point. Median grain price volatility went from 1.305% to 1.310%. On settled Matter 7, unfilled orders in ordinary years fell from 1.26% to 1.13% but exposure in the severe harvest year rose by 10.77 points. The recovery limit cannot detect suffering confined to that first year.

The two sets together give a reason to keep testing merchant choices locally. I would leave shipping as it is. Any future comparison should also put an explicit limit on harm in the harvest year and measure the effects at both ends of a route.

## How far does the abstraction go?

The [ledger](../../crates/isostate-core/src/ledger.rs) already handles what buyers ask for, receive and pay. The useful addition is a step before that ledger. Collect the activities that draw on one resource, decide their quantities together and send the resulting requests to the existing market. Keep the owner, the activity and the market separate. A market price and the value of an owner's last unit answer different questions.

One activity still has to say what a service is worth, another what freight costs, another what all the co-products together earn. The common calculation can carry those differences. In a separate replica on settled Matter 7, retaining the old spending preferences and the land formula inside the common calculation reproduced the control's measured history exactly. This is a halfway point for moving code without moving a game. It is also a warning about how little code disappears if all of those decisions have to be preserved.

A [lender test](../../tools/agent_trial/checks.rs) gives a sharper boundary. Eight units can be lent against two attractive credit lines and one unprofitable line. The same calculation allocates about 4.94 and 3.06 to the first two and zero to the third. For divisible loans this is useful. If a plant needs six or it cannot open, the same allocation opens **neither**. Enumerating all the feasible portfolios opens the first and keeps two in cash. This example tests indivisibility. It says nothing about defaults, maturity or how banks create credit.

My proposed boundary for the next piece of work is **one owner, one scarce resource, several divisible uses**. Keep the existing accounts and storage layout. Use a bid calculation where there is a real choice between uses. Keep complementary inputs, indivisible projects, contractual promises and the rules that give activities value explicit. If a future activity needs that calculation, try it there first. Existing decisions can keep their current rules.

## Verification and limits

Seven focused tests passed. The original CLI export for settled Matter 7 agreed byte for byte with the instrumented control for all 240 months. A fresh process in reverse policy order reproduced both the control and Shared. The 42 original histories and their shock branches reproduced the same monthly readings and audit summaries in the expanded run.

The game's monthly money check passed throughout. The largest relative money drift among the four full sets was below 2.4 × 10⁻¹⁴. **Some goods failed the annual balance check.** In the first twelve cases all such warnings were for coal on settled Matter 7. The control itself exceeded the 10⁻⁹ bound twice in normal play and once in the shock history. Shared added a warning in 1751 and Matched added warnings in several years. The preference-preserving version's only warning was also present in the control in 1768. The underlying coal discrepancy remains unexplained. Removing the books criterion leaves the case counts unchanged.

The faults watcher also reported negative merchant balances in normal histories, with 511 town and year reports in the control, 554 in Shared, 575 in Matched and 542 after restoring preferences. The shipping cross-check gave 531 reports against the original 511, with no additional annual balance or money warnings. The counts cover different numbers of active towns. They warrant a separate look at merchant financing before treating the budget of a trader as a hard cash constraint.

On settled Matter 17, all five follow-up policies reproduced their recorded histories in reverse order. Its control also matched the unmodified CLI series. No money check failed. The only new annual balance warning was for clay in 1756 in Shared on settled Matter 17, before the histories split. Negative merchant balance reports in normal years numbered 217 in Control, 259 in Shared, 221 in Bridge and 214 in Trade.

The same five planets recur across conditions, so the cases are statistically dependent. Twenty early years leave industrialisation, long-lived investments and a mature railway economy untested. The imposed harvest failures measure resilience. Their historical frequency remains an open question. The broadest conclusion supported here is about the risk and payoff of this particular change.
