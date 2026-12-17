# What a household buys: Engel's curve and the five kitchens

A town's households split their purse over their needs, eat first and eat only so much, and spend less of a further shilling on bread the richer they are.

## How it works

Each month, in `econ::month_ledger` (econ.rs):

1. **Five fifths.** The town's goods budget a head is cut into five equal groups at 0.375, 0.525, 0.8, 1.25 and 2.05 times the mean (`preview_meals::BUDGETS`; they average to the mean). `Meals::orders` plans each group in turn.
2. **The needs.** For each group `wants::choose` runs the linear expenditure system: the floors (`subsistence`) first, then the money above them split by the content's `shares` up to `y_ref` bundles a head, leaning toward `shares_rich` past it by `weight(y) = 1 - (y_ref / y)^strength`. What a household spends by the richer set is the integral of that weight, in closed form (`engel::richer_part`), so there is no step. Care gives each town its own richer set once it knows care (`care::town_rich`, `engel::les_rows`).
3. **Food.** The group's kitchen then orders its food itself (`Menu::order`). The staple is the cheapest food a ration at the town's prices. The value of the next ration eaten is the sum of two falling lines, 24 falling to nothing at 0.87 of a ration and 4.28 falling to nothing at 1.12; a ration kept in the cupboard is worth 1.35 falling to nothing at 0.65. Meat (Matter goods `m1698` and `m1705`, one appetite) is worth 2.30 a ration falling to nothing at 0.27, milk (`m1699`) 1.05 falling to nothing at 0.30, each against its premium over the staple. Money spent elsewhere is worth one over the money left. The order is found by halving until the values meet.
4. **The rest.** What the kitchen did not spend goes to the other needs in the proportions step 2 gave them (`spend_rest`), except drink.
5. **Drink.** The need `table` is served by grain brewed at home (0.15 a load) and beer (1.0). It has an end: one load of either a head a month (`DRINK_PER_HEAD`, `wants::drink_end_at`), and money above it goes to the other needs (`wants::spend`). Landlords meet the same end.
6. **Receipts** (`Meals::receive`, after the sale). Each group gets the market's fill of each food it ordered. If it is short of a month's ration, grain it bought for brewing can go into the pot instead (`from_brewing`), and the accounts move that cost from drink to food. It then eats by the same values, keeps the rest in its cupboard, and each food spoils at its own rate. A group eating under `people::FAMINE_LINE` (0.82) is hungry; the worst month of a year is the town's dearth, which deaths and sailings read (`peopling::town_dearth`).

Landlords (1 per cent of a town) keep `lord_shares`, no curve, and food's end of 1.7 rations.

### After 1900: the lean toward services

From the months of 1901 the richer set itself moves a seventieth of the way a year toward `shares_lean`, complete in 1970 (`engel::rich_now`, `lean_weight`): shelter 0.20 to 0.14, clothing 0.17 to 0.03, comfort 0.28 to 0.48.

### The chained index

The observer keeps `cpi_chained` (one Fisher link a year on what households and landlords bought, from the 1750 basket), `real_wage_chained`, `real_income` (budget over the cost of the floors) and `budget_<need>` (`engel::record_month`). [gauges.md](gauges.md#the-linked-measure) says which measure to read for what.

## Its numbers

| Name | Value | What it does | From |
|---|---|---|---|
| `engel.y_ref` | 2 | income in bundles where the curve starts | picked by hand (about 1750's income) |
| `engel.strength` | 3 | how fast it turns | picked by hand |
| `lean_from`, `lean_years` | 1900, 70 | the lean's dates | picked by hand |
| `shares`, `shares_rich`, `shares_lean` | data/content.toml, stage 1 and 6 | the three sets | picked by hand |
| `BUDGETS` | 0.375 ... 2.05 | the fifths | picked in the farm trial |
| meal, cupboard, meat, milk | (24, 0.87) + (4.28, 1.12); (1.35, 0.65); (2.30, 0.27); (1.05, 0.30) | value of the next ration (peak, end) | picked in the farm and food trials (deleted 17 December 2026; git history keeps them) |
| `DRINK_PER_HEAD` | 1 load | drink's end | picked by hand |
| home brewing, beer | 0.15, 1.0 of `table` | drink a load | picked by hand |
| `FAMINE_LINE` | 0.82 ration | hungry | people.rs |

## What must stay true

- Every set adds up to what `shares` adds up to, none under nothing; content.rs refuses any other. So the budget is spent exactly and more income never buys less of anything (`tests/engel.rs`).
- Food is need 0 and the staple's ration is `subsistence[0]`: the kitchens read `servers[0]` and skip column 0 in `spend_rest`.
- The kitchens replace the curve's food column. **The food entries of `shares`, `shares_rich` and `shares_lean` move nothing a household buys**; to make people eat more or less, change the appetite. Food's floor still counts in the cost of subsistence, which sets `y`.
- A group's food is its own: a full table in one fifth cannot feed another, and milk delivered to one cannot fill another's grain order (`preview_meals` tests).
- Cupboards hold absolute rations, move with a district that changes market (`move_with_cells`), and survive the year's turn. Opening plus delivered equals eaten, lost and closing.
- Only grain the group bought for brewing, and delivered, can be cooked; bought beer cannot.
- The halvings run a fixed count, so the result is the same to the bit on every machine.

## What is wrong with it

The fifths are fixed shares of one purse in every year, not people with incomes. Meat and milk are named by key in the code. The drink's end and the landlords' food end are special cases. The lean runs on the calendar, and the richer set is a judgement. All of it is replaced by **Incomes from work and property, one rule for every need** ([designs/incomes.md](../designs/incomes.md)); the lean's date goes with **No dates left in the rules**.
