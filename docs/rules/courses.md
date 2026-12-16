# Courses: which ways the carts wore, where they pass and the course they run

**On under the game's rules since 27 November 2026; off under the port's. Read by no rule: the economy, the books and the news are the same to the bit with it on or off.** What moves with it is where the squares stand ([squares.md](squares.md)), which now face the kept courses, and the record, which carries a log of the ways and of the order each works took its squares in.

The code is `courses.rs`, and the way-finder that finds a link's course (the box, the carter's and the builder's searches, the taut pull, the grader) is `finder.rs`, which stands alone since 10 December 2026 so that other ways can be put on it; what a road is, its numbers and the card that hands them to the finder stay in `courses.rs` ("The box and the card", below). There are two hooks in `sim.rs` marked "courses": `courses::open` as the run opens (in `start_from`, just before `squares::open`) and `courses::close_year` at each year's end (in `end_year`, just before `squares::close_year`). The state is `State::wc`. The record keeps the log in `record.rs` (`courses_snapshot`; the arrays `way_first` and `way_log`), the live year in `live.rs` (`LiveYear::ways`).

## Why

The designer asked on 26 November to leave the grid: "I hope that might actually improve the look a lot, especially for the current grid of roads", and then for small squares of one use that a works may span. The two had come apart. The simulation's squares of 125 m faced eight straight half-links from the middle of each cell, so a town's houses ran out in stars; the game drew a road only where carts had worn one, on a course it found over the ground for itself. When works and houses are drawn on their own squares, they would stand beside roads that are not there. One thing must know where a way runs, and it has to be the simulation, because the squares are its own.

## What it keeps

**Which ways exist.** A link is a cell's way to one of its eight neighbours, kept on the square that holds it as the traffic record has it (`traffic::SLOTS`: east, south, south-east, south-west). Since 26 November 2026 the game has drawn a road along a link only where the carts wore one (the viewer's `network::drawn_links`). The same rule now runs in the simulation, on the same numbers, at the same moment of the year (after the year's carting, before the record's snapshot):

- a link between two squares of made road (level 2 or 3 at both ends) is **worn** when it has carried 1,500 or more by cart in 10 of the last 20 years, a year of 40,000 or more counting as five; in the record's first ten years, when it has done so in every year so far;
- a worn link goes back to grass after 20 years in which it never carried 1,500;
- a link is **drawn** while it is worn, or while it is a trunk road's or a bypass's and today's rule joins it (`road_segments`: every two neighbouring squares of made road, a diagonal left out where a pair of straight links joins the two);
- a link once drawn **stays drawn**, as a quiet road, while both its squares stay made road, until the economy unmakes it (`CourseParams::made_stays`, since 10 December 2026: "A made road stays drawn", below);
- the weight is read as the record's byte keeps it (`traffic::goods_byte`, then `byte_goods`), so that the simulation and the viewer read the same number.

The year each link was first drawn is kept (`CourseBook::first`).

**A cell's place.** The ways through a cell pass at one place (`CourseBook::place`), chosen the year the first way reaches the cell and never moved after. A cell that is a town's when its first way comes keeps its meeting place (`crossings::meeting_place`), where the game draws its market and lays its streets, so that no street of a town moves. Elsewhere **the ground chooses**:

- the spots tried are the meeting place and a grid of nine by nine over the cell, kept 300 m from its edges;
- a spot in water, on a river's band (its half width and 100 m), or on ground under 1.8 m above the tide is not taken; nor one steeper than the cart's limit (15 per cent, "The carter's way");
- of the rest, the place is the spot where **the ways that meet there that year run cheapest** to the places at their other ends (or their meeting places, where those have no place yet), each priced as a carter prices the straight way over the ground (below), and half a cell of way for each cell of distance from the meeting place. That last term keeps the place of a road's end from sliding to the edge of its cell; it is the only lean.

**A link's course.** Found the year the link is first drawn, over the ground between its two places (`seek`), and kept, in the state and in the record, as a line of points in 256ths of a cell (7.8 m), until its road rises a kind (below). How it is found depends on what the road is:

- **a lane** is the carter's way: the course a carter pays least to haul over, both ways, over ground that wears ("The carter's way");
- **a turnpike or a trunk road** is the builder's way: the course that costs least to build and to haul over, its formation graded to its ruling grade ("The builder's way");
- **a trunk road the treasury paid for** is laid on the course it was priced by ("The trunk road's bill").

Each search runs over squares of 125 m in a box 800 m round the two places, sixteen steps from each (the eight neighbours and the knight's moves), and reads the ground on the line itself ("The true line"). The way found over the squares is pulled taut: from each point, straight to the furthest point the straight line reaches for no more than the squares' way costs between them. What is kept is the taut line's corners, the two places first and last, and a corner that costs more than the straight line past it is dropped. A town's ground that is neither of the link's own cells costs six times open ground's length. Standing water is refused; where no way round lies within the box, the way crosses as little of it as it can (a ferry).

The ground is the simulation's: heights from `crossings::metres_at`, the smooth surface through the land's nodes 500 m apart that the game lays its own heights through (the viewer's `newland/ground.rs`), water and lakes from the nodes, marsh and flood plain from the nodes' wetness, and the rivers' lines from the land, those the game draws (a cubic metre a second or more) above the tide. No height the game draws moves.

**When a road rises a level.** A lane made a turnpike, or a turnpike made a trunk road, seeks its course again as its new kind, the year it rises, and the new course goes to the log. The old lane's squares stay worn for the carts. The game draws the course kept; a road that went back to grass and is worn again comes back on its old course. (Until 4 December 2026 a course was kept for ever, and a trunk road ran on the zigzags of the carts that wore it.) Squares already taken beside the old course keep their tenants ("The squares read it").

**The roads that stand in 1750.** The island's roads are older than the record. As the run opens, every made road that today's rule joins is given its places and its course, dated the year before the first; the squares of the opening face them, so that the towns of 1750 line their own roads. From the first year on, links are drawn by the carts.

### A made road stays drawn

Built on 10 December 2026. **The fault.** The railway takes the carting, and a road the carts no longer wear went back to grass after twenty years, though the economy kept it made: a turnpike or a made road (`trans` 2 or 3) stood in the books with nothing drawn. This morning's look at the ways counted it (`drawn.py`, links within 3 cells of a town's seat): on planet 6 the eleven towns that get a railway had 124 links drawn in 1800 and 96 in 1900, while their made-road links rose from 213 to 359; Ashmouth had 8 made-road links and no road drawn from 1870 to 2050. A town without a railway kept its roads.

**The rule** (`CourseParams::made_stays`). A link drawn last year is drawn this year while both its squares are still made road. Which links are drawn by the carts' rule is not touched, and only that rule finds courses: a link newly drawn, and a road that rises a kind, are sought as before, and a link drawn only because it stays has the course it was drawn on. So every course, every place and every worn square of the carter's way are the same to the bit with the rule on or off; only the ways' log in the record moves (the links it says are drawn), and the measures that read the drawn links (`probe`, `water_runs`, `share_on_eight`). The roads of 1750 stay drawn too while they stay made, where before one the carts did not wear in the first year went at the first year's end.

**Measured** on the gate's planets 6 and 22, each played to 2050 with the rule on and off (`isostate-core run --seed 6 --end-year 2050`, and `--params` a file saying `courses = { made_stays = false }`). The record was read back year by year: the links drawn whose cell lies within 3 cells (6 km) of a town's seat, beside the links there between two cells of made road (diagonals counted too), summed over the towns that have a railway by 1900 (eleven of twelve on planet 6, all thirteen on planet 22).

| | 1800 | 1850 | 1900 | 2050 |
|---|---|---|---|---|
| planet 6, made-road links | 213 | 277 | 359 | 515 |
| drawn, the rule off | 124 | 97 | 96 | 155 |
| drawn, the rule on | 163 | 175 | 196 | 298 |
| planet 22, made-road links | 394 | 452 | 530 | 828 |
| drawn, the rule off | 208 | 230 | 136 | 264 |
| drawn, the rule on | 295 | 314 | 312 | 456 |

With the rule off the railway towns lose a quarter (planet 6, 1800 to 1900) to two fifths (planet 22, 1850 to 1900) of their roads while their made roads grow; with it on they keep them and add the new. Every other array of the record, its header, the series and the news were the same to the byte, and every place and course in the ways' log; the log is 4 to 5 per cent longer (planet 6: 125,548 bytes against 120,415).

**What it does not do.** A made road the carts never wore is still not drawn: it has no course, and finding one would move the worn squares the carter's way reads. Ashmouth on planet 6 keeps 3 of its 8 made-road links drawn in 1900, where it had none.

## The true line

**The game's since 4 December 2026** (the ways' planned move, below). Stage 1 of One cost of ground; it added no number. Built behind a switch, `ways.true_line`, the same day; the switch went with the move.

