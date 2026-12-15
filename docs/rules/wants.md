# Needs with an end: room let at rent, and food's end

`wants.enabled`, off in the game's rules, and not in the experimental set. The code is
`crates/isostate-core/src/wants.rs`; the tests are `crates/isostate-core/tests/wants.rs`. Built on 15 December
2026. It is judged in the matter world first (`data/worlds/matter`, docs/worlds/matter.md), and it joins the
game when the game's content becomes the world's.

## Why

Households buy every need with a fixed share of their money above the floors: the linear expenditure system
(`econ::les`), with Engel's lean on it (engel.md). Above the floor every need then has a price elasticity of
exactly one, and no need has an end in quantity. Shelter shows it worst. A house stands for sixty years and
more, but here it is bought as a flow every month, at about a fifth of the budget whatever it costs. Where stone
is cheap, households heap it up: in the matter world, whose hours make stone nearly free, they took 4.5 t of
stone a head a year in 1751 and 9.4 t in 1800, against history's 0.2-0.5 t of house material a head about 1800.
And where building work costs more than twelve times stone (the logit's break-even), they heap raw stone at home
instead of paying masons.

## What the switch does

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
- **Delivery and wear.** The room wears a month of its life, then what the builders handed over meets the
  month's repair first and the rest is put up. A town at rest stays at rest to the last digits.
- **The purse.** It pays the builders as they deliver, keeps the value of what is on order and of a month's
  repair, and pays the rest out to the owners as house rent is paid (the families' town cells first, then the
  landlords, or the fund under the commons). `econ::money_total` counts it. The books take what the owners are
  paid as town rent, and their building as investment.
- **The opening.** A town opens at rest in the first month it is played, at that month's budgets: its room what
  is wanted at rent `u`, its rent `u`; and again at the warm-up's end, at the prices the warm-up settled on and
  its last month's baskets, with nothing on order (`wants::after_warmup`). The first month's prices are the
  content's own, and in the matter world building work stood at about forty times its base price by the
  warm-up's end: opened at the base price alone, the island had 47 m² a head in 1751. The first works are sized at 2.1 baskets a head (`sim::seed_firms`)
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

### Sources opened

- Food's end: Harris, Floud and Hong, "How many calories?", *Research in Economic History* 31 (2015): calories a
  day *a person* (the whole population) 2,439-2,633 in 1800 and 2,977 in 1909/13; the United Kingdom's food
  supply a head today, about 3,340 kcal (FAO's balances, as Our World in Data gives them). The end is the
  asymptote of what a head buys, so it lies above both: 1.7 is kept.
- Rent's share: Rowntree's York minimum of 1899, rent 4s of 21s 8d a week (18 per cent), and Shergold's
  Birmingham budgets of 1901-14 (17.7 per cent), as summarised secondhand.
- The elasticities: Carliner's income elasticities, about 0.5 for renters and 0.6-0.7 for owners on permanent
  income, and Mayo (1981) and Quigley, both elasticities well under one, as summarised in the literature.
- Room a head: Germany 47.4 m² in 2020 (Destatis, as the Umweltbundesamt tabulates it) and 18.4 m² in 1956 (DIW).

None of them moved an anchor.

## Facts

Given where the rule is on, or `wants.facts` is set: in 1751, 1800, 1850, 1900, 1950, 2000 and the run's last
year, a head and a year unless said:

- `wants_stone_made_Y`, and the stone bought by `wants_stone_hh_Y` (households and landlords), `_builders_Y`
  (the works that make building work), `_works_Y` (every other works' inputs and plant) and `_others_Y` (the
  land, the lorries, the ways, the university and the houses' owners), in tonnes;
- `wants_material_Y`: house material in tonnes: goods with a mass bought for shelter, and the building work
  bought for it at its builders' tonnes a unit;
- `wants_food_Y`: the food need's quantity a head a month (grain's units), and `wants_food_all_Y`, all that the
  goods that serve food served a head, whatever they were bought for (grain for home brewing among it: today's
  `food_ratio` reads that); `wants_baskets_Y`: baskets a head;
- `wants_building_made_Y`: building work made, units a head;
- under room: `wants_room_hh_Y` and `wants_room_lords_Y` (m² a head), `wants_rent_share_Y` (households' room rent
  over their budget), `wants_rent_towns_Y` (the townsfolk's ground charge and room rent over their budget),
  `wants_rent_country_Y`, `wants_empty_Y`, `wants_built_Y`, `wants_renew_aim_Y` and `wants_repair_Y` (m²),
  `wants_years_purchase_Y`, `wants_cost_wage_Y` (a m² put up, in months of the wage), `wants_invest_gdp_Y` (the
  owners' building over the books' income), `wants_schwabe_Y` (across towns, the correlation of the logarithms
  of rent's share and baskets a head: below nought where it falls with income), and `wants_shacks` (the room
  given to new towns over the room standing at the end);
- `wants_d_..._Y` every tenth year, for the charts; `wants_building_saw`, how far a year's building strays from
  its five-year mean.

## What a sweep showed

(Filled in from the verdict's runs below.)

## What worries me

(Filled in below.)
