# Towns: town ground that is kept

A town keeps the ground it builds on and grows outward from it, one square at a time, the cheapest to reach first.

## How it works

`towns::update_urban` (towns.rs) runs once a year from `land::update_land_use`. After 1900 [ground.md](ground.md) steers its room, reach and filling. Founding is in [towns-founded.md](towns-founded.md).

1. **Blocked:** the sea, land of a mine's sector (`land::mine_use`), a pit head at work (`mines::blocks_town`).
2. A cell whose market town (`State::catch`) changed goes to its new town and keeps its year; one with no market is given up.
3. **Townsfolk:** people times `0.04 + 0.8 x` works' hands over hands of working age (`who_works::hands`), held to 0.06 to 0.95; university students all count. `State::urban_pop` is `smooth` of last year's plus the rest of this year's.
4. **Room** (`towns::room_at`): `d_new` the year a cell joins, filling in as `1 - exp(-age / tau)` toward the ceiling `d_old + d_old_growth x` years since the start. A cell wholly under works keeps `works_room` of it (`towns::room_beside_works`).
5. **Growth:** while the townsfolk outgrow the room, the town takes its best free neighbour (of the eight round its ground, in its market area, not blocked; a pit is grown round). Best is `-cost + 0.8 jitter + 0.4` by coast or river, so towns grow in ribbons along roads and shores.
6. **First towns,** before the first recorded year: they fit their people exactly, and their cells are dated from the centre out, the newest `back_years` before the start, the centre `BACK_SPAN` more.
7. **Decline:** under `empty` of its peak townsfolk for `DECLINE_YEARS` running, a town gives up its newest cell, one a year; each takes its share off the peak.
8. **Rent:** residents are shared by room and pay `urban_rent_rate x` the wage, falling as `1 - distance / fringe`. The floor is the cell's rent under the plough (`towns::plough_rent`: farm, pasture, wood). Residents pay `max(houses, floor x min(people / room, 1))`; a works' yard pays the whole `max(houses, floor)` (`State::town_ground_rent`). The bill, `State::urban_rent`, is paid in `econ::step_month`, at most half the budget.
9. **A new town's first year** (`towns::new_town_year`, `sim::yearly`): after the foundings and before the market areas are redone, it gets its donor's mean wage and prices.
10. **Ground for works** (`towns::price_ground`): on town ground, `town_ground_rent`; elsewhere a cell three fifths under works costs its open-land rent, pits included (`towns::open_rent`).
11. **Record:** `built`, `res`, `works` a cell a year (`record::TOWN_LAYERS`, `record::TownBytes`).

## Its numbers

| Name | Value | What it does | Source |
|---|---|---|---|
| `d_new` | 300 | room the year a cell joins | by hand |
| `d_old` | 530 | the first year's ceiling | as many first cells as the old yearly pick |
| `d_old_growth` | 6 | the ceiling's rise a year | town ground fivefold by 1900 (30-goods game) |
| `tau` | 30 | years to fill 63 per cent | by hand |
| `works_room` | 0.5 | room left under works | by hand |
| `smooth` | 0.5 | weight of last year's count | by hand |
| `empty` | 0.6 | share of the peak that starts decline | by hand |
| `DECLINE_YEARS` | 15 | years before a cell goes | by hand; 7 to 30 moved nothing |
| `back_years`, `BACK_SPAN` | 60, 40 | age of the first towns' ground | by hand; `BACK_SPAN` 20 to 80 moved nothing |
| townsfolk share | 0.04, 0.8, 0.06-0.95 | townsfolk from works' hands | by hand |
| score | 0.8, 0.4 | jitter, water beside | by hand |
| `urban_rent_rate` | 0.12 | the wage paid as rent at the centre | by hand |
| open-land floor | 0.6 | works' share priced as open land | where the land rule leaves no other use |

## What must stay true

- Nothing here moves money and no random stream is drawn.
- `tests/towns.rs`: the sums, the floor (a pit's bid leaves a town's rent alone, a farm's moves it, an emptied town pays in proportion, a yard pays the whole), a town with nowhere to grow, decline one cell a year, the record's layers.
- Decline is against the peak of people, not room: against room a town standing still was found wanting as its old ground filled in, and cells came and went.
- Pits are left out of the floor. With them a town on coal paid half its wages in rent in a dear year, a hamlet on a coalfield several times its wages.
- In an emptied town the floor falls with the people, or the few left pay the farm rent of empty ground, more than their wages.
- A yard pays for the housing it displaces, or a cell half under works is half price.
- `new_town_year` runs after both foundings and before the market areas are redone (the donor is last year's). Without it a new town's wage is nothing, its land is priced as if labour were free (rents of 1e9), and entry founds works there with unpaid hands. That accident once started the island's industry.
- With `d_new` near 0 towns take the whole island and wages fall to nothing.
- Read wages as twenty-year means: one year's real wage moves by a fifth.
- `towns.decline_years` and `towns.back_span` are refused (`params::RETIRED`).

## What is wrong with it

- The ceiling rises with the calendar until 1900, not with what is built; townsfolk are a formula of works' hands; rent is a fixed share of the wage. Replaced by "Towns by cause" and "Prices that ration" in [ROADMAP.md](../ROADMAP.md).
- Town ground is taken whole from the plough: a square of 300 people on four square kilometres grows nothing. Smaller squares ([squares.md](squares.md)) are where that would mend.
- A new town's first year uses its donor's prices whole, so its land is priced as if beside the old market and its few townsfolk can be billed near their whole wage. `prices::found_town` takes the carriage off; `new_town_year` does not.
- Works crowd the centre, since rent is small beside wages and the walk is shortest there.
- The sea is not grown round: a harbour town on a spit could run out of neighbours.