**The fault.** A course's straight lines were priced on the heights at the middles of the 125 m squares they pass: a climb each time the line entered another square, judged steep over the length since it entered the last. A line that runs level along a hillside clips a higher square, then a lower one, and was charged a climb and a fall each time. On a plane at 1 in 15, a line along the contour 9.2 km long was charged 2.6 times its length as a lane, 3.4 times as a turnpike and 2.5 times as a trunk road. So the taut pull could not take the straight line along a hillside, and the courses kept short zigzags.

**What it does.**

- a straight line between two points of a course (the taut pull's `Field::line`) and between two spots of a cell (a cell's place, `straight_cost`) reads the ground's metres on the line itself, at each of its samples (`crossings::metres_at`, the same surface the squares are read from), and each step between samples pays for its own climb, as its kind's way prices a climb (`Field::climb`). The samples are every half square, and every square for a cell's place. What a square is to haul over, and the towns, are read square by square;
- a corner of a course found is dropped wherever the straight line from the corner before it to the corner after costs less than the two lines through it, until none can be (`drop_corners`), on the corners as the record keeps them (in 256ths of a cell). The taut pull compares a line with the way over the squares, not with the two lines through a corner, so without this a course could keep a corner that costs it more.

The search's own steps read their climbs on the line too, at their two ends and their middle.

So on a plane a lane along the contour costs its length and nothing more, and a built road there moves no earth beyond its levels' grid; and no course is laid with a corner that could be dropped for a lower price, as `seek` prices it in its box the moment it is found (the tests in `finder.rs`). Read again afterwards, a lane's or a built road's corner may be droppable, and most likely because its own course, laid that moment, wears the squares along it and leaves its formation, so the line past a corner lies on cheaper ground. (Until the move, `tests/courses.rs` read every course found in a year again at the year's end, with the true line alone; under the game's ways 74 of 978 corners on island 5 to 1770 read droppable so, 51 of lanes and 23 of turnpikes, and the same 74 read the moment after each was laid, so that test went.) Nothing in the economy, the books or the news moves with it; the ways' log in the record does.

**What it measured when it was built**, against the rules before it (the probe, `examples/true_line.rs`, went with the move). Islands 1 to 8 under the game's rules with six families, played to 2050 with the true line off and on, the courses drawn in each year, summed over the eight islands:

| start | year | true line | km of course | corners a km | km on ground steeper than the kind's ruling | corners there a km of it | length within a square of another course (away from its ends) | corners that could be dropped |
|---|---|---|---|---|---|---|---|---|
| settled | 1900 | off | 37,356 | 0.79 | 2,513 | 3.86 | 0.111 (0.045) | 8,871 of 29,623 |
| settled | 1900 | on | 37,185 | 0.37 | 2,389 | 2.41 | 0.111 (0.045) | 24 of 13,645 |
| settled | 2050 | off | 47,586 | 1.14 | 5,959 | 3.80 | 0.149 (0.075) | 15,937 of 54,119 |
| settled | 2050 | on | 47,289 | 0.55 | 5,758 | 2.35 | 0.148 (0.073) | 718 of 25,793 |
| landfall | 1900 | off | 36,917 | 0.86 | 3,476 | 3.96 | 0.127 (0.055) | 8,858 of 31,827 |
| landfall | 1900 | on | 36,704 | 0.43 | 3,339 | 2.56 | 0.126 (0.053) | 14 of 15,947 |
| landfall | 2050 | off | 68,423 | 0.92 | 5,359 | 3.80 | 0.143 (0.069) | 18,641 of 62,815 |
| landfall | 2050 | on | 68,080 | 0.41 | 5,177 | 2.38 | 0.142 (0.067) | 456 of 27,960 |

What it says:

- **The fault was large.** With the squares' middles, between 28 and 30 per cent of the corners of the courses drawn could be dropped for a lower price on the ground as it is; with the true line on, the courses have half the corners a km (0.37 to 0.55 against 0.79 to 1.14), on every island and both starts (each island alone: 0.44 to 0.63 against 0.96 to 1.32 settled, 0.35 to 0.47 against 0.79 to 1.07 at landfall, in 2050).
- **The zigzags are fewer, not gone.** On ground steeper than a kind's ruling grade the corners fall by about 38 per cent (3.8 to 4.0 a km of such ground, to 2.35 to 2.56). What is left there is what the prices ask for: a lane rules at 1 in 12 and pays 60 metres of level way for each metre beyond, so on a hillside steeper than that it climbs in hairpins. Stage 2 (the carter's way) takes the lane's ruling and steep price away.
- The courses are about half a per cent shorter (0.46 to 0.62 per cent). Roads side by side are as many as before (a ninth to a seventh of the length within one square of another course): that is stage 2's, which makes worn ground cheaper to follow.
- The corners that could still be dropped with the true line on (24 to 718) are on courses found in earlier years whose boxes a town has since grown into: priced with the towns of the year each was found, none has one.
- A run takes the same time either way (the 32 runs of the table, side by side on a shared machine: 403 s off and 407 s on for the settled island, 655 and 653 s at landfall, wall clock, the mean of eight).

## The carter's way

**The game's since 4 December 2026** (the ways' planned move, below). Stage 2 of One cost of ground. Built behind a switch, `ways.carters`, the same day; the switch went with the move.

**The fault.** A lane paid a price of its own for each metre it climbed or fell (20 metres of level way), far more beyond a ruling grade of 1 in 12 (60), for each cell it strayed off the straight line between its places, and for wet ground by kind (standing water 40, ground under 1.8 m 3, marsh 1.5, a valley's floor 0.3, a river's band 16). Nothing made ground that was already a way cheaper to follow, so two lanes over one hill each found their own line and ran side by side, and the net did not branch. The ground study (27 November) found that hauling alone, over ground that wears, does what those prices were reaching for.

**Its four numbers, each with its source, written before any course was read.** A carter pays for the pull: a share of the load, the ground's rolling resistance r, for each metre of length, and the load itself for each metre climbed. So a metre of length on ground of resistance r costs r / r_way metres of worn way, and a metre climbed costs 1 / r_way.

| number | value | source |
|---|---|---|
| r_way, a worn way | 1/20 of the load (100 lb a short ton) | the middle of the earth road "in ordinary condition", 50 to 200 lb a ton, in Table I ("Resistance to traction") of A. T. Byrne, *Modern Road Construction* (American Technical Society, 1917), read directly; the ground study's history report gives an earth road 1/10 to 1/25 from memory |
| r_open, ground no cart has worn | 1/10 (200 lb a ton) | the worst end of the same table's earth road, and of its sand (100 to 200 lb a ton): unworn ground is taken at the range's end |
| r_wet, marsh, ground under 1.8 m above the tide, and a river's band | 1/5 (400 lb a ton) | twice open ground: I. O. Baker (*A Treatise on Roads and Pavements*, 1903), as a search's summary quotes him and not read directly, has a horse pull 1,000 lb on a muddy level road against 2,000 on a spongy earth road. The weakest of the four sources |
| the cart's limit | 15 per cent (1 in 6.7) | Byrne (1917), on grades: a horse "on a level is as strong as five men, on a grade of 15 per cent, it is less strong than three". The study had 1 in 6 from memory, and the history report a lane's grades of 1 in 6 to 1 in 10, also from memory; this is the end a source gives. The army handbook of 1884, as a history blog quotes it, puts light carriages at 33 per cent: an outer bound for a cart with no load |

Standing water (the sea and the lakes) is no ground for a cart at all: it is refused, not priced.

**What it does.**

- **A lane is the carter's way.** Each step of its search over the squares, and each straight line of its taut pull and of a cell's place, costs its length times r(square) / r_way, read square by square (a worn way 1, open ground 2, wet ground 4), and its rise and fall at 1 / r_way a metre, halved: a link is hauled both ways, so each metre between the ends is climbed once in the two journeys. The climbs are read on the line, as the true line reads them (a step of the search at its two ends and its middle). A step or a line steeper anywhere than the cart's limit is refused.
- **A square on a kept course is worn** (r_way), from the moment the course is found: every square whose middle lies within half a square of its straight lengths (below).
- **The heaviest link first.** The links of a year are found in the order of the weight carted over them that year, the heaviest first, so that a small lane finds the main one worn and joins it.
- **A cell's place** is the spot where the lanes that meet there run cheapest by the same prices, half a cell of way for each cell of distance from the meeting place, and not in water, on a river's band, under 1.8 m above the tide, or on ground steeper than the cart's limit. (Its straight lines read the cart's limit as no refusal: a straight line is not the course.)
- **The taut pull takes no slack**, and the corners are dropped as the true line drops them.
- **Where no way keeps to the refusals** within the box round the two places, the way is sought again over ground steeper than the cart takes, and if there is still none, across the water, crossing as little of it as it can (a ferry: each square of water costs `FERRY`, 1,000 cells of worn way, which is no price but a number large enough that no way over the land of a box costs as much). Such courses are counted (`CourseBook::lifted`).
- **Deleted:** the lane's rise, ruling, steep, off-line and wet prices; the turnpike's and the trunk road's off-line and wet; standing water 40, low ground 3, marsh 1.5, a valley's floor 0.3, a river's band 16 and the slack of 3 per cent; and a cell's place's 0.1, 0.083 and cap of 4 for steepness and its 1 in 8. Nineteen numbers out, four in, and `FERRY`, which stands for "the least water first" and is no price. Kept: a town's ground 6, the box 0.4 cell round the two places, and the place's lean to the meeting place.

