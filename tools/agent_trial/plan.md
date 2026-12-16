# Decision before running

Should the core adopt one marginal decision rule for very different activities?
The alternative is to keep the current decision rules and share settlement as
the ledger already does. A yes here would justify a staged migration trial,
never an automatic change to the game.

## Design

Use the real monthly game, six families. Cross planets 7, 5 and 11 (dry,
cold and wet) with settled and landfall and with ordinary and compiled
Matter content. Keep the same warm-up and random streams within each pair.
Start changing decisions in January 1750. Run through 1769. In a paired
branch halve farm productivity for 1760 only, observing through 1764.
Do not reset prices, stocks or expectations on restoration.

* Control uses the existing rules.
* Shared uses one diminishing marginal value curve. Household services and
  shipments compete for a purse or a stock. Works bid for labour at the
  clearing wage. All three use unit elasticity. Land retains the elasticity
  implied by its production function and is the algebraic control.
* Matched uses the same engine with works' response slope matched at half
  utilisation to the old sigmoid. This tests whether a miss is simply the
  speed of the response.
* On 7 with Matter, isolate the changes to consumption, trade and works,
  one at a time. Repeat a control and a shared run to check determinism.
  Check the control against unmodified code.

## Decision

These are judgement calls for a migration, not estimates of historical truth.
Score shared first. Show matched separately. No averaging away an island
that collapses.

1. Require deterministic replay, complete histories, finite measurements,
   the game's monthly money check and no new money-drift or annual books
   violations. Report negative purses separately, including the control.
2. In every unshocked pair, over 1765–69, require at least 90% of control
   population and household real income (goods budget in subsistence baskets),
   and at most one percentage point more exposure to hunger. Exposure is
   the fraction of person-months in towns below the game's 0.82 food ratio.
3. In the first four years after the bad harvest, require at most one point
   more **excess** hunger than control in every pair. Subtract each policy's
   own no-shock history. Also report the loss during the shock.
4. Require a reason to migrate. Either remove distinct behavioural settings
   while covering all four decisions or reduce median hunger or unmet grain
   demand by 10% relative, without widening median monthly grain price
   volatility by more than 25%. Check the cost of the new code and name any
   special rules still needed. A renamed dispatch table does not count.

Score the economics over cases, not independent samples. This is a stress
test, not a significance test. Dates, policy choices and thresholds stay
fixed for the main comparison. Additional runs are exploratory.

## Follow-up decided after the first twelve cases, before scoring new planets

Freeze the rules above, including the exploratory Bridge (Matched with the
original spending preferences). Use two new planets, 17 and 39, chosen
from the gate for contrasting coal endowments. Cross the same starts and
content for eight new cases. Keep Control and Shared. Test Bridge and
the shipping change alone (Trade). Also require the land and spending
rewrite alone (Replica) to reproduce the control's measured histories.

Fork each case twice from January 1760, cutting farm productivity by 50%
as before and by 25% as a sensitivity check. Apply the same limits to each
severity and count a case as passing only if both pass. These are still
eight cases. Report harvest-year exposure separately. Keep the original
improvement criterion for Bridge. For Trade alone look for at least 10%
lower median unmet grain demand in normal years within the same volatility
and case limits. A baseline of zero cannot improve. Keep the first twelve
cases separate.

## Shipping cross-check after scoring the two new planets

Trade cleared the follow-up criterion. Apply the same two severities and
criterion to Trade and Control on all twelve original cases. Two of these
already have severe Trade results. This is a check of consistency across
the full first set, with ten new shipping comparisons. Compare the repeated
observations with the archived runs. Report both the relative change in the
median and the number of cases that improve. Check the absolute levels
since almost no orders go unfilled in some of these economies.
