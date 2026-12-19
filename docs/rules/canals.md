# Canals

A canal is dug where the carting it would save pays for it, once a town knows how to cut one.

## How it works

The code is `canals.rs`; the promoters are the railways' (`ways.rs`, [railways.md](railways.md)) with the canal as their `Way`.

1. **The know-how.** Under `tree.causes` the canal is the idea `canal` of data/content.toml, found as every idea is ([tree.md](tree.md)), with draws of its own and sought only while `canals.enabled` is on. `canals::knowledge` then gives the finding town 0.25 and spreads it by `tech::diffusion`'s sum, with one change: a town counts in full once a canal it subscribed to is open, and for `hearsay` until then. It is kept in `CanalState::know`.
2. **The promoters** (`canals::plan`, yearly from `sim::yearly`). `canals::way` hands `ways::plan` the canal: a step on the water at history's rate and a wharf charged on and off ([modes.md](modes.md)); 150 stone, 80 bricks, 60 timber and 200 clay a cell; locks, `lock_cells` cells' worth of stone, bricks and timber for every unit of height; two shillings of wages on each of materials; 36 months; the hurdle on today's traffic (`induced` 1). Three fields differ from the railway: a branch may start at any town or navigable river (`canal_heads`), the districts looked at are those whose own market town knows how (`local`), and the railways being laid are put on the promoters' copy of the graph (`railways_building`). The railway's promoters see canals being dug (`canals::digging`).
3. **The route** (`canals::build_cost`, `ways::build_graph`): lowland 1, hills 2, mountains refused, a river's cell 0.3 cheaper, a cell already dug 0.15, and every unit of height `lock_cells`. Heights are `landcells::way_heights`: the map's height, and past `h_ref` (1,500 m) the metres over 1,500.
4. **Opening** (`canals::progress`, monthly, through `ways::progress`). `canal_opened` keeps each new link between two cells, in the order dug. A line with no new cell (a junction) still pays a cell's materials (`ways::materials`).
5. **The water** (`canals::float`, from `land::update_transport` after `ports::charges`). Each link is an edge of a boat layer over the cells (`Graph::link_boats`); `transport::dijkstra_boats` searches both layers.
6. **The navvies.** `econ::step_month` pays each project `ways::navvy_share` times its materials. `canals::take_navvies` turns last month's pay at the town's wage into hands not for hire, moving `NAVVY_ADJUST` of the way each month, at most `NAVVY_MAX_SHARE` of what the carters and the sinkers left; `count_navvies` counts them employed.
7. **The course** (`canals::promoted`, called by `ways::promote` as each canal is put in hand), on the new land where the roads' courses are kept (`coursed`). Each cell of the line gets a canal point once (`canal_point`), as the railway's is chosen (`rail_course::best_spot`) but on the canal's card and no nearer the roads' meeting place than `APART`. Each link gets a course between its two points, found by the carter's search of `finder.rs` on the canal's card (`canal_card`): a cell of length costs 1 on open or wet ground, a town's house or park square `TOWN` more, standing water is refused, and each metre of rise or fall costs `lock_cells` cells over the height's unit, the locks' price of the route. So a canal keeps to the contour where going round costs less than the locks, and goes round a town to end at its edge. Its water (`pounds`) is the ground's at the first point and steps by whole locks of `LOCK_RISE_M` wherever the ground lies more than a lock above or below it, and is the ground's at the last point. Then the bill: the materials of a cell for each cell of the new links' courses' length, and the locks' for each metre their water rises and falls, in place of the promoters' reckoning by cells and the cells' heights. The promoters decided on and raised their reckoning; what the course costs more is called up month by month (`ways::progress`), and what is left goes back to the subscribers at the opening. The boats still pay the cells' steps.
8. **The record.** `note_trade` (monthly) and `year_traffic` (yearly) say what the boats carried. The header's `canals` has `cost`, `wharf` and `links` (`links_out`, `opened` null while digging, and each link's course, `pts`, and its water's levels in decimetres, `levels`, at the points of `courses::spaced` of it); the `trans` layer marks 16 for a canal open and 32 for one being dug; news kinds `canal` and `canal_plan`.

## Its numbers