A spot is on a worn way where it lies within half a square (62.5 m) of a kept course's line: a square is worn where its middle does, and a straight line reads each of its samples so. Read square by square alone, a lane that followed a kept course had to step through the middles of the squares the course crossed, and kept the steps.

**What it measured when it was built**, against the rules before it. Islands 1 to 8 under the game's rules with six families, played to 2050 with both ways off, the true line alone, and the carter's way, the courses drawn in each year, summed over the eight islands. "Shared" is the length further than a square from a course's own ends that lies within a quarter of a square (31 m) of another drawn course; "beside" is the rest of that length within a square (125 m).

| start | year | rule | km | corners a km | corners a km of ground steeper than the kind's ruling | shared | beside | courses that share | ferries | km over standing water |
|---|---|---|---|---|---|---|---|---|---|---|
| settled | 1850 | off | 28,872 | 1.04 | 3.83 | 0.015 | 0.037 | 872 | 0 | 57.3 |
| settled | 1850 | true line | 28,716 | 0.49 | 2.31 | 0.014 | 0.039 | 794 | 0 | 55.6 |
| settled | 1850 | carter's way | 29,114 | 0.51 | 1.63 | 0.181 | 0.068 | 4,539 | 212 | 48.9 |
| settled | 2050 | off | 47,586 | 1.14 | 3.80 | 0.024 | 0.051 | 1,939 | 0 | 88.7 |
| settled | 2050 | true line | 47,289 | 0.55 | 2.35 | 0.023 | 0.050 | 1,784 | 0 | 85.1 |
| settled | 2050 | carter's way | 50,498 | 0.72 | 1.91 | 0.251 | 0.105 | 10,000 | 499 | 76.9 |
| landfall | 1850 | off | 19,392 | 1.22 | 3.85 | 0.009 | 0.021 | 308 | 0 | 54.9 |
| landfall | 1850 | true line | 19,259 | 0.63 | 2.34 | 0.009 | 0.020 | 289 | 0 | 52.4 |
| landfall | 1850 | carter's way | 18,913 | 0.51 | 1.73 | 0.083 | 0.033 | 1,700 | 138 | 49.4 |
| landfall | 2050 | off | 68,423 | 0.92 | 3.80 | 0.020 | 0.049 | 2,426 | 0 | 138.0 |
| landfall | 2050 | true line | 68,080 | 0.41 | 2.38 | 0.019 | 0.048 | 2,188 | 0 | 131.8 |
| landfall | 2050 | carter's way | 73,528 | 0.65 | 1.95 | 0.269 | 0.113 | 15,088 | 536 | 123.0 |

What it says:

- **Lanes join.** Ten times as much of the courses' length is shared with another course (a quarter of it by 2050, against 2 per cent), and five to six times as many courses share some of their way, on both starts. A small lane runs into the main one and along it, and the net branches (the pictures of island 7 in 1850).
- **Fewer zigzags on steep ground**: about half the corners a km of such ground of the old prices, and a fifth to three tenths fewer than the true line alone, since the lane's ruling of 1 in 12 and its price of 60 a metre beyond are gone. On gentle ground the carter's way has more corners than the true line alone (0.51 to 0.72 a km against 0.37 to 0.63): the bends where a lane turns onto a worn way and off it again.
- **What is left:** on ground steeper than the cart's limit a lane winds in short zigzags, since nothing prices a corner and every zigzag within the limit costs the same (a test on a plane at 1 in 4, and the steepest side of a bare hill on island 7). And roads beside one another: the length 31 to 125 m from another course doubles (0.05 to 0.11 by 2050), partly the last few hundred metres before two lanes meet, partly lanes that follow one worn way up to half a square apart, which the game draws as two roads.
- The courses are up to 7 per cent longer by 2050 (they go round to a worn way), and 2.5 per cent shorter at landfall in 1850.
- **Standing water** is crossed only by ferries: the links whose two places lie across water with no way round in their box, 1.5 to 2 per cent of the courses found, which cross as little as they can (11 to 13 per cent less water than off by 2050).
- **The box.** Without the price for straying, about a tenth of the courses found touch the edge of their box (1,669 by 2050 on the settled islands, against 379 off). Played with a box twice as wide on island 7, 223 such courses became 19, and the island's length, corners and sharing moved by under 1 per cent: the box binds, and little rides on it.
- The run takes the same time (island 1, settled, to 2050: 323 s against 320, side by side on a shared machine); the economy, the books and the news are the same to the byte.

## The builder's way

**The game's since 4 December 2026** (the ways' planned move, below). Stage 3 of One cost of ground. Built behind a switch, `ways.builders`, the same day; the switch went with the move. Its search and its grader were changed in stage 4b (the level in the search, below): what follows is the way as it was built.

**The fault.** A turnpike and a trunk road priced a metre climbed at a number of metres of level road of their own (20 and 10), and far more beyond their ruling grade (60 and 30): numbers that say nothing of what a climb costs to build, or of how much traffic the road carries. And a road that rose a level kept the lane's course for ever, so a trunk road ran on the zigzags of the carts that wore it.

**Its numbers, each with its source, written before any course was found under them.**

| number | value | source |
|---|---|---|
| p, the hands a cubic metre of earth | 1/110 hand-month (`EARTH`) | five cubic metres a man-day, twenty-two working days a month. W. M. Gillespie, *A Manual of the Principles and Practice of Road-Making* (copyright 1847, third edition 1860, read directly): "An average laborer can shovel into a cart, in a day of ten hours, from 10 to 14 cubic yards" of loosened earth, and at a dollar a day loosening costs 1 to 8 cents a cubic yard and loading 7 to 10: loosened and loaded, 4.2 to 9.6 m3 a man-day. The FAO's field manual for watersheds (read directly): "a man can cut and fill 3 to 4 cubic m of earth" in an eight-hour day. The ground study's history report: 4 to 6 m3 dig and load. Five sits between cutting and filling (FAO) and loosening and loading (Gillespie). The study's other figure, 250 m3 a hand-month, counts the navvy's throw alone (the pickmen, drivers and tippers are other men) |
| the side slope of a cutting and a bank | 1.5 across to 1 up (`SIDE`) | Gillespie: cuttings in common earth stand "at 1 to 1, or at 1 1/2 to 1; the latter is safer", banks "usually 1 1/2 to 1, or 2 to 1". The one figure both lists hold |
| a turnpike's width | 6.7 m (`WIDTH`) | Gillespie, on the turnpike: twenty-two feet "to be bedded with stone" |
| a trunk road's width | 12.2 m (`WIDTH`) | the carriageway of the arterial road from Wolverhampton to Birmingham, 40 feet of 100 between fences (Hansard, written answer, 9 May 1929, as a search's summary gives it; other answers in the same search give 50 feet in 1925 and 22 feet for a two-lane carriageway in 1955) |
| the haul, in money | `longrun::freight` times the kind's units of path a cell | `longrun::freight(st, P)` is the money it costs to cart a unit of weight over a unit of the cost graph's path, the same number `highways::plan_trunk` prices a trunk road's yearly saving with. A cell of turnpike is `lorry::road_mult(st, P)[3]` units of path on lowland, a cell of trunk road `highways::trunk_mult` (the lorries' share read). So it can be read in one call and one multiple; over its hurdle (0.05 a year, the trusts' `roads.hurdle` and the treasury's `HURDLE`) it is capitalised, and over the island's wage (`carriage::island_wage`) it is hand-months |

The ruling grades stay as the viewer had them (a turnpike 1 in 20, a trunk road 1 in 25), within history's range (improved turnpikes 1 in 20 to 1 in 30; a motor road 3 to 4 per cent; the study's history report, from memory). The surface is not new: a trunk road's is `highways::SURFACE`, 360 hand-months a km (until the trunk road's bill, `highways::WORK_YEARS`, 60 men's years a cell of lowland); a turnpike's is the roads' `turnpike_stone`, 110 stone a cell, with its wages (`roads.wages`, two shillings of wages to one of stone) at the island's price of stone, which comes to 12 to 22 hand-months a km on island 7 between 1800 and 1850. What a hand is against history: the game's hand is paid the town's wage for a month, and history's labourer worked about twenty-two days of it; the ledger study found the game charges a railway about fifty times fewer hand-months a km than history did, and a trunk road's 360 hand-months a km is about a fifth of an arterial road of the 1920s on new ground (`SURFACE`). So the earth of a cutting, at history's rate, weighs more against the surface than the game's own charges would suggest; the bill says how much.

**What it does.**

