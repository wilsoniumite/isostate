# What a household buys: one rule for every need, cleared with the market

A household spends its next shilling where it does most good across its needs. A town's market is cleared together with that choice, within one budget for each group.

The code is `crates/isostate-core/src/wants.rs`, with the kitchens in `preview_meals.rs` and the month's order in `econ::month_ledger`. Built on 18 December 2026 ([designs/incomes.md](../designs/incomes.md), pieces 1 and 2; [designs/market.md](../designs/market.md), "What it needs first", 1 and 2).

## The groups

Each town has two groups, by what they live on (`wants::GROUPS`):

- **The hands** live on wages: the land's, the works', the carters', the navvies' and the teachers', earned by men, women and children at their own pay ([hands.md](hands.md)). Their purse also takes pensions, the common fund's dividend by head (under the commons, the rent paid out by head), and their part of the month's new money, as far as they hold money ([money.md](money.md)). Their purse is `hh_cash`.
- **The owners** live on the rent of land, its royalties, the works' dividends ([owners.md](owners.md)), the merchants' dividends and their part of the new money. They keep the works and the shops: the pool that builds the works is theirs. Their purse is `lord_cash`.

Each purse gets what its group earned or owns. Until 18 December 2026 the hands' purse also took a part of the works' dividends (they paid into the pool), all of the merchants' and the new money by head, and the hands spent about 1.2 times their pay; a labourer of 1750 had no dividends (Humphries and Weisdorf 2016 reckon a family's living from the man's pay and his wife's and children's, and nothing else). The hands' income is now their pay, their pensions and about a fiftieth more.

The owners are `lord_share` (1%) of the town's people and the hands the rest; until 18 December the landlords were 1% on top of the people. Each group's budget is what its purse spends this month (`cons_income`, `cons_wealth`; saving is piece 4 of incomes.md, with the rate). Nobody's budget is a share of anybody else's: the five fifths cut from one purse at 0.375 to 2.05 of the mean went.

## The rule

Each need has a floor (`subsistence`), sometimes an end (`ends`), a weight (`weights`) and a number for variety (`theta`), all in data/content.toml. Goods serve needs by matter's measures (`[services.props]`: calories, heat, hours of light).

1. **Floors first, the cheapest ways.** What a household lacks of each floor is bought of the goods that serve the need cheapest: the cheapest a unit, and those that cost nearly the same, by a logit a tenth wide on the cost of a unit (`Shop::floor`, `FLOOR_WIDTH`): a good a tenth dearer a unit of the need gets about a third of the cheapest's weight, one half as dear again hardly any, and one with under a thousandth of it none. A unit of the floor costs what that mix costs (`Shop::least`). Below the cost of the floors the money is shared over them in proportion to what each lacks. Until 21 December 2026 the whole floor went to the one good cheapest by a hair: where two foods cost the same a ration a town's whole floor went from one to the other with a farthing, no maker could be asked for the right load of either, and a town went hungry beside full shelves (below, "A second round within the need").
2. **Above the floors, where the next shilling does most good.** A need holding `a` units past its floor is worth `weight * (ln a - a / (end - floor))` (no second term without an end). So the first units count most, and past the end a unit counts for nothing. The money goes to `e = weight / (lambda + c) - unit * h`, never under nothing, with `c = weight / (unit (end - floor))` and `h` what is at hand past the floor; `lambda` is found by 64 halvings (`wants::choose`).
3. **Variety above the floor.** Above its floor a need is bought in a mix of the goods that serve it, by a logit of width `theta` on the cost of a unit (`Shop::at`): a good a share dearer a unit gets `exp(-share / theta)` of the cheapest's weight.
4. **What is at hand counts.** A group's cupboard of food (`Meals::held`) is held before it buys.

With no further rule this gives bread first and meat when the money allows, a smaller share for food as people grow richer (food ends at 1.7 rations), going without when there is nothing to buy, and a dear harvest that cuts meat before bread (the bench, `tests/wants.rs`).

## A town's market, cleared with its households

