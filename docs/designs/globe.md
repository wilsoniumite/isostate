# A globe of our own

3 December 2026. The line as agreed with Stella that day, and what its first stage built. Her words are at the foot of `docs/BACKLOG.md` ("3 December 2026, on a globe made as Dwarf Fortress makes its world") and the agreement is that file's section "A globe of our own (her notes of 3 December)". Stage 1 is built, in the crate `crates/isostate-globe`; nothing else on this page is, and nothing of it is reached by the core or the viewer yet.

## The line, in short

- **One and the same.** The globe is the land, with no second generator: a player picks an area on it and the economy runs there. `Design`, today's menu of an island, goes in time.
- **A small planet at full detail.** About 350 km in radius, held at 500 m everywhere, so that Earth's climate bands, kept by latitude, are squeezed: an area of 240 km crosses about 40 degrees, a jungle town, a desert town and a temperate town in one game. Only the sky is squeezed: mountains, rivers and erosion keep their true size.
- **The plates are there for the rock.** Each era lays down rock from where a place then was (coal in swamps near the equator, limestone in warm shallow seas, salt in dry rifts, granite and copper over subduction, iron in old shields); collisions fold it and erosion bares it. So the plates must leave behind each place's past as well as today's continents.
- **Ice and the sea's level** carve the land; **rivers** gain from the rock and the past.
- **The stages,** each ending in pictures: 1 the planet and its plates through the eras; 2 climate; 3 rock by era; 4 erosion, rivers, lakes and ice over the whole planet at 500 m; 5 an area picked, laid flat and the economy run on it, switched off; 6 the start page's globe, its past played as a film while it is made; 7 the economy reads climate.

## Stage 1: what was built

`cargo run --profile work -p isostate-globe --example globe -- --seed N --out DIR` makes planet N and draws it (the example's head lists what it writes and its options). The crate depends on no crate of ours, only on rand, rand_pcg, rayon and serde, so that the core can depend on it later.

### The ball and its grid (`src/grid.rs`)

A cube blown up onto the sphere: each face cut into n by n cells, equiangular, so that every column spans the same angle from the planet's middle and the cells stay nearly square and nearly of one size (the largest is 1.41 times the smallest in area, at most the square root of 2; a test holds it under 1.42). Any n. For each cell: its middle as a unit vector, its latitude and longitude (the planet's axis is z), its area in km² at radius R (by the exact formula for a patch of a cube's face seen from the middle, so the areas sum to the sphere's to rounding), and its neighbours. The neighbours are found by counting in half-cells on the cube's surface and folding a step over a face's edge, which is exact: a cell has eight, except the 24 round the cube's eight corners, which have seven, since only three cells meet there. `Grid::sample` reads a field at any point (bilinear in the face's angles, the next face's cells standing in across an edge) and `Grid::resample` reads a field of one grid onto another, which is how any field is read at any resolution later.

At the default radius, 500 m cells are 1,100 to a face's side (7.26 million cells).

### The plates through the eras (`src/plates.rs`)

A toy that moves plates, not a model of the mantle. Every rule is in kilometres and millions of years, never in cells, so that the plates may run on a coarser grid than the land will be held at.