- **A turnpike's or trunk road's step** costs, in hand-months: its length times its surface a km and its haul a km (the weight its link carried last year, both ways, times the carting price over the hurdle), and the earth to hold its ruling grade, at p. The earth of a step is read as the true line reads its climb, on the line at its two ends and its middle: what it climbs beyond the ruling over its own length is cut at one end and banked at the other, the formation's section its width times its depth and the side slopes' two triangles (`excess_earth`). Standing water is refused, as for a cart, and crossed by ferry only where no way round is in the box, at `FERRY` times the length's price. A town's ground costs as many times the length's price more as it is dearer than open ground for a carter (`TOWN` over r_open). Nothing for a river's band or wet ground: a bridge is the crossings' business.
- **The grader** (`grade`) then lays the course's formation: every quarter of a square along it, the level (on a grid of 25 cm) that moves least earth while it climbs no steeper than the ruling grade, meeting the ground at both places. Where the two places lie further apart in height than the ruling grade climbs over the course, it climbs at the least grade that reaches (counted: `Bill::steep_ends`). Its **bill** is the length's price and the earth of that formation, the ground and the formation straight between samples. Over standing water there is no earth and no grade held.
- **Three courses are graded:** the one the search found, the straight line between the two places, and the lane's course kept before, where the road was a lane. The one with the least bill is kept. The search's sum and the bill of all three are kept for every course (`CourseBook::bills`), and the probe prints how often the two rank them differently.
- **Earth moved stays moved.** The kept course's formation is kept in the state at each of the grader's samples (`CourseBook::made`); a later turnpike or trunk road reads the ground, wherever it lies within half a square of a kept built course's line, as that course's formation (`Field::ground_at`): its search and its grader both. So a course graded again onto its own levels moves no earth, and a road that joins one already built pays nothing for the stretch it shares.
- **A level at each corner:** each kept built course carries its formation's level at each of its points, in decimetres (`Course::levels`), in the state and in the ways' log (the link's byte 4).
- **A road that rises a level seeks its course again:** each year's end, a drawn link whose kind is now above its kept course's (a lane become a turnpike or a trunk road, a turnpike become a trunk road) is found anew as its new kind, and its new course and levels go to the log. The old lane's squares stay worn for the carts. Lanes are found as the carter's way finds them.
- **Deleted:** the turnpike's and the trunk road's rise and steep prices (20 and 60, 10 and 30), and the course kept for ever when its road rises. Four numbers out, four in (p, the side slope, the two widths), and the grid of the grader's levels, which is no price.

**What the builder's way measured when it was built**, against the rules before it. The probe, islands 1 to 8 under the game's rules, both starts, each run three times: off, the carter's way, and the carter's way with the builder's. Summed over the islands, every drawn course, lanes among them:

| start | year | rule | km | corners a km | corners a km on steep ground | length beside another course, away from its ends | of which shared (within 31 m) | courses at their box's edge so far | km over standing water |
|---|---|---|---|---|---|---|---|---|---|
| settled | 1850 | off | 28,872 | 1.04 | 3.83 | 0.052 | 0.015 | 132 | 57.3 |
| settled | 1850 | carter's way | 29,114 | 0.51 | 1.63 | 0.249 | 0.181 | 295 | 48.9 |
| settled | 1850 | builder's way | 28,217 | 0.28 | 0.76 | 0.158 | 0.101 | 196 | 57.7 |
| settled | 2050 | off | 47,586 | 1.14 | 3.80 | 0.075 | 0.024 | 379 | 88.7 |
| settled | 2050 | carter's way | 50,498 | 0.72 | 1.91 | 0.356 | 0.251 | 1,669 | 76.9 |
| settled | 2050 | builder's way | 46,537 | 0.26 | 0.89 | 0.112 | 0.051 | 1,125 | 97.6 |
| landfall | 1850 | off | 19,392 | 1.22 | 3.85 | 0.030 | 0.009 | 87 | 54.9 |
| landfall | 1850 | carter's way | 18,913 | 0.51 | 1.73 | 0.116 | 0.083 | 114 | 49.4 |
| landfall | 1850 | builder's way | 18,416 | 0.27 | 0.84 | 0.065 | 0.040 | 82 | 51.6 |
| landfall | 2050 | off | 68,423 | 0.92 | 3.80 | 0.069 | 0.020 | 389 | 138.0 |
| landfall | 2050 | carter's way | 73,528 | 0.65 | 1.95 | 0.382 | 0.269 | 1,721 | 123.0 |
| landfall | 2050 | builder's way | 67,843 | 0.24 | 1.12 | 0.113 | 0.054 | 1,057 | 145.9 |

1900 lies between (builder's way 0.31 to 0.32 corners a km). And the search's sum against the bill, for the turnpikes and trunk roads found:

| start | year | built courses found so far | ranked differently by sum and bill | of them against the straight line | against the lane's course | kept the straight line or the lane's | ends further apart than the ruling climbs | earth, million m3 | earth, hand-months a km | bill, hand-months a km | found courses' bills over their sums | found courses billed over twice their sum |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| settled | 1850 | 10,181 | 353 | 64 | 305 | 641 | 542 | 3,957 | 1,566 | 2,889 | 2.42 | 1,094 |
| settled | 2050 | 34,348 | 1,090 | 372 | 829 | 1,796 | 1,396 | 9,885 | 1,129 | 3,407 | 1.65 | 3,487 |
| landfall | 1850 | 5,902 | 272 | 69 | 229 | 579 | 400 | 3,671 | 2,447 | 3,274 | 4.34 | 956 |
| landfall | 2050 | 38,617 | 1,234 | 431 | 932 | 2,123 | 1,182 | 10,115 | 1,016 | 2,163 | 2.06 | 3,216 |

What it says:

- **The built roads run straight.** A quarter of the carter's corners a km and under half on steep ground (0.76 to 1.12, against 1.63 to 1.95, and 3.8 off); the courses 3 to 8 per cent shorter than the carter's way and 1 to 3 per cent shorter than off. A road over a hill climbs across it rather than up it in turns (the pictures).
- **They go their own way.** The length shared with another course falls by three fifths to four fifths from the carter's way: a built road does not follow the lanes the carts wore, as a turnpike trust's surveyor did not.
- **Where the traffic is heavy they cut; where light they barely do.** Of the trunk roads found (1,402 on the sixteen runs, 1750 to 2050), the lightest quarter by weight moves a median 108 m3 a km and the heaviest 602, and a fifth of the two heavier quarters move over 10,000 m3 a km against 6 to 8 per cent of the two lighter. Of the turnpikes (61,055) the median is the same in every quarter (about 335 m3 a km, the grid of 25 cm over rolling ground), and those moving over 10,000 m3 a km rise from 6.5 per cent of the lightest quarter to 10 per cent of the two heaviest. The straight line is kept for 1 to 3 per cent of them, the lane's course for up to 5 per cent of turnpikes and never for a trunk road.
- **The search cannot see the level, and it shows.** The search prices each step's earth on its own (what it climbs beyond the ruling over its own length); the grader holds the grade over the whole course, so a course that climbs at the ruling in every step but meets a ridge it must cut pays the cutting only in the bill. The two rank the found course and the straight line or the lane's course differently in 3 per cent of the courses found (11 per cent of the pairs whose sums differ), far more than a handful; the median found course bills 1.06 times its sum, but one in a hundred over 80 times and the worst 3,000 times, and the mean bill a km is two to four times the sums'. The guard keeps the least bill of three, so no kept bill is above the straight line's or the lane's; but the earth it keeps is too much (10 billion m3 by 2050 on eight islands, about 1,000 hand-months a km against a surface of 4 to 22 for a turnpike). **The level must go into the search's state before stage 5** charges this bill to anyone.
- **Zigzags.** The built roads have few (the pictures); what is left on steep ground is the lanes', which stay the carter's way, and corners on steep ground still count those. No hairpin price is added. The card's radius the verdict would take, from the ground study's history: a turnpike's 60 m (the study's card; history gives none for an English turnpike, and the Simplon road of 1805 turns in hairpins at about 1 in 13), a trunk road's 400 m (the study's card again, between a motor road's and a motorway's), and a motorway's 720 to 1,000 m at 120 km/h (history, from memory, middling sure).
- **The box's edge.** The builder's way presses on its box a third less than the carter's way (1,057 to 1,125 courses by 2050 against 1,669 to 1,721; about 3 per cent of the courses found). Played with a box twice as wide on island 7 (settled, to 2050, one build not kept), its 145 courses at the edge became 13, and the island's length moved 0.3 per cent, its corners a km 0.9 per cent and its shared length from 0.045 to 0.047 of it: less than the carter's way moved in the same trial (length 0.9 per cent, shared 0.245 to 0.254). The box is kept at 0.4 of a cell.
- **Water.** A fifth more length over standing water by 2050 than the carter's way, 10 per cent more than off: a road that rises a level is sought again, so more links are found by the ferry's lift, and over water a built road pays no earth.
- **Its time.** On the probe's twelve threads on a shared machine, wall clock, island 7 settled to 2050: 824 s against the carter's way's 778 s and off's 1,014 s; the runs' times are as noisy as each other.

