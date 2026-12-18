# The state's ways: trunk roads between the large towns, and bypasses

The treasury buys road-making: it betters the way between two large towns into a trunk road where the traffic pays, and cures a town on a trunk road with a way round or a wider high street.

## How it works

All in highways.rs. `highways::yearly` runs at each year's end after the warm-up, only with `state.enabled`.

1. **Watched first.** `through` walks each trade between two towns along the seller's tree and adds its weight on every square of a third town's ground it passes by cart: the through traffic of each square and town.
2. **The budget.** `WORKS_SHARE` of last year's pay, less the works in hand.
3. **Trunk roads** (`plan_trunk`), from the end of `highways.trunk_from`, or from the motor vehicle's find under `lorry.from_motor`. The large towns are those with `LARGE` of all townsfolk or more, the `LARGE_MOST` largest (`large_towns`). For each pair it takes the cheapest way over the ground (`ground`: no trains or boats). The squares to better are those not yet trunk road and not a third town's ground, where the old road is a high street and is left alone.
   - *Gain a year*: each square's weight by road (`hw.wear`, what wore the roads) × `longrun::freight` × what a trunk road takes off its cost; plus the ford or ferry charge on the links it bridges.
   - *Cost*: each new link at the bill of its course as a trunk road (`courses::price_trunk`: `SURFACE` a km and its earth, [courses.md](courses.md)) at the month's wage of the town that buys for it, plus a bridge on every link that fords or ferries. With no course, the surface on the straight line. A way whose least cost (`way_floor`) fails the hurdle is not priced further.
   - Ways that save `HURDLE` of their cost a year are put in hand best first, while the budget lasts; the first of a year goes ahead even if it alone costs more, and takes as many years (`months_for`). Each link is laid on the course it was priced by (`courses::plan`).
4. **Bypasses** (`plan_bypass`). For each town on a trunk road open all its length outside the towns, with through traffic on its stretch, two cures are priced:
   - *a way round*: the cheapest way outside every town's ground from where the trunk road enters the town to where it leaves, at its courses' bills, its bridges and the land it takes (`LAND_TAKEN` of each square's value at `years_purchase`). It saves the through traffic what crossing the town costs over going round on trunk road.
   - *widening the high street*: `FRONTAGE` of the houses' value along it and half its courses' bills. It saves every load over those squares what a trunk road takes off.
   The better one is built where it saves `HURDLE` a year.
5. **Building** (`put_in_hand`). A works is a road works (`ways::ROAD`, serves `TRUNK`, `BYPASS` or `WIDEN`): stone bought at the market of the town whose district holds the squares, `WAGES` on each shilling of it paid to that town's men, taken from its farms and works as menders are ([crossings.md](crossings.md)). Each month (`highways::month`) `fund` pays each works its coming month's bill out of what the treasury holds above a month of schools, pensions and the university; it never borrows. `purse::close_year` adds next year's bill to next year's spending (`spend_next`): the rate on pay rises to meet it ([state.md](state.md)).
6. **On the graph.** `highways::graph` (from `haulage::build_graph`) prices every land edge touching a trunk square at `trunk_mult`: a turnpike's cost, less a third of it on the share of hauling the lorries did last month (`motor_share`, [tasks.md](tasks.md#the-lorry)). A horse goes no faster on a surfaced road; a motor does.
7. **The record.** `mark` sets 64 in a trunk square's road byte, 128 in a bypass's.

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `highways.trunk_from` (`TRUNK_FROM`) | 1909 | first year at whose end a trunk road is put in hand | the year of Britain's Road Board |
| `TRUNK_MULT` | 0.2 | a trunk square where every load goes by motor, against a turnpike's 0.3 | picked by hand |
| `SURFACE` | 360 | hand-months to surface a km, a third stone, two thirds wages | a fifth of a 1920s arterial road on new ground |
| `WAGES` | 2 | shillings of wages on each shilling of stone | picked by hand |
| `HURDLE` | 0.05 | saving a year over cost | picked by hand |
| `WORKS_SHARE` | 0.01 | most of last year's pay in hand at once | picked by hand |
| `LARGE`, `LARGE_MOST` | 0.04, 10 | a large town's share of all townsfolk; how many at most | picked by hand |
| `FRONTAGE` | 0.15 | share of the houses' value a widening pulls down | picked by hand |
| `LAND_TAKEN` | 0.02 | share of a square's land a road takes | picked by hand |

## What must stay true

- **No trunk road fords a river**: its fords are bridged with it (`fords`), and the gain counts the charge saved.
- **Priced whole.** A route is reckoned whole between two towns. Reckoned square by square, trunk roads become stubs round each large town where its own carts are.
- **A cart gains nothing.** `trunk_mult` with no lorries is a turnpike's; with all, `TRUNK_MULT`; it scales with the lorry's road multiplier (highways.rs's test). So before the lorry a trunk road pays only where it betters a track or made road; with the year at 0 a few islands built them in the age of the horse.
- **Money.** Every flow is between purses `econ::money_total` counts.

## What is wrong with it

- **A date.** 1909 stands in for the missing cause: who builds the island's roads before the state does. "No dates left in the rules" ([ROADMAP.md](../ROADMAP.md), part 3) replaces it; `lorry.from_motor` is the cause-shaped switch, off.
- **No upkeep.** A trunk road, like every road here, costs nothing to keep.
- **Land and houses** are reckoned in a cure's cost, and no money passes for them.
- **Through traffic is goods between towns only.** A district's own carts and people's journeys never count, and the largest towns, being the ends, are never bypassed.
- No motorway, no car, no look of its own: "The look of the later centuries" (part 3).