- **The start.** Continental crust (36 per cent of the surface) gathered in one ragged supercontinent, or two (the seed chooses, one three times in five); shields 300 to 2,000 Myr old, ocean floor up to 150. Seven plates, drawn as a warped and weighted Voronoi of points spread over the ball, so that their edges are ragged and their sizes differ; each turns about a pole of its own at 50 to 140 km an era at its fastest point, mostly away from the supercontinent.
- **Ten eras of 50 Myr,** each in eight steps; the last era ends today. In each step every cell turns its middle back by each plate's motion and asks whether that plate's crust was there.
  - One plate's crust was: the crust moves on with it.
  - Several were: plates meet. Continental crust floats and is never pushed under; between two oceans the older, colder floor goes down. Which plate rides over the other is settled the first step two plates meet and then holds, so that one boundary keeps one side up along its length (without this the two plates' cells came through a collision interleaved like a zip). Ocean going under is **subduction**: the cell is the trench's edge, and on the plate that stays up an **arc** of volcanoes 110 km behind the trench (a bell 30 km wide) gains 4 km³ of crust for each km² of floor that goes down. Ocean thickened past 20 km in an arc becomes arc crust, which floats: an **island arc** grows into land. Continent against continent is a **collision**: half the crust that would have gone down is spread as thickening over a bell 40 km wide on both sides of the suture, to at most 65 km of crust, and two plates that have pushed 25,000 km² of continent into each other (a front of 250 km pushed 100 km, counting only steps in which at least 400 km² met) are **welded** into one.
  - None was: the plates part. The gap is filled from its edges inward. Continental crust beside it is stretched, thinning by e for each 40 km of opening (a **rift**); below 22 km, or beside ocean, the gap is new ocean floor (a **ridge**).
  - Four **hotspots** sit still under the moving plates and add 30 km of crust an era at their middle (a bell 20 km wide): chains of volcanic islands. Thickened crust settles back with an e-folding time of 250 Myr (125 under the sea), so old belts wear low.
- **At the start of each era** the plates' headings drift (a random turn), and are turned away from the middle of the continents by a share three times their gathering (the length of the mean of the floating crust's positions: 1 when all of it is in one place, near 0 when it is spread round the ball). This is the toy's supercontinent cycle: gathered land warms the mantle under it, which rises and breaks it up. Without it the continents of a planet this small gathered again into one by today on most seeds (part "Numbers"). The first era always splits the plate with the most continent along a ragged line through the middle of its continents (the supercontinent breaks); later eras split it with a chance of one half, and again while there are fewer than six plates. A plate under 1 per cent of the surface is taken in by the neighbour it shares the longest edge with.
- **Heights** (`raw_height`), before the sea is put on: continents 250 m at 35 km of crust and 150 m higher for each km more (as ice floats); the ocean floor 2,600 m down at the ridge, sinking 330 m for each square root of a million years of age to 6,000 m, and raised 350 m for each km of volcanic crust over 7 km; today's trenches 2,500 m deeper in a bell 25 km wide on the side that goes down; today's arcs up to 1,200 m higher. Smoothed over about 12 km so that a continent's edge falls as a slope, roughened by noise of 350 m at 90 km read where the crust was made (so the roughness moves with the crust), and lifted and lowered by broad swells of the mantle 300 km across that stay put as the crust passes. The sea's level is then set so that land is 30 per cent of the surface, today and in each era of the past. No erosion: that is stage 4.

### What each cell keeps for stage 3

Everything moves with the crust, so a cell today carries its own crust's story:

- its **kind** (ocean, continent, arc crust), its **age** in Myr, and its **thickness** in km;
- for **each era** three bytes (`Era`): the **latitude** it sat at by the era's end, in whole degrees; **what was happening** there in the era, the most telling of nothing, rift, ridge, shelf (continent under less than 600 m of sea at the era's end), trench (within 40 km of the trench's edge on the plate that stays up), arc, collision, hotspot; and its **height** against that era's sea, in hundreds of metres. Crust made in a later era has the eras before it marked "unmade", at the latitude where it was made.

A planet at the default grid keeps 30 bytes of past for each of its 393,216 cells (11.8 MB). Stage 3 will read the rock's latitude, whether it was land, shelf or deep sea, and whether it was in a rift, an arc or a belt, era by era.

The film's frames (the start and each era's end, heights and plates) are kept on a grid of at most 256 a side.

### The same planet every time

The same seed and settings give the same planet to the bit, whatever the number of threads: every parallel loop works out each cell's answer from the state before the step, every sum is taken in one order, and the distances over the grid (Dijkstra's way) break ties by cell. `tests/same.rs` makes two planets in one, five and sixteen threads and compares a fingerprint of every field, every cell's past and every frame.

## Numbers

All from `cargo run --profile work -p isostate-globe --example globe -- --seed 1 --seeds 1-8 --out DIR` at the defaults (n 256, cells of 1.98 km), 3 December 2026; the notes of the night (`build.md` in its report folder) have each command and its whole output.

