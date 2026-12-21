# Poor relief: the parish

Who is fed when they cannot buy. Two answers: nobody, as before, and the parish, which gives a town's workers short of food the money to buy it, out of a rate on that town's rent. Piece 3 of [designs/politics.md](../designs/politics.md). Code: `purse::rents` (crates/isostate-core/src/purse.rs), the kitchens' count in `preview_meals::Meals::receive`; the law is `state.relief`, on the Laws tab ([laws.md](laws.md)) as Poor relief.

## How it works

1. **Who is short.** Each month the kitchens note, town by town, how far the workers (the hands, `wants::HANDS`) ate short of a full ration, summed over their heads: `heads × (dearth_from − eaten)` where they ate less than `dearth_from`, the ration below which a dearth begins ([people.md](people.md)). The owners are not relieved.
2. **What they lacked.** That shortfall times what a ration costs in the town at the prices its households will meet next month: the food that gives a ration for least (`purse::ration_prices`, over the foods of the first need and their measures, as the kitchens count a ration).
3. **What the rent bears.** The relief is paid out of a rate on the same town's rent of the month, after the state's rate on rent has taken its part ([state.md](state.md), "The rate on rent"). Where the town's rent cannot bear the whole, the relief is what it bears. A town with no rent above nothing that month pays none.
4. **Who pays.** The poor rate falls on the rent where it went: the owners' part out of the owners' purse, the part paid by head (`rent_by_head`) out of the common fund ([commons.md](commons.md)).
5. **When.** The relief is paid as the month closes, after the economy's month (`sim::run_month`, `purse::rents`), into the workers' purse and their month's income. It is spent the month after, at those prices, as a pension is. A dearth of one month is relieved too late. A dearth that lasts is relieved from its second month.
6. **The toll.** The dearth's deaths and sailings still read what each town ate in its worst month ([people.md](people.md)). Relief changes them only as far as money was what the hungry lacked. Where the food was not on the shelf, the money buys nothing more, prices rise, and the parish feeds nobody. Nothing of the market reads relief but the money in the workers' purse.
7. **The law.** `state.relief`, 0 or 1, read as the year closes and in force from 1 January, as the state's other laws are. Under nobody the purse still counts what the parish would have paid (`PurseYear::relief_want`), which the Laws tab's sheet reads: the owners' and the fund's poor rate, the workers' relief.

## What it was in England

The old poor law (before 1834) was paid for by a rate on property levied by each parish's overseers and paid by the occupiers of houses and land (Higginbotham, "The Poor Rate", workhouses.org.uk; Boyer 2002). Most relief was outdoor, paid to people in their own homes. In dear years, as 1795–96 and 1800–01, wages were topped up to a scale set by the price of bread: at Speenhamland in 1795 a man was to have 3s a week with the gallon loaf at 1s, and each other member of his family 1s 6d. Relief ran at 2.15% of England's income in 1803, 2.58% in 1813, 2.66% in 1821 and 2.00% in 1831 (Lindert's series in Boyer 2002, table 1), and 11.4% of the people of England and Wales were relieved in 1802–03. Sources: George R. Boyer, "English Poor Laws", EH.Net Encyclopedia, 2002 (eh.net/encyclopedia/english-poor-laws/); Peter Higginbotham, "The Poor Rate" (workhouses.org.uk/poorlaws/poorrate.shtml); "Speenhamland system", Wikipedia, read 21 December 2026.

The game's parish is narrower: it relieves hunger only, and only the workers' food. It falls on the rent and not on the occupiers. That is a choice, the design's: the old rate was paid by tenants on what their holding would let for, and how much of it the landlord bore through a lower rent is a question the sources opened here do not settle.

## Its numbers

| Name | Value | What it does | Where it comes from |
|---|---|---|---|
| `state.relief` | 0 or 1 | the law: nobody or the parish | the design's two answers |
| `dearth_from` | 1 ration | the line relief fills to | the dearth's own ([people.md](people.md)), picked by hand there |

Nothing else: the shortfall, the ration's price and the rent are the game's own.

## What must stay true

- The money balances: the poor rate leaves the owners and the fund in the month the relief reaches the workers (`tests/purse_rent.rs`, and the run's monthly check).
- Relief never pays more than it raised, nor more than the rent left by the rate on rent (`relief_never_pays_more_than_it_raised`).
- Under nobody, nothing is paid, and the game is the game before (the golden games).
- A game saved under the parish opens and plays on the same (`a_game_saved_under_the_rate_on_rent_and_the_parish_opens_the_same`).

## What is wrong with it

- **A month late.** The relief is reckoned from the month's meals and spent the month after. Paid before the month's buying it would feed the first month of a dearth too, but the buying is `econ.rs`'s and the market's rework holds that file.
- **Food only.** The old relief kept families in warmth and rent as well, and kept the old and the sick. The game's parish answers hunger alone.
- **No workhouse, no settlement.** Relief carries no test and no stigma, and nobody is sent back to the parish of their birth. Both shaped who asked for it.
- **The rent of the town.** A town whose rent is small and whose people are many is relieved by little; the old law's rates in a poor parish were as thin. Rates in aid between parishes came only with the unions of 1834.