Each month, after every other buyer has asked (`clear_town`, called from the month's clearing):

1. Every group chooses at the month's prices with its whole budget. Each good's stock is shared at one share over all who asked of it: the groups, the works, the land's machines. That share is the other buyers' fill.
2. What a group could not get of a good it seeks of the other goods that serve the same need and are still on the shelf, cheapest a unit of the need first, shared over the groups as they seek it: as far as the money it meant for the short good goes, and no further than the need it left unmet. What it still could not get leaves its money in the purse. It is not spent again this month.
3. Orders for plant wait for the day's trade (tree: "plant waits") and share what is left.

Prices do not move here. The price step reads everything the groups asked, the goods no shop had among them: that asking is what calls a maker to a good the town lacks.

**A second round within the need, since 20 December 2026** (the supply turn's round four, not landed). A group's whole floor of food goes to the one food cheapest a ration, and the turn's line prices that food where the choice flips, so a town's month asked several times what its shelf held of it: on planet 1's half start Elmgate asked 105,322 of milk in July 1801 with 15,487 on the shelf, beside 12,600 of preserved food unsold, and from 1801 to 1812 a group somewhere went short in 56 town-months, 30 of them on milk. Sought of the need's other goods, 7 (4 of them groups of a few hundred), each where every food on the shelf ran out. It is the round dropped on 18 December, below, held to the need it left unmet; whether the colony now makes its iron is to be seen. The round mends the month; the floor bought as a mix (the rule's item 1, 21 December 2026) mends the cause, and with it the round has little left to do.

**One round, not several.** Two ways to spend what a short good leaves were tried on 18 December 2026, and both are gone:
- Later rounds that spent it on whatever was still on the shelves, or on the same need's goods still there. In a new colony most shelves are bare, so the households' spending and the money wage doubled, and no working of ore paid: planet 7's colony made no iron by 1800 (57 and then 52 goods of 87 in `tests/whole_game.rs`).
- Leaving a good with no stock and no maker in the town off a household's list. Nobody then asked for it, so nothing called a maker: the colony made 44 goods of 87 by 1800, and the settled start 31 of 89 by 1775.

The later rounds wait for the rate ([designs/market.md](../designs/market.md)), when money held has a worth of its own and a household chooses between a dearer good and keeping its shilling.

## The kitchens

Each group's food goes into its own cupboard (`Meals::receive`). It eats by the kitchen's curves (from the farm trial: 24 falling to nothing at 0.87 of a ration and 4.28 at 1.12; a ration kept is worth 1.35 falling to nothing at 0.65), and keeps the rest. Each food spoils at its own rate. A group eating under `people::FAMINE_LINE` (0.82) is hungry. The town's dearth is the heads-weighted mean over its groups of the worst month. The staple is the cheapest food a ration in the town.

## Its numbers

| Name | Value | What it does | From |
|---|---|---|---|
| `weights` | food 0.25, warmth 0.13, shelter 0.2, clothing 0.17, implements 0.07, comfort 0.09, drink 0.06, household goods 0.03 | how much each need counts above its floor | picked by hand (they were the shares of the linear expenditure system) |
| `subsistence` | food 1.0, warmth 0.25, shelter 0.06, clothing 0.03, implements 0.002 | the floors | picked by hand |
| `ends` | food 1.7, drink 1.0 | where a further unit does no good | food: about 3,350 kcal a day (data/content.toml); drink: picked by hand |
| `theta` | food 2.0; others 0.25; household goods 2.0 | variety | food fitted to Allen et al. 2009, Tables 4 and 5 (data/content.toml); the others picked by hand |
| `FLOOR_WIDTH` | 0.1 | how near the cheapest a good must cost a unit to share a need's floor | picked by hand: narrow, since the poorest ate the cheapest grain of their country and little else, and wide enough that two foods a farthing apart share the floor |
| `lord_share` | 0.01 | the owners among a town's people | picked by hand |
| kitchen curves | 24, 0.87; 4.28, 1.12; 1.35, 0.65 | eating and keeping | the farm trial |

## What must stay true

- No good is named in the code of the wants; a need is named only through the content.
- The money is spent exactly where there is something to buy, and never more than a group holds (`tests/wants.rs`).
- Every group of a town shares a short good at one share with the other buyers of the day's trade, and money a short good leaves stays in the purse.
- Opening plus delivered equals eaten, lost and closing in every cupboard (`preview_meals` tests).
- The halvings run a fixed count, so the result is the same to the bit on every machine.

## What is wrong with it

- Two groups only. The hands all earn one wage a town, so a poor and a rich household of hands differ only in mouths to each earner, which is not kept yet (hours.md). Hunger is now that of a whole group, which is coarser than the fifths were.
- The owners' share of the people is picked by hand. It should be the people who own land and shares, which needs wealth (incomes.md, piece 4, and the rate's "Ground has a price").
- The floor is bought wholly of the cheapest good. When a dearer food passes the staple a ration, the floor moves to it at once.
- The weights are the same for every group and year. The rich spend more on comfort only where the other needs end, and only food and drink have ends.
- The groups' budgets are still fixed shares of income and cash (`cons_income`, `cons_wealth`), until saving comes with the rate.
- A short loaf does not send its shilling to the next food this month: the money waits in the purse for next month's choice, at prices the shortage has moved.