**The pictures** (island 7, settled; the same place under the carter's way and the builder's): over the hill at 65.0, 59.0 in 1850, a lane zigzags up the hill where the built road crosses the hillside straight; at 78.5, 38.5 in 2050, the carter's way has many winding roads over the hill and the builder's way long straight ones, with a few zigzags left on its lanes. The link (66, 38) slot 2, a lane in 1977 and a trunk road from 1978 (at 67.0, 39.0 in 1977 and 1980): under the carter's way the trunk road keeps the lane's kinks, under the builder's it runs one straight line down the slope to the junction. The game draws every course on the natural ground, so no cutting or bank is seen yet.

## The level in the search

**Built 4 December 2026 on its own branch**, stage 4b of One cost of ground. It added no number.

**The fault.** The builder's search priced each step's earth on its own (what the step climbed beyond the ruling over its own length), and a grader then laid the formation over the whole course. So a course that climbed at the ruling in every step but met a ridge paid the cutting only in the bill: the two ranked courses differently in 3 per cent of those found, the median found course billed 1.06 times its sum and one in a hundred over 80 times (the table above), and the earth kept was far too much.

**What it does.**

- **One rule prices a straight piece of built way** (`carry`), for the search, its taut pull, its corners and the bill alike. The piece is read at its two ends and at equal spaces between, in as many gaps as leave none longer than half a knight's step of the search (140 m), and never fewer than two: so a step of the search is read at its two ends and its middle, the points of the lattice of half squares the search already read. Each sample's depth below the ground (or height above it, a bank) costs the formation's width times the depth and the side slopes' two triangles, for half the gap on each side of it, at p. From sample to sample the formation's level changes by no more than the ruling grade allows over the gap, on the grid of 25 cm. Over standing water there is no earth and no grade. Its length's price is as before.
- **The search runs over squares and levels.** Each square of the box keeps, for each level, the least cost of reaching its middle at that level. The square whose cost has bettered least, with what no way on from it can undercut (the length's price of the straight distance to the far place, and its own sample's earth for the least half gap it pays on the way on), is taken next, and all its bettered levels are carried together to its sixteen neighbours. It starts at the near place at the ground's level and ends at the far place at the ground's level.
- **No level is carried straight back over the step it came by.** Without that, on ground steeper than the grade, a course could lose height by going to and fro over one step, paying its length and no earth, and its formation would lie over itself. A road's card keeps exactly this rule. A railway's card may carry a least radius (`ways.rail_radius`, asleep; docs/rules/rail-course.md, "The least radius"): then the search's state is a square and the step it was reached by, and no step turns from that heading more sharply than a curve of the radius turns between the two steps' middles. The step straight back is the sharpest turn of all, so for a railway the rule above sits inside that one.
- **The bound** is the straight line's bill, or the bill of the course the link kept before (a lane's, or a turnpike's where a trunk road is sought), graded the same way, where that is less. A level whose cost and the price of the distance left reach the bound is dropped, and so is a level further from the far place's than the grade can climb over the distance left. Where no way over the squares comes under the bound, the straight line is handed back, and the course kept before is kept where it bills less.
- **Steep ends** as before: where no way climbs from one place to the other at the ruling grade and the straight line cannot either, the search runs again at the least grade at which the straight line climbs it.
- **The taut pull and the corners** price each straight piece by the same rule, its two ends at the levels the search carried. So a course keeps its levels at its corners.
- **The bill is read back.** The kept course's formation is laid piece by piece between its corners, at the levels the search carried to them (`grade` with `pins`), and its bill is the length's price and the earth of that formation: the search's sum, but for the order of the adding. The grader no longer finds levels of its own for a course the search found; it still grades the straight line and the course kept before, with their corners free.
- **The guard stays, as the bound.** The course found, the straight line and the course kept before are graded and the least bill kept. The search's courses run through the squares' middles and the course kept before need not, so the course kept before can bill less than anything the search can find (on islands 1 to 8, both starts, to 2050, in 536 of 37,662 links that had one; the straight line was never kept). Binding the search by it drops the levels that cannot win, though the search stays dearer than the old one: a trunk road's search reads some 60,000 states, about 40 to 50 ms a link, a turnpike's some 12,000, about 6.5 ms, and a run to 2050 took 1.7 times as long.
- **The time, the same courses** (the second sitting, 4 December evening). Three things make the search quicker and change no course, bill, route or month: a test plays island 2 to 1935 with them and without (`CourseBook::plain`) and finds everything the same to the bit, and the golden hashes did not move.
  - *A quick search first.* Each built way is first sought with every square's levels held within what the ruling grade climbs over the shortest half step (62.5 m) of its ground's. Its cost, a hair over, bounds the full search. That bound only drops levels whose cost and floor already reach it, and every level of the cheapest course costs less, so the full search takes the same squares in the same order for every level it keeps and finds the same course. Where nothing comes under the quick bound, the full search runs again without it.
  - *Shared rows.* A square's steps of one length start from the same sample at the same levels: the earth there and the least cost within the grade's reach of each level are worked out once for the eight of them, not eight times.
  - *A trunk road searched again only when something it reads has changed.* The trunk road's candidates are priced every year. Each search is kept with everything it reads: its two places, its weight and length's price, the surface, width and grade, the course kept before, the box's open ground, the town's price, the heights and the formations made in the box. Where all of that is the same to the bit, the course is laid again without a search. The length's price moves each year with the haul and is in what it reads, since it weighs length against earth and so changes the course: so it skips little, a tenth of the trunk road's searches at most, and the turnpikes' none (each is sought once). But most years the course comes out the same, so it also keeps the squares of the way each link's last search found. A search of the link that reads something changed runs first over those squares alone, at every level, and the cost of the way it finds there is its guess, in place of the quick search's (which runs only where none is found there).
