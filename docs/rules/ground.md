# Ground: the growing town after 1900

After 1900 a town's room is a market: rent clears the room that is built, a town reaches only so far from its centre, builds higher where rent is high, and people and work gather in the towns whose works grow.

## How it works

The code is `ground.rs` and `city.rs`; each rule acts only after its `from` (1900). Town ground itself, and the old rent bill, are in [towns.md](towns.md).

1. **Taking over** (`ground::year_end`, at the end of `towns::update_urban`). At the end of 1900 each town's bill over its room is kept as its rent a unit of room, `rent0`, with that day's long-run anchor (`anchor0`); a town founded later takes its own at first sight. A unit of room is room for one person at the ceiling of 1900. A cell no town holds loses its `dens` and its fill.
2. **Room by what is built** (`ground::ceiling_year`, `ground::dens_of`, read in `towns::update_urban`). From the yearly step of 1901 a cell's ceiling is read at 1900, and its room is multiplied by its `dens`.
3. **Building higher** (`ground::year_start`, before the towns grow). Each town cell's `dens` moves by at most `dens_rate` of itself a year toward the square root of its rent a unit of room over its town's `rent0`, both over the anchor. It stays between 1 and `floors + (floors_frame - floors) x know`, where `know` is the town's knowledge of the method `steel_frame`. A cell's rent is the town's, shared by `1 - distance / fringe` and weighted by room, so the centre builds up first.
4. **The tramway** (`ground::year_start`). Found on the whole island in the first year the `electricals` made since the start reach `tram_floor` a head.
5. **Reach** (`ground::reach_of`). A cell may join a town only within `reach_walk` cells of its centre, in a straight line across land or water. Once the tramway is found and the town has `tram_people` townsfolk, the limit is `reach_tram`. Ground held beyond reach in 1900 stays the town's.
6. **Filling** (`ground::square_bid`, `ground::clear_room`). A town bids its mean rent a unit of room times the room of a whole square (less the works' part) for each square it takes. Where that bid is at least `outbid` times `towns::plough_rent`, the square is built whole at once, less `park`. Otherwise it fills in with age, so a town on cheap ground still spreads in ribbons.
7. **Rent that clears** (`ground::month`, called from `econ::step_month` before the households spend). Take `n` townsfolk, a budget `b` a head, `C` the cost of the subsistence bundle at the town's prices, `spare = b - C`, room `S` and `e = room_elasticity`. The reference rent `ref` is `rent0 / anchor0 x` today's anchor. The rent aimed at is `(n beta spare ref^(e-1) / (S - room_min n (1 - beta)))^(1/e)`. Where the denominator is not positive, the aim is the rent at which they would pay half their budget. The month's rent moves a third of the way to the aim. Each head pays `rent room_min (1 - beta) + beta spare (rent / ref)^(1-e)`, at most half its budget. The charge moves from the old bill to this one over `blend_years`: `w = (year - from) / blend_years`.
8. **People follow jobs** (`city::pull`, from `people::migration`). From the yearly step of 1901 migration weighs each town by `wbar x (1 + jobs x new)` in place of income a head. Here `new` is the growth in the town's works' hands over the year, over its people of working age (`who_works::hands`), held between 0 and a half. The step of 1900 only stores each town's hands. The rest of migration is in [people.md](people.md).
9. **Work gathers** (`city::year_scale`, in `sim::yearly`). Each year every town gets a factor `(max(U, 1000) / size)^p` on its works' productivity, `U` being its townsfolk. The power `p` rises from nothing to `power` over `ramp_years` from 1901. `firms::update_productivity`, `firms::evaluate_sites` and `entry::could_pay` all read the same `State::city.scale`.
10. **What the record keeps.** A record past 1900 has four layers (`record::GROUND_LAYERS`): `dens`, `value` (`ground::land_value`), `fill` (`ground::built_share`) and `park`. The gauges' `fork_room` is the wage over the rent of room ([gauges.md](gauges.md)).

## Its numbers

| Name | Value | What it does | Source |
|---|---|---|---|
| `ground.from`, `city.from` | 1900 | the last year of the old rules | picked by hand |
| `blend_years` | 20 | years over which the charge moves to the new rent | picked by hand |
| `room_min` | 0.3 | units of room a head at least | picked by hand |
| `beta` | 0.09 | share of the spare budget spent on room, at `ref` | picked by hand |
| `dens_rate` | 0.02 | of itself a year | picked by hand |
| `floors`, `floors_frame` | 1.5, 3 | the top of `dens`, without and with steel frames | picked by hand |
| `reach_walk`, `reach_tram` | 5, 8 | cells from the centre | the design; a walk of five held nine tenths of town ground in 1900 |
| `tram_people` | 30,000 | townsfolk for trams | picked by hand |
| `tram_floor` | 0.02 | `electricals` made a head | the office machines' floor: the electric drive's threshold of 15,000 made, over island 7's people in 1893 |
| `park` | 0.1 | share of a square built whole kept open | picked by hand |
| `outbid` | 1 | the town's bid over the plough's for a whole square | picked by hand |
| `jobs` | 2 | how much new hands raise the pull | picked by hand |
| `power` | 0.07 | 5 per cent more a works for a doubling of its town | picked by hand; real cities are put at 2 to 8 per cent a doubling (no reference kept) |
| `size` | 20,000 | townsfolk at which the factor is 1 | picked by hand |
| `ramp_years` | 10 | years for the power to rise | picked by hand |
| `room_elasticity` | 0.5 | held to 0.05 to 1; 1 is a fixed share on room | picked by hand |

## What must stay true

- Nothing acts in the yearly step of 1900 or before; `tests/years.rs` lists both `from`s.
- The order holds: `year_start` before the towns grow, `year_end` after their bills are set, `month` before the households spend, and `year_scale` before `firms::update_productivity`.
- One factor, `State::city.scale`, is read by productivity, by the reckoning of sites and by entry's bound, so a works is planned at the productivity it will have.
- Filling prices a square at the town's mean rent. The share by `1 - distance / fringe` prices the edge at nothing by construction, so under it no edge square would ever outbid the plough.
- **Why the burden is flat with `e` at 1.** A town's room follows its townsfolk, so rent over budget is about `beta (b - C) / b x S / (S - room_min (1 - beta) n)`, a constant whatever the wage. Rent rises only where a town presses on its ground. That is why `room_elasticity` is under 1: without it no town's ground grew dear enough for `dens` to pass 2.
- The pull reads the wage a job pays, not income a head. Local prices keep income a head within a few per cent across towns, so with income alone nobody moves and the towns stay alike.
- A larger `power`, or a migration that reaches the whole island, made a larger first city but a wage in 2050 below that of 1970. Raise either only with that in view.
- The tramway is not an invention of the tree: one added would change the record of inventions and draw from their random stream every year.
- A record past 1900 packs residents in sixteens, to 4,080; a cell at 1900's ceiling built up threefold (4,300) would saturate.
- A save keeps `State::ground` and `State::city` with the rest of the state (`state_file.rs`).

## What is wrong with it

- It starts on a date and eases in over fixed years (1900, 20 and 10). It should start from a cause, such as towns pressing on their ground. Replaced by "No dates left in the rules" in [ROADMAP.md](../ROADMAP.md).
- Two rent rules run side by side. The old bill by the head ([towns.md](towns.md)) is still reckoned, still shares rent by distance, and still prices the works' sites (`towns::price_ground` reads `town_ground_rent`). Replaced by "Towns by cause" and "Prices that ration".
- One kind of household bids for room. Landlords and the middling sort do not bid. Replaced by "Incomes from work and property, one rule for every need".
- The pull reads the money wage. A town whose wage is high because its prices are high draws people as readily as one whose works want hands.
- The gains of size are one power on townsfolk; the tops of `dens` are by hand, not what frames and lifts allow; reach runs straight across water; trams come from electrical goods made, not from knowing trams.
- On some islands the first city lost half its townsfolk within a decade, as another town took its district's lead. Not traced.
