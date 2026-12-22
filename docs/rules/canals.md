# Canals

A canal is dug where the carting it would save pays for it, once a town knows how to cut one.

## How it works

The code is `canals.rs`; the promoters are the railways' (`ways.rs`, [railways.md](railways.md)) with the canal as their `Way`.

1. **The know-how.** Under `tree.causes` the canal is the idea `canal` of data/content.toml, found as every idea is ([tree.md](tree.md)), with draws of its own and sought only while `canals.enabled` is on. `canals::knowledge` then gives the finding town 0.25 and spreads it by `tech::diffusion`'s sum, with one change: a town counts in full once a canal it subscribed to is open, and for `hearsay` until then. It is kept in `CanalState::know`.
2. **The promoters** (`canals::plan`, yearly from `sim::yearly`). `canals::way` hands `ways::plan` the canal: a step on the water at history's rate and a wharf charged on and off ([modes.md](modes.md)); 150 stone, 80 bricks, 60 timber and 200 clay a cell; locks, `lock_cells` cells' worth of stone, bricks and timber for every unit of height (a lock as dear as some 730 m of level cut, "Its numbers"); two shillings of wages on each of materials; 36 months; the hurdle on today's traffic (`induced` 1). Three fields differ from the railway: a branch may start at any town or navigable river (`canal_heads`), the districts looked at are those whose own market town knows how (`local`), and the railways being laid are put on the promoters' copy of the graph (`railways_building`). The railway's promoters see canals being dug (`canals::digging`).
3. **The route** (`canals::build_cost`, `ways::build_graph`): lowland 1, hills 2, mountains refused, a river's cell 0.3 cheaper, a cell already dug 0.15, and every unit of height `lock_cells`. Heights are `landcells::way_heights`: the map's height, and past `h_ref` (1,500 m) the metres over 1,500.
4. **Opening** (`canals::progress`, monthly, through `ways::progress`). `canal_opened` keeps each new link between two cells, in the order dug. A line with no new cell (a junction) still pays a cell's materials (`ways::materials`). A canal buys its materials along its way as a railway does (railways.md, "Where a line buys"), but where its route runs through a canal still being dug it waits for that one to open: its links pass through the cells they share.
5. **The water** (`canals::float`, from `land::update_transport` after `ports::charges`). Each link is an edge of a boat layer over the cells (`Graph::link_boats`); `transport::dijkstra_boats` searches both layers.
6. **The navvies.** `econ::step_month` pays each project `ways::navvy_share` times its materials. `canals::take_navvies` turns last month's pay at the town's wage into hands not for hire, moving `NAVVY_ADJUST` of the way each month, at most `NAVVY_MAX_SHARE` of what the carters and the sinkers left; `count_navvies` counts them employed.
7. **The course** (`canals::promoted`, called by `ways::promote` as each canal is put in hand), on the new land where the roads' courses are kept (`coursed`). Each cell of the line gets a canal point once (`canal_point`), as the railway's is chosen (`rail_course::best_spot`) but on the canal's card, its straight lengths to the points either side priced by the squares' resistance and the town's price (`finder::length_price`), and no nearer the roads' meeting place than `APART`. In a town's cell the canal counts the squares beside its blocks as the town's too (`streets`), so that its point and course keep off the streets between the blocks and a wharf stands at the town's edge. A town's cell built up whole has no such spot: there the point is a basin at the built ground's edge (`basin`), on a square of open ground beside the town's last street, in the cell or within `BASIN_REACH` of it, the one whose straight lengths cost least, so that it faces the way the canal comes; only where no such square is in reach does it lie in a street off the blocks. Each link gets a course between its two points, found by the carter's search of `finder.rs` on the canal's card (`canal_card`): a cell of length costs 1 on open or wet ground, a town's house or park square, or one beside them in a town's cell, `TOWN` more, standing water is refused, and each metre of rise or fall costs `lock_cells` cells over the height's unit, the locks' price of the route. So a canal keeps to the contour where going round costs less than the locks, and goes round a town to end at its edge. Its water (`pounds`) lies in the pounds and locks that cost least: each lock at its price in cells of level cut (`lock_price`, from `lock_cells`), and each stretch's cut or bank between its water and the ground at the earth it moves (`earth`: a section `CUT_WIDTH_M` wide with sides of `CUT_SLOPE`, at `EARTH_CELLS` cells of level cut a square metre of it a cell), never more than `MAX_CUT_M` from the ground. It steps by whole locks of `LOCK_RISE_M` from the first point's level. Where a course already dug meets a point, the water holds that course's level there (`level_at`), at the first point and at the last, where the last lock makes up what is left; where none does, the first point's water is the ground's and the last's is free. So a pound holds its level through a rise of the ground where cutting is cheaper than two locks, and through a meeting place where the ground lets it, and the locks gather where the ground falls steeply, in flights. Then the bill: the materials of a cell for each cell of the new links' courses' length and for each cell's worth of their earth (`course_earth`), `TOWN` cells more for each cell of length cut through house blocks that stood that year (`course_houses`: the houses the cut takes), and the locks' for each metre their water rises and falls, in place of the promoters' reckoning by cells and the cells' heights. The promoters decided on and raised their reckoning; what the course costs more is called up month by month (`ways::progress`), and what is left goes back to the subscribers at the opening. The boats still pay the cells' steps.
8. **The record.** `note_trade` (monthly) and `year_traffic` (yearly) say what the boats carried. The header's `canals` has `cost`, `wharf` and `links` (`links_out`, `opened` null while digging, and each link's course, `pts`, and its water's levels in decimetres, `levels`, at the points of `courses::spaced` of it); the `trans` layer marks 16 for a canal open and 32 for one being dug; news kinds `canal` and `canal_plan`.

