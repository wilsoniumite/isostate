# Room let at rent and a limit to food demand

`wants.enabled` is off in the game, in the experimental set and in the Matter world.
The rule lives in `crates/isostate-core/src/wants.rs`, with tests in
`crates/isostate-core/tests/wants.rs`. Its two parts can be tried separately in a run's parameters.

## Why

Households buy every need with a fixed share of their money above the floors: the linear expenditure system
(`econ::les`), with Engel's lean on it (engel.md). Above the floor every need then has a price elasticity of
exactly one, and no need has an end in quantity. Shelter shows it worst. A house stands for sixty years and
more, but here it is bought as a flow every month, at about a fifth of the budget whatever it costs. Where stone
is cheap, households can heap it up. An early Matter world made 4.5 t of
stone a head in 1751 and 9.4 t in 1800. Those totals included every buyer.
And where building work costs more than twelve times stone (the logit's break-even), they heap raw stone at home
instead of paying masons.

## What the switch does

Where a town lets room, its fields can bid only for work its people can
supply. The [limit on land bids](hands.md#what-a-whole-field-can-bid)
also applies to competing uses of a square. Set `hands.feasible_bids=true`
for a comparison with the old households under the same auction. Merely
watching the households or limiting food alone leaves the auction as chosen.

Two parts, each with a lesser switch of its own for the ablation pass, as ground has `room` and `reach`.

### Room (`wants.room`)

Shelter leaves the monthly budget. Each town holds a stock of floor, in m² (`State::wants.room`).

- **The want.** A head wants `h = h_ref × y^eta × (rho / rho_ref)^-sigma` m², where `y` is its baskets a head
  (its budget after the town's ground charge over the cost of the floors, shelter's included: today's
  definition, the one births read), `rho` is the rent of a m² in baskets, and `rho_ref = s_ref / h_ref`. The
  landlords want by the same form at their own baskets. With `eta` 0.7 and `sigma` 0.5, the housing
  literature's elasticities, rent's share of the budget, `s_ref × y^(eta-1) × (rho/rho_ref)^(1-sigma)`, falls
  with income at a given rent and rises when a m² dears in baskets.
- **The rent clears the room.** Each month a town's rent moves a third of the way to the rent at which the room
  wanted equals the room standing (exact, since the want is a power of the rent). Where room is short it is
  shared pro rata; what is not wanted stands empty.
- **Paying.** Households pay the rent of the room they take, never more than half their budget with the town's
  ground charge (ground's cap); the landlords pay theirs, never more than half of theirs; families pay their part
  of their landlords' as they pay their part of the goods. The rent goes into the town's houses' purse.
- **The goods budget** is what is left. The floors and the shares of every set (shares, the richer set and its
  lean, the landlords', and care's rows) lose shelter's and are divided by one less it, so they still add up.
  Nobody buys stone, bricks, timber, lumber, lime or building work to live in.
- **The owners' order.** The price of a m² put up, `c`, is the logit over the goods that build at price over m² a
  unit. The rent that just pays for new room is `u = (r + 1/life + upkeep) × c / 12`, with `r` one over
  `years_purchase` (0.04): a house at rest sells at 14 years' purchase. Each month the owners order the renewal
  of the room let (`let / (12 life)`; empty room is not renewed, and nor is let room beyond what is wanted at
  rent `u`, so where the rent does not pay for new room the room beyond the want wears away), and grow toward the room wanted at rent `u`
  (Tobin's q) over `adjust_years`, counting what is on order; repair is `upkeep` a year of the room let and adds
  no room. The order is asked of the town's builders as one line of the ledger (`Buyer::Houses`, an order for
  plant, served after the day's trade), as far as the purse and the month's rent will pay.
- **Pacing orders** (`wants.paced_orders`, off by default) changes that request only when room is rented.
  At each new market the owners drop last month's unfilled request. No builder has promised to carry it
  out. Missing floor is already in the difference between the target and the room standing. The owners
  ask for one month's renewal and repair, plus the positive difference divided by the months in
  `adjust_years` (at least one month). The same fraction applies to both an old shortage and a new one.
  This keeps a queue of several years' work from entering the price calculation as one month's demand.
  The purse keeps money for the balance of this month's order and one month's repair. All other payment,
  allocation and wear rules are unchanged.
- **Delivery and wear.** The room wears a month of its life, then what the builders handed over meets the
  month's repair first and the rest is put up. A town at rest stays at rest to the last digits.
- **The purse.** It pays the builders as they deliver, keeps the value of what is on order and of a month's
  repair, and pays the rest out to the owners as house rent is paid (the families' town cells first, then the
  landlords, or the fund under the commons). `econ::money_total` and the year-end books count it.
  The books show households' and landlords' gross room rent against the shelter need. On the island's income
  and spending accounts they count the owners' distribution as town rent, repairs as a separate outlay and
  only added floor space as investment. The change in the purse is saving. Counting tenants' payments again
  in spending would count the same money twice. The distant farms' spending weights also include room rent.
- **The opening.** A town opens at rest in the first month it is played, at that month's budgets: its room what
  is wanted at rent `u`, its rent `u`; and again at the warm-up's end, at the prices the warm-up settled on and
  its last month's baskets, with nothing on order (`wants::after_warmup`). This keeps a short-lived starting
  quote from setting the island's floor stock for decades. The owners keep the money in their purses.
  The first works are sized at 2.1 baskets a head (`sim::seed_firms`)
  without shelter's floor and share, less the rent, and with the builders' rest order added. A town founded later
  takes its donor's rent and its first heads' shacks at `h_ref` a head (counted: `wants_shacks`).
- **The town's ground charge is unchanged**, the towns' charge to 1900 and ground's clearing rent from 1901
  (ground.md), and is read as the site's rent; the room's rent is the house's. Both are paid from 1901 and the
  overlap is measured, not refused.

### Ends (`wants.ends`)

A need may have an end, the quantity a head a month at which one more unit is worth nothing (`[services] ends`
in the content). The utility a head is

    U = sum over s of  b_s [ ln(q_s - g_s) - (q_s - g_s) / H_s ],   H_s = end_s - g_s  (infinite: no end)

where `b_s` are the shares the system would spend by (Engel's lean and care's rows included), so the money above
the floors is spent `e_s = b_s / (lambda + c_s)` with `c_s = b_s / (unit_s H_s)` and `lambda` the one root of
`sum e_s = X`, found by sixty halvings of its logarithm between the open needs' shares and all the shares over
the money (`wants::spend`). The money is spent exactly, nothing falls as income rises, no need reaches its end,
and the money a need near its end no longer takes goes to the needs with no end by their shares. With no end
anywhere the code calls `econ::les` or `engel::les` itself, to the bit. The game's content gives food alone an
end; warmth waits until light is a need of its own (gas, oil and electric light never saturated).

Off, every hook returns at once, the state stays empty and nothing of the run changes. The rule draws no random
number.

### Grain for meals (`wants.meals`)

A household can buy grain to eat and grain to brew. Both
orders reach the merchant as one bill for grain. Ordinarily
every unit that comes home counts towards the food floor.
With `wants.enabled` and `wants.meals` on, only the part
bought for meals counts. The trial can be run with or
without a limit on food demand and with or without rent.

For each good supplying food, take the town's share of its
food order that went to that good. Multiply by the fraction
of orders the merchants filled for the good. The sum gives
the fraction of the meal delivered. If two thirds of the
meal was to come from grain and only half the grain was
available, that grain supplied a third of the meal.
Nothing changes hands twice. The payments and quantities
stay as they were. The change is in the food reading and
hence in hunger and population. It gives no food credit to
either home brew or bought beer.

The two measures in the facts, `wants_food` for meals and
`wants_food_all` for all uses, keep their meanings on either
setting. As before, the food floor is reckoned for at least
one head in a town with a fraction of a person.

### Eating before brewing

Count a year with hunger when an established town gets less
than 82% of its food floor in at least one month. Sum those
years over the eight starts of each kind from 1901 to 2050.
All four comparisons include rent and the limit on food
orders. The last two columns refresh the building order.

| World and start | All grain | Meals only | All grain, fresh order | Meals only, fresh order |
|---|---:|---:|---:|---:|
| Game, settled | 23 | 165 | 20 | 141 |
| Game, landfall | 6 | 110 | 9 | 55 |
| Matter, settled | 94 | 413 | 78 | 574 |
| Matter, landfall | 46 | 118 | 37 | 190 |

The meal order and the brewing order are filled in the same
proportion. This can leave most of the grain in the kitchen
earmarked for brewing when the family is short of food.
In February 1964 on settled 7, Ivelstrand ordered 1.70 units
of grain a head for meals and 216.53 to brew. Each person
received 21.76 units. Only 0.17 went to food.

In the 30-good world on this island with the ordinary building
order, counting all grain gave two years with hunger. Counting
only the meal on that same history gave 97. Allowing the change
to affect population and trade gave 91. Most of the difference
comes from the way we count the grain on the table.

With `wants.enabled`, `wants.meals` and `wants.meals_first` all
on, households may take grain they bought for brewing to make
up the meal as far as the floor or the meal order, whichever
is lower. Its cost moves from drink to food. No one can take
another buyer's grain. The rule leaves purchased beer and
grain sold to a brewer alone.

This brought the count back to two years. Across all 97,680
town-months of this comparison, purchases of grain, the price
paid, population and the depth of any shortage agreed with
the all-grain history. The use of the grain changed in 2,261
town-months. The separate measure `share_table_grain` still
counts the possible drink in all grain bought by households
and landlords.

## The numbers

| name | value | what |
|---|---|---|
| `h_ref` | 8 m² | the room a head wants at one basket and the reference rent |
| `s_ref` | 0.06 | rent's share of the budget there (the 1790s' 4-8 per cent) |
| `eta` | 0.7 | room's income elasticity |
| `sigma` | 0.5 | room's price elasticity |
| `upkeep` | 0.015 | repair a year, of the room let's cost |
| `adjust_years` | 5 | the years over which the owners close the gap to the room wanted |
| content `ends` | food 1.7 a head a month | about 3,350 kcal a day: a head's food supply in a rich country today |
| content `room.life` | 60 years | matter's dwelling |
| content `room.builds` | building 0.05 m² a unit | the masons' 51 kg a unit, against about a tonne of wall a m² of floor |

`wants.facts` (off) gives the rule's facts with the rule off too, for an island to set beside one with it. The
world's content lays no needs of its own: its building work is defined as the kilograms the game's own card puts
in place (docs/worlds/matter.md, "Units"), so its m² a unit is the game's, and it keeps the game's food end,
calorie for calorie.

### Where the numbers come from

- [Harris, Floud and Hong, Table 1](https://strathprints.strath.ac.uk/50435/) estimate 2,977 kcal a day
  per person in 1909–13, including children. The [FAO supply series](https://ourworldindata.org/grapher/daily-per-capita-caloric-supply?country=~GBR)
  puts the UK near 3,330 kcal in 2018. Food available includes waste. The 1.7-unit end is a round estimate for
  purchases, and rich countries can exceed it.
- [Davies, table 4.1](https://research-information.bris.ac.uk/files/34489335/288471.pdf#page=116)
  finds rent took 6.43% of 78 southern English labouring families' spending in 1787–93.
  [Engel's Belgian budgets, table 6 reproduced in Pope, table 1](https://website-files-bucket.s3.us-west-2.amazonaws.com/articles/article_pdfs/Engel%E2%80%99s_Law.pdf#page=7)
  give housing 8.33–9.04% across three groups. [Glennerster and colleagues, table 6](https://eprints.lse.ac.uk/3913/1/One_hundred_years_of_poverty.pdf#page=56)
  report 18% for York's poorest fifth in 1899 and 13% in the highest group.
- [Mayo's review, p. 103](https://sites.socsci.uci.edu/~jkbrueck/course%20readings/mayo.pdf#page=9)
  puts renters' permanent-income elasticity at 0.25–0.70, mostly 0.3–0.5. The rule takes the high end.
  [Hanushek and Quigley, table 1](https://hanushek.stanford.edu/sites/default/files/publications/Hanushek%2BQuigley%201980%20REStat%2062%283%29_0.pdf)
  find price elasticities of −0.36 and −0.41 in their extended model. The two powers are estimates for floor
  area using studies of housing services, which include quality and location.
- [Duncan, pp. 140–41](https://electricscotland.com/agriculture/The%20Scottish%20Journal%20Of%20Agricultre%20Vol-xiii1.pdf#page=158)
  reports Scottish farm cottages around 1813 with footprints of 27–40 m². Four or five occupants would
  have 5–10 m² each, with storage included. [DIW's German figures](https://www.diw.de/documents/publikationen/73/diw_01.c.993926.de/dwr-26-01.pdf#page=4)
  give 18.4 m² per person in 1956 and 49.2 in 2024.
- The [UK national accounts, tables 1 and 2](https://www.ons.gov.uk/economy/nationalaccounts/uksectoraccounts/articles/nationalaccountsarticles/changestothecapitalstockestimationmethodsforbluebook2019)
  changed dwellings' assumed service life from 59 years to 50. The 60 years here is Matter's common
  life. The annual loss of 1/60 of standing floor is an assumption about wear.

## Facts

The rule or `wants.facts` gives these figures in 1750, 1751, 1800, 1850, 1900, 1950, 2000 and the run's last
year. Quantities are per head per year unless stated otherwise.

- `wants_stone_made_Y` counts stone output in tonnes. The purchases are split into `wants_stone_hh_Y`
  (households and landlords), `_builders_Y` (the builders' inputs), `_works_Y` (other works' inputs and
  all plant orders) and `_others_Y` (the land, the lorries, the ways, the university and the houses' owners).
- `wants_material_Y` counts tonnes of house material bought for shelter. It includes building work
  at the builders' tonnes of inputs a unit.
- `wants_food_Y` counts what the food need received a head a month in grain units. `wants_food_asked_Y`
  counts orders before shortages. `wants_food_all_Y` counts all purchases that could serve food,
  including grain for brewing. This last quantity enters `food_ratio`.
  `wants_baskets_Y` counts baskets a head.
- `wants_building_made_Y` counts building work made in the year, in units a head.
- With the books, `wants_cart_stone_Y`, `wants_cart_clay_Y` and `wants_cart_grain_Y` are the shares of the
  carting bill for bringing each from its land sector to market. `wants_builder_share_Y` counts hands
  making building work as a share of hands in work.
- With room on, the figures include `wants_room_hh_Y` and `wants_room_lords_Y` (m² a head), `wants_rent_share_Y` (households' room rent
  over their budget), `wants_rent_towns_Y` (the townsfolk's ground charge and room rent over their budget),
  `wants_rent_country_Y`, `wants_empty_Y` (vacant share at letting, before wear and delivery),
  `wants_built_Y`, `wants_renew_aim_Y` and `wants_repair_Y` (m² per head in the year),
  `wants_years_purchase_Y`, `wants_cost_wage_Y` (a m² put up, in months of the wage), `wants_invest_gdp_Y` (the
  owners' investment in floor space over the books' income), `wants_repairs_gdp_Y` (repairs over the same
  income), `wants_schwabe_Y` (across towns, the correlation of the logarithms
  of rent's share and baskets a head, negative where it falls with income), and `wants_shacks` (the room
  given to new towns over the room standing at the end).
- `wants_d_..._Y` supplies the charts every tenth year. `wants_building_saw` is the root mean square
  proportional departure of each year's building from its centred five-year mean.

## What a sweep showed

In December 2026, before putting the limit on land bids into the housing trial,
we tried six families over the eight gate areas on both starts through 2050.
The Matter trial used the established-works prices and opening stocks of 87db3f8c, with room for
500,000 works. Both parts of the rule were tried together and separately. The comparisons below give
settled then landfall. They use completed areas. One of the eight landfalls stopped when both parts
were on. Watching the old rules alone changed no annual row in either the game or Matter.

| Matter | Settled | Landfall |
|---|---:|---:|
| Stone made in 1800, old rules, tonnes a head | 10.16 | 4.70 |
| Stone made in 1800, room alone | 1.55 | 0.63 |
| Stone made in 1800, food's end alone | 8.28 | 5.56 |
| Stone made in 1800, both changes | 1.01 | 0.43 |
| Stone made in 1850, both changes | 1.36 | 1.41 |
| Food received in 1751, old rules, grain units a head a month | 1.72 | 2.16 |
| Food received in 1751, room alone | 1.76 | 2.05 |
| Food received in 1751, food's end alone | 1.37 | 1.40 |
| Food received in 1751, both changes | 1.37 | 1.39 |
| Room let to households in 1800, both changes, m² a head | 6.33 | 3.81 |
| Country rent in 1800, both changes, share of household budget | 24.8% | 29.8% |
| Room let to households in 2050, both changes, m² a head | 119.5 | 107.3 |

The old households and landlords bought 8.72 and 4.33 tonnes of stone a head in 1800.
They buy none directly with room on. By 1900 other works and orders for plant still buy
3.60 and 3.40 tonnes a head with both changes on. Stone's share of the carting bill for bringing
it to market falls below 7% in 1800 and 1900. The carters' share of hands falls by less than a
third on average on either start. Grain alone accounts for about a quarter of the bill in 1800.

In the game the same rule gives too little room, just 2.08 and 1.80 m² a head in 1800. A square
metre then costs 17.1 and 15.5 months' wages. The settled households ask for and receive only
0.83 grain units a head in 1750, below the subsistence floor. Room alone gives 0.82 and food's
end alone 1.12. The shortfall under room is already in what they can afford to order. With both
parts on, four of the twelve standing facts remain inside their tolerances on settled and five
on landfall. The switches stay off.

## Repeating the trial with the limit on land bids

Every island here reached 2050 with the [new bids](hands.md#when-a-pasture-bids-with-hands-it-cannot-hire).
The world, six families and two starts are as above. Turn on
`wants.enabled` and leave the other settings alone. Then repeat
with `wants.paced_orders = true`. The table gives the mean across
the eight areas. The rent here is for room alone. The count of
years with hunger is the total over all eight histories.

| Matter | Settled | Orders paced | Landfall | Orders paced |
|---|---:|---:|---:|---:|
| Floor occupied in 1800, m² a head | 5.82 | 6.88 | 3.66 | 4.39 |
| Cost of a m² in 1800, months of wages | 2.56 | 2.26 | 3.65 | 3.26 |
| Rent as a share of the household budget in 1800 | 23.7% | 23.7% | 30.1% | 28.3% |
| Floor occupied in 2050, m² a head | 118 | 193 | 107 | 115 |
| Years with hunger from 1901 to 2050 | 94 | 78 | 46 | 37 |

A new order each month keeps a builder from counting the same
shortfall over and over. On settled 7, in 1800, the order in hand
fell from 301 months of deliveries to less than two. The household
got 6.07 m² a head in place of 4.93. Across the islands the lower
cost of a square metre bought more room on average, with little
change in the share of the budget spent on rent.

The food limit matters to this result. With room alone, refreshing
orders moved the settled average in 1800 from 6.50 to 6.47 m².
On landfall it moved from 4.09 to 4.47. There were 52 years with
hunger after 1900 on landfall in place of 47.

In the game with the food limit, the same change gave settled
households 2.07 m² in place of 2.08 in 1800. They received 0.835
units of food a head a month in 1751 in place of 0.837. A shorter
order book does little for a household short of food there.

## What worries me

- The amount of floor a unit of building buys is a guess. In Matter the cost of a square metre
  falls from 2.47 and 3.48 months' wages in 1800 to 0.73 and 0.28 by 2050. Very high purchasing
  power then buys enormous houses, especially for landlords. The rents exceed the historical shares
  of early household budgets, and in 1900 their share tends to rise with income across towns on both starts.
- The half-budget cap applies to households pooled across the town and its countryside. The
  town reading apportions room rent with population and gives the ground charge to townsfolk
  alone, so that subgroup's estimated rent share can exceed half.
- A household buys grain for food and to brew at home. The food limit applies to the first order.
  Once the orders are combined, `food_ratio` gives every raw grain unit a full unit of food credit.
  Home brewing also serves 0.15 units of drink and groceries per grain unit. Bought beer serves
  that need alone. With both changes on in Matter in 2050, households receive 1.52 and 1.45
  grain units a head a month for food. Brewing adds 1.98 and 0.49 to the food reading.
  These credits have no allowance for losses in brewing or the food value of bought drink.
- Before the limit on bids, Matter landfall 39 with both changes stopped at the fourth money check in 1964. Pasture bids
  counted on far more hands than the town could supply. Three established service works then
  owed about 211 trillion a month in ground rents, against net island money of 3.78 million.
  The discrepancy exceeded the money tolerance. The houses' purses remained positive.
  In a separate trial bounding the bids by available labour, the same island reached 2050
  but lost most of its population after 2000.