| name | value | what it does | from |
|---|---|---|---|
| step by canal | 0.08 | a cell of water in the cost graph | history: 2d a ton-mile against the wagon's 7.5d ([modes.md](modes.md)) |
| wharf | 0.45 | on to a boat, and again off | history: 13.9d a ton |
| `cost`, `wharf` | 0.13, 0.4 | weigh only a journey's time (`far::journey_paths`); `tests/modes.rs` holds that they move no graph | by hand |
| `stone`, `bricks`, `timber`, `clay` | 150, 80, 60, 200 | materials a cell | by hand |
| `lock_cells` | 80 | cells' worth of locks a unit of height, in the route and the bill | by hand |
| `wages` | 2 | wages on each shilling of materials | by hand |
| `build_months` | 36 | if every order is filled | by hand |
| `hurdle` | 0.1 | yearly saving over cost a canal must show | by hand |
| `know`, `hearsay` | 0.25, 0.2 | know-how to dig; a town with no canal teaches at a fifth | by hand |
| idea `canal` | coal 3,000,000, stone 1,050,000 | dug before it can be found | by hand (data/content.toml) |
| `MAX_PROJECTS`, `DISTRICTS` | 12, 6 | canals at once; districts a year | by hand |
| `BRANCH_GAP`, `DISTRICT_SPACING`, `COOL_YEARS` | 3, 6, 5 | branches: cells from water and town, apart, years of rest | by hand |
| `NAVVY_MAX_SHARE`, `NAVVY_ADJUST` | 0.2, 0.25 | the navvies' cap and pace | by hand |
| `LOCK_RISE_M` | 2.5 m | a lock's rise | the Caen Hill flight, Kennet and Avon: 29 locks for 237 feet |
| `TOWN` | 30 | a town's house or park square to a course, against open ground's 1 | by hand |
| `APART` | 0.06 cell | a canal's point from the roads' meeting place | by hand |

## What must stay true

- Two canals in neighbouring cells are one only where a link was dug. The viewer gets the links and guesses no junctions (`tests/canals.rs`).
- The locks' materials use the same `lock_cells` as the route, so the route and the bill agree (`ways.rs` tests).
- A height past 1,500 m must read its metres. Read as 1,500 m, canals climbed among mountains for nothing.
- Navvies move by degrees. Taken all at once on last month's bill, which comes in lumps, a town's wage rose and fell by half. They come last of carters, sinkers and navvies: a canal can wait a month.
- A short hop stays on the road, a long haul takes the boat (`tests/canals.rs`).
- The canal idea draws from its own stream, so switching canals off moves no other idea. Off, nothing of canals is kept.
- Every payment is between purses `econ::money_total` counts.
- Coal's price between towns did not level with canals: the trade rule's caps in `econ::step_month` bind first, so cheaper carriage moves no more coal.

## What is wrong with it

- The canal age comes in some thirty years: canals pay too well and nobody collects a toll. Promoters' money and a return to own: **W3 and W4** (savings and one rate of interest).
- Every canal takes 36 months, a junction of one cell too.
- Nothing closes a canal; `CanalState::traffic` is not in the record.
- Railway navvies cost nobody's time; a canal's do.
- The route asks no water of a summit. A rule must feed the summit pound alone, the pounds below are fed through its locks: **Water: irrigation, reservoirs, dams**.
- A wharf founds no town: **Towns by cause**.
- The viewer draws a canal on its course with a lock wherever its water steps and a wharf where it ends on a town's ground (`network::canals`), but no aqueduct where it crosses a river and no bridge where a road crosses it; trees are drawn on it, and the town's streets, which the viewer lays, may run where it ends: **The look of the later centuries**.
- The canals climb about four locks a kilometre (planet 7 to 1805: 6,300 m of rise and fall on 622 km), where England's canals average well under one (the Grand Union, some 166 locks on 137 miles; from memory). The route's lock price, `lock_cells` 80 cells a unit of height, is some 107 m of cut a metre: cheap enough that the promoters' route climbs where history's went round.
- Every link's water ends at its far point's ground, so a lock stands at most points where two links meet.
- The boats pay the cells' steps, not the course's length.
- `canals.discover_coal`, `discover_stone` and `tree.canal_stone` feed only the old survey, which does not run under `tree.causes`.
