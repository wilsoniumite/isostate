# Railways

Promoters build a line where the carting it saves pays for it, and the line's course is then laid over the ground and kept.

## How it works

**The promoters** (`ways.rs`, with the railway's numbers in `railways.rs`). Each year `railways::plan` hands `railways::way` to `ways::plan`. `ways.rs` knows nothing of railways; the canals are a second `Way` on the same promoters ([canals.md](canals.md)).

1. Nothing is promoted until a town knows the railway to `rail_know`, nor while `MAX_PROJECTS` lines build (`ways::promote`).
2. **Trunks.** The 30 pairs of towns that trade most, routed over the cells (`ways::build_graph` with `railways::build_cost`). A pair with no way over land rests 10 years.
3. **A town's first line.** Every town without track, the largest first, is routed to the nearest point of the network (`Net::route_to`), so a line may leave from any junction.
4. **District branches.** Each cell's traffic times its cost to market is summed over 5 by 5 blocks. The `districts` dearest blocks at least `branch_gap` cells from track and `district_spacing` from each other are routed the same way.
5. **One sum for every line** (`Net::sums`): the cost graph is copied, the line laid on the copy, and the fall in every cell's cost to market and in the served towns' cost to every other town, times traffic and trade, is the saving. Lines still building count as laid, so two lines never pay twice for shared cells. The line goes ahead if `rail_induced` × saving / cost ≥ `rail_hurdle`.
6. **The cost** (`expected_cost`): `cost_mult` times 40 rails, 30 timber and 30 stone a new cell, with three tenths more for the navvies. Each material is reckoned where it comes cheapest to the line: in each town that can reach it, what the town's makers can supply in `build_months` at the town's price and the rest at no less than the country's makers' price (`reckoned_price`), and the carting from the town to the nearest cell of the line at the island's freight (`reach`). Rails are marked up by one plus all lines' rails on order over a year's make of rails. The line's own town, whose hands are its navvies and whose market serves what no other town has, is the market town of the middle of its new cells (`home_town`).
7. **A refusal rests**: a pair 4 years, a town or district `cool_years` and the 4 cells round it, 2 years if only money was short.
8. **Money** (`subscribe`): the two towns' landlords put in up to 35 per cent of their cash and households 8 per cent. Under half the cost raised, all is returned. Each month a line orders only what its cash pays for at the prices where it buys (`within_means`); short of next month's order, it calls on its landlords for a tenth of their cash, or, where they have none, the households for a fortieth (`ways::progress`). What is left at opening is repaid pro rata (`repay`).
9. **Opened in sections.** A line opens when its own materials are in, and lays its own cells. Where its route runs over, or branches from, a line still building, that line lays the cells they share when it opens, and the news says the line opened in sections. A canal waits for the other: its links run through the cells they share ([canals.md](canals.md)). News: a trunk's scheme, each trunk and first line opening, the year's branches as one item (`report_branches`). The chronicle asks `railways::line_for_coal` what carries a town's coal.

### Where a line buys

Each month, before the materials are asked for, every railway's and canal's line places its order of each material it still owes (`ways::choose_sellers`). Of the towns that can reach the line and have a price for the material, it goes first to the one where the price and the carting from there to the nearest cell of the line come to least (`reach`, at the town's freight, `carriage::freight_at`), and takes what that town's shelves hold, then to the next, until the order is placed. A town whose day's trade was short of the material last month (`State::fill` under one) has nothing on its shelves for plant, which waits for the day's trade ([tree.md](tree.md)). The lines go in the order they were promoted, and what one has taken of a town's shelves is not there for the next. What no shelf holds is ordered where it is cheapest of the towns whose shelves served the day's trade, or else where it is cheapest. The order goes to the ledger as a row for each town (`Project::buy`, `Project::sellers`), each paid at its town's price into its town's merchants; the navvies' wages go to the line's own town.

So contractors bought: Brassey "owned or managed sand and stone quarries in Wirral", his lime for the Barentin viaduct was to be "obtained locally", and he and Stephenson went to the quarry at Storeton for the Sankey viaduct's stone (Wikipedia, "Thomas Brassey"). Lines opened in sections as they were finished: the London and Birmingham from Euston to Boxmoor on 20 July 1837 and whole on 17 September 1838, its middle late for the Kilsby tunnel (Wikipedia, "London and Birmingham Railway"); the Great Western from Paddington to Maidenhead on 4 June 1838 and through to Bristol in 1841 (Wikipedia, "Great Western Railway").

**The course** (`rail_course.rs`, on the builder of `finder.rs` that the roads use, [courses.md](courses.md)). `ways::promote` calls `rail_course::promoted` for each line:

1. **A point in each new cell** (`place_points`, `choose_point`): the dry spot, off rivers and a town's houses and parks, whose straight lengths to its neighbours cost least, leaning toward the meeting place (`LEAN`). Never moved.
2. **Its level** (`point_levels`): least earth at the points, every two neighbours within the bank over the straight line between them, old points held.
3. **Each link's course** (`lay_link`): the box priced on the railway's card (`rail_card`), ends pinned to the points' levels, searched at `need_grade` (the ruling grade, steeper up to the bank only where the points need it) within the corridor, turning no tighter than `RADIUS_M`, never ferried (`Card::round_water`). Laid straight or not found, it is sought once more in the flank `WIDER`. Where a lake parts the points in the corridor nothing is searched and the course is the straight line with no quantities.
4. **Graded and kept** (`finder::grade`, `quantities`): each sample is the cheapest of its earth, a tunnel and a viaduct (`BuildStep::class`). The formation is kept (`RailBook::made`) and later railways ride it.
5. `close_year` writes the year's points and courses in the ways' log layout. The record keeps `rail_first`, `rail_log`, `rail_quant`, `rail_works` and `rail_lines`; a live game gets `LiveYear::rails`. The viewer draws the logged line and classes it with `rail_course::class` (`isostate-viewer/src/rails.rs`).

### The least radius

The search refuses a step that turns from the step it came by more than θ = (l₁/2 + l₂/2) / r allows; its state is a square and the step it came by. On 125 m squares 264 m refuses a straight step to a diagonal, so a full turn needs a ring some 750 m across. It is a floor set by rolling stock (rigid wheelbases), the median of three lines on a bank: Semmering 190 m (1854), Brenner 264 m (1867), Gotthard's ramps 300 m (1882) (de.wikipedia, "Semmeringbahn", "Brennerbahn", "Gotthardbahn").

## Its numbers

| name | value | what it does | from |
|---|---|---|---|
| `rail_know` | 0.25 | know-how before any line | picked by hand |
| `rail_hurdle`, `rail_induced` | 0.06, 2.5 | a line pays if a year's saving is 0.024 of its cost | picked by hand |
| `cost_mult` × 40/30/30 | 5 | rails, timber, stone a cell | picked by hand |
| `build_months` | 24 | months if every order is filled | picked by hand |
| `districts`, `branch_gap`, `district_spacing` | 8, 3, 6 | districts a year and their spacing, cells | picked by hand |
| `cool_years` | 5 | a refused town or district rests | picked by hand |
| `MAX_PROJECTS` | 40 | lines building at once; a backstop | picked by hand |
| `RAIL_COST` | 0.07 a cell | running on track | 1.8d a ton-mile against road's 7.5d ([modes.md](modes.md)) |
| `build_cost` | 1, 2.2, 6; river 1.5; 40 a 1,500 m; laid 0.15 | the cells' route | picked by hand |
| `RULING` | 1 in 100 | the grade a link keeps to | Wikipedia, "Settle-Carlisle line" |
| `BANK` | 1 in 37.7 | the steepest held | Wikipedia, "Lickey Incline" |
| `WIDTH_M` | 9.1 m | formation of a double line | estimated: rmweb.co.uk, "1820 embankment dimensions GWR" |
| `TUNNEL_HM`, `COVER_HM` | 20.9, 0.0111 | hand-months a metre, and per metre of cover | the price list |
| `VIADUCT_HM` | 0.90 | hand-months a metre per metre of height | the price list |
| `CORRIDOR`, `WIDER` | 2, 2.9 squares | 250 m either side; 362 m beside the line | picked for time |
| `RADIUS_M` | 264 m | least radius | above |

### The price list

Each work's cost a metre over 22 days of an ordinary hand's wage of its year, a single bore counted twice; the ten works with sources and wages are in `crates/isostate-matter/data/works.toml`. Tunnels (median 20.9): Blechingley, Saltwood, Kilsby, Woodhead, Standedge, Blea Moor. Viaducts (median 0.90): Stockport, Ouse Valley, Digswell, Lockwood. Sources: F. W. Simms, *Practical Tunnelling* (1844, archive.org `practicaltunnel00simmgoog`), also for the shafts behind `COVER_HM`; A. L. Bowley, *Wages in the United Kingdom in the Nineteenth Century* (1900, archive.org `cu31924032453502`); Wikipedia for the rest. From these a cutting becomes a tunnel at about 37 m and a bank a viaduct at about 60 m.

## What must stay true

- Nothing in the economy reads the course. A change to it moves only `run.bin` among the golden hashes; months and news stay the same.
- A road's card has no tunnel, viaduct, radius or corridor, and its arithmetic is unchanged to the bit (`finder.rs` tests).
- `rail_hurdle` and `rail_induced` are one dial: only their ratio decides. `tests/retired.rs` holds the railway's `Way` to them.
- Every payment moves between purses `econ::money_total` counts.
- **A line is never tied to one town.** Until 19 December 2026 a line bought everything in the cheaper of its two towns, chosen when it was promoted, and waited for every line whose cells it ran over. On planet 1's landing two trunks of 1878 from Ulmouth bought in Oakwick and Coldstrand, where the works' day's trade took every load of stone (stone at its ceiling, nothing left for plant): they had their rails and timber by 1882 and the last of their stone in 1897, and 32 lines that ran over their cells, or over the cells of lines that ran over theirs, waited with them, the 40 at once full from 1892 (devlog, 19 December 2026).
- **Lines that choose by price alone herd.** Each line sending its whole order to the town cheapest delivered, and leaving a town that served it badly, sent every line on planet 3's settled start to the one town with rails on its shelves, which served four in a hundred; 40 lines waited from 1892 to 1900. A line takes only what is on the shelves, and the next line what is left.
- A town that never bought rails shows a price near the floor; lines reckoned on it cost many times their estimate (test `promoters_are_not_fooled_by_a_price_nobody_pays`).
- Landlords can be in debt for decades; without the households' call lines waited forty years (test `a_line_whose_landlords_are_in_debt_calls_on_the_households`).
- Laying a line and improving must equal a search from scratch (test of that name in `ways.rs`).
- Points never move and levels are kept, so lines meet at one level.
- The radius needs the heading in the search's state. Keeping only the cheapest arrival's heading let a bettered level change heading under its children, and courses turned at 159 m.
- The flank must stay under 375 m and only beside the line: wider, or behind the points, and rings of the radius fit and the course coils again.
- A railway is never ferried. If a lake in the box lifts the bound on levels, the search coils and one link takes seconds; `least_grade` must read the water's gaps as land.
- The corridor is searched in full: a guess found nothing on the costly links and made the search read more.
- The log keeps the grader's samples (140 m apart at most). Read between corners only, a bank across a valley draws as a 2 km viaduct.
- The tests' island lays no course (`WaysParams::default`).

## What is wrong with it

- **The route reads cells' mean heights.** It crosses ridges a railway would go round, so tunnels are kilometres long and deep. Two cures were tried and removed (`params::FORGOTTEN`: `railways.climb`, `ways.rail_route`). No piece of the road names it yet.
- **Nothing charges the line by its course.** Promoters pay the cells' materials; the course's bill is far higher. The price list is ten works of 1835 to 1875 for every rock and year, the haul of spoil is unpriced, and the width estimated. Matter's card of structures ([designs/matter-card.md](../designs/matter-card.md)) is to replace it.
- **A cutting's stone is not used.** Lines cut through rock and built their bridges of it, but nothing in the economy reads the course, and its quantities do not say what rock is cut. Matter's card of structures, which is to charge a line by its course, is where it belongs.
- **The shelves a line counts on are last month's,** and the day's trade and the works' plant draw on them too, so a line may be rationed where it expected a full shelf; it goes elsewhere the next month.
- **Subscribers get nothing back**, though fares over track would pay a dividend; calls have no limit and nothing abandons a line. "W3 and W4: savings and one rate of interest" and "Incomes from work and property" replace this.
- **The railway age follows the discovery** (`rail_know`), which moves by decades: "Who knows how: one number for all ideas".
- Every cell of track is a station, and what a branch serves is an estimate.
