# The railway's course: laid by the simulation and kept (`ways.rail_course`, off)

**10 December 2026, roads stage 5b.** Born asleep: off under the game's rules, and nothing in the economy reads what it lays. The code is `crates/isostate-core/src/rail_course.rs`; its test is `tests/rail_course.rs`.

## Why

The promoters (`ways.rs`) choose a railway's route over the 2 km cells, and the record keeps it cell by cell. The viewer then invents the line's course and its levels on its own (`rails.rs`, `course.rs`, `profile.rs`, `newland/passing.rs`). On planet 6 in 1850 the viewer's line stood on viaducts for 274 km, the tallest 1,204 m over the ground, and climbed 413 km of inclines. The roads have had their courses laid by the simulation since 27 November (docs/rules/courses.md). This piece does the same for the railway, on the same finder, so that the viewer can draw the simulation's line (stage 5c) and the promoters can one day pay for it (5f). First it is measured.

## What it keeps

With the switch on, the year a line is promoted (`ways::promote` calls `rail_course::promoted` once the project is made):

- **A point in each cell of the line**, chosen the first year a line reaches the cell and never moved (`choose_point`). Of the cell's meeting place and the 81 spots the roads try for a place, the dry ones off a river's band, not on a town's built square, and no steeper than a cart takes, it is the one where the straight lengths to the points on either side cost the railway least, each cell of distance from the meeting place costing half a cell of open line (the roads' `LEAN`). A town's built squares (house blocks and parks, as the squares book holds them) are priced at the road card's town price, four times open ground, so a station stands at the edge of an old town, near its market.
- **Each point's level**, chosen with it (`point_levels`) and kept: of the levels that keep every two neighbouring points of the line within the ruling grade, 1 in 100, over the straight line between them (as the finder reads that line, `finder::straight_reach`), those that move least earth at the points themselves. Points kept before hold their levels, so lines meet at one level and a branch added later moves nothing. Only where two kept points lie further apart than the ruling grade climbs is the step between them allowed the bank, 1 in 37.7, and past that it is free (and counted).
- **Each link's course**, between its two cells' points, found by the builder's search on the railway's card with its two ends pinned to the points' kept levels (`Field::ends`), and graded (`lay_link`). Its formation is kept, and later railways ride it (only railways' formations: a railway does not ride a road's).
- **Its quantities, apart from its prices** (`Quantities`): its length, the metres climbed and fallen, the earth cut and banked, the steepest grade along it, and its structures, each by kind (bridge, viaduct, tunnel, bank, cutting), where it begins, its length and its greatest height or depth. The card prices them; it does not compute them, so a later price list can price the same quantities.

## The railway's card

Laid on the same box as a road's (`finder::LandBox`), with the roads' reading of each square (open, wet, a river's band, standing water):

| | value | source |
|---|---|---|
| length's price | a cell of line's rails, timber and stone (`railways::way`'s materials, five times the port's) at the island's prices, the people's mean of the towns' (as a turnpike's stone is priced), with the navvies' three tenths, in hand-months at the island's wage | the game's own numbers; no haul, since the line's traffic is not known when it is promoted |
| formation's width | 9.1 m, 30 feet, for a double line | **estimated**: a modellers' forum's recollection of the Great Western's 30 ft between the walls of its bridges and tunnels and on its banks (rmweb.co.uk, "1820 embankment dimensions GWR", read 10 December 2026); Mills, *Railway Construction* (1910), and the 1911 Britannica's "Railways" gave no figure in the parts read |
| ruling grade | 1 in 100 | the Settle and Carlisle (`railways::RULING`, docs/rules/railways.md, "What a climb costs") |
| bank | 1 in 37.7 | the Lickey Incline (`railways::BANK`) |
| earth | Gillespie's 1/110 hand-month a cubic metre, side slopes 1.5 to 1 | the roads' (docs/rules/courses.md, "The builder's way") |
| a tunnel | a cutting deeper than 67 m; its earth priced to 67 m only | the viewer's `rails::metres::TUNNEL` |
| a viaduct | a bank higher than 47 m; its earth priced to 47 m only | the viewer's `rails::metres::VIADUCT` |
| a town's built square | 6 against open ground's 2 | the road card's `TOWN` |
| standing water | refused | |
| formations ridden | the railways' alone | |