| seed | land | landmasses over 10,000 km² (1,000 km²) | today's land once within 15° of the equator | once in a collision belt | once in an arc |
|---|---|---|---|---|---|
| 1 | 0.300 | 192, 107, 67, 64, 15, 14 | 0.62 | 0.66 | 0.90 |
| 2 | 0.300 | 164, 87, 77, 73, 61 | 0.60 | 0.57 | 0.87 |
| 3 | 0.300 | 202, 182, 75 | 0.69 | 0.54 | 0.74 |
| 4 | 0.300 | 151, 108, 90, 62, 51 | 0.68 | 0.53 | 0.88 |
| 5 | 0.300 | 257, 106, 47, 44 | 0.76 | 0.50 | 0.77 |
| 6 | 0.300 | 309, 96, 56 | 0.83 | 0.72 | 0.86 |
| 7 | 0.300 | 219, 176, 52, 12 | 0.44 | 0.63 | 0.83 |
| 8 | 0.300 | 260, 141, 61 | 0.59 | 0.42 | 0.87 |

Every seed has three or more landmasses over 10,000 km², and so do seeds 9 to 16. The planet's surface is 1,539,000 km², so the land is 462,000 km²: the largest continents are 150,000 to 310,000 km² (some 400 to 550 km across), and most seeds have three to six. Mountain belts stand 3 to 4.6 km high today, the deepest trenches 6.6 to 7.8 km down. Every seed had collisions (267,000 to 457,000 km² of today's crust has been in a belt) and arcs; welds 2 to 5, splits 3 to 6; between 5 and 9 plates today. Continental crust grows from 0.36 of the surface to 0.39 to 0.43 by rifting.

Without the push apart (`disperse` 0) the continents of a planet this small gathered again into one by today on most seeds (at n 128: three seeds of eight with three landmasses over 10,000 km²; seeds 1 and 6 had one landmass holding all the land). With welding at 60,000 km² plates hardly welded (0 or 1 a seed); after one era of any collision (the first try) they all welded into one by the fifth era.

**Times,** planet 1, the whole of `make` (wall clock on a 48-thread machine shared with other work; `--times 128,256,512,1100`):

| n | cell | cells | time |
|---|---|---|---|
| 128 | 3.96 km | 98,304 | 2.9 s |
| 256 | 1.98 km | 393,216 | 10.7 s (23.7 s on one thread) |
| 512 | 0.99 km | 1,572,864 | 43.7 s |
| 1,100 | 0.46 km | 7,260,000 | 214 s |

The default is n 256. Nearly the same planet comes out at 256, 512 and 1,100, the same continents in the same places with their coasts and belts drawn a little differently (the two maps of seed 1 at 256 and 512 side by side in the night's pictures): on seed 1, six landmasses over 10,000 km² at each, the largest 192,000, 194,000 and 189,000 km², the next 107,000, 107,000 and 100,000; at 128 the history parts (four landmasses, the largest 272,000). So the plates need not run finer than 256, and stage 4 reads their fields onto its 500 m grid with `Grid::resample`. Most of the time is spent in the distances over the grid that spread belts and arcs, which run on one thread.

## What looks wrong

- **Arcs and belts touch most of the land.** 74 to 90 per cent of today's land has been in an arc in some era and 42 to 72 per cent in a collision belt: on a planet this small a continent is only a few times as wide as an arc stands behind its trench, and the continents keep moving over new subduction. Stage 3 should weigh by how much crust an era added, not by the mark alone; the record could keep that amount in place of the height if it is wanted.
- **Ancient ocean floor survives.** Floor from before the record can sit unsubducted through all ten eras (the dark blue basins of the age map), where Earth's oldest is about 180 Myr. Nothing pulls an old, cold plate down; slab pull would.
- **Sampling artefacts in the ocean floor.** Where a plate turns past a boundary, the nearest-cell tracing leaves ladders and straight-edged patches of age (the age map's right side), and faint lines where old trenches stood show in the film. They are a cell or two wide and do not touch the land.
- **The relief is smooth and blobby.** No erosion yet (stage 4); a belt is a smooth swell 3 to 4.6 km high, and continents' interiors stand 300 to 1,000 m above the sea, higher than Earth's.
- **A seam at the cube's edges.** `Grid::sample` is off by up to a fifth of a cell's step near a face's edge (the next face's cells are not quite where the weights assume); inside a face, a twentieth. Not visible at the plates' scale; worth mending before stage 4 reads 500 m fields across edges.
- **Island arcs rarely become land.** Arc crust is 0 to 1 per cent of the surface today: ocean seldom thickens past 20 km before it is carried off, so the island arcs show as shallows more than islands.
