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

A cube blown up onto the sphere: each face cut into n by n cells, equiangular, so that every column spans the same angle from the planet's middle and the cells stay nearly square and nearly of one size (the largest is 1.30 times the smallest in area; a test holds it under 1.42). Any n. For each cell: its middle as a unit vector, its latitude and longitude (the planet's axis is z), its area in km² at radius R (by the exact formula for a patch of a cube's face seen from the middle, so the areas sum to the sphere's to rounding), and its neighbours. The neighbours are found by counting in half-cells on the cube's surface and folding a step over a face's edge, which is exact: a cell has eight, except the 24 round the cube's eight corners, which have seven, since only three cells meet there. `Grid::sample` reads a field at any point (bilinear in the face's angles, the next face's cells standing in across an edge) and `Grid::resample` reads a field of one grid onto another, which is how any field is read at any resolution later.

At the default radius, 500 m cells are 1,100 to a face's side (7.26 million cells).

### The plates through the eras (`src/plates.rs`)

A toy that moves plates, not a model of the mantle. Every rule is in kilometres and millions of years, never in cells, so that the plates may run on a coarser grid than the land will be held at.

- **The start.** Continental crust (36 per cent of the surface) gathered in one ragged supercontinent, or two (the seed chooses, one three times in five); shields 300 to 2,000 Myr old, ocean floor up to 150. Seven plates, drawn as a warped and weighted Voronoi of points spread over the ball, so that their edges are ragged and their sizes differ; each turns about a pole of its own at 50 to 140 km an era at its fastest point, mostly away from the supercontinent.
- **Ten eras of 50 Myr,** each in eight steps; the last era ends today. In each step every cell turns its middle back by each plate's motion and asks whether that plate's crust was there.
  - One plate's crust was: the crust moves on with it.
  - Several were: plates meet. Continental crust floats and is never pushed under; between two oceans the older, colder floor goes down. Ocean going under is **subduction**: the cell is the trench's edge, and on the plate that stays up an **arc** of volcanoes 110 km behind the trench (a bell 30 km wide) gains 4 km³ of crust for each km² of floor that goes down. Ocean thickened past 20 km in an arc becomes arc crust, which floats: an **island arc** grows into land. Continent against continent is a **collision**: half the crust that would have gone down is spread as thickening over a bell 40 km wide on both sides of the suture, to at most 65 km of crust, and two plates that have pushed 60,000 km² of continent into each other are **welded** into one.
  - None was: the plates part. The gap is filled from its edges inward. Continental crust beside it is stretched, thinning by e for each 80 km of opening (a **rift**); below 22 km, or beside ocean, the gap is new ocean floor (a **ridge**).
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

NUMBERS

WRONG