Tunnels and viaducts are counted, not priced: no source for their cost has been read (F. W. Simms, *Practical Tunnelling*, 1844, is still to read). A cutting or a bank is listed among the structures where it is deeper or higher than 2 m (`LISTED_M`, a threshold of the list, not a price).

**The corridor.** The builder's search reads only the squares within 2 squares (250 m) of the straight line between the two points (`Card::corridor`), searched in full there with no guess. Over the whole box (0.4 cells either side) a run of planet 6 to 1850 spent 158 s of search on its 650 links, 38 s with the corridor and 6.5 s with the water's check below as well (wall clock, on a machine shared by other work at loads that changed through the hour, so only a rough guide). Narrowed from 3 squares to 2, the eight areas' runs to 2050 from both starts, side by side with main's under one load, went from 1.093 to 1.068 times main's processor time, and the km of line fell by 2 per cent. Railways are straight in kind, and a 2 km link climbing at 1 in 100 has little room to wind. Where standing water parts the points within the corridor, no search is run (`Field::reachable`) and the link keeps the straight line between its points with no quantities.

## In the record

Beside the ways' log and in its layout (`courses::encode_year`): `rail_first` and `rail_log`, each year's points chosen (cell, point in 256ths of a cell, year) and courses laid (link, its points, and the formation's level at each in decimetres, flag 4), told once, the year the line is promoted, with the "drawn" flag set. The header's `"rails"` says the layout. Beside them three tables for the whole run: `rail_quant`, a row a course (its columns named in the header's `rails.quant`: link, year, length, climbed, fallen, cut, banked, steepest, the grade held, the bill and what building costs in hand-months, whether found, its points, and the line it was laid for); `rail_works`, a row a structure (link, kind, from, length, height); and `rail_lines`, a row a line promoted (year, new cells, what the promoters reckoned to pay in hand-months, links laid). With the switch off none of them is written.

## What it measured

The gate's eight areas from both starts, played to 2050 under the game's rules with six families and the switch on, each beside main's program for its processor time (notes: `.claude/night/reports/go/roads-5b/build.md`). Measured on the tree with the ferries and the height in metres on in the game, the corridor at 2 squares.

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
- The viewer still draws its own railway; stage 5c switches this on and draws the simulation's points, levels and structures, deleting the viewer's finder.
- A live game is not yet handed the rail log (the ways' log has `LiveWays`; a twin is 5c's).

## What worries me

- The tunnels and viaducts are counted and not priced; the earth up to their depths stands in for their price, and dominates the bill. A source for a tunnel's and a viaduct's cost a metre is the first thing the charging piece needs.
- The corridor is a number chosen for time, not read; a course that would wind more than 250 m off the straight line to hold its grade is not found.
- The points' levels hold the ruling grade, not the bank, between new points. Tried held to the bank instead (a build not kept, settled start to 2050): the tunnels fall from 25.6 to 10.4 per cent (both measured with the corridor at 3 squares, before main's ferries landed) of the line and the viaducts from 12.5 to 7.5, the bill halves to 11,085 hand-months a km, but 3,768 of 8,206 courses then climb steeper than 1 in 100, and the run takes 1.16 times main's time, since a search at the steeper grade runs twice. A main line's grade first, and the bank where the points demand it, is the rule kept; whether to bank a climb is a choice for the charging piece, once a tunnel has a price.
- The width of the formation is estimated.

## Its switch

| setting | off | the game | what it does |
|---|---|---|---|
| `ways.rail_course` | false | false | the railway's course laid and kept, its quantities and the rail log |