### In the picture

The simulation's locks lift some 2.5 m each, and the ground is drawn `RELIEF` (3) times as high as it is, so a true flight was a ladder of tiny gates. The view draws fewer and larger ones (`network::canal_locks`, 21 December 2026). The open links are joined into whole canals, square after square, the straightest on through a junction (`canal_waters`). A climb is all the steps from where the water turns to rise until it turns to fall (`canal_climbs`). A climb under `LOCK_LEAST_M` has no lock: the water only slopes. Any other has a lock at each step that passes a line of the level, one every `LOCK_SHOWN_M` above the sea, or one half way up if it passes none. So a lock stays where it is when a canal is lengthened. No lock stands nearer than `LOCK_PITCH` to another; the older canal's stays. Bills, boats and the card keep the true count.

| planet 12 | 1800 | 1850 | 1950 |
|---|---|---|---|
| climbs | 334 | 749 | 958 |
| rising 5 m or less | 19% | 15% | 14% |
| 5 to 25 m | 35% | 36% | 35% |
| 25 to 75 m | 32% | 33% | 34% |
| over 75 m | 14% | 17% | 17% |
| locks in the simulation | 5,831 | 14,246 | 17,846 |
| locks drawn | 557 | 1,317 | 1,653 |
| rows of three or fewer (a lock within three pitches, 1 km, of the next is in its row) | 96% | 95% | 95% |
| the longest row | 10 | 10 | 14 |

**Bridges over a canal** are the view's alone (`network::canal_bridges`): one wherever a drawn way crosses an open canal, a stone one under a road and a small timber footbridge under a path (`bridge::foot_bridge`). A bridge over a river is another thing: the parish builds it, pays for it and keeps it for good ([crossings.md](crossings.md)), so it stays stone when its road has dwindled to a path, and is not drawn where its road is not. On planet 12 in 1850 the parishes' bridges on worn links stand 228 under roads, 118 under paths and 252 under nothing drawn.

`ISOSTATE_ROADS=1800` with a saved game prints the climbs (`network::climbs_check`).

## Its numbers

