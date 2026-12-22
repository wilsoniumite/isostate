# Courses: which ways the carts wore, and the course each runs

Where a road actually runs over the ground: which links between cells carry a road, where the ways meet inside a cell, and the line each takes.

## How it works

`courses.rs` keeps the book (`State::wc`); the search is `finder.rs`. `courses::open` runs as the run opens, `courses::close_year` at each year's end, before the squares. It acts only where `courses.enabled`, `traffic.enabled` and the new land are all on (`courses::active`).

### Which ways are drawn

A link (a cell's way to a neighbour, `c * 4 + slot`) between two squares of made road (level 2 or 3) is **worn** once it has carried `WORN_WEIGHT` by cart in `WORN_YEARS` of the last `WORN_WINDOW` years (`wear`). It is **drawn** while worn, while a trunk road or bypass joins it, or while it was drawn last year and its road stays made. As the run opens, every made road that `joined` allows is given a course, dated the year before.

### In the picture

The core keeps the course of every link that is drawn above; the view then sorts them by what they carry (`network::drawn_links`, 21 December 2026). It takes the weight carted along the link in a year, the mean of the last `LOOK_BACK` years (`carted`; loads by boat or rail count for nothing):

- from `ROAD_CARRIES` up, a dirt road as before, with carts on it where its level is 3;
- from `PATH_CARRIES`, a **path**: a thin line, no carts, drawn only while the camera is within `PATHS_FROM` cells of what it looks at (`year::show_near`);
- under that, nothing. The course and the wear are kept, so the road is back when its traffic is.

What has become a road or a path stays one until it carries under half its bound (`ROAD_KEEPS`, `PATH_KEEPS`; `stays` reads it back from the year shown), so a link whose load goes up and down about a bound does not come and go. Farms and hedgerow trees keep clear of every worn link, drawn or not, so none comes or goes with a link's traffic; a farm's lane runs to a road that is drawn. A way out of a town that goes on as a path is still the town's own street among its houses (`kept.rs`).

A road that ends off town ground narrows over its last `TAPER` to a path's width (`road_ends`, `tapered`): its load begins there, a little from each field. A trunk road, a bypass and a street between two squares of town ground are always roads. The two loads are the core's own for a track first trodden and a road made good (`road_thresholds`, 1,500 and 40,000); 20,000 and 12,000 were tried for the road and left the country between towns nearly as full as before. Nothing in the core reads any of this, and the Traffic view still shows every worn link (`worn_links`).

| planet 7 / planet 12, half settled | 1750 | 1800 (drawn: planet 12) | 1850 (drawn: planet 12) | 1950 (planet 12) |
|---|---|---|---|---|
| links drawn before | 9,535 / 12,365 | 13,255 / 14,496 | 18,204 / 20,064 | 22,886 |
| drawn as roads | 2,683 / 3,565 | 5,140 | 4,965 | 5,728 |
| drawn as paths | 1,794 / 1,910 | 1,382 | 3,396 | 2,540 |
| not drawn | 53% / 56% | 55% | 58% | 64% |

Six in ten worn links carry nothing by cart in the year: the opening gives every made road a course, and wear fades slowly. `ISOSTATE_ROADS=1750,1800` with a saved game prints the table (`network::kinds_check`).

### A cell's place

The ways through a cell meet at one place, chosen once (`choose_place`) and never moved. A town's cell keeps its meeting place (`crossings::meeting_place`). Elsewhere the place is the spot, of the meeting place and a 9 by 9 grid, that is dry, off a river's band, no steeper than `CART_LIMIT`, and where the ways meeting there cost least (`straight_cost`), plus `LEAN` a cell of distance from the meeting place.

### A link's course

Found the year the link is first drawn (`find`, heaviest link first; `lay`), and again when its road rises a kind. The box (`finder::LandBox::laid`) is the 125 m squares within `PAD` of the two places; the roads' card (`road_card`) prices it (`finder::Field::of`). `finder::seek` searches sixteen steps a square, then pulls the way taut (`pull`) and drops corners (`drop_corners`). Standing water is refused; where no way exists, a lane is sought with the cart's limit lifted, then across water at `FERRY` a square (`CourseBook::lifted`). A link's search reads the book only in and about its box: the formations, the worn squares and the courses within half a square of it. So a link whose box keeps more than `APART` squares from every heavier link's box needs none of them laid before it is sought, and the core's threads (`threads::pool`) seek such links at once; each course is laid on the book as its search comes back, and the bills, the crossings and the counts in the links' order at the end (the roads' courses at speed, 20 December 2026). The rule is held as the searches go, in every debug build and in `tests/threads.rs` (`threads::checked`): all the roads' card hands a search from the book comes within `APART` squares of its box (`reads_held`), and all a link lays, its course, the squares it wears and its formation, within `APART` squares of its own (`writes_held`).

### The true line

Every straight piece is priced on the ground's metres along the line itself (`crossings::metres_at`), sampled every half square, never at squares' middles. A corner goes where the straight line past it costs less (`drop_corners`).

### The line as it runs

A course is drawn eased through its points (`eased`: points put in every `SPACING` along a long length and `CORNER` either side of a corner, and a chain of the railways' curves through them). The crossings read a link's water on that line ([crossings.md](crossings.md), "Read on the road's course"), and the viewer draws it by the same function, so the two agree to the bit.

### The carter's way

A lane (`finder::walk`): length at rolling resistance r over `R_WAY` (worn 1, open 2, wet 4), half its rise and fall at 1/`R_WAY` (`Field::climb`). Ground steeper than `CART_LIMIT` is refused. A square within half a square of a kept course is worn, so lanes join.

### The builder's way

A turnpike or trunk road (`finder::walk_built`) carries the formation's level, on a grid of `RES`, square by square. A piece costs its surface and haul (`ways_year`, `BuildStep::lp`) and its earth at `EARTH`, width `WIDTH`, side slopes `SIDE` (`earth_at`). The search is bound by the straight line's bill or the old course's. Quick searches near the ground, then four and sixteen times wider, give a guess that bounds the full search (`quick_guess`); where no way comes under it, the quick search's way is laid, which the full search could not undercut (it was searched again with no bound, which once read 42 million levels for one link). A trunk road's link keeps a memo and a price bracket (`Memo`, `bracket`). The grader (`grade`) bills the course found, the straight line and the old course; the least is kept. A built road reads the ground as earlier formations left it (`CourseBook::made`).

### The trunk road's bill

The treasury prices a trunk road link by its course (`price_trunk`, `Bill::build`, at least `trunk_floor`); a link put in hand is laid on that course (`plan`). See [highways.md](highways.md).

### In the record

The ways' log (`way_first`, `way_log`; `encode_year`, `decode_year`): places chosen, courses found, links drawn or no longer drawn, each year. A live game gets the same bytes (`LiveYear::ways`, `whole`).

## Its numbers

| name | value | what it does | source |
|---|---|---|---|
| `WORN_WEIGHT`, `WORN_YEARS`/`WORN_WINDOW`, `WORN_HEAVY`/`HEAVY_COUNTS`, `WORN_FADE` | 1,500; 10 of 20; 40,000 counts 5; 1 | wear | picked by hand (the viewer's) |
| `ROAD_CARRIES`, `PATH_CARRIES` (the view's) | 40,000; 1,500 weight a year | what is drawn as a road, as a path | the core's `road_thresholds`, chosen by hand from pictures |
| `ROAD_KEEPS`, `PATH_KEEPS` (the view's) | half of each | what keeps it one | picked by hand |
| `LOOK_BACK`, `PATHS_FROM`, `TAPER`, a path's width (the view's) | 5 years; 22 cells; 0.8 cell; 0.009 cell | see In the picture | picked by hand |
| `R_WAY`, `R_OPEN`, `R_WET` | 1/20, 1/10, 1/5 | rolling resistance | Byrne, *Modern Road Construction* (1917), Table I; wet: Baker (1903), second-hand |
| `CART_LIMIT` | 0.15 | steepest a lane | Byrne (1917) |
| `EARTH` | 1/110 hand-month a m3 | earthwork | 5 m3 a man-day: Gillespie, *Road-Making* (1847); FAO field manual |
| `SIDE` | 1.5 | side slope | Gillespie (1847) |
| `WIDTH` | 6.7, 12.2 m | turnpike, trunk | Gillespie; Hansard, 9 May 1929 |
| `ruling` | 1 in 20, 1 in 25 | steepest grade | picked by hand |
| `TURNPIKE_STONE`, `_WAGES`, `_HURDLE` | 110, 2, 0.05 | turnpike surface | picked by hand |
| `TOWN`, `PAD`, `LEAN` | 6, 0.4 cell, 0.5 | town's price, box, place's lean | picked by hand |
| `FERRY` | 1,000 | water crossed least | no price |

## What must stay true

- `WORN_*` equal the viewer's `network::WORN_*` (test `the_roads_drawn_are_those_the_carts_wore_and_close_few_squares`).
- A place never moves; a course keeps its points till its road rises (`tests/courses.rs`).
- A built course's bill equals the search's sum; a course regraded onto its own levels moves no earth (`finder.rs` tests).
- A link's search reads nothing of the book further than `APART` squares from its box, so the links sought at once on several threads find the courses found one after another, on any number of threads (`ISOSTATE_THREADS`). `tests/threads.rs` plays a short history with the courses sought one after another (`threads::in_turn`), on one thread, on four and on many, and finds every year the same to the byte.
- Every speed-up must find the same courses. A stronger floor was tried and dropped: where two ways cost the same to the bit the first found is kept, and a floor changes the order levels are taken.
- No level goes straight back over its step: on steep ground a way would lose height for its length alone.
- The squares of the sea: on a globe piece a square is water where its nearest node is under the sea (`nodes_sea`), or roads cross bays.

## What is wrong with it

- The viewer keeps its own wear rule for old records (`network::wear_through`).
- A town grown later where a place was chosen in the fields has its market and its ways apart.
- A drawn road can end in a field, narrowed: its load begins in that cell, and what goes on from there is a path, unseen from far.
- Lanes zigzag on ground steeper than the cart's limit.

None of this has its own piece in [ROADMAP.md](../ROADMAP.md); the look of the later centuries (section 3) is where the drawing of ways is next taken up.
