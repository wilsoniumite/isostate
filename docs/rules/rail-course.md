# The railway's course: laid by the simulation and kept (`ways.rail_course`, on in the game)

**10 December 2026, roads stage 5b; priced the same day; its points levelled within the bank on 11 December; a least radius, asleep, the same day, and on in the game since 16 December 2026 ("The least radius", "The least radius made the game's").** Born asleep; **on under the game's rules since roads stage 5c (11 December 2026)**, when the viewer began to draw the line it lays, and off on the tests' island. Nothing in the economy reads what it lays. The code is `crates/isostate-core/src/rail_course.rs`; its test is `tests/rail_course.rs`.

## Why

The promoters (`ways.rs`) choose a railway's route over the 2 km cells, and the record keeps it cell by cell. The viewer then invents the line's course and its levels on its own (`rails.rs`, `course.rs`, `profile.rs`, `newland/passing.rs`). On planet 6 in 1850 the viewer's line stood on viaducts for 274 km, the tallest 1,204 m over the ground, and climbed 413 km of inclines. The roads have had their courses laid by the simulation since 27 November (docs/rules/courses.md). This piece does the same for the railway, on the same finder, so that the viewer can draw the simulation's line (stage 5c) and the promoters can one day pay for it (5f). First it is measured.

## What it keeps

With the switch on, the year a line is promoted (`ways::promote` calls `rail_course::promoted` once the project is made):

- **A point in each cell of the line**, chosen the first year a line reaches the cell and never moved (`choose_point`). Of the cell's meeting place and the 81 spots the roads try for a place, the dry ones off a river's band, not on a town's built square, and no steeper than a cart takes, it is the one where the straight lengths to the points on either side cost the railway least, each cell of distance from the meeting place costing half a cell of open line (the roads' `LEAN`). A town's built squares (house blocks and parks, as the squares book holds them) are priced at the road card's town price, four times open ground, so a station stands at the edge of an old town, near its market.
- **Each point's level**, chosen with it (`point_levels`) and kept: of the levels that keep every two neighbouring points of the line within the bank, 1 in 37.7, over the straight line between them (as the finder reads that line, `finder::straight_reach`), those that cost least at the points themselves (each the cheapest of its earth, a tunnel and a viaduct). Points kept before hold their levels, so lines meet at one level and a branch added later moves nothing. Only where two kept points lie further apart than the bank climbs is the step between them free (and counted).
- **Each link's course**, between its two cells' points, found by the builder's search on the railway's card with its two ends pinned to the points' kept levels (`Field::ends`), and graded (`lay_link`). The search holds the least grade the two points need (`need_grade`): the least at which the straight line between them climbs from one to the other, from the ruling grade, 1 in 100, up by 5 per cent at a time, and the bank where that is steeper than the bank but the bank climbs it. So a link keeps to the ruling grade where its points allow, and its search runs once. Its formation is kept, and later railways ride it (only railways' formations: a railway does not ride a road's).
- **Its quantities, apart from its prices** (`Quantities`): its length, the metres climbed and fallen, the earth cut and banked, the steepest grade along it, and its structures, each by kind (bridge, viaduct, tunnel, bank, cutting), where it begins, its length and its greatest height or depth. The card prices them; it does not compute them, so a later price list can price the same quantities.

## The railway's card

Laid on the same box as a road's (`finder::LandBox`), with the roads' reading of each square (open, wet, a river's band, standing water):

| | value | source |
|---|---|---|
| length's price | a cell of line's rails, timber and stone (`railways::way`'s materials, five times the port's) at the island's prices, the people's mean of the towns' (as a turnpike's stone is priced), with the navvies' three tenths, in hand-months at the island's wage | the game's own numbers; no haul, since the line's traffic is not known when it is promoted |
| formation's width | 9.1 m, 30 feet, for a double line | **estimated**: a modellers' forum's recollection of the Great Western's 30 ft between the walls of its bridges and tunnels and on its banks (rmweb.co.uk, "1820 embankment dimensions GWR", read 10 December 2026); Mills, *Railway Construction* (1910), and the 1911 Britannica's "Railways" gave no figure in the parts read |
| ruling grade | 1 in 100, where the points allow | the Settle and Carlisle (`railways::RULING`, docs/rules/railways.md, "What a climb cost") |
| bank | 1 in 37.7, between the points where they need it | the Lickey Incline (`railways::BANK`) |
| earth | Gillespie's 1/110 hand-month a cubic metre, side slopes 1.5 to 1 | the roads' (docs/rules/courses.md, "The builder's way") |
| a tunnel | 20.9 hand-months a metre, and 0.0111 more for each metre of cover (`TUNNEL_HM`, `COVER_HM`) | the median of six tunnels, and Simms's shafts: "The price list" below |
| a viaduct | 0.90 hand-months a metre of length for each metre of height (`VIADUCT_HM`) | the median of four viaducts: "The price list" below |
| a town's built square | 6 against open ground's 2 | the road card's `TOWN` |
| standing water | refused | |
| formations ridden | the railways' alone | |
| least radius | 264 m in every year, where `ways.rail_radius` is on (on in the game since 16 December 2026) | the median of three standard-gauge main lines on a bank: "The least radius" below |
| working a grade | where `ways.rail_bank_price` is on (asleep): a link held steeper than 1 in 100 pays E = 0.0693 km of its traffic's running for each metre it would climb beyond 1 in 100 at its grade (`E_KM`), once a link; each metre a gap climbs or falls beyond the free grade of 1 in 333 pays F = 0.0386 km (`F_KM`, `FREE`); a km of running is worth `working`, hand-months | Webb's banking engines (§204-208) and Wellington's (1887, ch. IX, XIII, XVI): "Working a grade" below |
| the cover beyond the era's deepest shaft (interim) | where `ways.rail_bank_price` is on (asleep): a metre of tunnel under more cover than the deepest shaft of its year (`SHAFT`, 91 m before 1778 to 2,000 m from 1961) pays interest at the railway's hurdle on the years its face takes to reach it (`PACE`, 464 m a year by hand to 9,180 by boring machine); a tunnel's two ends 228 hand-months each (`END_HM`). Matter's card of structures (M1, docs/designs/matter-core.md) replaces it | the Pribram and Dolcoath shafts, the Mont Cenis, Gotthard, Simplon and Channel tunnels, Simms's Saltwood: "Working a grade" below |
| curvature | read, measured and never charged: C = 0.00191 km of running a degree (`C_KM`) | Wellington, ch. VIII: "Working a grade" below |

Each sample of a course costs the least of its earth (uncapped), a tunnel at its depth and a viaduct at its height, and is a tunnel or a viaduct where that is the cheapest (`finder::BuildStep::earth` and `class`). The thresholds follow from the prices: a cutting costs more than a tunnel from 36.7 m deep, and a bank more than a viaduct from 60.2 m high. A cutting or a bank is listed among the structures where it is deeper or higher than 2 m (`LISTED_M`, a threshold of the list, not a price). A road's card has no price for either and its arithmetic is as it was, to the bit.

## The price list

**10 December 2026.** Read directly, each cost turned into hand-months the same way: its money a metre over 22 working days of the day wage of an ordinary hand (a labourer or a navvy) of its trade and year, since the game's hand-month is one ordinary hand's month and Gillespie's earth is a labourer's work. A single-line tunnel is counted twice for the card's double line, as Woodhead was doubled by a second single bore.