| name | value | what it does | from |
|---|---|---|---|
| step by canal | 0.08 | a cell of water in the cost graph | history: 2d a ton-mile against the wagon's 7.5d ([modes.md](modes.md)) |
| wharf | 0.45 | on to a boat, and again off | history: 13.9d a ton |
| `cost`, `wharf` | 0.13, 0.4 | weigh only a journey's time (`far::journey_paths`); `tests/modes.rs` holds that they move no graph | by hand |
| `stone`, `bricks`, `timber`, `clay` | 150, 80, 60, 200 | materials a cell | by hand |
| `lock_cells` | 218 | cells' worth of locks a unit of height (1,500 m), in the route, the course and the bill: a lock of 2.5 m is 0.36 cells, some 730 m, of level cut | history: the Grantham Canal (Jessop, 1793 to 1797), 18 locks at about £950 each (C. Beadle, "A Short History of the Grantham Canal", Hickling local history), on 33 miles; its Acts raised £75,000 and later £24,000 more, so its cut without the locks cost some £1,755 to £2,480 a mile, about £2,100, or £2,610 a cell. Rennie put the Gipping's last twelve locks at £550 each in 1792 (Wikipedia, "River Gipping"); both read, the Grantham's capital as its Acts raised it, not its accounts |
| `EARTH_CELLS` | 0.0146 | cells of level cut for a square metre of cut or bank a cell long | history: earth cut at 3½d a cubic yard (the Brecon canal's contract with Henry Harris in the 1790s, Brecon and Radnor Express, "Then and now: cutting the canal"; the Market Weighton's the same, R. Robinson, "The industrial and maritime history of the Market Weighton Canal"; read), some £0.019 a cubic metre, against the Grantham's £2,610 a cell |
| `CUT_WIDTH_M`, `CUT_SLOPE` | 14 m, 1.5 | a cut's width at the water with its towpath, and its sides' slope | a narrow canal's 30 feet of water and some 15 of paths; sides at one and a half to one; by hand from the textbook shape |
| `MAX_CUT_M` | 18 m | the deepest cut or highest bank | the Shelmore bank of the Shropshire Union, some 18 m; the Tring cutting some 9 m (from memory) |
| `wages` | 2 | wages on each shilling of materials | by hand |
| `build_months` | 36 | if every order is filled | by hand |
| `hurdle` | 0.1 | yearly saving over cost a canal must show | by hand |
| `know`, `hearsay` | 0.25, 0.2 | know-how to dig; a town with no canal teaches at a fifth | by hand |
| idea `canal` | coal 3,000,000, stone 1,050,000 | dug before it can be found | by hand (data/content.toml) |
| `MAX_PROJECTS`, `DISTRICTS` | 12, 6 | canals at once; districts a year | by hand |
| `BRANCH_GAP`, `DISTRICT_SPACING`, `COOL_YEARS` | 3, 6, 5 | branches: cells from water and town, apart, years of rest | by hand |
| `NAVVY_MAX_SHARE`, `NAVVY_ADJUST` | 0.2, 0.25 | the navvies' cap and pace | by hand |
| `LOCK_RISE_M` | 2.5 m | a lock's rise | the Caen Hill flight, Kennet and Avon: 29 locks for 237 feet |
| `TOWN` | 30 | a town's house or park square to a course, against open ground's 1; and a cell of cut through houses billed so much more than a cell of level cut | by hand; the houses a cut takes at the period's prices come to some 15 to 20 (a swath of some 30 m through a 125 m block takes about 30 houses at £70 to £100 each, against £2,610 a cell of level cut, from memory), the rest the towns' price beyond their houses |
| `BASIN_REACH` | 0.5 cell | how far past its cell a town's canal point may lie, at the built ground's edge | by hand |
| `LOCK_LEAST_M`, `LOCK_SHOWN_M`, `LOCK_PITCH` (the view's) | 5 m; 25 m; 0.16 cell | which locks are drawn | by hand, from the climbs of two games |
| `LOCK_LEN`, `LOCK_WALL`, `LOCK_FREE` (the view's) | 0.07, 0.006, 0.004 cell | a drawn lock's size | by hand |
| `APART` | 0.06 cell | a canal's point from the roads' meeting place | by hand |

## What must stay true

- Two canals in neighbouring cells are one only where a link was dug. The viewer gets the links and guesses no junctions (`tests/canals.rs`).
- The locks' materials use the same `lock_cells` as the route, so the route and the bill agree (`ways.rs` tests).
- The links that meet at a canal point hold one level there, so a join is a lock only where a link's own ground forces one (`tests/canals.rs`).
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
- The viewer draws an aqueduct where a canal's course crosses a river (`network::canal_aqueduct`), but the core bills no aqueduct: its banks across the valley are billed as earth, and the arch over the water is not. A canal is not refused a river it cannot span.
- The canals climb some 3 to 6 locks a kilometre by 1900 on planets 1 to 3 and 7 (planet 7, settled: 3.0, and 7.3 m of rise and fall a km), where England's network has about half a lock a km (the Canal & River Trust's 1,582 locks on 1,588 miles of canal and 465 of river, its fact sheet of 2018; the Kennet and Avon 105 locks on 140 km; read). The lock is history's price and the pounds hold their level where the ground lets them; what is left is the ground, since nine tenths of the water's rise and fall is net from one point to the next. The boats pay no time in the locks beyond what the canal's rate already holds for England's half a lock a km (`modes.md`), and the route asks no water of a summit: both would keep canals off the hills.
- The bill has no bridge for the roads and tracks a canal cuts, though the view draws them. History's canal companies had to build them, for farms too, so a canal costs less here than it did.
- A cut through houses is billed for them, but the town's squares keep them (a way takes no square, `squares.rs`), so its people are not moved and its room is not lost; the viewer only keeps its houses off the cut.
- The boats pay the cells' steps, not the course's length.
- `canals.discover_coal`, `discover_stone` and `tree.canal_stone` feed only the old survey, which does not run under `tree.causes`.