- **Less work, the same courses** (the third sitting, 5 December). Three more things spare work that cannot change a course, and the same test and the golden hashes hold them.
  - *A step is not carried where it cannot better.* Before a step is carried to a square, the levels at either end of its band that the square already holds for no more than the least the step could bring there (the least cost carried, the square's own earth and the step's price) are left out. A level is only ever bettered by a cost strictly less, so nothing they could have held changes. About a fifth of the levels carried go.
  - *A link that cannot climb at all is found out first.* Where the straight line cannot climb at the ruling grade, the search has no bound and reads every level it may hold before it gives up and tries a steeper grade. Now it first spreads, back from the far place over the squares, the levels from which the far place can be reached at the grade (a level reaches another over a step where they lie within the step's climb of each other, each square holding only the levels the search lets it hold), and asks whether the near place reaches any of them. It reads no cost and lets through more than the search does, so where it says no, no way climbs, and the search goes straight to the steeper grade, as it did after reading everything.
  - *The quick searches guess again at the steeper grade.* There the straight line only just climbs and cuts deep, so it bounds the search loosely; the quick searches run first at that grade too, as at the ruling grade.
  - *Not used: a stronger floor.* A search back from the far place over classes of levels gives a floor that never overstates what is left to pay, but it changed one course in a few hundred on island 1 to 1850: where two ways cost the same to the bit, the first found is kept, and a floor changes the order in which levels are taken. It also cost more than it saved. The guesses above keep the order, since they only drop levels that would be taken after the bound.
- **A link priced again at a new weight** (the fourth sitting, 5 December). Since the births rule, the treasury prices island 6's trunk-road links 3,480 times to 2050, and the memo holds few of them, since the weight carted moves every year.
  - *The price bracket.* A way's cost is its earth, which the weight does not touch, plus the price of a cell of length times its length: a straight line in that price. The cheapest of all ways, as the price moves, is then a curve that bends only downward, and a way that is the cheapest at two prices is the cheapest at every price between. So each link keeps, while nothing else its search reads changes, the way over the squares found at each price it was sought at. Where the searches at the nearest price below this year's and the nearest above found the same way, at the ruling grade, the link is laid on that way unsought, pulled taut and priced at this year's price.
  - *Why it is checked and not only argued.* The argument holds where the search finds the cheapest way. Two things could break it: two ways whose costs are the same line, where the search keeps the first it meets, and the rule that no level turns back over its step, which can keep the search from the cheapest way. So it is checked as the guesses were: the sixteen runs to 2050 with it and without agree in all 82,624 facts, the plain-against-quick test (then island 6 to 1968; island 7 to 1966 since 15 December 2026) finds every course alike, and the golden hashes held.
  - *What it saves.* On island 6 settled, 1,017 of the 3,480 pricings, holding about two thirds of the trunk road's search time there; that island's run went from 1.36 to 1.53 times `main`'s to about 1.18, and the sweep to 2050, both starts, from 1.08 to 1.14 times `main`'s processor seconds to 1.06 to 1.07 (three paired measures each).
  - *Not used: a stronger floor to drop levels only.* A level dropped by it would still, without it, have made its square be taken sooner and changed its neighbours' keys, so it too changes the order in which levels are taken. And it needs a search back from the far place, as dear as the search itself.
- **The year's end's spikes** (15 December 2026, from the speed bar's measure). The turn timer, split by system, showed the courses as nearly all of the year's end outside the yearly step, in spikes of one year: 1.69 s of settled area 17's 1848, nearly all of it one turnpike's link (3.1 million levels carried). Its quick search found no way with each square's levels within the grade's reach of half a step of its ground (a hillside too steep for a formation near the ground), so the full search had no bound and read nearly every level of the box, from the sea to a thousand metres.
  - *Wider quick searches.* Where the quick search near the ground finds none at the ruling grade, it is run again with each square's levels within four times that reach, and then sixteen times, before the full search. The first that finds a way gives the guess, as the quick search's own would, and so (by the argument above) the same course. On settled area 17 that link carried 0.27 million levels in all and took 0.22 s; the year's end's slowest year there went from 1.69 s to 0.36 s. The sixteen runs, the golden hashes and the plain-against-quick test hold it.
  - *Not at a steeper grade.* Where no way climbs at the ruling grade the search tries the straight line's own grade, and there the straight line already bounds it. The wider searches were tried there too and found nothing under that bound (landfall area 3's 1850: 0.44 million levels more for nothing), so they run at the ruling grade alone. That link, 1.9 million levels and 0.9 s of landfall area 3's 1850, is the year's end's largest left on the four runs measured.
- **The grader reads the levels the box allows** (no lower than the sea, no further than the ground's least and most in the box), as the search does. A course is graded again over its own formation, each of its samples first, so a spot where a hairpin's other leg passes near reads its own level.
- **Lanes** are untouched: the carter's way as before.
- **Deleted:** the step's own excess earth (`excess_earth`), the search's sum along a course (`sum_along`), the grader's samples every quarter square and its exact prism between them (the bill is now the trapezoids' sum the grader minimised), and the grader's own levels for a found course. No number in, none of the four of stage 3 out.

**What it measured** (islands 1 to 8, both starts, to 2050, against the branch's base):

- Bill over sum 1 at every quantile (before: median 1.06, p90 1.9, p99 79).
- Turnpikes' earth down some fourteen times (9.6 billion m3 to 0.7 settled, 9.7 to 1.0 landfall); trunk roads' up, 4.3 to 7.2 million and 11.6 to 14.1, most of it in decades where the treasury now lays roads it did not before (the 1970s and 2000s on the settled islands).
- Courses 1 to 3 per cent longer; corners a km on ground steeper than the ruling from about 0.6 to 1.2 to about 2 to 2.3: the built roads go round and up hills where before they cut.
- Island 7's link 15613, the trunk road the grader cut through a hill: 259,111 m3 to 48,792, the same straight course and levels; the grader's samples every 31 m had lost a level of reach to rounding at each.

## The trunk road's bill

**The game's since 4 December 2026**, stage 4 of One cost of ground. Built behind a switch, `ways.bill`, the same day; the switch went with the move.

The treasury priced a trunk road at `highways::WORK_YEARS`, 60 men's years a square of lowland and the carting cost's multiple on hills and mountains, whatever course the road would take. Now it prices each link of the way that its works would make a trunk road's (`highways::way_links`) by the course the builder's way finds for it as a trunk road that year (`courses::price_trunk`): what building that course costs, its surface for its length over land and its earth at p (`Bill::build`, the bill less the haul, the town's price and the ferry's, which choose a course and are not paid to build one), in hand-months, at the month's wage of the town that buys for the link's new squares. The bridges over its fords are priced as before. The course priced is kept, and a link put in hand is laid on it when it opens (`CourseBook::planned`), so the money put in hand is the bill of the courses the road runs on. A bypass and a high street widened are priced the same way (the street at half, as before). A cell of the way with no place yet is given one the year it is priced. A link whose course is not graded, and every link where the courses are not kept, pays a trunk road's surface (`highways::SURFACE`, 360 hand-months a km) on the straight line. No number is added: `WORK_YEARS` became `SURFACE`, the surface alone, and the terrain's multiple went, since the earth of the course is billed.

A course is found only where the reckoning might pay: a way whose surface alone on the straight lines between its places, with its bridges, does not save its hurdle is not priced further (`courses::trunk_floor`).

## The ways' planned move

**4 December 2026.** The four stages above went into the game together, their switches with them: a lane is the carter's way, a turnpike and a trunk road the builder's way, every straight line is read on the line itself, a road that rises a kind seeks its course again, and the treasury pays for a trunk road what its courses cost to build. What they replaced went: the old prices of the lane, the turnpike and the trunk road (the climbs, the rulings' steep prices, the wet ground's, the straying's and the slack), the reading at the squares' middles, the course kept for ever, and the trunk road's price by terrain.

**What it measured.** Islands 1 to 8 under the game's rules with six families, both starts, played to 2050 with `main` before the move and with the move, the two programs side by side under one load (`cargo run --profile work -p isostate-core --example trunk_bill -- --seeds 1-8 --start settled,landfall --jobs 12`, built against both trees). Summed over the eight islands, every drawn course, by the kind of its kept course:

| start | year | | km of lane | km of turnpike | km of trunk road | km | corners a km | corners a km on steep ground | shared within 31 m, away from its ends |
|---|---|---|---|---|---|---|---|---|---|
| settled | 1850 | before | 20,726 | 8,147 | 0 | 28,872 | 1.04 | 3.83 | 0.015 |
| settled | 1850 | the move | 13,687 | 14,530 | 0 | 28,217 | 0.28 | 0.76 | 0.101 |
| settled | 1900 | before | 29,815 | 7,541 | 0 | 37,356 | 0.79 | 3.86 | 0.014 |
| settled | 1900 | the move | 23,782 | 14,011 | 0 | 37,794 | 0.32 | 0.61 | 0.118 |
| settled | 1950 | before | 36,155 | 14,749 | 304 | 51,207 | 0.86 | 3.76 | 0.015 |
| settled | 1950 | the move | 23,292 | 27,862 | 882 | 52,035 | 0.29 | 0.65 | 0.090 |
| settled | 2050 | before | 23,081 | 23,628 | 878 | 47,586 | 1.14 | 3.80 | 0.024 |
| settled | 2050 | the move | 7,824 | 37,211 | 1,568 | 46,603 | 0.26 | 0.93 | 0.054 |
| landfall | 1850 | before | 15,779 | 3,612 | 0 | 19,392 | 1.22 | 3.85 | 0.009 |
| landfall | 1850 | the move | 7,126 | 11,290 | 0 | 18,416 | 0.27 | 0.84 | 0.040 |
| landfall | 1900 | before | 29,910 | 7,006 | 0 | 36,917 | 0.86 | 3.96 | 0.018 |
| landfall | 1900 | the move | 21,734 | 14,795 | 0 | 36,529 | 0.31 | 0.71 | 0.133 |
| landfall | 1950 | before | 43,447 | 15,308 | 436 | 59,192 | 0.86 | 3.84 | 0.019 |
| landfall | 1950 | the move | 26,124 | 31,975 | 771 | 58,870 | 0.28 | 0.82 | 0.101 |
| landfall | 2050 | before | 36,614 | 31,176 | 634 | 68,423 | 0.92 | 3.80 | 0.020 |
| landfall | 2050 | the move | 13,610 | 54,470 | 1,154 | 69,234 | 0.24 | 1.18 | 0.059 |

What it says:

- **The kinds.** Before the move a course kept the kind it was found as, so a lane made a turnpike was still counted, and drawn, as a lane's course; now its course is a turnpike's. So the move does not make more turnpikes: the roads (the economy's `road` levels) are the same to 1909, and what moved is that each road now runs on a course of its own kind. The total length moves by up to 5 per cent either way.
- **Straight.** About a quarter of the corners a km, and a sixth to a third on steep ground: the builder's way's straight built roads and the carter's way's lanes, as the stages measured them alone.
- **Lanes join.** Two to eight times as much length is shared with another course; less than the carter's way alone (a quarter of it by 2050), since the built roads go their own way.
- **Trunk money by decade**, money put in hand (each route's cost, its bridges in), thousands, summed over the eight islands:

| start | | 1910s | 1920s | 1930s | 1940s | 1950s | 1960s | 1970s | 1980s | 1990s | 2000s | 2010s | 2020s | in all |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| settled | before | 335 | 355 | 2,568 | 4,140 | 1,945 | 1,636 | 2,754 | 135 | 1,985 | 102 | 0 | 1,951 | 17,906 |
| settled | the move | 326 | 255 | 2,714 | 4,197 | 1,211 | 341 | 1,073 | 52 | 292 | 0 | 0 | 2,303 | 12,765 |
| landfall | before | 0 | 9 | 142 | 58 | 9 | 61 | 1 | 0 | 0 | 0 | 0 | 0 | 279 |
| landfall | the move | 0 | 10 | 85 | 141 | 39 | 1 | 0 | 2 | 0 | 0 | 0 | 0 | 278 |

  The first trunk roads cost what they did (a km of lowland is 360 hand-months either way). From the 1950s to the 1990s the settled islands put 3.0 million in hand against 8.5 million: fewer routes (55 against 74 settled in all, 25 against 34 at landfall), and, likely, cheaper ones where the old price charged a hill square its carting multiple and the course goes round the hill or cuts it at 1 in 25. The first comes up to two years later on most islands, five and thirteen on landfall islands 6 and 7 (below).
- **Time.** Wall clock, the mean of eight runs to 2050, the four programs of the table and of the date's run (below) side by side on a shared machine, twelve threads each: 235 s a settled run against 269 before, 198 at landfall against 211. The move does not slow the run.

**The date of trunk roads.** `highways.trunk_from` (1909) was played at 0, on the same sixteen runs, before and after the move. The first trunk road put in hand, by island:

| start | island | before | the move | before, no date | the move, no date |
|---|---|---|---|---|---|
| settled | 1 | 1948 | 1949 | 1857 | 1857 |
| settled | 2 | 1933 | 1933 | 1933 | 1933 |
| settled | 3 | 1929 | 1930 | 1929 | 1930 |
| settled | 4 | 1930 | 1931 | 1930 | 1931 |
| settled | 5 | 1913 | 1914 | 1913 | 1914 |
| settled | 6 | 1940 | 1940 | 1940 | 1940 |
| settled | 7 | 1930 | 1931 | 1930 | 1931 |
| settled | 8 | 1939 | 1941 | 1939 | 1941 |
| landfall | 1 | 1928 | 1928 | 1928 | 1928 |
| landfall | 2 | 1940 | 1942 | 1940 | 1942 |
| landfall | 3 | 1928 | 1929 | 1791 | 1804 |
| landfall | 4 | 1931 | 1932 | 1931 | 1932 |
| landfall | 5 | 1931 | 1933 | 1931 | 1933 |
| landfall | 6 | 1935 | 1940 | 1935 | 1940 |
| landfall | 7 | 1933 | 1946 | 1933 | 1946 |
| landfall | 8 | 1930 | 1932 | 1930 | 1932 |

On fourteen of the sixteen the trunk roads come with the motor whatever the date; on two they come in the age of the horse, in 1857 on settled island 1 and in 1791 (1804 after the move) on landfall island 3, opened two to eight years later. A trunk road's square costs a turnpike's to pass until the lorries take the hauling (`trunk_mult`), so before the motor it saves only where it betters a track to a turnpike's standard; on those two islands a busy way between two large towns stayed a track long enough for the treasury to make it a turnpike. So **the date stays**, as the stand-in for the cause that is missing: who builds the island's roads before 1900. It is named for step 4 of the order toward a stable core, knowledge and the clock ([highways.md](highways.md), "Its numbers").

## The box and the card

**10 December 2026, roads stage 5a. It moves no number.** The finder priced its box by reading the roads' book in five places: the ground as the roads' earthworks left it, the carter's resistances from the worn squares and the kept courses, the built way's prices by kind, width and ruling grade, a town's price and the ferry's. So no other way could be put on it. Now its work starts from two things.

- **The box** (`finder::LandBox::laid`): the squares of 125 m round the two places as the land has them: each square's ground (open, wet, a river's band, or standing water), the natural heights on the lattice of half squares, and which squares are a town's other than the two places' own cells. It reads the land only. A lake's number and level are read from the land beside it, which every search holds. Every kind of way's search starts from one.
- **The card** (`finder::Card`), handed in by the way's own book: what a length costs (the carter's resistances on open, wet and worn ground, the worn squares and the kept courses' lengths; a built way's surface and haul a cell), the steepest a lane climbs, the formation's width and ruling grade, the formations already made that the way rides, what a town's square costs, and what the way does at standing water (refuses it, or crosses it at the ferry's price). The roads' card is `courses::road_card` (its bare numbers `courses::road_numbers`), and it is today's prices exactly.

`finder::Field::of` prices a box by a card, and the searches (`walk`, `walk_built`, the grader) read the card and nothing of the book. `courses::priced` lays the roads' box and card together, as `Field::priced` did.

**The seam for a railway's earthworks.** The roads' card hands in every road's formation about the box (`CourseBook::made`), and a turnpike or a trunk road reads the ground where one passes as that formation left it: a road rides any road's earthworks. A railway will ride only railways' formations, so its card will hand in its own book's formations alone (`Card::made`); nothing else in the finder needs to change for it. Nothing is built for it yet.

**The railway's card, laid (stage 5b, 10 December 2026).** It is `rail_course::rail_card`, asleep behind `ways.rail_course`: [rail-course.md](rail-course.md). Two things were added to the finder for it, neither of which moves a road: a built way's sample priced as the least of its earth, a tunnel and a viaduct (`BuildStep::tunnel`, `cover` and `viaduct`, read from history the same day and infinite for a road, where the arithmetic is the old to the bit), and a built way's two ends held at given levels (`Field::ends`, None for a road). A railway's search also keeps to a corridor along the straight line (`Card::corridor`, None for a road). The plan as it was written:

**Where the railway's card plugs in (stage 5b).** A `card` in the railway's book beside `road_card`: no carter's way (`build` set, so `seek` takes the builder's search), its own price of a cell of length, its formation's width and ruling grade, the railways' formations alone in `made`, a town's square at the road card's price, and standing water refused. It is laid on the same box (`LandBox::laid` between the railway's two points) with `Field::of`, and sought with `finder::seek` and graded with `finder::grade` as a turnpike is; `walk_built` will need its two ends pinned to the points' kept levels, which `grade` already takes (`pins`).

**Where the canal's card plugs in (stage 5d).** A `card` in the canal's book: no carter's way, a ruling grade of nought, the channel's section as the formation's width, no formations to ride, and at standing water a third answer beside `Water::Refused` and `Water::Ferried`: floating at the lake's own level, read from the land as the box's squares are. The one change to the search is the lock, a step between levels at a price at a square's middle, which the card would carry as its price and the most a square may buy.

## The squares read it

With the courses on, a square's way (`squares::frame`) is no longer the cell's eight half-links: it is every kept course that comes within half a cell of the cell, and the cell's place where no course does. A course whose link the carts no longer wear still counts: a town draws such a road as its own street. Each square keeps, as before, the bearing from its middle to the nearest point of a way when it is taken (`Table::face`), and a works or working the heading of the way at its first square (`Holding::along`).

**Frontage first.** A house block or a shop's square within one square (125 m) of a course is worth one more in the placing score (`squares::FRONTAGE`, about eight squares nearer the town's middle), so a town takes its frontage along a way before the ground behind.

**Nothing is moved.** A square once taken keeps its tenant and year until the books take its tenant's ground away, as before: a way found later changes where the next squares go, never the squares already taken. Switched off, the book is empty and the squares face the half-links as they did.

## In the record

**The ways' log** (`way_first`, `way_log`, the header's `"ways": {"layout": 1, "unit": 256, "slots": [...], "kinds": ["lane", "turnpike", "trunk"]}`), written only by a run that keeps the courses. Year k's bytes are `way_log[way_first[k] .. way_first[k + 1]]` (`courses::encode_year`, read back by `courses::decode_year`):

- the number of cells placed; for each, the cell less the one before it, its place as two little-endian `u16`s in 256ths of a cell, and the year it was chosen, zigzagged;
- the number of links; for each, the link (`cell * 4 + slot`) less the one before it, a byte (1: drawn from this year on; 2: its course follows), and where its course follows, the year it was found (zigzagged), its kind, its number of points and each point as a zigzagged step from the one before. A course's first point is the place of the link's own cell, its last the place of its neighbour.

Every other number is a varint, seven bits a byte, low first. A year lists the places chosen and the courses found since the last, and every link drawn or no longer drawn. The first year's log is made out of nothing and carries the opening's roads too. A reader that applies every year in turn holds each cell's place, each link's course and the links drawn that year, as the simulation does (`tests/courses.rs`).

**The holdings' log** (layout 3 of the squares: `sq_hold_first`, `sq_hold`; `squares::encode_holds`, `decode_holds`). For each works and working that took squares in a year: its cell, its number (a working's by its resource row), whether it held none before, and then the heading of the way at its first square (`Holding::along`, in 256ths of a half turn), and the squares it took, in the order it took them. A holding's squares are a stack: the first it ever took is where it first stood, and what it gives back is always what it took last, which the squares' log shows going. The first year's holdings' log is every holding's squares from nothing. `sq_log` is laid out as in layout 2, so a reader of layout 2 reads it (the viewer reads both, `squares::LOG_READS`); a record written before has no `sq_hold` and reads as it did.

**A live game** is handed the same bytes each year (`LiveYear::ways`, `LiveSquares::holds`); a cursor that has missed a year's end is sent the whole book (`courses::whole`, `squares::whole_holds`), marked `whole`.

## The sea's squares

Built on 5 December 2026, for 0.3.0 (docs/designs/globe.md, "Before 0.3.0").

**The fault.** On a piece of a globe in 1750 roads ran straight across bays, a kilometre and more of them, drawn as stone causeways (Cragmouth on planet 12, three bays). The search refuses standing water, and takes a square for the sea where the smooth surface through the land's nodes stands at the tide or under it. That surface is drawn through nodes 500 m apart: beside a steep coast whose first node in the sea is the shelf's (4 m down, 250 m off the shore) it stays above the tide most of the way out to that node, so the sea of the search was a strip far narrower than the sea of the nodes, which is the sea the picture draws and the boats sail. Across a bay a node or two wide the search found land from side to side and laid a way over it at the price of low ground.

**The rule** (`CourseParams::nodes_sea`). A square is the sea's also where the node nearest it is under the sea. The search then refuses the same water the picture draws, and a way goes round a bay where there is a way round within its box. Where there is none (two places a bay apart) it is sought again across the water, crossing as little as it can, as before, and counted (`CourseBook::lifted`). On the island maker's land, now only the tests' frozen island (`params::test_island`), the squares are as they were (the rule asks for a piece of a globe): that land is kept frozen as the tests' reference, and has the same fault (20 to 47 links on islands 1 to 8, the search seeing a quarter of their water).

**Measured** on the gate's eight areas at the opening (`cargo run --profile work -p isostate-core --example water_runs`; water by the nodes, a link counted where it crosses 100 m or more):

| | planet 6 | 7 | 22 | 11 | 12 | 21 | 13 | 23 | all |
|---|---|---|---|---|---|---|---|---|---|
| links crossing water, before | 22 | 5 | 8 | 15 | 25 | 4 | 6 | 14 | 99 |
| with the rule | 10 | 3 | 6 | 7 | 13 | 2 | 6 | 3 | 50 |
| km of road over water, before | 14.1 | 3.9 | 7.4 | 8.5 | 18.4 | 4.0 | 7.4 | 12.4 | 76.1 |
| of it water to the search | 6.2 | 1.5 | 3.0 | 4.1 | 6.5 | 0.3 | 5.7 | 2.3 | 29.6 |
| km with the rule, all of it water to the search | 7.4 | 1.6 | 3.5 | 4.5 | 9.8 | 0.7 | 6.2 | 3.2 | 36.9 |

What is left is the links whose two places lie across water with no way round in their box. Those are the crossings' to price (docs/rules/crossings.md, "Lakes and tideways": a ferry's charge, or a bridge no longer than the year's builders made); until then the picture draws them as ferries where they are longer than a bridge of their year (the viewer's `network::water_span`), and the simulation carts across at the price of dry land. `courses::water_runs` lists every stretch of a course over standing water; `tests/courses.rs` holds that the search knows every metre of it for water, and that the island maker's courses do not move with the switch.