| work | years | £ a metre | day wage | hand-months a metre | what it includes |
|---|---|---|---|---|---|
| Blechingley tunnel | 1840-41 | 78.7 | 3s 6d, its labourers (Simms) | 20.4 | the whole tunnel: shafts, bricks, plant, inspection; Weald clay |
| Saltwood tunnel | 1842-43 | 129.0 | 3s 3d, its labourers (Simms) | 36.1 | the whole tunnel; quicksand works |
| Kilsby tunnel | 1835-38 | 144.4 | 3s 6d (Simms's of 1840, the nearest read) | 37.5 | its cost as given; quicksand and pumping |
| Woodhead 1, twice | 1838-45 | 82.6 | 3s 6d (Simms's of 1840) | 21.5 | a single bore's cost, twice |
| Standedge 1848, twice | 1846-48 | 82.6 | 5s, the navvies at Bramhope, 1845-49 | 15.0 | a single bore's cost, twice |
| Blea Moor tunnel | 1872-75 | 45.3 | 5s 3d, its miners (no labourer's wage read) | 7.9 | its cost as given, 150 m of cover; a floor |
| **a tunnel, the median** | | | | **20.9** | |
| Stockport viaduct | 1839-40 | 3.89 a m2 | 3s 6d (Simms) | 1.01 | brick; its cost over length times greatest height |
| Ouse Valley viaduct | 1839-41 | 2.92 a m2 | 3s 6d (Simms) | 0.76 | brick; the accepted tender over length times greatest height |
| Digswell viaduct | 1848-50 | 4.87 a m2 | 3s, London builders' labourers in 1847 (Bowley) | 1.48 | brick; 475 m by 30 m (1.59 at 440 m) |
| Lockwood viaduct | 1846-48 | 2.62 a m2 | 3s (Bowley) | 0.79 | stone; its cost over length times its average height |
| **a viaduct, the median** | | | | **0.90** a metre of length a metre of height | |

The cover: Simms's working shafts cost £5 16s 4d a yard down and a ring curb of £3 19s 4d about every third yard, 2.03 hand-months a metre down at 3s 6d, one shaft each 200 yards: 0.0111 hand-months a metre of tunnel for each metre of cover. The six tunnels' own costs include their shafts, so the term counts a little twice at shallow cover (2 per cent at Blechingley's depth).

The sources:

- F. W. Simms, *Practical Tunnelling* (1844; archive.org `practicaltunnel00simmgoog`): Blechingley, "£71 : 18s : 7d. per lineal yard, for the whole tunnel"; Saltwood, "£118 per lineal yard"; the wages, "5s. and 3s. 3d. per diem" for miners and labourers at Saltwood, "6s. and 3s. 6d." at Blechingley; the working shafts. The study before this page called 3s 6d the miners' wage: Simms gives it as the labourers', the miners' being 6s.
- A. L. Bowley, *Wages in the United Kingdom in the Nineteenth Century* (1900; archive.org `cu31924032453502`), section XII: London builders' labourers had 3s a day in 1847.
- Wikipedia, read 10 December 2026: Kilsby Tunnel (2,216 m, £320,000), Woodhead Tunnel (Woodhead 1, 4,840 m, about £200,000), Standedge Tunnels (the 1848 bore, 4,880 m, £201,608), Bramhope Tunnel (the navvies' £1.50 a week), Blea Moor Tunnel (2,404 m, £109,000; its miners' 5s to 5s 6d a day), Stockport Viaduct (546.2 m by 33.85 m, £72,000), Ouse Valley Viaduct (450 m by 29.3 m, the tender £38,500), Digswell Viaduct (about 475 m by 30 m, £69,397), Lockwood Viaduct (340 m, 37 m on average, £33,000).
- Read and not used: Box and Clayton tunnels (no cost given), Primrose Hill (its cost is a six-mile section's), Ribblehead (its £343,318 is the whole first contract's estimate), Harringworth (an infobox's £12,000 for 30 million bricks).

**The haul of spoil is not priced.** Earth is paid as dug and placed, wherever it goes. W. M. Gillespie, *A Manual of the Principles and Practice of Road-Making* (1853 edition, pp. 128-131; archive.org `manualofprincipl00gill_0`), prices it: hauling a cubic yard on the level by one-horse cart costs the day's wage of a cart and driver ($1.34 against a labourer's $1.00) divided by 12 for a lead of 1,000 feet, by 5 for 3,000 feet, and "vertical transport of the earth" counts 14 to 24 times the same horizontal distance. A lead of 305 m then adds 73 per cent to the earth's price and one of 914 m 175 per cent. Applied, a bank would become a viaduct from 32 m (Stockport chose arches at 34 m) and a cutting a tunnel from 27 m, at the shorter lead; from 18 m and 21 m at the longer. It is not applied: the earth's price is shared with the roads, so pricing the haul is a planned move of its own, for every built way at once.

**The corridor.** The builder's search reads only the squares within 2 squares (250 m) of the straight line between the two points (`Card::corridor`), searched in full there with no guess. Over the whole box (0.4 cells either side) a run of planet 6 to 1850 spent 158 s of search on its 650 links, 38 s with the corridor and 6.5 s with the water's check below as well (wall clock, on a machine shared by other work at loads that changed through the hour, so only a rough guide). Narrowed from 3 squares to 2, the eight areas' runs to 2050 from both starts, side by side with main's under one load, went from 1.093 to 1.068 times main's processor time, and the km of line fell by 2 per cent. Railways are straight in kind, and a 2 km link climbing at 1 in 100 has little room to wind. Where standing water parts the points within the corridor, no search is run (`Field::reachable`) and the link keeps the straight line between its points with no quantities.

## In the record

Beside the ways' log and in its layout (`courses::encode_year`): `rail_first` and `rail_log`, each year's points chosen (cell, point in 256ths of a cell, year) and courses laid (link, its points, and the formation's level at each in decimetres, flag 4; since stage 5c the points are the grader's samples, one every 140 m or closer, and not only the course's corners, so that a course read straight between its points is the formation as it was graded: read between its corners only, a bank across a valley would be a viaduct 2 km long), told once, the year the line is promoted, with the "drawn" flag set. The header's `"rails"` says the layout. Beside them three tables for the whole run: `rail_quant`, a row a course (its columns named in the header's `rails.quant`: link, year, length, climbed, fallen, cut, banked, steepest, the grade held, the bill and what building costs in hand-months, whether found, its points, and the line it was laid for); `rail_works`, a row a structure (link, kind, from, length, height); and `rail_lines`, a row a line promoted (year, new cells, what the promoters reckoned to pay in hand-months, links laid). With the switch off none of them is written. A live game is handed the year's points and courses as a recording keeps them (`LiveYear::rails`, the whole book again after a year missed).

## How the viewer draws it (stage 5c)

**11 December 2026.** The viewer draws the simulation's line and lays none of its own (`crates/isostate-viewer/src/rails.rs`). It reads the rail log year by year, from a recording or a live game; the line between two cells runs through the logged samples, its corners eased into curves (two rounds of cutting each corner a quarter of the way along), at the logged level. What a stretch stands on is classed by the simulation's own rule (`rail_course::class`), on the simulation's ground in metres less the logged level: a tunnel from 36.6 m of cover, a viaduct from 60 m of bank, earth between (a bank where the formation stands over the ground, a cutting where under it). So `--relief`, which stretches the drawn ground and the drawn formation alike, never changes a structure's kind. The viewer's ground is squares of 250 m and is not cut: a cutting is drawn on the ground with its faces either side, and the check says how far the drawn rails stand over the simulation's level there. A stretch steeper than 1 in 45 for 3 km is worked as a bank (a winding engine's house at its head before 1850, a banking engine's shed at its foot after). A record with no rail log (before this stage, or the tests' island) has its railways drawn straight between the cells' places on the ground with no structure, and the terminal says so once. The viewer's own course and levels (`course.rs`'s winding, `profile.rs`, `newland/passing.rs`) are deleted.

Planet 6, settled, as `ISOSTATE_RAIL_CHECK=list` counts the drawn line (a cell 2 km): 

| | the viewer's own line, 1850 | the simulation's, 1850 | the viewer's own, 1900 | the simulation's, 1900 |
|---|---|---|---|---|
| line drawn, km | 1,173 | 1,355 | 1,838 | 2,117 |
| on viaducts, km | 188 | 19 | 262 | 29 |
| the tallest over the ground, m | 727 | 324 | 727 | 324 |
| in tunnels, km | 26 | 419 | 97 | 660 |
| worked as inclines or banks, km (the viewer's own up to 1 in 0.5; the simulation's 1 in 45 to 1 in 37.7 for 3 km, many underground) | 238 | 267 | 412 | 390 |
| the steepest track drawn where it can be seen | 1 in 4.4 | see below | 1 in 0.5 | see below |

## The least radius (`ways.rail_radius`, on in the game since 16 December 2026)

**11 December 2026.** A train cannot turn tighter than its line's least radius. With the switch on, the railway's card carries that radius (`finder::Card::radius`, `rail_course::RADIUS_M`), and the builder's search refuses any step that turns from the step a level came by more sharply than a curve of the radius turns between the two steps' middles: a turn of θ radians over a step of length l₁ followed by one of l₂ is allowed where θ ≤ (l₁/2 + l₂/2) / r. The step straight back is the sharpest turn there is, so the old rule against it ("No level is carried straight back", docs/rules/courses.md) sits inside this one. A road's card has no radius and keeps the old rule, to the bit.

To check each step against the turn a level truly made, the search's state is, with a radius, a square and the step it was reached by (one of the sixteen, or the piece from the first point): seventeen rows of levels a square where a road's search keeps one. A level that keeps only the heading of its cheapest arrival was tried first and found wanting: a level bettered after it had been carried on changed its heading under the levels already carried from it, and a course traced back through it turned at 159 m. The heading in the state costs little: the radius refuses most of the steps a level could take, so on planet 6 to 1900 the search carried 6.2 million levels in 1.2 s where main's carries 21.4 million in 6.0 s. Where a point lies within a quarter square (31 m) of its square's middle, the piece to it has no direction, and the turn there is free: it is the point's turn, which belongs to the route.

**The radius is a floor set by the rolling stock.** The formula for a curve's radius, r = v² s / (g (c + d)), with v the line's speed, s the distance between the rails' centres (1,500 mm for standard gauge), g Earth's 9.81 m/s², c the cant and d the cant deficiency (EBO section 40; Wikipedia, "Minimum railway curve radius"), does not give the radii of the early lines on a bank. At the working speeds the sources give for them, 15 to 19 km/h uphill, it gives 18 to 57 m, against their 190 to 300 m. Their radii were set by their engines' rigid wheelbases, their flanges' wear and their drag in a curve: the Semmering's engines had to be found for it by trials. So the radius is the median of the least radii of standard-gauge main lines laid on a bank near the card's, each read from its own article:

| line | opened | steepest | least radius | source |
|---|---|---|---|---|
| Semmering | 1854 | 28 per mille | 190 m | de.wikipedia, "Semmeringbahn" |
| Brenner, Innsbruck to Bozen | 1867 | 25 per mille (north ramp) | 264 m | de.wikipedia, "Brennerbahn" (its infobox); en.wikipedia, "Brenner Railway" (opened 24 August 1867) |
| Gotthard, its ramps | 1882 | 28 per mille | 300 m | de.wikipedia, "Gotthardbahn" |

The median, **264 m**, serves every year. Lines before 1854 had no more freedom to turn, their stock's wheelbases being rigid too. It is a lower bound after 1882: later lines were laid wider as their speeds rose, and the speed's term, v² s / (g (c + d)), waits for the line speeds by year to be read (leads: a 1908 German textbook on classing lines by their speed, the VDEV's Technische Vereinbarungen, Wellington's *Economic Theory of the Location of Railways* of 1887, and the EBO for the modern era). The core has no planet's g yet; when the planet brings gravity, that term reads it. No British line on a bank was found whose radius a source gives.

On squares of 125 m, 264 m allows a turn from a straight step to a knight's (26.6 degrees, under 436 m), between two knight's steps (36.9 and 53.1 degrees, under 434 m and 301 m) and from a knight's step to a diagonal (18.4 degrees, under 709 m), and refuses a turn from a straight step to a diagonal (45 degrees, under 192 m) and every turn of 90 degrees or more. A full turn then needs a ring some 750 m across, and the corridor, 250 m either side of the straight line, holds none: no course can come back over itself. The radius never passes 434 m or 709 m, being one floor.

## What the least radius measured

The gate's eight areas from both starts, played to 2050 under the game's rules with six families, main's rules and the switch on side by side on each area and start, four areas at once. A course coils where a sample comes back within 60 m of one of its own three or more samples before; a corner's radius is half its two pieces over its turn, read on the log after merging samples within 10 m of a straight line (the log rounds each point to 8 m). Each cell gives main's figure, then the radius's; tunnels and viaducts summed over the eight areas.

| | settled 1850 | settled 1900 | settled 2050 | landfall 1850 | landfall 1900 | landfall 2050 |
|---|---|---|---|---|---|---|
| km of line | 8,357; 6,987 | 15,216; 12,508 | 21,496; 17,547 | 3,700; 3,147 | 13,992; 11,511 | 22,898; 18,555 |
| km coiling | 524.0; 1.4 | 1,060.7; 2.9 | 1,579.2; 3.9 | 216.7; 0.3 | 973.5; 2.1 | 1,769.1; 4.6 |
| turns sharper than 90 degrees | 6,051; 53 | 11,966; 111 | 17,362; 155 | 2,400; 18 | 10,797; 98 | 18,965; 182 |
| km in tunnel | 1,413; 1,533 | 2,679; 2,912 | 3,982; 4,314 | 626; 684 | 2,370; 2,598 | 4,365; 4,729 |
| km on viaducts | 200; 202 | 300; 329 | 485; 544 | 42; 48 | 275; 319 | 627; 705 |
| links laid straight or not found, more in a hundred | 5.8 | 6.6 | 6.8 | 5.9 | 6.6 | 7.4 |
| processor time, the radius over main | | | 0.52 (0.95 without planet 12) | | | 0.95 |

The coils go: 99.7 to 99.8 per cent of their length on both starts. What is left is a turn at a point (a piece of under 31 m to the point's square's middle, then back), under 0.25 km each and never more than 2 m of height; no knot remains whose corners break the radius, and none passes as a spiral (one that keeps the radius, climbs one way within its grade, and gains no height the link must give back). On the formation as graded, unrounded, planet 3 to 1850 (`tests/rail_course.rs`), the tightest corner is 270 m. The trunk roads' and turnpikes' log is the same byte for byte with the switch on.

It is asleep because the line gets dearer where the coils go. The coils lost height for nothing but their length; without them, the straight line, in a tunnel or on a viaduct where the ground asks, is often the cheapest course that keeps the radius. Some six links in a hundred more are laid straight, and the km on viaducts rise by an eighth to a sixth: more than the tenth and the one in a hundred set beforehand as the bound of a cure that buries the line. Carrying the heading in the search's state took only 7 of planet 6's 62 extra straight links back, so the cause is the radius, not the search. The tunnels and viaducts are the cells' route's, which a price for working a grade and a route priced by the same card are to mend; the radius is to go on with them.

## The corridor under the least radius (with `ways.rail_radius`)

**11 December 2026.** Under the radius some six links in a hundred more were laid straight than on main. The first thought was that a curve of 264 m round a spur does not fit 250 m either side of the straight line. So, with the radius only, a link the search lays straight or does not find is sought once more with its corridor widened beside the straight line to 2.9 squares, 362 m either side (`rail_course::WIDER`, `finder::Card::flank`), and the first way found under the straight line's bill is kept. Two things bound the width. A ring of the radius is some 750 m across, so a corridor of 375 m or more either side lets the course coil again. And the corridor is the distance to the straight line, so it reaches as far behind each point as beside the line: the widening is beside the line alone, between the two points, and behind them the corridor stays 250 m. A first try that widened the whole corridor to 375 m and then 500 m brought rings back round the points, with knots of grade and need among them. Roads have no corridor and no radius, and their log is the same byte for byte (planet 6, both starts, to 2050).

It measured as follows: the gate's eight areas from both starts to 2050, six families, the radius with the widened corridor against main and against the radius alone, summed over the areas.

| | settled 1850 | settled 1900 | settled 2050 | landfall 1850 | landfall 1900 | landfall 2050 |
|---|---|---|---|---|---|---|
| km coiling: main; radius; widened | 524.0; 1.4; 14.3 | 1,060.7; 2.9; 21.6 | 1,579.2; 3.9; 33.8 | 216.7; 0.3; 7.2 | 973.5; 2.1; 19.1 | 1,769.1; 4.6; 30.6 |
| share of the coils gone, widened | 97.3% | 98.0% | 97.9% | 96.7% | 98.0% | 98.3% |
| knots, widened (beside the turns at the points) | none | none | none | none | 2 of grade | 2 of grade, 1 of need |
| spirals, widened | 3 | 6 | 7 | 1 | 3 | 4 |
| links laid straight or not found, more in a hundred than main: radius; widened | 5.8; 3.9 | 6.6; 4.8 | 6.8; 5.1 | 5.9; 4.1 | 6.6; 5.0 | 7.4; 5.8 |
| km in tunnel and on viaducts, over main: radius; widened | 1.08; 1.08 | 1.09; 1.09 | 1.09; 1.09 | 1.10; 1.10 | 1.10; 1.10 | 1.09; 1.09 |

The railway's search to 2050 took 23 s settled and 12 s from landfall, where main's took 40 s and 45 s and the radius alone's 8 s each.

So the wider corridor takes back only a quarter to a third of the extra straight links, and the switch stays off: the bound set beforehand was one link in a hundred. For most of those links the corridor was never too narrow: within 362 m of the straight line, and within 500 m in the first try, no course that keeps the radius costs less than the straight line in a tunnel or on a viaduct. Main's cheaper courses there were the knots, which lost height for nothing but their length. The rest is for a price of working a grade and a route priced by the card. The few coils that come back are mostly spirals, which climb one way within their grade and pass over themselves, as the Gotthard's do; tests/rail_course.rs allows a coil only as such a spiral.

## The least radius made the game's

**16 December 2026.** `ways.rail_radius` is on under the game's rules (`WaysParams::game()`), on Stella's yes of that day, and Curves has left the experimental rules. It slept for the bound set before it was first measured: at most one link in a hundred more laid straight or not found than main. That bound read the radius against main's own courses, and on those links main's cheaper course was the knot, which lost height for nothing but its length and which no train could take. A link the radius lays straight is one where no curve of 264 m within the corridor costs less than the straight line in a tunnel or on a viaduct; the links not found do not rise. Nothing in the economy reads the course, so what the radius costs is in the line drawn, and the knots were the worse line. The pieces that were to come with it, working a grade and the route by the card, sleep for faults of their own ("What the bank's price measured", "What the route measured"), and the radius no longer waits on them.

The bars, set before this measure: no knot left; no more links not found than main; no fact of the economy moved; the course's search no slower. Measured on the gate's eight areas as chosen on 15 December 2026, both starts, played to 2050 under the game's rules with six families, round the water on, one program with the radius off and on (`examples/rail_curves.rs`, sixteen runs at a time beside a landing). The measure is the one of `tests/rail_course.rs`, read on the formation as graded (`RailBook::made`, unrounded), so its counts of main's turns and coils are not those of "What the least radius measured", which read the rounded log on the planets of 11 December. Sums over the eight areas, off → on:

| | settled 1900 | settled 2050 | landfall 1900 | landfall 2050 |
|---|---|---|---|---|
| km of line | 13,555 → 11,775 | 19,768 → 17,038 | 12,775 → 11,039 | 19,929 → 16,923 |
| km coiling | 1,393.7 → 21.2 | 2,300.8 → 25.4 | 1,650.2 → 20.1 | 3,290.1 → 24.4 |
| of it neither one way nor passing over itself 5 m apart, km | 310.6 → 0 | 507.3 → 0 | 296.1 → 12.1 | 622.0 → 12.1 |
| turns sharper than 90 degrees | 8,334 → 2 | 12,799 → 3 | 8,024 → 5 | 13,740 → 7 |
| corners tighter than 264 m | 10,273 → 2 | 15,806 → 2 | 10,066 → 0 | 17,059 → 1 |
| links laid straight or not found, in 100 | 23.7 → 26.8 | 23.8 → 27.5 | 25.3 → 28.5 | 24.7 → 28.3 |
| links not found | 23 → 23 | 31 → 31 | 19 → 18 | 29 → 27 |
| km in tunnel | 1,390 → 1,509 | 2,483 → 2,669 | 1,346 → 1,470 | 2,253 → 2,455 |
| km on viaducts | 119.5 → 145.2 | 172.1 → 210.0 | 167.1 → 194.7 | 415.6 → 490.3 |

- **The knots go.** Without the radius a coil that falls one way is no spiral: its corners are tighter than any train takes (main's tightest are 27 to 30 m), so all of main's coiling is knots. 98.9 and 99.3 per cent of it goes by 2050. What is left is spirals (14 settled, 6 from landfall), which keep the radius, climb one way and pass over themselves, as the Gotthard's do, and four knots from landfall, 12.1 km in all, which the wider corridor's flank brings back round a point (as on 11 December, "The corridor under the least radius").
- **Two corners of 207 m** stand on planet 11's settled run from 1900, under the radius by a fifth; not traced.
- **The line is shorter by 14 to 15 per cent:** that much of main's length was the knots' doubling back.
- **Straight links rise by 3.1 to 3.8 in 100** (6.6 to 7.4 on the planets of 11 December, which were upland), with the tunnel and viaduct km together 1.08 to 1.10 times main's. Links not found do not rise.
- **The search is a third of main's:** the course's search to 2050, summed over the eight areas, 45.3 s → 14.6 s settled and 47.9 s → 14.9 s from landfall (`RailBook::secs`); the runs' processor time 715 s → 684 s and 849 s → 816 s.
- **The economy does not move.** The gate's sweeps on both starts find no fact moved, and of the game's golden hashes only each start's `run.bin`, which carries the rail log, moved.

The tests: `tests/rail_course.rs` plays planet 3 to 1850 under `default_params()`, so its first test now lays the radius's course; the test of the bank's price plays its case with the radius off, as that rule landed, since under the radius one link's bill parts from its search's sum by 0.12 per cent (link 39058), a fault for the bank's price to trace before it is switched on.

## Working a grade (`ways.rail_bank_price`, asleep)

**14 December 2026.** Since the bank (below), nothing gave a steep grade a cost, so the line climbed at the bank wherever that saved a hand-month. With this switch on, working a grade has a price, read from A. M. Wellington's *The Economic Theory of the Location of Railways* (the 1887 text, in a printing of 1893), which prices distance, curvature, rise and fall and the ruling grade per train and then capitalises them, and from W. L. Webb's *The Economics of Railroad Construction*. Three prices and one interim term, each for a link in its year:

- **What a km of running is worth** (`rail_course::working`): `transport::RAIL_COST` a cell, half of it a km, at the island's carting price (`longrun::freight`), for half the weight the link carried last year both ways together (`TrafficState::goods`; a gap climbed one way is the other way's descent), times the promoters' induced traffic (`rail_induced`, 2.5), capitalised over the railway's hurdle (`rail_hurdle`, 6 per cent), at the island's wage: hand-months for one km of the link's traffic's running. A link that carried nothing has nothing to pay for.
- **The ruling grade, once a link** (`ruling_price`). A train is loaded for the steepest grade it must climb. On a grade G steeper than the ruling grade R, a train loaded for R needs (r + 20G)/(r + 20R) engines' pull (r the resistance on the level, lb a ton; 20 lb a ton for each per cent of grade). The bankers climb with it and come back light, so each metre the link would climb beyond R costs 2k/(r + R) engine-metres, k a banker's mile-run against a train-mile. Webb gives k = 0.4505 (§206: a pusher's mile-run is 45.05 per cent of a $1.50 train-mile) and r = 6 lb a ton (§204), so E = 0.0693 km of running a metre. Wellington's own figure (76.6 cents a mile of incline a round trip, on a $1.00 train-mile) gives 0.0589; the two agree within 1.2, so Webb's is kept. (Webb's 62.5 cents of §208 is the cost of a train-mile not run, not a train-mile, so it is not the k.) The price is `working` × E × (G − R) × L, nought at or under R.
- **Rise and fall, gap by gap.** A descent steeper than the train's own resistance needs its brakes, so rise and fall within the free grade r = 0.003 (1 in 333: the median of Wellington's usual 4 lb a ton, Webb's 6 and Vose's 8.6 at 10 mph) is free, and each metre a gap climbs beyond what r climbs over it pays F = 0.0386 km: Wellington's Class C rise and fall, $2.67 a year a foot a daily train for the round trip on a $1.00 train-mile (ch. IX, Table 124), the brakes included ("excessively destructive to wheels", par. 454; the Lickey's goods trains stopped at its top to pin their brakes down). The work m g h alone, at the fuel's share of a train-mile, gives 0.025 to 0.038 km; Wellington's figure, in the units of the rest, is used.
- **Curvature** is read and measured, never charged: Wellington's 600 degrees add 35.6 per cent to a train-mile (Table 115), so C = 0.00191 km of running a degree both ways. The levelling, the ladder and the route price straight pieces, which have no curve, and in the search a turn's cost would sit on each level's heading and unshare the rows the search shares. Measured, it comes to about an eighth of rise and fall's price.
- **The cover beyond the era's deepest shaft (interim).** The price list prices a tunnel as though Simms's shafts, 200 yards apart, could be sunk to any depth in any year. Under this switch, a metre of tunnel under more cover than the deepest shaft of its year (D: Dolcoath's 91 m before 1778, 180 m from 1778; the Vojtech shaft at Pribram, 284 m from 1800, 317 m 1820, 478 m 1840, 1,001 m 1875, 1,108 m 1890, 1,206 m 1920, 1,263 m 1935; Western Deep Levels' No. 3 shaft, 2,000 m, from 1961) is reached by no shaft. It keeps the price list's price, but it is driven from where a heading could start, the nearest square of the corridor whose ground lies no more than D above the formation, x metres off, at the era's pace v (464 m a year by hand, the Mont Cenis to 1863; 818 m with compressed-air drills from 1863; 1,010 m with dynamite from 1872, the Gotthard; 1,582 m with hydraulic drills from 1898, the Simplon; 9,180 m with boring machines from 1988, the Channel Tunnel). The money waits x / v years and pays interest at the railway's hurdle: price × ((1 + 0.06)^(x / v) − 1). Summed over a straight run driven from both ends, that is exactly what the money's years in the ground cost. Where no square of the corridor lies within D of a level, the heading starts at the nearer of the link's two points (no sample of the measure needed it). It leaves out the rest of the money that waits, the traffic forgone, and the rock's heat and weight, so it is a floor; matter's card of structures (M1, docs/designs/matter-core.md) replaces it. Its check: the Mont Cenis (13.7 km from 1857, nearly all beyond the 478 m of its day) would take 14.8 years at the hand's pace, and took 13.3 with machines from 1863; the Gotthard's and the Simplon's 7.4 and 6.3 years are the paces themselves.
- **A tunnel's two ends.** Each sample chose alone among its cutting, a tunnel and a viaduct, so a tunnel had no cost at its ends, and a ridge that passed the crossover for a sample or two got a tunnel a few dozen metres long. Under this switch a run of tunnel pays 228 hand-months where it begins and where it ends (`END_HM`): Saltwood's "Tunnel Entrances", excavation and brickwork, £1,628 8s 9d for the two in Simms's *Practical Tunnelling* (1844), at its labourers' 3s 3d a day. It is the one tunnel whose ends Simms prices apart; its approach cutting is the earth of the samples before it, priced already, and no cost of setting out a tunnel was found. A sample's kind is read at its own level by the price list (`BuildStep::class`, which the viewer reads too), so the charge is a function of the two levels of each gap, an exact equivalent of carrying the structure with each level; the search's sharing of its first gap's rows is given up where it is on.

Where these enter. Rise and fall, the cover term and the tunnel's ends are in the builder's one sum (`finder::carry`, `carry_step`, `carry_on`; `slide_g` prices rise and fall in the window exactly, `slide_e` the tunnel's ends), so the search, the grader (`grade`: rise and fall in the bill, the cover term and the ends in the bill and in what building costs, apart from the earth), the taut pull and the levelling read it alike. The ruling price is the same for every way one link's search may find at one grade, so it is not carried: it enters where the grade is chosen and in the bill. The search's grade (`need_grade`) walks a ladder from the least grade the straight line needs up by 5 per cent at a time to the bank, pinning the straight piece at each (`finder::ladder_grade`) with the ruling price added, and holds the least; it stops once the ruling price alone, with the piece pinned at the bank, reaches the least so far. The points are levelled by the same sum (`finder::level_line`): the straight pieces through the line's points carried in one pass at each grade of the ladder, each link's ruling price added once, the least taken level by level; the points kept before are held, and past the bank only over the links between two kept points that the bank cannot join, at the least grade their straight pieces need. The one-metre stand-in of the old levelling goes. The bill gains the ruling price at the course's steepest grade as graded. The search's bounds stay lower bounds, since each price only adds. A road's card has none of them and its arithmetic is as it was, to the bit; off, the railway's is too.

## What the bank's price measured

**14 December 2026.** The gate's eight areas from both starts, played to 2050 under the game's rules with six families, side by side: main's rules, the least radius alone (`ways.rail_radius`, the line this piece is set against), the radius with this switch, and two diagnostics in builds not kept: the new levelling and ladder with every price of working nought and no cover term or ends ("levelling"), and the radius line with the cover term alone ("cover"). Sums over the eight areas in 2050, settled / landfall; a gap is steeper than 1 in 100 above 0.011 (the log rounds a level to 0.1 m and a point to 8 m).

| | main | radius | levelling | cover | radius and this switch |
|---|---|---|---|---|---|
| km of line | 21,496 / 22,898 | 17,619 / 18,620 | 17,488 / 18,496 | 17,619 / 18,621 | 17,495 / 18,505 |
| share of the line steeper than 1 in 100, by length | 56.8 / 58.0 % | 57.9 / 58.8 % | 73.1 / 73.4 % | 57.9 / 58.8 % | 72.2 / 72.3 % |
| share of courses with a gap steeper | 63.7 / 64.1 % | 63.6 / 63.9 % | 91.7 / 91.6 % | 63.6 / 63.9 % | 90.2 / 89.5 % |
| links laid straight or not found, in 100 | 25.5 / 26.9 | 30.6 / 32.7 | 43.4 / 44.1 | 30.5 / 32.6 | 42.0 / 42.3 |
| tunnel km (share) | 3,982 (18.5 %) / 4,365 (19.1 %) | 4,295 (24.4 %) / 4,710 (25.3 %) | 4,138 / 4,483 | 4,295 / 4,710 | 4,165 (23.8 %) / 4,503 (24.3 %) |
| tunnels under 100 m, count | 95 / 128 | 23 / 22 | 54 / 63 | 23 / 22 | 47 / 55 |
| median tunnel, m (median of the areas') | 1,525 / 1,493 | 1,665 / 1,685 | 1,629 / 1,599 | 1,665 / 1,685 | 1,654 / 1,622 |
| deepest cover, m | 2,829 / 3,870 | 2,829 / 3,870 | 2,820 / 3,855 | 2,829 / 3,870 | 2,817 / 3,874 |
| tallest viaduct, m | 1,353 / 860 | 1,353 / 863 | 1,417 / 870 | 1,353 / 863 | 1,417 / 863 |
| the bill a km, hand-months | 12,870 / 12,014 | 16,997 / 16,181 | 16,522 / 15,358 | 17,088 / 16,250 | 16,738 / 15,442 |
| processor time, s | 999 / 1,163 | 935 / 1,110 | 1,028 / 1,184 | 976 / 1,146 | 1,237 / 1,399 |

(The radius and cover columns were run in one batch and the rest in another; the radius column's time is from the first. A run of main's took four times as long in one of three batches on planets 22 and 12, so main's time is the batch with this switch.)

- **The prices are small beside the earth.** Half the links (3,820 of 7,590 settled) carried no weight the year before their line was promoted, and pay nothing for working a grade; on planet 6 to 1900 the median of the rest is 5.6 hand-months a km of running. Over a link of 2 km held at the bank that is some 14 hand-months, against tens of thousands for its earth and structures. In the bill by 2050 (settled): the ruling price 0.17 per cent, rise and fall 0.13, the cover term 0.55, a tunnel's ends 0.24, and curvature, if it were charged, 0.02. That is what the game's traffic says beside the price list, and it is for the charging piece (5f) to weigh, not tuned here.
- **So the levelling decides.** Levelled by the straight pieces' own earth with every price nought, the points fall where a straight piece at the bank between them moves least earth, and the search then holds the bank: the share of the line steeper than 1 in 100 rises from 58 to 73 per cent, and a straight piece levelled for is often the cheapest course, so 13 more links in 100 are laid straight. The prices take back a tenth of that (73.1 to 72.2 per cent; 43.4 to 42.0 straight). The trade is there where there is traffic: on planet 6 to 1900, 214 of 746 links stopped on the ladder below the bank because the next grade's price passed what it saved (link 36413: 54 hand-months saved at 1 in 86 against a price of 45). No link held within 1 in 100 that the radius line held steeper.
- **The cover term moves nothing on the course.** On the radius line alone, the bill rises 0.4 to 1.5 per cent and not one tunnel goes: within the corridor there is no cheaper way round a ridge than its tunnel, and the term is at most a sixth of a tunnel's price (5 km beyond the deepest shaft by hand: 5.4 years, 17.5 per cent). 494 km of tunnel lie beyond their year's deepest shaft by 2050 settled, the longest drive 8.2 years.
- **A tunnel's ends** take tunnels under 100 m from 54 to 47 (settled) and 63 to 55 (landfall) against the levelling's; the radius line had 23 and 22, so the new levelling makes more short tunnels than the ends take away.
- **Britain's rulers.** A line steeper than 1 in 100 for 72 per cent of its length is a mountain railway's, not a main line's (the Settle and Carlisle none, the West Coast some 4 per cent, the Gotthard's ramps most of their length). Runs steeper than 1 in 45 over 3 km: 410 / 458 by 2050, against Britain's handful.
- **Arcshore's land** (`land.globe.arcshore`), the same eight areas: the same story, sharper. The share steeper than 1 in 100 by length 45.3 to 62.6 per cent (settled 2050), straight or not found 24.5 to 43.6 in 100 against main's 21.3; tunnel km 2,195 to 2,104; the median tunnel 1,374 to 1,424 m and the deepest cover 2,124 to 2,143 m; 14 samples beyond the deepest shaft had no square of the corridor within its reach and were driven from the link's nearer point.
- Off, it is main to the digit: on both starts' sweeps no fact differs, and both golden files stand. The roads' log (`way_first`, `way_log`) is the same byte for byte with the switch on on every area compared, planet 6 and 12 from both starts among them.

So the switch sleeps, and the least radius with it: under both switches 16.5 more links in 100 than main's are laid straight or not found (settled 2050; 15.4 from landfall), where the radius alone gave 5.1. What a grade's price was to cure, the levelling by straight pieces undoes. The route priced by the card (the next piece) levels by the same pieces, and should be measured with this in mind: a point levelled for the straight piece makes the straight piece the course.

## The route (`ways.rail_route`, asleep)

**14 December 2026.** The promoters choose a line's cells on the cells' graph (`ways::build_graph`), priced by `railways::build_cost`: lowland 1, hills 2.2, mountains 6, a river 1.5, 40 cells of level line for each 1,500 m between two cells' mean heights, a laid cell 0.15. Two cells of one mean height with a ridge between them look level to it, and the course, which must run from point to point within its corridor, then goes under the ridge. With this switch the route reads the course's own card instead:

- **Each link between two land cells is priced once a run**, the first time the railway's promoters reckon with the switch on (`rail_course::route_prices`, called by `ways::promote`), and again when a cell at either end gets its point and level (`promoted`). The prices are kept in the book (`RailBook::route_len`, `route_works`, `route_bridge`).
- **The piece** is the straight line between the two cells' points, or a cell's meeting place where it has none yet, read at the course's own samples (no gap longer than half the search's longest step, about 140 m), its ground by the land's surface at each (`crossings::metres_at`), with no box. A sample on standing water, other than at the two places' own squares, refuses the link, as the card refuses it (the sea, a lake, ground at or under the sea, read at the square's middle as the roads' ground is read). A town's houses and parks cost its length four times, as on the card.
- **It is graded on the card** (`finder::grade_ends`, beside `grade`, on `carry` as the course is): each sample the least of its earth, a tunnel and a viaduct, at levels from the least ground on the piece to the most, none below the sea. An end whose point has its kept level stands at it; an end with none is free, at any level, its earth charged for its half gap. Where both ends are held further apart than the bank climbs over the piece, it is priced at the least grade that climbs it, as a course's search is (`least_grade`). With `ways.rail_bank_price` on, the piece is held at the grade its ladder chooses, from 1 in 100 up by 5 per cent at a time to the bank, the link's ruling price added once at each and the least sum taken, with rise and fall gap by gap, a tunnel's ends, and the interim cover term in the sum; the cover term's heading starts at the nearest sample along the line itself whose ground lies within the year's deepest shaft of the formation (there is no corridor), or at the nearer end. With that switch off, at the bank alone. A straight piece has no curvature, so none is priced.
- **Each river it crosses** is paid where it is crossed, every point at which the straight line meets a drawn river (one that carries 1 m3/s and up), at the width the crossings reckon costs in (4.4 times the root of the flow), at `BRIDGE_HM`, **317 hand-months a metre of water**: the median of three railway bridges over rivers, each its cost over the metres of water it spans and 22 days of a London builder's labourer's wage of its years (A. L. Bowley, *Wages in the United Kingdom in the Nineteenth Century*, 1900, section XII: 3s a day from 1847, 3s 4d from 1853). The High Level Bridge at Newcastle, 1847 to 1849, "the bridge and its immediate approaches had cost £243,000" over four river spans of 38.1 m: 483. The Royal Border Bridge at Berwick, 1847 to 1850, £253,000 (the Tweed's bridges' own history) over thirteen arches over the river of 18.6 m: 317. The Royal Albert Bridge at Saltash, 1854 to 1859, the contractor's fee of £162,000 over the Tamar's 340 m: 130. All three are high over large rivers and the first two include their land arches and approaches, so the price is a ceiling for a small river; London's wage is the country's highest, so in hand-months they are a floor. Every page was read on 14 December 2026 on Wikipedia but the Berwick bridge's cost.
- **Its units stay cells of open line.** A link costs its length in cells, a town's square at its multiple, and its works and bridges in hand-months over the year's price of a cell of line (`cell_price`, the one the course is laid with), the graph made again from the kept prices each time the promoters reckon (`rail_course::route_graph`), so that the route's test of 1e5 keeps its meaning. A link with a kept course costs its length alone. No link is refused for its grade. With the switch on the route reads none of the cells' prices; `build_graph` stays for the switch off, the canal and the tests' island, which lays no course.
- **One pass.** The route is not looped against its graded line. For each link laid, its price as the route guessed it is printed beside its course's bill (`ISOSTATE_RAIL_ROUTE`; never recorded), the per-link check.

`railways.climb`, which wound the route at the ruling grade and refused a link past the bank, never switched on, went with this piece ([railways.md](railways.md), "What a climb cost").

## What the route measured

**14 December 2026.** The gate's eight areas from both starts, played to 2050 under the game's rules with six families, side by side: main's rules, the bank's price's line (`ways.rail_radius` and `ways.rail_bank_price` on: the line this piece is set against) and the route on top of it. Sums over the eight areas in 2050, settled / landfall, unless a year is given.

| | main | the bank's price | with the route |
|---|---|---|---|
| km of line, 1900 | 15,216 / 13,992 | 12,462 / 11,474 | 14,065 / 13,493 |
| km of line, 2050 | 21,496 / 22,898 | 17,495 / 18,505 | 19,482 / 21,904 |
| tunnel km (share) | 3,982 (18.5 %) / 4,365 (19.1 %) | 4,165 (23.8 %) / 4,503 (24.3 %) | 2,144 (11.0 %) / 2,813 (12.8 %) |
| of it between the points (a ridge in the corridor), share of the line | 2.9 / 2.9 % | 3.5 / 3.5 % | 1.0 / 1.2 % |
| tunnel km in strings | 2,417 / 2,646 | 2,959 / 3,240 | 1,601 / 2,136 |
| median tunnel, m | 1,525 / 1,493 | 1,654 / 1,622 | 1,161 / 1,196 |
| viaduct share | 2.3 / 2.7 % | 3.0 / 3.7 % | 1.1 / 1.7 % |
| tallest viaduct, m | 1,353 / 860 | 1,417 / 863 | 1,291 / 1,713 |
| deepest cover, m | 2,829 / 3,870 | 2,817 / 3,874 | 2,952 / 2,981 |
| the bill a km, hand-months | 12,870 / 12,014 | 16,738 / 15,442 | 6,814 / 10,679 |
| runs steeper than 1 in 45 over 3 km | 497 / 567 | 410 / 458 | 113 / 125 |
| links laid straight or not found, in 100 | 25.5 / 26.9 | 42.0 / 42.3 | 38.9 / 39.3 |
| knots at a point (the coils' measure's kind) | 1,183 / 1,390 | 48 / 40 | 116 / 154 |
| trunks' course over the straight between their ends, median | 1.52 / 1.58 | 1.27 / 1.29 | 1.51 / 1.55 |
| processor time, s | 1,013 / 1,159 | 1,250 / 1,399 | 1,586 / 1,848 |

- **It does what it is for.** The tunnels a route makes by crossing a ridge between two points fall by two thirds, to 1.0 and 1.2 per cent of the line, and with them the tunnel share halves, the strings fall by a third to a half, the median tunnel by 500 m, and the bill a km by 59 and 31 per cent. The lines wind (a trunk's course is 1.5 times the straight line between its ends, beside the Semmering's 2.0 and the Albula's 1.85), and the railway keeps more of main's length than the bank's price alone did (91 and 96 per cent of main's km by 2050, against 81). What is left of the tunnels, nine tenths, lies at a link's end: points levelled below their ground.
- **Planet 7 moved onto lowland** (45 S 120 W, settled, to 1900): main 2,341 km and no tunnel, the bank's price 1,999 km and 1.5 km of tunnel, the route 2,395 km and none.
- **The per-link check finds the guess right for most links and badly wrong for a few.** Of 9,618 links laid with the route (settled; 10,908 from landfall), the median bill is the guess to a thousandth, and half lie within a half of it. But 13 to 15 per cent are billed more than ten times their guess, and they hold two thirds to three quarters of the whole bill: 81 and 86 per cent of the bill was not in the guesses. The worst are viaducts 800 to 1,500 m tall, kilometres long, every one with both its points new with its own line and both ends free in the guess. Each link was guessed alone, its ends free, so each straight piece followed the ground down into a deep valley and up again; but a line's new points are levelled together within the bank (`finder::level_line`), and a chain of 2 km links cannot get a kilometre down and back at 1 in 37.7, so it stays high and bridges the valley. That is the free ends' risk, and it is why the tallest viaducts are taller than before (planet 12 from landfall: 1,467 m in 1918, against the bank's price's 602 m), not a point kept high before the valley was priced.
- **Standing water** refuses a link whose straight piece crosses it: some 150 to 480 an area. Of the links laid on the bank's price's line, 87 (settled) and 92 (landfall) crossed standing water straight, and its course went round within its corridor for 12 and 7; the rest were drawn straight, not found. On planet 21, settled, main's first trunk (1886) began with such a link; with the route its way round is longer in cells, the money by the cell does not pay for it, and the area's first line waits until 1909. By 2050 it has 1,345 km against main's 1,250.
- **Arcshore's land** (`land.globe.arcshore`), the same eight areas, 2050, settled / landfall, main, the bank's price, the route: km 21,774 / 22,818, 18,164 / 19,279, 21,370 / 22,759; tunnel share 9.2 / 10.0, 11.6 / 11.8, 4.7 / 6.2 per cent, of it between the points 1.5 / 1.7, 1.7 / 1.7, 0.4 / 0.6 per cent of the line; viaducts 1.1 / 1.2, 1.6 / 1.7, 0.2 / 0.4 per cent; the bill a km 6,060 / 6,006, 7,693 / 7,329, 2,096 / 3,030; the tallest viaduct 1,050 / 1,041, 1,049 / 777, 571 / 1,371 m; the deepest cover 2,124 / 3,037, 2,143 / 3,033, 2,766 / 3,016 m; straight or not found 21.3 / 23.9, 43.6 / 45.9, 50.0 / 50.4 in 100. The route keeps main's km to 2 per cent, no area loses its railway, and the lived cells a line crosses by 1900 rise or hold on every area. The per-link check is better there (within twice for 81 and 79 per cent of links) but 4.5 and 6.5 per cent of links billed more than ten times their guess still hold 40 and 52 per cent of the bill. Its processor time is 1.29 and 1.22 times the bank's price's, 1.58 and 1.51 times main's.
- **The economy moves** (the bank's price alone moves none of it: it changes only the drawn course). Eight islands from both starts to 2050: the colony's standing check holds at 15 of 24. On the settled island's table three facts leave their band: years with hunger after 1900, none on any island under main's rules, 0.8 a run with the route (seeds 3, 6 and 8 settled, 3 and 8 from landfall; not yet traced to their districts); railway in 1900, 3.19 km a thousand people to 4.04 (the band's top is 4.00), the network being longer; and a town's prices over its city's, least, to 1900, 0.70 to 0.66 at the band's edge.
- **The time.** The first pricing of an area's 20,000 to 34,000 links takes 20 to 80 s (planet 6: 47 s), three quarters of it the ladder of `ways.rail_bank_price`'s grades (without that switch, 4 s; on flat ground, 4 s either way); pricing again after a line, a few hundred links, a tenth of a second. With the longer network this is 1.27 and 1.32 times the bank's price's processor time and 1.56 and 1.59 times main's, past the 1.1 asked.

So it sleeps. The route sees the ridges, and the line is truer on most of the rulers; but its guess does not see the chain of a line's points, and a few links' viaducts cost more than all the rest. Before it is switched on, the guess should see that chain: a loop (route, level, price the line's links at their levelled points, route again), or a cheaper guess in which each cell stands at one level for all its links.

## Round the water (`ways.rail_round_water`, on in the game since 15 December 2026)

**15 December 2026.** The builder's search keeps each level it carries within what the grade climbs over the straight distance left to the link's far point (`finder::search_built`, its `lefts`): a course does not wind to lose height. Standing water anywhere in the box lifts that rule, since a road ferried over water may change its level there for nothing. But the railway's card refuses standing water, and its points are chosen dry: nothing of it is ferried. So for the railway the lift does one thing, it lets the course coil, and with no bound to stop it the search reads every level of the box on every square of the corridor before a coil reaches the far point.

That is what the speed bar found holding the slowest year of ten runs in sixteen (railway planning, `rail::plan`, 2 to 5.5 s in a single year). The promoters' own work, the pairs' routes and the savings, is a few hundredths of a second a year; nearly all of a spike is the course's search for one link. On landfall, area 17, in 1851, two points stand 3 km apart and 77 m apart in level, with a lake across the straight line between them. The straight line bounds nothing (it crosses water) and the grade is held at 1 in 100 (none steeper is read off a straight line that crosses water), so the only course is 7.7 km of line coiled inside a corridor 500 m wide. The search read 2.1 million levels, over the box's whole range of 1,753 m, two seconds, nine tenths of that year's railway planning. On landfall, area 4, in 1945, the same, with one of the two points standing in a lake (a point is put at its cell's meeting place where no dry spot is fit): 3.6 million levels.

With the switch a way that is never ferried (`Card::round_water`, set by `lay_link`) reads no water's lift: in a box with a lake its levels are held to the grade's climb as on dry ground. A link that only a coil could lay was then not found at all and kept the straight line between its points with no quantities, as a link parted by standing water does (one link of 295 on landfall 17 to 1852), until the grade it needs across the water was read ("The grade across the water, and on in the game"). Nothing in the economy reads the course, so only the rail log moves; tests/rail_course.rs plays planet 17 from landfall to 1852 with it on and off and holds the months and the news the same to the bit, and no course falling further between its points than its grade climbs over the straight line between them and 750 m more (without it, one coil does, by 39 m).

Two cures that would have changed nothing were tried first and dropped. A guess for the corridor, as the roads have (a quick search near the ground, its cost a hair over bounding the full search): it found a way on none of the costly links, whose points' kept levels stand off the ground, and even a perfect bound, the full search's own cost, made the costly search read more levels, not fewer (2.39 million against 2.12 million), since a bound only splits each square's levels into more takings. And a stronger floor, which the roads found changes one course in a few hundred where two ways cost the same to the bit (courses.md, "Not used: a stronger floor"). The search reads what it reads because its bound is infinite and its reach is lifted, and both are rules, not waste: so the cure is a rule, and it sleeps.

## What round the water measured

**15 December 2026.** The gate's eight areas from both starts, played to 2050 under the game's rules with six families, release builds: main's program (c3dfcf36) and the branch's with `--params` setting `[ways] rail_round_water = true`, two runs at a time, each year's processor time read at its end (the speed bar's timer, which reads the turn timer's `rail::plan` as railway planning, its wall seconds scaled to the year's processor time). Every run's months and news hash the same to the bit as main's; only `run.bin`, which carries the rail log, differs.

| start, area | railway planning, worst year, main | with the switch | slowest year of the run, main | with the switch | railway planning in the run, main / with, s |
|---|---|---|---|---|---|
| landfall 17 | 2.02 (1851) | 0.90 (1842) | 2.27 (1851) | 2.22 (1856) | 12.1 / 8.2 |
| settled 11 | 0.61 (1966) | 0.31 (1836) | 0.91 (1966) | 0.59 (1981) | 7.6 / 6.4 |
| landfall 4 | 2.52 (1945) | 0.40 (1913) | 3.30 (1945) | 1.62 (1924) | 16.7 / 9.8 |
| landfall 11 | 2.20 (1879) | 0.46 (1861) | 2.70 (1859) | 2.78 (1859) | 13.3 / 7.9 |
| settled 7 | 0.46 (1859) | 0.51 (1859) | 0.73 (1998) | 0.78 (1859) | 4.9 / 5.4 |
| landfall 7 | 0.32 (1849) | 0.33 (1849) | 1.00 (1960) | 0.91 (1973) | 5.3 / 5.3 |
| settled 33 | 0.44 (1831) | 0.31 (1836) | 1.44 (1973) | 1.48 (1973) | 11.1 / 9.0 |
| landfall 33 | 0.82 (1859) | 0.37 (1841) | 1.34 (1961) | 1.02 (1958) | 10.1 / 8.0 |
| settled 5 | 0.51 (1828) | 0.50 (1828) | 0.81 (1935) | 0.80 (1935) | 8.7 / 7.8 |
| landfall 5 | 2.49 (1867) | 0.57 (1833) | 2.69 (1867) | 0.97 (1959) | 10.4 / 7.1 |
| settled 4 | 0.89 (1875) | 0.36 (1839) | 1.23 (1869) | 1.27 (1869) | 11.5 / 9.6 |
| settled 3 | 0.47 (1822) | 0.47 (1822) | 0.75 (1968) | 0.75 (1968) | 8.9 / 8.5 |
| landfall 3 | 0.64 (1840) | 0.80 (1840) | 1.66 (1850) | 1.59 (1850) | 7.1 / 7.1 |
| settled 17 | 2.13 (1845) | 0.74 (1928) | 2.52 (1845) | 2.17 (1848) | 13.7 / 9.4 |
| settled 39 | 0.62 (1958) | 0.49 (1958) | 1.58 (1868) | 1.38 (1868) | 5.5 / 4.8 |
| landfall 39 | 1.19 (1969) | 0.47 (1958) | 1.61 (1969) | 0.97 (1968) | 14.0 / 9.7 |

- Railway planning's worst year falls from 2.0 to 2.5 s on six runs to 0.9 s at most on all sixteen; the rest were never spikes and move only by the machine's noise (the same program read twice moves a year by up to a fifth). Over the sixteen it took 161 s of processor time in all, and 124 s with the switch.
- The four runs again, both programs (a second reading): landfall 17 2.02 to 0.83 s, settled 11 0.61 to 0.29, landfall 4 2.49 to 0.39, landfall 11 2.16 to 0.43.
- The slowest year of all sixteen is then landfall 11's 1859, 2.78 s (2.05 s at the second reading), held by the year's end outside the yearly step (2.5 s), which was already there; railway planning is still the largest part of three runs' slowest years, but those years are 0.6 to 0.8 s.
- What the line becomes: on landfall 17 to 1852, 295 links either way; 18 whose box held a lake read fewer levels and may lie differently; one, the coil, is not found. The links by levels read, to 1946 on landfall 4 and to 1860 on landfall 17, cost 160,000 levels at most, where the coils cost 2.1 and 3.6 million.

It slept by the convention every new rule follows, and was switched on in the game the same day, once the grade it was missing was read (below): its coils are a fault the page names ("What worries me"), and a railway's course should not be what decides the slowest year of the game.

## The grade across the water, and on in the game

**15 December 2026.** With round the water, a link whose straight line crosses standing water was held at the ruling grade, 1 in 100, however far apart its points lie in level: the grade a link's search begins at (`need_grade`, through `Field::straight_grade`) and the steeper grade it tries when it finds nothing (in `finder::search_built`) are both read off the straight line by `finder::least_grade`, and that read no grade at all off a line that crosses water, since a ferried road's level is free over the water. The railway is never ferried, and its search holds every level within the grade's climb over the straight distance left to the far point, water or not. So `least_grade` now reads a way that rounds the water (`Card::round_water`) as climbing over the water's gaps as over the land's: the grade the land on either side needs. A road's card does not round the water, and its arithmetic is as it was, to the bit.

Measured on the gate's eight areas from both starts, played to 2050 under the game's rules with six families and the switch on (work builds, four runs at a time; `ISOSTATE_RAIL_LINKS`, whose line now says whether water parts the link and where its two points are):

| | before the grade | after |
|---|---|---|
| links sought, sixteen runs | 14,736 | 14,736 |
| not found (the search ran and found nothing) | 5 | 0 |
| parted by water within the corridor (no search) | 60 | 60 |
| months and news, against the switch off | the same, all sixteen | the same, all sixteen |

The five were landfall 17's and settled 17's link 26929 (77 m apart over 3 km, the coil of "Round the water"), landfall 11's 21215, landfall 4's 17507 (the point in the lake) and settled 5's 33422; four are now found at the bank, 1 in 37.7, and one at 1 in 53, each with 51,000 to 117,000 levels read, none a spike (the costliest link of any run reads 399,000, the same before and after). A sixth link, settled 3's 27111, was taken as found with nothing read at 1 in 100, a grade at which its two points 66.5 m apart over 2.5 km cannot be joined; it is now found at the bank. The sixty links parted by water stand where a lake lies truly between the two points within the corridor, which no grade lays: they keep the straight line with no quantities, as before.

So the switch is on under the game's rules. Nothing in the economy reads the course: of the game's golden hashes, only each start's `run.bin` of the run to 2050 moved, which carries the rail log, and the colony's check (seeds 1 to 8 from both starts to 2050) differs from the switch off in none of its 4,846 and 4,855 facts. The sixteen runs above under the game's rules, each year's processor time read at its end (work builds, four at a time on a loaded machine): railway planning's worst year is landfall 17's 1842, 0.92 s, and 124 s over the sixteen, as with the switch alone; the slowest year of all is landfall 11's 1859, 3.1 s, nearly all of it the year's end outside the yearly step, as before.


## What the bank measured

**11 December 2026.** The points levelled within the bank, each link searched at the least grade its points need, measured as the price list was: the gate's eight areas from both starts, played to 2050 under the game's rules with six families, main's program with the switch off, the price list's and this one's with it on, side by side on each area and start, four areas at once. Each cell gives the price list's figure, then the bank's; the price list's equal its own table above, so they are that rule measured afresh. The rulers are those above.

| | settled 1850 | settled 1900 | settled 2050 | landfall 1900 | landfall 2050 |
|---|---|---|---|---|---|
| km of line | 7,777 / 7,895 | 15,994 / 16,233 | 22,292 / 22,757 | 14,717 / 14,776 | 21,313 / 21,636 |
| in tunnel | 32.5 / 17.6 % | 32.6 / 17.0 % | 34.9 / 18.6 % | 32.7 / 16.9 % | 35.0 / 18.5 % |
| on viaducts | 2.2 / 1.0 % | 2.6 / 1.1 % | 2.7 / 1.2 % | 3.1 / 1.7 % | 4.3 / 2.5 % |
| the median tunnel, m | 1,932 / 1,566 | 1,875 / 1,520 | 1,871 / 1,528 | 1,894 / 1,562 | 1,870 / 1,560 |
| tunnel km in strings | 75 / 62 % | 72 / 60 % | 72 / 59 % | 72 / 59 % | 72 / 60 % |
| the deepest cover, m | 1,804 / 1,709 | 3,052 / 2,731 | 3,667 / 2,843 | 2,897 / 2,415 | 4,203 / 2,560 |
| the tallest viaduct, m | 571 / 589 | 571 / 651 | 692 / 651 | 698 / 616 | 770 / 2,358 |
| the bill, hand-months a km | 12,572 / 6,676 | 12,916 / 6,895 | 14,001 / 7,579 | 16,318 / 8,481 | 19,730 / 16,059 |
| courses steeper than 1 in 100 | 0.3 / 57.9 % | 0.2 / 59.8 % | 0.5 / 62.7 % | 0.5 / 59.9 % | 0.5 / 64.2 % |
| courses steeper than 1 in 37.7 | 0.2 / 0.1 % | 0.1 / 0.1 % | 0.3 / 0.3 % | 0.3 / 0.2 % | 0.3 / 0.3 % |
| links searched steeper than 1 in 100 | 0.2 / 57.3 % | 0.2 / 59.3 % | 0.5 / 62.1 % | 0.5 / 59.1 % | 0.4 / 63.5 % |

Landfall in 1850 (3,565 / 3,506 km): tunnel 23.3 / 13.4 %, viaduct 0.9 / 0.4 %, the bill 8,048 / 4,751 a km. Processor time, summed over the eight areas against main's with the switch off: settled 1.036 for the price list and 1.067 with the bank (924 s, 957 s, 986 s; the bank by area 1.05 to 1.08), landfall 1.039 and 1.052 (897 s, 931 s, 943 s; by area 1.03 to 1.08). Off, it is main to the digit: on both starts' sweeps of the eight areas no fact differs, and both golden files stand.

What it says:

- **The tunnels halve,** from a third of the line to under a fifth, and the bill with them, to 6,700 to 8,500 hand-months a km, near the Settle and Carlisle's 8,100. The median tunnel is still 1.5 km and the deepest still kilometres: the cells' route still crosses ridges a railway would go round.
- **Three links in five need more than the ruling grade,** and most of those need the bank itself. Levelling the points weighs only what the points cost, so wherever following the ground saves anything there, a link takes the bank; nothing in the game yet prices a steep grade (a banking engine, a lighter train). Under 0.3 per cent of courses are steeper than the bank, where points kept by two lines lie further apart.
- **One area climbs into the sky.** Planet 12 from landfall builds lines from 1950 high in the mountains beyond its ridge on viaducts up to 2,358 m tall, and its bill is 60,710 hand-months a km; without it, landfall's bill in 2050 is 8,344 a km against the price list's 18,059. Most likely a point on a high pass, kept near the pass's height, from which a later branch may fall only 53 m a link.
- **One search a link.** No link is sought twice now (none on planet 6 to 1900, where the price list sought two again), but a search at the bank carries about 2.7 times the levels one at the ruling grade carries, so the run costs 1 to 3 per cent more than the price list's.

## What the price list measured

The gate's eight areas from both starts, played to 2050 under the game's rules with six families and the switch on: main's program with the switch off, the course as landed in stage 5b (the earth capped at 67 and 47 m) and the course with the price list, side by side on each area and start, four areas at once. Each cell gives 5b's figure, then the price list's. A tunnel here is a run of tunnel within one link, as the record lists it; "in strings" is the share of tunnel km in links that are more than 90 per cent tunnel. The rulers are the study's, and are rulers, not gates.

| | settled 1850 | settled 1900 | settled 2050 | landfall 1900 | landfall 2050 | ruler |
|---|---|---|---|---|---|---|
| km of line | 7,670 / 7,777 | 15,708 / 15,994 | 21,825 / 22,292 | 14,279 / 14,717 | 20,563 / 21,313 | |
| in tunnel | 23.7 / 32.5 % | 23.4 / 32.6 % | 24.4 / 34.9 % | 25.0 / 32.7 % | 28.4 / 35.0 % | Britain 2.1 %, Settle and Carlisle 5.6 %, Gotthard 14.5 % |
| on viaducts | 12.7 / 2.2 % | 13.4 / 2.6 % | 14.8 / 2.7 % | 12.2 / 3.1 % | 12.6 / 4.3 % | 1.3 to 3.5 % |
| the median tunnel, m | 1,989 / 1,932 | 1,963 / 1,875 | 1,944 / 1,871 | 1,966 / 1,894 | 1,958 / 1,870 | 323 to 532 |
| tunnel km in strings | 74 / 75 % | 73 / 72 % | 73 / 72 % | 73 / 72 % | 74 / 72 % | toward nothing |
| the deepest cover, m | 1,886 / 1,804 | 3,257 / 3,052 | 4,260 / 3,667 | 3,406 / 2,897 | 5,408 / 4,203 | Simplon 2,150 |
| the tallest viaduct, m | 1,067 / 571 | 1,067 / 571 | 1,912 / 692 | 836 / 698 | 1,017 / 770 | Fades 132.5 before 1914 |
| the bill, hand-months a km | 22,246 / 12,572 | 22,229 / 12,916 | 23,351 / 14,001 | 22,794 / 16,318 | 25,113 / 19,730 | Settle and Carlisle 8,100 |
| courses steeper than 1 in 100 | 7 / 7 | 15 / 12 | 49 / 37 | 17 / 26 | 25 / 36 | |

Landfall in 1850 (3,488 / 3,565 km): tunnel 14.4 / 23.3 %, viaduct 8.2 / 0.9 %, the bill 14,615 / 8,048 a km. Processor time, summed over the eight areas against main's with the switch off: settled 1.049 for 5b and 1.062 with the price list (960 s, 1,007 s, 1,020 s; the price list by area 1.01 to 1.14), landfall 1.042 and 1.045 (999 s, 1,041 s, 1,044 s; by area 1.03 to 1.06). Off, the price list is main to the digit: on both starts' sweeps of the eight areas no fact differs, and both golden files stand.

What it says:

- **The viaducts are history's now.** A bank becomes a viaduct only from 60 m, and a viaduct costs by its height, so the line no longer strides over valleys on arches: 2 to 4 per cent of it is on viaducts, inside the ruler. The tallest are still 570 to 770 m, where the points' levels hold the line high over a valley between two ridges.
- **The tunnels are not.** A cutting becomes a tunnel from 37 m, not 67 m, so the share in tunnel rises from a quarter to a third. They are still kilometres long and kilometres deep: nearly three quarters of the tunnel km lie in links that are all tunnel. A price cannot mend that. The line is held to the ruling grade between points set on the promoters' route over the cells, and that route crosses ridges a railway would go round. Depth now costs, so the deepest cover falls by 5 to 22 per cent, to what the points force and no further.
- **The bill falls by a third to a half,** to 13,000 to 20,000 hand-months a km, against the Settle and Carlisle's 8,100 with everything in it. Nearly all of it is tunnel. The earth moved falls from 2.5 million m3 a km to about 0.11 million, since earth is now counted only where it is the cheapest.
- **The haul of spoil.** A diagnostic build (not kept) with the railway's earth dearer by Gillespie's haul at a 305 m lead, settled to 2050: tunnels 34.7 per cent in 1900 (32.6 without), viaducts 3.7 (2.6), the bill 13,494 a km (12,916). It moves the thresholds a long way but the shares only by a point or two.

## What it measured (stage 5b, as landed)

The gate's eight areas from both starts, played to 2050 under the game's rules with six families and the switch on, each beside main's program for its processor time. Measured on the tree with the ferries and the height in metres on in the game, the corridor at 2 squares. The earth was then priced only to 67 m and 47 m, and tunnels and viaducts were counted, not priced.

| | settled 1850 | settled 1900 | settled 2050 | landfall 1900 | landfall 2050 |
|---|---|---|---|---|---|
| links laid (no course: water) | 2,817 (28) | 5,726 (55) | 7,999 (71) | 5,271 (68) | 7,631 (85) |
| km of line, along the courses | 7,670 | 15,708 | 21,825 | 14,279 | 20,563 |
| km the promoters counted, 2 km a new cell | 5,594 | 11,370 | 15,782 | 10,388 | 15,064 |
| earth, m3 a km | 2.41 million | 2.42 million | 2.54 million | 2.48 million | 2.74 million |
| in tunnel, km (share) | 1,815 (23.7 %) | 3,676 (23.4 %) | 5,325 (24.4 %) | 3,570 (25.0 %) | 5,839 (28.4 %) |
| the deepest tunnel, m under the ground | 1,886 | 3,257 | 4,260 | 3,406 | 5,408 |
| on viaducts, km (share) | 976 (12.7 %) | 2,108 (13.4 %) | 3,225 (14.8 %) | 1,744 (12.2 %) | 2,588 (12.6 %) |
| the tallest viaduct, m | 1,067 | 1,067 | 1,912 | 836 | 1,017 |
| courses steeper than 1 in 100 / 1 in 37.7 | 7 / 3 | 15 / 7 | 49 / 22 | 17 / 8 | 25 / 12 |
| the bill, hand-months a km | 22,246 | 22,229 | 23,351 | 22,794 | 25,113 |
| what the promoters paid, hand-months a km of new cells | 439 | 333 | 289 | 334 | 283 |

Planet 6, settled, in 1850: 1,357 km of line, 426 km in tunnel (the deepest 1,880 m under the ground) and 214 km on viaducts (the tallest 520 m). The viewer's own finder had 274 km on viaducts, the tallest 1,204 m, and 413 km of inclines: where its line climbed, this one, held to 1 in 100, goes under.

What it says:

- **The cells' route is the fault.** Held to a main line's grade between its points, a quarter of the railway is in tunnel and a seventh on viaducts, on every area but the flattest, from both starts. The tunnels are not tunnels: a line a kilometre or more under the ground is the measure of how far the promoters' route over the cells (`ways::build_graph`, a unit of height 40 cells of level line, nothing refusing a grade) climbs past what a railway can. Climbing and falling come to under 8 m a km, since the levels hold the grade and the ground does the rest.
- **The courses hold their grade.** Of 7,999 courses on the settled start to 2050, 49 are steeper than 1 in 100 and 22 than 1 in 37.7, every one where two points kept by earlier lines lie further apart than the grade climbs (a junction closing a loop).
- **The bill dwarfs what was paid.** At Gillespie's rate for the earth up to a tunnel's depth and a viaduct's height, a km of these courses costs some 22,000 to 25,000 hand-months to build, about 40 to 120 times what the promoters reckoned for their materials and navvies. Most of it is the earth of the tunnels' and viaducts' stretches, priced to 67 m and 47 m as the brief asked: a stretch in tunnel moves 7,300 m3 a metre at that depth. The materials alone, the length's price, are under 2 per cent of the bill.
- **Processor time**: main's program and the branch's, side by side on each area and start, three areas at once, summed over the eight areas: 1.068 times on the settled start (722 s against 771 s) and 1.060 on landfall (763 s against 809 s); by area 1.04 to 1.09. Runs beside other work swung by 10 per cent either way.

**Its time.** `ISOSTATE_RAIL_TIMES=1` prints at each year's end the links sought so far, the levels their searches carried and the seconds they took; `ISOSTATE_RAIL_LINKS=1` prints each link as it is sought. Neither is written to the record.

## What it does not do

- It changes no rule: the promoters' route is the cells', and their bill the cells'. Charging the line by its courses is stage 5f.
- The viewer's ground is not dug: a cutting is drawn on the ground with faces either side, the rails up to some 50 m over the level the simulation laid them at (stage 5c).

## What worries me

- **The course coiled in the game** (seen when it was first drawn, stage 5c). The builder's search carried a level with each square but no heading, so where losing height is cheaper than a bank or a tunnel it doubles back and forth over the same squares of 125 m, falling at the bank's grade on each pass: a knot some 60 m across that no train could take. Played to 1900, settled, 167 of planet 6's 744 links coiled, 250 of its 2,247 km (the most 369 m of height in one coil), on planet 22 220 of 2,477 km and on planet 21 58 of 767; over the eight areas, 1,579 km of 21,496 by 2050. The least radius ("The least radius") cures it: 99.7 per cent of the coils go. It slept from 11 to 16 December because the line it leaves is dearer in viaducts and straight links than was allowed beforehand; it is on in the game since 16 December 2026 ("The least radius made the game's"), and the viewer no longer draws knots. Round the water (on in the game since 15 December 2026, "Round the water") takes away the coils that a lake in the box allowed, which lose height beyond the grade's climb over the straight line; the knots that stayed within it were the radius's to cure.
- The price list is thin: six tunnels and four viaducts, built from 1835 to 1875, each turned into hand-months at one ordinary hand's wage of its year, three of them at a wage read for a nearby year or another trade. One price serves every rock and every year to 2050, and the rock drill and the steam shovel are not in it.
- The haul of spoil is not priced (see "The price list"). Pricing it moves the earth's price for the roads too, so it is a planned move of its own.
- The tunnels are still kilometres deep and long, though half as many with the points within the bank. The cells' route makes them; the route priced by the same card is the next step.
- Three links in five climbed at more than the ruling grade, most at the bank, since nothing priced a steep grade. On 14 December working a grade was priced ("Working a grade"), and it was found to weigh little: the traffic a link carried before its line is small beside its earth, half the links carried none, and levelling the points by the straight pieces between them pushed the line further to the bank, nine courses in ten. It sleeps.
- A point kept high on a pass makes a later branch from it stand on viaducts kilometres tall (planet 12 from landfall).
- The corridor is a number chosen for time, not read; a course that would wind more than 250 m off the straight line to hold its grade is not found (362 m beside the line under the radius, "The corridor under the least radius").
- The points' levels were held at first to the ruling grade, and the bank only where kept points demanded it; tried within the bank in a build not kept (settled to 2050, before the price list), the tunnels fell from 25.6 to 10.4 per cent, but each steeper search ran twice and the run took 1.16 times main's time. On 11 December the bank became the rule and each search begins at the grade its points need ("What the bank measured").
- The width of the formation is estimated.

## Its switch

| setting | off | the game | what it does |
|---|---|---|---|
| `ways.rail_course` | false | true | the railway's course laid and kept, its quantities and the rail log |
| `ways.rail_radius` | false | true | the course turns no tighter than its least radius, 264 m (`RADIUS_M`), so it no longer coils; only the rail log moves |
| `ways.rail_bank_price` | false | false | working a grade priced (the ruling grade once a link, rise and fall gap by gap), the interim cover term and a tunnel's two ends, and the points levelled by the builder's sum; only the rail log moves |
| `ways.rail_route` | false | false | the promoters' route reads the course's card: each link priced by grading the straight piece between its two cells' points, a river at `BRIDGE_HM` a metre, standing water refused, in place of the cells' prices ("The route"); every fact moves from the first railway |
| `ways.rail_round_water` | false | true | standing water the railway refuses (and a point's own square in it) no longer frees the course's levels from the grade's climb to the far point, so it does not coil in a box with a lake, and a link whose straight line crosses the lake is sought at the grade the land on either side needs ("Round the water"); only the rail log moves |

The least radius was one of the experimental rules (docs/designs/experimental.md) from 11 December 2026, under the name Curves, until it became the game's on 16 December 2026.