Nothing in the economy reads the courses but the trunk road's bill (from the 1930s) and the squares that face them, so the played century's economy moves only as the squares' frontage does.

## Its numbers

`CourseParams`, in `courses.rs`. Off at its `Default`; `CourseParams::game()` in `default_params()`. It acts only where the traffic is kept (`traffic.enabled`, whose carting wears the ways) and on the new land (whose heights and rivers the courses read).

| | off (`Default`) | game | |
|---|---|---|---|
| `enabled` | false | true | the simulation keeps the ways, their places and courses, and the squares face them |
| `nodes_sea` | false | true | on a piece of a globe a square is the sea's also where the node nearest it is under the sea ("The sea's squares") |
| `made_stays` | false | true | a link once drawn stays drawn while both its squares are made road ("A made road stays drawn") |

The ways' four stages have no switches of their own: they are the game's wherever the courses are kept. The wear's numbers are the viewer's (`courses::WORN_*`, which must stay equal to `network::WORN_*`; the viewer's test `the_roads_drawn_are_those_the_carts_wore_and_close_few_squares` holds the two to the link). The prices are constants in `courses.rs`: the carter's `R_WAY`, `R_OPEN`, `R_WET` and `CART_LIMIT`; the builder's `EARTH`, `SIDE`, `WIDTH` and the grader's `RES`; the ruling grades at `courses::ruling` (a turnpike 1 in 20, a trunk road 1 in 25); `TOWN`, `PAD` and `FERRY`.

**A works wants its way within reach.** With the eight half-links every square of a cell was near a way; with the courses a cell has one or two, and works pulled to them as before (0.2 of a point a square) crowded along them and hemmed each other in: works in more than one piece in 1790, islands 1 to 8, rose from 103 to 155. So with the courses a works' yard counts its way as reached within three squares (`squares::YARD_REACH`, 375 m); house blocks and shops still take the frontage. In pieces then: 131.

## What it measured

Island 7 under the game's rules with six families, played to 2050 twice side by side, with the courses on and off (`cargo run --profile work -p isostate-core --example courses -- --seeds 7 --to 2050 --time`, and `--start landfall`). The economy, the books and the news were the same in every year on both starts; every place stayed where it was chosen and every course kept its points; played as a live game, every year's ways' log, squares' log and holdings' log handed over were the record's bytes, and a reader of the ways' log held the simulation's places, courses and drawn links.

| island 7, settled | 1750 | 1800 | 1850 | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|---|---|---|
| links drawn | 878 | 1,034 | 1,812 | 2,061 | 3,259 | 2,819 | 2,292 |
| courses kept | 1,348 | 1,738 | 2,646 | 4,757 | 6,513 | 7,002 | 7,136 |
| cells placed | 1,026 | 1,327 | 2,013 | 3,268 | 3,789 | 3,885 | 3,969 |
| drawn courses' length within 5 degrees of the eight directions | 0.357 | 0.365 | 0.376 | 0.358 | 0.356 | 0.349 | 0.349 |
| the same, straight between meeting places | 0.496 | 0.470 | 0.483 | 0.458 | 0.486 | 0.478 | 0.476 |
| house blocks taken since 1750 within a square of a kept course, courses on | 0.184 | 0.245 | 0.226 | 0.256 | 0.286 | 0.283 | 0.294 |
| the same, courses off | 0.178 | 0.194 | 0.199 | 0.213 | 0.279 | 0.284 | 0.297 |
| works' first squares within a square of a kept course, on | 0.604 | 0.535 | 0.548 | 0.557 | 0.615 | 0.622 | 0.560 |
| the same, off | 0.185 | 0.240 | 0.263 | 0.255 | 0.309 | 0.287 | 0.275 |

On the landfall start (`courses-7-landfall`, before the works' reach): 75 links drawn in 1750, 2,071 in 1900 and 3,615 in 2050; within 5 degrees of the eight directions 0.341 to 0.426 (straight 0.47 to 0.61); house blocks near a course 0.206 against 0.192 in 1800 and 0.215 against 0.188 in 1900, and the same with or without by 2000.

What it says. The courses leave the lattice: a third of their length lies within 5 degrees of the map's eight directions, where the straight links between meeting places have nearly half, and the game's own courses over the ground 0.397 (island 7, 2050, roads-ground). Up to 1900 a fifth more of the new house blocks stand on a course's frontage, and the stars are gone from part-built cells (the pictures); after 1950 the kept courses are so many (7,000 on island 7, faded ones among them) that nearly every square is near one, and the share is the same either way. Twice as many works stand by their way. The squares of the opening are on ground built before 1750 and stand as the books dated them.

**What it costs.** At the year's end on island 7 to 2050, timed alone beside a run (one thread, the clock, a shared machine): the courses 1.29 s in all, a year's median 3.4 ms, the most 22 ms (1750, the opening's roads); the squares 2.54 s, median 7.8 ms, against main's squares 1.79 s, median 5.5 ms taken beside it (they now look at more ways). The year's end of the two together is about 11 ms on the median against 5.5. A whole run of island 7 to 2050, in processor seconds, main and the branch in turn: 115.8 and 129.6, then 113.0 and 114.4. The record of island 7 to 2050 is 256.8 MB against 256.0 (+0.29 per cent): the ways' log 191 kB and the holdings' log 547 kB. With the courses off the squares' log is main's to the byte.

## What worries me

- **Two rules of wear.** Since 27 November 2026 the game draws the links this log says are drawn, and the course kept for each, eased through its corners (the viewer's README, "Roads on the simulation's courses"); its own rule of wear (`network::wear_through`) is left for a record made before, and a test still holds the two to the link on island 7 for forty years.
- **A town that grew where a way had passed.** A cell's place is chosen once, the year a way first reaches it; a town's cell keeps its meeting place only if it was a town's then. A town that grows later in a cell whose place was chosen out in the fields has its market at the meeting place and its ways meeting elsewhere (on island 7, 1 of 10 towns' cells, 900 m apart), and its streets, which the game lays along the straight lines between meeting places, do not run along the roads drawn.
- **Bridges.** The crossings' table (`crossings.rs`) prices a link's fords and bridges where the straight line between meeting places crosses a river; a course may cross it elsewhere, or a link whose straight line crosses none may have a course that does. Nothing in the economy reads the courses, so the books are not wrong; the picture would put the bridge where the course crosses.
- **Zigzags.** On a steep valley side a lane's course climbs in short hairpins, as the prices say a carter would; drawn as it is kept it looks nervous. The game should ease it when it draws it, and not keep the easing. Half the corners came from reading the ground at the squares' middles, which the true line mends (above); the hairpins on ground steeper than a lane's 1 in 12 stay until the lane's ruling goes (stage 2). With the carter's way they are fewer, and what is left is on ground steeper than the cart's limit, where a lane winds in short zigzags because nothing prices a corner ("The carter's way"). The ground study says not to price a hairpin unless the builder's way (stage 3) still shows them.
