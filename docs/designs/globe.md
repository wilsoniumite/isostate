# A globe of our own

3 December 2026. The line as agreed with Stella that day, and what its first stages built. Her words are at the foot of `docs/BACKLOG.md` ("3 December 2026, on a globe made as Dwarf Fortress makes its world") and the agreement is that file's section "A globe of our own (her notes of 3 December)". Stages 1 (the plates), 2 (climate), 3 (rock), 4a (water and wear at 500 m), 4b (ice and the sea's past) and 4c (rivers that wander, the ice read at 500 m, one climate through the wear) are built, and deep time A (the land's shape from its history, the rivers wearing every era of the plates), in the crate `crates/isostate-globe`; nothing else on this page is, and nothing of it is reached by the core or the viewer yet.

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
- **Heights** (`raw_height`), before the sea is put on: continents 250 m at 35 km of crust and 150 m higher for each km more (as ice floats); the ocean floor 2,600 m down at the ridge, sinking 330 m for each square root of a million years of age to 6,000 m, and raised 350 m for each km of volcanic crust over 7 km; today's trenches 2,500 m deeper in a bell 25 km wide on the side that goes down; today's arcs up to 1,200 m higher (`arc_bump_m`). Smoothed over about 12 km so that a continent's edge falls as a slope, roughened by noise of 350 m at 90 km (`rough_m`) read where the crust was made (so the roughness moves with the crust), and lifted and lowered by broad swells of the mantle 300 km across that stay put as the crust passes. The sea's level is then set so that land is 30 per cent of the surface, today and in each era of the past. No erosion: that is stage 4.

### What each cell keeps for stage 3

Everything moves with the crust, so a cell today carries its own crust's story:

- its **kind** (ocean, continent, arc crust), its **age** in Myr, and its **thickness** in km;
- for **each era** three bytes (`Era`): the **latitude** it sat at by the era's end, in whole degrees; **what was happening** there in the era, the most telling of nothing, rift, ridge, shelf (continent under less than 600 m of sea at the era's end), trench (within 40 km of the trench's edge on the plate that stays up), arc, collision, hotspot; and its **height** against that era's sea, in hundreds of metres. Crust made in a later era has the eras before it marked "unmade", at the latitude where it was made. Stage 2 adds a fourth byte, the climate (below).

Stage 1 kept 30 bytes of past for each of the 393,216 cells of a planet at the default grid (11.8 MB); with the climate, 40; with the crust each era added (stage 3), 50. Stage 3 will read the rock's latitude, whether it was land, shelf or deep sea, and whether it was in a rift, an arc or a belt, era by era.

The film's frames (the start and each era's end, heights and plates) are kept on a grid of at most 256 a side.

### The same planet every time

The same seed and settings give the same planet to the bit, whatever the number of threads: every parallel loop works out each cell's answer from the state before the step, every sum is taken in one order, and the distances over the grid (Dijkstra's way) break ties by cell. `tests/same.rs` makes two planets in one, five and sixteen threads and compares a fingerprint of every field, every cell's past and every frame.

### The same planet everywhere

Until 14 December 2026 the same planet was not the same on Windows, Linux and the Mac: 0.4.0's carried planet 7 was 9,586,496 bytes on Windows, 9,586,700 on Linux and 9,586,684 on the Mac, the files parting at their 81st byte, and the trials' first towns differed. The continents were the same; the heights, the rivers and where the towns fell were not. The cause was Rust's own `sin`, `exp`, `powf` and the like, which call the system's maths library, and each library rounds the last digit its own way; over the millions of such calls that make a planet, each fed by the last, the last digits grow into other ground.

Now every such call on the planet's path goes through `src/m.rs`, a module of wrappers over the pure-Rust `libm` crate, which is the same code, giving the same bits, on every system (`powi` is written out as square and multiply). `tests/same_maths.rs` reads the crate's source and examples and fails, naming the line, if a call such as `x.sin()` or `f64::exp` comes back. What is exact by the IEEE standard (`sqrt`, `abs`, `floor`, `round`, `to_radians` and their like) is left as it is. In the core, `globeland.rs` uses the same functions, and the land built from an area (`globeland::build`) runs the water and the cells (`landwater.rs`, `landcells.rs`) in them too, through `landwater::maths`, a switch of the thread's own: libm's while a globe's land is built, Rust's own for the tests' frozen island, whose bits the mechanism tests' numbers were read from (tests/test_island.rs). Since 15 December 2026 the switch is gone: every such call in the core, the economy's too, goes through the same functions (docs/rules/README.md, "The same game everywhere"), the frozen island with them. The format of a kept area, `globeland::FORMAT`, went from 1 to 2, so every planet kept before is made again under a new name.

Measured with `cargo run --profile work -p isostate-core --example planet_bytes -- 7,3 DIR`, built on Windows and, from a copy of the tree, in Linux under WSL, with the same toolchain (1.97.1): before, planet 7 was 9,586,496 bytes on Windows and 9,586,700 on Linux, and planet 3 9,594,296 and 9,594,664, with four and five of their six first towns elsewhere; after, planet 7 is 9,586,124 bytes and planet 3 9,594,380 on both, the same files to the byte (SHA-256 `40fdebb0…1b28` and `2652a143…18bf`), and the land the game builds from each is the same to the bit on both (`--land FILE SEED` prints its hash and each part's). The planets themselves look as they did: the same continents and the same played area, with other details and other first towns. The Mac was not tried here; libm has no code of the system's in it, so its planets should be the same files, and the release's Mac and Linux archives carry the planet under the same name as the Windows zip's, where `sha256sum` can set them side by side.

## Numbers (stage 1)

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

## What looks wrong (stage 1)

- **Arcs and belts touch most of the land.** 74 to 90 per cent of today's land has been in an arc in some era and 42 to 72 per cent in a collision belt: on a planet this small a continent is only a few times as wide as an arc stands behind its trench, and the continents keep moving over new subduction. Stage 3 should weigh by how much crust an era added, not by the mark alone; the record could keep that amount in place of the height if it is wanted.
- **Ancient ocean floor survives.** Floor from before the record can sit unsubducted through all ten eras (the dark blue basins of the age map), where Earth's oldest is about 180 Myr. Nothing pulls an old, cold plate down; slab pull would.
- **Sampling artefacts in the ocean floor.** Where a plate turns past a boundary, the nearest-cell tracing leaves ladders and straight-edged patches of age (the age map's right side), and faint lines where old trenches stood show in the film. They are a cell or two wide and do not touch the land.
- **The relief is smooth and blobby.** No erosion yet (stage 4); a belt is a smooth swell 3 to 4.6 km high, and continents' interiors stand 300 to 1,000 m above the sea, higher than Earth's.
- **A seam at the cube's edges.** `Grid::sample` is off by up to a fifth of a cell's step near a face's edge (the next face's cells are not quite where the weights assume); inside a face, a twentieth. Not visible at the plates' scale; worth mending before stage 4 reads 500 m fields across edges. *Mended in stage 4a.*
- **Island arcs rarely become land.** Arc crust is 0 to 1 per cent of the surface today: ocean seldom thickens past 20 km before it is carried off, so the island arcs show as shallows more than islands.

## Stage 2: climate

Built on 3 December 2026, in `src/climate.rs` and `src/area.rs`. It is a toy built from parts that each make sense, not a model of the atmosphere. The example draws it (its head lists the pictures; `--squeeze` adds the comparison below).

### Only the sky is squeezed

The planet is 350 km in radius, so a degree of latitude is 6.1 km and an area of 240 km north to south crosses 39 degrees. Earth's climate bands are kept by latitude. Every distance the air carries something over is Earth's divided by Earth's radius over ours, 6,371 / 350 = 18.2 (`Sky::shrink`): how far moisture reaches inland, how far the sea's mildness reaches, how large a stretch of land draws a monsoon, how far a cold current chills the coast. A continent of 500 km then has the climate of one of Earth's of 9,000 km, with a dry heart in the dry belts. The ground keeps its true size: lift is read from true slopes, cooling from true heights, and ice sheets flow over true distances. `squeeze` is a setting: 1 is the full squeeze, 0 keeps Earth's distances.

### The rules, and their numbers

All settings are in `Sky` (`Settings::climate`); Earth's distances are divided by the squeeze.

- **Temperature at sea level** from latitude, fitted to Earth's zonal means: 27 - 24 sin²φ - 12 sin⁴φ - 8 sin⁸φ, which is 27 °C at the equator, 24 at 20 degrees, 20 at 30, 7.6 at 50, 0 at 60 and -17 at the pole. The world of an era is warmer by its warmth at the equator and twice that at the poles.
- **The year's swing:** on land in a continent's heart, 32 sin^1.5 φ °C either side of the mean, falling back by a third from 60 degrees to the pole (half-ranges on Earth: Niamey about 5 °C at 13 N, In Salah 12 at 27 N, Yakutsk 29 at 62 N, Eureka about 22 at 80 N). The sea's swing is a quarter of that, the coast's between, by how far the sea's mildness reaches upwind. The warmest month comes a month after the solstice inland, two by the sea. The southern hemisphere's seasons are the other way. The axis's tilt is a setting (23.4 degrees); the swing and the belts' wandering grow with its sine.
- **The sea's mildness** (`inland_km` 1,500): a tracer that is 1 over the sea and is carried inland on each month's wind, falling by e every 1,500 km (82 km here); a continent's heart has little of it. Air from the sea is milder than the zonal mean away from the tropics, a continent's heart as much colder, 6 °C times sin²φ (Ireland's 10 °C a year at 52 N against Siberia's -9 at 62 N); this fades past 60 degrees, where the sea freezes.
- **Height** cools at 6.5 °C a km of true height.
- **Currents:** the sea off a west coast between about 12 and 40 degrees (land to its east) is up to 5 °C colder, off an east coast up to 2 °C warmer, fading over 600 km of Earth's from the coast; the coast feels it too. Colder sea gives the air less moisture and less rain: coastal deserts, as the Atacama and the Namib.
- **Wind:** trades from the east to about 30 degrees, westerlies to about 60, polar easterlies beyond, each with its turn toward or away from the equator, read at the latitude shifted by the sun. The belts beyond the tropics wander 6 degrees with the sun; the rain belt under the sun (the ITCZ) wanders 5 degrees over open sea and up to 18 over land, by how much of the country round is land. Air is also drawn onto the land in summer and pushed off it in winter, strongest at 18 degrees of latitude, in proportion to how fast the share of land changes across 1,500 km of Earth's (`monsoon` 1.5 against the belts' 1): monsoons.
- **Rain** in a month: the belt's own wetness at the shifted latitude (Earth's ocean zonal means, 2,300 mm a year under the ITCZ, 300 at 25 degrees, 1,200 at 45, 150 at the poles), times the moisture in the air, times lift, times the cold.
  - Moisture is a tracer that is 1 over the sea (less over a cold current), taken up again over 800 km of Earth's sea, and carried inland on the wind, falling by e every 6,000 km of Earth's in a belt of 1,000 mm (Eurasia's rain falls by about e from Ireland to Novosibirsk), half again as far under the ITCZ and a third less under the subtropical highs. Wet warm country gives some back: under the ITCZ the air's moisture does not fall below 0.6 (`recycle`), and in belts drier than 600 mm a year it gets nothing back. Air lifted over high ground loses moisture by e for each 2,500 m it rises.
  - Lift: a slope facing the wind gets 1 + 0.04 times its rise in metres a km more rain (a slope of 50 m a km, three times); a slope behind it 1 - 0.015 times its fall, at least 0.35 (the rain shadow).
  - Cold air holds little water: 0.15 + 0.85 / (1 + e^-(T+10)/8) of the rain, so 0.97 at 20 °C, 0.5 at -10, 0.2 at -30.
- **Carrying the tracers.** Each cell reads the point upwind of it, two cells away, as `Grid::sample` reads it (`Grid::stencil` keeps the four cells and weights), and takes its value from there, a fixed number of steps: January's from the sea alone (2.5 e-folding distances), each later month from the month before (1.2). So the same planet comes out in any number of threads.
- **Ice** today where the warmest month stays below 0 °C and at least 30 mm a year falls in months below 2 °C, and on any ground above the snowline (the height at which the warmest month is 0 °C, kept for each cell so that it can be read at 500 m later). An ice sheet of the glacial maximum lingers today wherever the warmest month stays below 3 °C: its own height and whiteness keep it, as Greenland's and Antarctica's do.
- **The glacial maximum:** the same climate 6 °C colder at the equator and 12 at the poles, the sea 120 m lower (so more land), ice where it would lie then, and ice sheets flowing out from there ring by ring over land whose warmest month is below 6 °C, up to 250 km of true ground.
- **The eras:** each era of stage 1 has its own geography at its end and its own warmth drawn from the seed (stream 7): between 2 °C cooler and 8 °C warmer than today, and one era of the past, or two half the time, an icehouse 2 to 4 °C colder. The same climate is run on each era's heights on a grid of n 64 (cells of 8 km); today's runs on n 128 (4 km), each read anywhere with `Grid::sample`. It reads only heights against the sea, so stage 4 can run it again on the worn land.

Köppen's thirty classes follow Beck and others (2018), their colours too: B where the year's rain falls short of 20 times the mean temperature plus 280, 140 or 0 mm (by whether 70 per cent of it falls in summer, in neither half, or in winter), BW under half that; A where every month is 18 °C or warmer; C where the coldest month is above 0 °C; D below; E where the warmest is below 10 °C. Evaporation is Thornthwaite's, with the day's length from latitude and month; the aridity index is the year's rain over it.

### What each cell keeps

On today's grid (n 128), for each cell: twelve months of mean temperature (°C), rain (mm) and wind; the sea's mildness and the currents' anomaly; the year's mean temperature and rain; the Köppen class; the months above 5 °C and above 10 °C (the growing season) and below 0 °C (frost); the aridity index; a biome for drawing (rainforest, savanna, hot desert, cold desert, steppe, Mediterranean scrub, temperate forest, boreal forest, tundra, ice); the snowline and whether ice lies there. The same for the glacial maximum, with its own land and ice sheets. For each era, its warmth and its Köppen map (`Planet::era_climates`).

Each cell's past (`Era`) gains a fourth byte, `climate::Past`: the Köppen group (A to E), a mark for a dry season or a dry climate (Aw, Cs, Cw, Ds, Dw and B; Am's short dry season, which the forest rides out, does not count), ice, and whether the crust lay under the sea at the era's end. It is written at each era's end from that era's climate, so it moves with the crust. Crust made later is given, for the eras before it was made, the open sea's climate at the latitude where it was made (the commonest over that era's sea cells of that degree). Stage 3 reads coal where the crust sat on land in a wet tropical climate (`Past::wet_tropical`), salt where it sat in a dry one, tillite where ice lay. A planet at the default grid keeps 40 bytes of past for each of its 393,216 cells (15.7 MB).

### The played area

`area::best` tries every middle 2 degrees of latitude and about 12 km of longitude apart, lays each area of 240 km north to south by 168 km flat about its middle (a map of true distances from the middle), reads it every 8 km, and keeps the one at least half land that holds the most of the least of three things: lowland (below 800 m) of group A, land of group B, lowland of group C. Then the most classes that hold 2 per cent of its land each, then the most land. Lowland, because the first search counted any C and on every seed chose an area on the equator whose C was a tropical highland (Cwb at 1,500 to 2,300 m, as Bogotá): our land stands high, and her wish is a jungle town, a desert town and a temperate town. Three towns are chosen at points 2 km apart, each low: the wettest of A, the driest of B, and the C nearest 12 °C a year. The picture classifies each pixel from the months read smoothly and brought to the ground's own height there.

### Numbers

`cargo run --profile work -p isostate-globe --example globe -- --seed 1 --seeds 1-8 --squeeze --out DIR`, the defaults, 3 December 2026; seeds 9 to 16 with `--seed 9 --seeds 9-16`. The night's notes (`build.md` in its report folder) have each command and its whole output.

Share of the land in each Köppen group, per cent, and the played area:

| seed | A | B | C | D | E | ice today | ice at the glacial maximum | area's middle | its lowland A, its B, its lowland C | its towns |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 17 | 33 | 14 | 18 | 17 | 7.7 | 28.0 | 29 N | 0.14, 0.52, 0.09 | Af, BWh, Cfb |
| 2 | 10 | 26 | 18 | 32 | 14 | 3.9 | 37.1 | 25 S | 0.12, 0.34, 0.11 | Am, BWk, Cfa |
| 3 | 20 | 39 | 20 | 14 | 6 | 2.7 | 13.1 | 29 N | 0.11, 0.46, 0.09 | Am, BWk, Cfb |
| 4 | 15 | 50 | 15 | 15 | 4 | 0.5 | 12.2 | 19 N | 0.09, 0.65, 0.09 | Af, BWh, Cfb |
| 5 | 14 | 40 | 15 | 18 | 12 | 3.9 | 24.3 | 15 N | 0.17, 0.48, 0.06 | Af, BWh, Csa |
| 6 | 12 | 47 | 25 | 9 | 7 | 2.4 | 12.6 | 25 S | 0.06, 0.70, 0.05 | Aw, BWh, Cfb |
| 7 | 9 | 32 | 11 | 24 | 24 | 11.2 | 38.7 | 27 N | 0.07, 0.79, 0.09 | Aw, BWh, Cfa |
| 8 | 10 | 32 | 10 | 27 | 20 | 6.1 | 35.5 | 21 N | 0.09, 0.61, 0.07 | Af, BWk, Cfb |
| mean | 13 | 37 | 16 | 20 | 13 | | | | | |
| Earth | 19 | 28 | 15 | 22 | 16 | about 10 | about 25 | | | |

Every seed of 1 to 8 has an area of 240 by 168 km, at least half land, whose land holds groups A, B and C, all three, at lowland; so has every seed of 9 to 16. The areas lie with their middles between 15 and 29 degrees, so they run from the tropics at one end (5 to 10 degrees) to the middle latitudes at the other (40 to 48): monsoon tropics, a hot desert, a cold desert, steppe, and a Cfb or Cs coast, one after another north to south (seed 3's picture is the plainest).

The land's mean temperature and rain by bands of 10 degrees, the eight seeds pooled, beside Earth's land (roughly, from memory of the CRU and GPCC zonal means: good to a few degrees and a few hundred mm):

| band | land, 1000 km² | °C, ours | °C, Earth | mm, ours | mm, Earth | mean height, m |
|---|---|---|---|---|---|---|
| 80 to 90 N | 15 | -19.4 | -20 | 51 | 150 | 549 |
| 70 to 80 N | 46 | -14.9 | -15 | 131 | 250 | 518 |
| 60 to 70 N | 113 | -9.5 | -8 | 278 | 400 | 691 |
| 50 to 60 N | 181 | -2.3 | 0 | 525 | 550 | 849 |
| 40 to 50 N | 208 | 5.4 | 7 | 655 | 550 | 841 |
| 30 to 40 N | 241 | 11.2 | 15 | 299 | 550 | 909 |
| 20 to 30 N | 348 | 15.4 | 21 | 238 | 350 | 953 |
| 10 to 20 N | 377 | 18.5 | 25 | 800 | 800 | 1,000 |
| 0 to 10 N | 374 | 20.1 | 25 | 1,322 | 1,800 | 1,020 |
| 0 to 10 S | 328 | 19.5 | 25 | 1,429 | 1,900 | 1,109 |
| 10 to 20 S | 272 | 18.2 | 24 | 920 | 1,100 | 1,055 |
| 20 to 30 S | 242 | 15.1 | 20 | 277 | 550 | 1,006 |
| 30 to 40 S | 203 | 10.4 | 15 | 346 | 600 | 1,007 |
| 40 to 50 S | 223 | 4.9 | 9 | 630 | 1,000 | 896 |
| 50 to 60 S | 230 | -4.4 | 4 | 467 | 1,000 | 1,085 |
| 60 to 70 S | 173 | -11.9 | -15 | 227 | 200 | 945 |
| 70 to 80 S | 94 | -18.9 | -30 | 81 | 150 | 1,050 |
| 80 to 90 S | 25 | -24.9 | -45 | 30 | 50 | 1,400 |

Where ours differs, mostly the land is to blame, not the sky. Our tropical land stands about 1,000 m high on average, Earth's 400 to 500 m, which takes 3.5 to 4 °C; the rest is that Earth's tropical land, dry and sunlit, runs 1 to 2 °C warmer than the zonal mean of land and sea together, which the toy does not do. Antarctica's cold comes from its 2 to 3 km of ice, which our polar land has not. Earth's land from 50 to 60 S is the tip of South America and islands in the westerlies, wet and mild; ours is the edge of a polar continent. The drier subtropics (20 to 40 degrees) are the large continents' hearts: in sky terms our continents are as large as Africa and Asia, and the land lies where it does.

**The squeeze,** seed 1 (`squeeze.png`): at the full squeeze, A 17, B 33, C 14, D 18, E 17; at none (Earth's distances on a planet of 350 km), A 15, B 36, C 19, D 3, E 27. With Earth's distances every continent is wholly maritime: no heart far from the sea, summers cool, so D gives way to C in the middle latitudes and to tundra (E) toward the poles. The dry belts stay dry either way: in them the belt's own wetness rules.

**The past,** for stage 3: the share of today's land that sat on land in a wet tropical climate (Af or Am) in some era is 0.15 to 0.26 by seed (coal), in a dry climate (B) 0.79 to 0.95 (salt), under ice 0.03 to 0.17 (tillite). Seed 1's eras were +2.9, +3.8, +1.8, -1.7, +1.2, +4.1, -2.5, +7.7 and +5.2 °C against today (`eras-climate.png`: the hothouse eras' continents red with desert, the icehouses grey with ice). Every cell's past holds a climate for every era on every seed (a test).

**Times,** seed 1, the whole of `make` at n 256 (`--times 256`): on one thread 31.0 s against stage 1's 23.7 s; the climate alone 4.8 s on one thread (today's 1.3, the glacial maximum's 1.4, nine eras' 2.2), and 2 to 3 s on all threads of the shared machine (as little as 0.4, 0.4 and 1.4 s when it was quiet). So the climate adds about 7 s on one thread, and a few seconds otherwise.

### The same planet every time

`tests/same.rs` compares a fingerprint of every field at one, five and sixteen threads, now with every climate field (months, winds, the classes, the growing season, aridity, the snowline, ice), the glacial maximum's, each era's, and the past's fourth byte; and once more with the climate on grids coarser than the plates'. `tests/climate.rs` holds Köppen's classes of seven real places from their normals (Singapore Af, Cairo BWh, London Cfb, Rome Csa, Moscow Dfb, Yakutsk Dfd, Sydney Cfa), Thornthwaite's evaporation for London (600 to 700 mm), and a made-up continent whose answers are known in kind: the equator warmer and wetter than the subtropics, the seasons the other way in the south, the land's year swinging more than the sea's, the westerlies' rain on a ridge's west side and the trades' on its east, the poles cold, A, B and C all present; a colder glacial maximum with more land and no less ice; and rain carried farther inland with no squeeze.

### What looks wrong (stage 2)

- **Too dry, and too little tropical.** B is 26 to 50 per cent of the land (37 on average against Earth's 28), A 9 to 20 (13 against 19). The continents are large in sky terms and the land is high: the tropics' highlands turn A into C, and their hearts are steppe and desert. Erosion (stage 4) will lower the land; the rest is the toy.
- **The tropics are 5 to 6 °C cooler than Earth's land,** most of it the land's height (above).
- **The belts run as ruled stripes.** With no storms or eddies, the classes' edges follow latitude closely across a continent, and a played area reads as stripes north to south. Good for the game's purpose, but less varied than Earth.
- **The glacial ice sheets have blocky edges** (they spread ring by ring over 4 km cells), and today's ice is wherever the glacial ice lingers, so it depends on a rule of thumb (3 °C).
- **A square patch of tundra** sits at 15 to 18 N in seed 3's played area, with straight edges, on high ground; not chased.
- **Most of today's land has been dry in some era** (0.79 to 0.95), as plates drift through the subtropics: stage 3 should lay salt only where a dry era met a basin or a rift, not wherever the mark is.
- **The monsoon's reach is set by the share of land,** not by the land's heating; a large, flat, low continent and a small, high one pull the same.

## Stage 3: rock by era

Built on 4 December 2026, in `src/rock.rs`, with a byte more of past in `src/plates.rs` and the islands there. `cargo run --profile work -p isostate-globe --example rock -- --seeds 1-8 --out DIR` makes each planet, prints its rock's numbers and draws its geology, its riches, two cross-sections and its played area's rock (the example's head lists what it writes; `--islands` counts and draws the islands before and after, `--gains` prints how much crust the eras added under each mark). Like the climate, it is a toy built from parts that each make sense, not a model of sedimentation.

### Weighing the marks

Stage 1 marked an era's crust as in an arc, a belt or over a hotspot whenever the bell of that happening reached it, so that 74 to 90 per cent of today's land carries an arc mark in some era and 41 to 72 per cent a belt mark. Each era's record now keeps a fifth byte, `Era::gain_qkm`: the crust the era added there, by belts, arcs and hotspots, in quarter km (what the thickness really rose, after its caps). It moves with the crust like the rest. The rock weighs each mark by it. On the eight seeds (`--gains`), the most an arc added to today's land in one era is a median 0 to 0.2 km, and only 2.4 to 8.7 per cent of the land had 2 km or more; collisions added a median 1.5 to 4.2 km and 8 km or more on 10 to 30 per cent; hotspots marked 1.4 to 6.8 per cent with a median of 5 to 10 km. So a collision tilts what lies in its path under 1.5 km, folds it from 1.5, bakes shale to slate from 3 and bakes hard from 8 km (schist, marble, quartzite); an arc does nothing under 2 km. Salt asks for a dry sky and a basin or a rift, not the dry mark alone (that mark is on 79 to 95 per cent of the land).

### The column

Each cell keeps a column: a stack of layers from the basement up, at most 16 (`MAX_LAYERS`), ten bytes a layer (`Layer`): its rock, its thickness in m, the era it was laid in, how it lies (flat, tilted or folded), a mark if its top was worn away (an unconformity above it), and up to two riches with an amount each, 1 to 255. A land column keeps 4 to 7 layers on average. Like layers lying together merge, thin layers with no riches (under 15 m) go into the one below, and past 16 the thinnest merge first. The planet's columns take about 30 MB at the default grid (2.7 million layers on seed 1, the ocean floor's among them).

Seventeen rocks: gneiss (the old basement), granite (intruded in an era), basalt, andesite, sandstone, shale, limestone, chalk, coal measures, evaporite (salt), red beds, tillite, slate, schist, marble, quartzite and alluvium.

The column is laid era by era from each cell's record (`rock::lay`, a function of one cell's past, so that tests feed it made-up pasts), and from three things round it read off today's neighbours' records for that era (crust that lies together today mostly lay together then): the share of land within about 60 km, the crust collisions added within about 100 km, and how far the cell lay below the mean height within about 120 km (a basin). Two numbers of noise read where the crust was made (so they move with it) place plutons, swamps and ore as blobs.

- **The basement.** Continental crust stands on 12 km of gneiss, with banded iron where the shield is 1,200 to 1,900 Myr older than the record and the noise is high. Ocean floor and the arc crust grown from it stand on basalt laid in the era it was made.
- **What happened** comes first in an era. A collision folds and bakes by the crust it added (above), and where it added 4 to 12 km and more, granite with tin intrudes 2 km down in up to half the cells. An arc that added 2 km or more piles 150 m of andesite for each km (copper and gold in it where the ore's noise is high) and, in up to 0.6 of the cells, intrudes granite with copper and gold 800 m down. A hotspot pours 150 m of basalt for each km; a rift 100 m and more. Lead and zinc go into the limestone of a belt's foreland, where a belt near by added much and this cell little.
- **Sediment** where there was room (for an era of 50 Myr): 1,500 m in a rift (red beds and salt under a dry sky, black shale in the wet tropics, sand and shale otherwise); up to 1,500 m in a foreland basin beside a belt (coal measures if wet and tropical, else shale under sandstone or red beds); 300 m of shale in deep water over a continent; 60 m of chalk or red clay on the deep ocean floor; 500 m on a shelf under 0 to 600 m of sea: salt over limestone where a sea above 18 °C was shut in by land (65 per cent of the land round it) under a dry sky, black shale where it was shut in or muddy (60 per cent) under a wet one, limestone where it was warm and open (chalk on the deeper shelf of an era 4 °C warmer than today), sandstone near the shore and shale deeper where it was cool. On land, 200 m at the shore falling to none at 250 m up (red beds if dry, coal measures in the swamps of the wet tropics and now and then of a wet temperate lowland, tillite under ice, river sands and muds otherwise), except in a basin, which gathers as much as the shore if it lies 250 m below the land round it. A cool sea shut in by land lays black shale too, as the Black Sea does.
- **Wear.** Land standing proud above 500 m loses 0.3 of its height over that in an era, and the top layer left is marked worn.
- **Heights against the era's own land.** The plates' land has not been worn and stands about twice as high as Earth's (a median of about 900 m against Earth's 450), so every height of land is read times Earth's median land height over that era's own: low ground is low against its era's land, as Earth's is against Earth's. Without this, try 1 gathered almost no sediment on land and wore most of it bare: gneiss lay at the surface of 46 to 81 per cent of the land.
- **Oil and gas** at the end: black shale buried 1.5 to 4 km (at its deepest, layers since worn away counted) gives oil, 4 to 6.5 km gas, which rises into the first sandstone, limestone or chalk within three layers above, if a layer still lies on that one to seal it. A shale baked to slate or more gives none.
- **Today** leaves 20 m of alluvium on wet land under 150 m.

### What lies at the surface: the rough stripping

Stage 4 will wear the land and bare what is below. Until then `Columns::strip_m` takes off, for the pictures and the numbers: a fifth of the (scaled) height of ground standing proud, 0.3 of its height over 500 m, and 40 m for each era it stood that high; a belt of the last three eras that baked its rock loses its cover down to the first schist, marble, quartzite, granite or basement, up to 2.5 km. Basins and lowland keep their young sediment. On the eight seeds it cuts a median of 83 to 95 m of the land, 221 to 276 m on average, 532 to 717 m at the ninetieth percentile and 2.5 km at most. `Columns::surface` is the layer at the stripped surface, `Columns::within(c, rich, m)` the most of a rich in a layer that reaches within m of it, and `Columns::near` whether a rich is near enough to be won: within 300 m, or oil and gas within 2,000 m, as a well of the early 1900s reached.

### Islands

Stage 1's island arcs and hotspot chains seldom reached the surface: the heights are smoothed over 12 km, which spreads a volcanic pile 20 to 30 km wide into a low swell. `Settings::volcano` (1 at the default, the players' knob "Islands") gives a pile on non-continental crust back its peaks: (crust - 7 km, at most 21) x 350 m less its own smoothing, at most 3 km, times 2 x `volcano` x a smoothstep of noise about 45 km across read at the crust's origin, so a chain breaks into islands with gaps; an island stands at most 2.5 km above the sea. The sea's level is set before the peaks go on, and they go only on cells under that sea, so every continent keeps its coast to the cell: the land is the share asked for plus the islands (0.301 to 0.305 of the planet on seeds 1 to 4; 0.303 to 0.310 with the knob at 2). The first try put the peaks on before setting the sea: 18 to 39 islands a seed, but the sea rose and drowned continental lowland (seed 8's second continent split into five pieces). At `volcano` 0 the planet is the one before stage 3 to the bit: the fingerprints of seeds 1 to 8 at the default grid are those taken before any change, and `tests/same.rs` holds the small planet's fingerprint as the crate before stage 3 made it.

Islands of 50 to 5,000 km², and the land that changed: below.

### Numbers

`cargo run --profile work -p isostate-globe --example rock -- --gains --seeds 1-8 --out DIR` and `-- --islands --seeds 1-8`, the defaults, 4 December 2026; the night's notes (`build.md` in its report folder) have each command and its whole output. Shares are of today's land, per cent; "near" is within 300 m of the surface after the rough stripping (oil or gas within 2,000 m); the area is stage 2's played area (240 by 168 km).

| seed | sedimentary at the surface | gneiss at the surface | near coal | near iron | near copper | near salt | oil or gas within 2 km | stripping m: mean, median, p90 | islands 50 to 5,000 km², before to after | land changed by the islands | area's middle | area's land near coal, near iron | land near coal that is near iron: in the cell, within 20 km |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 68.8 | 11.8 | 3.0 | 2.5 | 0.9 | 1.3 | 1.7 | 276, 91, 693 | 2 to 7 | 0.3 | 29 N | 3.5, 4.9 | 27.7, 91.3 |
| 2 | 59.1 | 25.6 | 2.4 | 4.3 | 0.3 | 1.0 | 0.4 | 225, 89, 572 | 0 to 17 | 1.2 | 23 S | 5.6, 1.8 | 26.5, 87.7 |
| 3 | 50.5 | 25.6 | 6.0 | 5.2 | 0.7 | 0.7 | 1.6 | 256, 88, 621 | 2 to 21 | 1.7 | 29 N | 7.4, 16.2 | 36.4, 98.0 |
| 4 | 55.4 | 28.4 | 4.4 | 8.7 | 0.3 | 0.7 | 0.8 | 223, 89, 540 | 1 to 19 | 1.7 | 29 N | 1.1, 8.6 | 27.7, 96.1 |
| 5 | 50.0 | 37.9 | 3.4 | 2.1 | 0.7 | 1.1 | 0.4 | 221, 93, 532 | 2 to 15 | 1.2 | 15 N | 6.7, 2.2 | 35.5, 94.5 |
| 6 | 53.5 | 15.1 | 3.2 | 2.7 | 0.6 | 1.3 | 1.0 | 260, 95, 565 | 1 to 24 | 1.6 | 25 S | 0.3, 0.3 | 25.6, 93.0 |
| 7 | 70.0 | 12.0 | 4.1 | 6.7 | 0.8 | 1.1 | 2.6 | 276, 83, 717 | 2 to 22 | 3.0 | 27 N | 0.0, 13.0 | 38.4, 96.1 |
| 8 | 57.0 | 30.5 | 5.2 | 6.2 | 0.6 | 0.8 | 0.2 | 243, 95, 575 | 0 to 16 | 2.8 | 21 N | 0.8, 0.2 | 41.2, 96.4 |

Every land cell has a column on every seed. Every seed has land near coal, iron, copper and salt. The played area holds both coal and iron within 300 m on seven seeds of eight; seed 7's area, the driest (79 per cent of its land group B in stage 2), has iron and no coal. Where there is coal, iron lies in the same cell a quarter to two fifths of the time (ironstone in the coal measures) and within 20 km nine times in ten, mostly because the old shields' banded iron is wide. The islands moved the played areas of seeds 2 and 4 (25 S to 23 S, 19 N to 29 N); the other six kept theirs. They move the shares of the land in Köppen's groups by at most a point on any seed (`globe -- --seed 1 --seeds 1-8` against stage 2's table), and the ice today by at most 0.1 of a point.

The shares of the surface, the eight seeds' mean (range), beside Earth's exposed rock (roughly, from memory of Blatt and Jones's survey: about two thirds of the land is sedimentary rock, and of that about half shale, a quarter sandstone and a fifth limestone and dolomite):

| | ours | Earth, about |
|---|---|---|
| sedimentary | 58 (50 to 70) | 66 |
| of it: shale (with coal measures and tillite) | 13 | 33 |
| of it: sandstone, red beds and alluvium | 40 | 16 |
| of it: limestone, chalk and evaporite | 5 | 14 |
| gneiss (the bared shields) | 23 (12 to 38) | 18 to 20 |
| schist, slate, marble, quartzite | 11 (6 to 24) | a few, much counted with the shields |
| granite, basalt, andesite | 8 (5 to 13) | about 10 |

Land near each rich, the mean (range): coal 4.0 (2.4 to 6.0), iron 4.8 (2.1 to 8.7), copper 0.6 (0.3 to 0.9), gold 0.3, lead and zinc 1.1, tin 1.8, salt 1.0 (0.7 to 1.3), oil or gas within 2 km 1.1 (0.2 to 2.6).

**Times:** the rock alone takes 0.8 s on all threads of the shared machine and 2.6 s on one; a whole planet on one thread took 29.0 and 29.9 s against 25.5 s for the crate before stage 3 (seed 1; the islands' extra smoothing at each era's end is the rest). So stage 3 adds about 4 s of processor time to a planet.

### The core's seven rocks

The core reads seven rocks (`landform::ROCK_NAMES`) and, in `landcells.rs`, gives each cell stone, clay and soil from the rock at its surface, coal from coal measures worn down near the seam, and ore from ore bodies in the belt's old rocks and from ironstone in the coal measures. Stage 5, which runs the economy on a played area, reads ours as in this table (`Rock::core_rock`). The stone, clay and soil are the core's own numbers for the core rock; the bulk goods are ours (`Rock::bulk`).

| our rock | the core's rock | stone, clay, soil (the core's) | our building stone, clay, limestone | coal and ore |
|---|---|---|---|---|
| gneiss | basement | 0.3, 0.05, 0.6 | 0.5, 0, 0 | ore: banded iron |
| granite | basement | 0.3, 0.05, 0.6 | 1, 0.1, 0 | ore: tin (belts), copper and gold (arcs) |
| schist | basement | 0.3, 0.05, 0.6 | 0.3, 0, 0 | |
| andesite | basement | 0.3, 0.05, 0.6 | 0.5, 0, 0 | ore: copper and gold |
| basalt | cap | 0.3, 0.05, 0.55 | 0.6, 0, 0 | |
| quartzite | cap | 0.3, 0.05, 0.55 | 0.7, 0, 0 | |
| marble | cap | 0.3, 0.05, 0.55 | 1, 0, 0.8 | ore: lead and zinc |
| sandstone | band | 0.2, 0.12, 0.65 | 0.9, 0.1, 0 | oil and gas held |
| limestone | band | 0.2, 0.12, 0.65 | 0.8, 0, 1 | ore: lead and zinc; oil and gas held |
| slate | band | 0.2, 0.12, 0.65 | 0.8, 0.1, 0 | |
| chalk | soft | 0.02, 0.5, 0.8 | 0.2, 0.1, 0.9 | oil and gas held |
| red beds | soft | 0.02, 0.5, 0.8 | 0.6, 0.4, 0 | |
| evaporite | soft | 0.02, 0.5, 0.8 | 0, 0.1, 0.1 | salt |
| shale | vale | 0.02, 0.55, 0.85 | 0.1, 0.9, 0 | ore: ironstone |
| tillite | vale | 0.02, 0.55, 0.85 | 0.3, 0.4, 0 | |
| coal measures | coal measures | 0.1, 0.35, 0.6 | 0.4, 0.6, 0 | coal; ore: ironstone |
| alluvium | alluvium | 0, 0.65, 1 | 0, 0.8, 0 | |
| till (stage 4b) | vale | 0.02, 0.55, 0.85 | 0.2, 0.5, 0 | |
| moraine (stage 4b) | band | 0.2, 0.12, 0.65 | 0.4, 0.1, 0 | |
| outwash (stage 4b) | band | 0.2, 0.12, 0.65 | 0.3, 0.1, 0 | |
| loess (stage 4b) | alluvium | 0, 0.65, 1 | 0, 0.6, 0.1 | |

How much coal or ore a cell gives should come from the rich's amount within reach of a mine, not from the rock alone: the core's coal field is 0 to 1 by cell, so an amount of 255 within 300 m would read as 1, falling with the depth of the layer's top. Salt, copper, tin, gold, lead, zinc and oil are not goods of the core yet; Lexi asked for oil and copper in the ground from the start, before they are used (her note 13), and here they are.

### The same planet every time

`tests/same.rs` compares, at one, five and sixteen threads, a second fingerprint (`Planet::rock_fingerprint`): every era's added crust, every column and its riches, and the stripping; the first fingerprint keeps stages 1 and 2's fields alone, so that it can say they did not move. `tests/rock.rs` feeds `rock::lay` made-up pasts whose answers are known in kind: a warm open shelf lays limestone and a collision that adds 12 km bakes it to marble and folds it (the basement not); half a km of collision only tilts; an era at 3 km wears away more than 500 m and marks the top; a tropical swamp lays coal (none with the coal knob at 0), a dry shut-in sea salt; a strong arc intrudes granite with copper and a weak one nothing; black shale buried past 1.5 km gives oil to the sandstone above (none with the oil knob at 0); ocean floor stands on basalt of the era it was made; forty busy eras keep at most 16 layers; and every land cell of a small planet has a column, with coal and iron somewhere, no riches but salt with the three rich knobs at 0, and stages 1 and 2 unmoved by those knobs.

### What looks wrong (stage 3)

- **Too much sandstone and red beds, too little shale and limestone** (40 and 5 per cent of the land against Earth's 16 and 14, roughly). Land deposits are what the youngest eras leave on top, and our land is mostly dry (group B is 37 per cent of today's land); the marine shales and limestones lie under them, and the epicontinental seas that spread limestone over Earth's cratons need a sea level that rises and falls, where ours holds the land at 30 per cent in every era.
- **Walls between columns.** Each cell's column is its own, so a cross-section shows granite as vertical bars and steps between neighbours where Earth's layers run on and fold smoothly; the pictures at 2 km cells are blocky. Stage 4 at 500 m should read the columns smoothly across cells. *Stage 4a reads them smoothly (below), and the walls are gone where neighbouring columns share an era's layers; where they do not, a wandering line still parts them.*
- **Iron almost everywhere coal is.** Banded iron is wide in the oldest shields, so 88 to 98 per cent of the land near coal has iron within 20 km; on Earth coal and iron together were rarer and that was the point. The share of shield that carries banded iron could be cut by half.
- **A last era's blanket.** Large low continents (seed 1's polar one) lie under the youngest era's sediment from coast to coast.
- **Islands stand straight out of deep water** with steep edges and flat tops at 2.5 km, and island arcs near a continent can run in one long ridge; stage 4's wear should round them. *Stage 4a's does (below).*
- **The neighbourhood is read from today's neighbours.** Crust that a ridge has since parted is read as if it lay together in an era before.

## Stage 4a: water and wear at 500 m

Built on 4 December 2026, in `src/wear.rs`, with the seam mended in `src/grid.rs`. Stage 4 of the line is split in two: 4a, the planet at 500 m worn by rain and rivers, with its lakes and rivers and its time and memory measured; 4b, later, ice and the sea's past. `cargo run --profile work -p isostate-globe --example wear -- --seeds 1-8 --out DIR` makes each planet, wears it, prints its numbers and draws its pictures (the example's head lists them; `--knob-ends` and `--knob-sheet` try the knobs). `make` does not wear: `wear::wear(&planet)` does, and returns the worn land, its water and its climate run again (`Worn`), so the planet of stages 1 to 3, its tests and its fingerprints stand apart from it. Like the stages before, it is a toy built from parts that each make sense; the island's own generator in the core (`landform.rs`, `landwater.rs`, docs/rules/land.md) lent it most of them.

### The seam

`Grid::sample` read a field bilinearly in a face's angles, as if the next face's cells stood on the same lattice; across an edge they stand up to a fifth of a step away along it, so a reading there was off by up to 0.17 of a step. Inside a face nothing changes, to the bit. Where one of the four cells round a point is over the next face, or missing at a cube's corner, the four middles and the point are laid on the plane touching the ball at the point, where great circles are straight, and the weights are those of that true quadrilateral (or a triangle's at a corner); if the point lies outside it, the next quadrilateral along is tried. The plane is the point's own, so both faces' lattices give one reading at an edge. Over 50,000 points at n 40 a reading of a smooth field is now off by at most 0.0097 of a step anywhere and under 0.02 near an edge; walked along 60 great circles, it never jumps by more than the field changes plus 0.0028 of a step's worth, where the face's own reading hands over to the true one a cell from the edge (`tests/grid.rs`). Flow routing needed nothing more: a cell's neighbours across an edge were already exact, and the way down is chosen by true distances between middles. Water routed down a smooth slope over the whole ball crosses the edges as straight as it runs inside a face, with no pool (`tests/water.rs`). The mend moves every reading near an edge, so every planet's fingerprint moved; the crate before stage 3 with the mended grid put in gives the small planet `tests/same.rs` holds with the islands at 0, as before.

### The rules, and their numbers

All settings are in `Wear` (`Settings::wear`).

- **Coarse to fine.** The plates' land is worn on their own grid (n 256, cells of 2 km) for 30 steps over 12 Myr, sampled up to n 512 (1 km) and worn 12 steps over 3 Myr, sampled up to n 1,100 (0.46 km) and worn 8 steps over 1 Myr. Before the first, the plates' smooth land gets noise of a quarter of its local relief and a hundredth of its height, in features three cells across; at each sampling up, noise of a quarter of the coarser grid's local relief, more on hard rock. Noise never makes a hollow: one that was not there before is filled. The steps were chosen by their cost: the first 500 m run, with 30, 8 and 3 steps, took 8.6 s for the wear, so the fine grids were given more.
- **Discharge from the climate,** not from area. Each cell gives, in each month, its rain less Thornthwaite's evaporation, where that is more than nothing; summed over the year (the climate's grid, n 128, read onto every grid). Rivers carry little out of deserts and swell in monsoon lands; they never lose water over dry land.
- **The law.** Stream power, dz/dt = U - K k Q^0.5 S, with Q in m³/s and K 2,000 m a Myr: a river of 100 m³/s on a slope of 1 in 100 in sandstone cuts 200 m a Myr, and a step in its bed climbs it 20 km a Myr. Solved implicitly from the sea up, one pass a step (Braun and Willett, 2013). A river drops load where it runs slack, the mean depth worn off upstream in the step before (Yuan and others, 2019, as the core does it), building its bed no steeper than it can carry the load on, gentler for big rivers. Lakes catch all the load that reaches them, spread over their floor; a playa's lowest cell keeps what reaches it up to its lowest neighbour's height, the rest blown away as dust; the sea's first cell takes what it can up to a metre under the sea, the rest is lost to the deep. Ground steeper than 0.7 slides back; soil creeps 0.01 m² a year on cells that drain fewer than four.
- **Uplift from the past.** Continental ground rises by 10 m a Myr for each km of crust the last era added there (half for the era before, a quarter for the one before that), at most 120 m a Myr; a rift of the last era sinks 30 m a Myr (15 for the one before). The old shields do not rise, and nor do the volcanic islands, whose pile is already in their height. A first try with 25 m a Myr, at most 300, raised seed 1's highest peak from 4.2 to 8.5 km. These rates are for the default's 16 Myr of wear; when the rivers work longer or shorter (the wear knob), the rates are spread over their years so that the lift in all is the same (`wear.lift_myr`, 16): without it, three times the wear lifted seed 1's highest peak to 14.4 km. Coastal land that a rift sinks below the sea, where it touches the sea, becomes sea before every step.
- **Erodibility from the rock,** against sandstone's 1: alluvium 2.5, evaporite 3, shale 2, coal measures and red beds 1.6, chalk 1.5, tillite 1.3, limestone 0.9, andesite and slate 0.8, basalt 0.7, schist and marble 0.6, gneiss 0.5, granite 0.4, quartzite 0.35 (`Rock::erodibility`). It is read at the depth the surface has worn to, in stage 3's columns read smoothly (`Strat`): each layer of the nearest column has its top at the weighted mean of the tops of that era's layer in the four columns round the point (its own where a column has none of that era), so strata dip from one column to the next and outcrop in bands along the valleys; and the nearest column is chosen at the point pushed aside by noise of half a column, so the line between two columns' different stacks wanders as a geological boundary does. Alluvium (where more than a metre is laid) is soft. This true wear replaces stage 3's rough stripping for the worn land, and the geological map is drawn again from it; `Columns::strip_m` remains, for a planet not worn.
- **Lakes.** A priority flood from the sea over the cube-sphere's graph (Barnes and others, 2014, with a queue for the pits) finds the hollows: every cell it raises belongs to the hollow of the cell that raised it, or to one new hollow whose outlet is that cell. Hollows shallower than a metre are flats. Going down the drainage, at each outlet: a hollow whose inflow (rivers and the runoff of its own slopes) beats the year's evaporation less rain over its whole floor fills to its rim and spills there, its one outlet the lowest point of the rim; otherwise it is a closed lake whose level is found by flooding its cells lowest first, each cell taken giving up its runoff and starting to lose its evaporation, until what flows in is spent: a salt lake; or, if not even its lowest cell stays wet, a playa. A closed hollow's dry slopes drain by a second flood from its water. At the end, flats and the dry floors of closed hollows are filled to their water's surface, as their sediment would fill them, so that the ground is the water's surface wherever there is no lake; and the floods' small steps (0.1 mm a cell) are taken out, so that no surface rises downstream by a millimetre.
- **Climate again.** Today's climate runs again on the worn land, its heights averaged over each cell of the climate's grid, with the glacial maximum's ice that lingers as `make` has it, and the final water is found with it.

### What each cell keeps

On the finest grid (`Worn`): the worn height and the plates' height sampled up (m); the rock worn away and the alluvium laid (m); where its water goes (a cell, or nothing for a closed lake's water), its discharge (m³/s) and the area draining through it (km²); its water's surface (m); its lake, if any, and for each lake its outlet or none, its level, its rim, its area, what flows in and out, salt or playa; the rock at the surface (alluvium where more than a metre lies). A river's width is 4 Q^0.5 m and its depth 0.3 Q^0.4 m (Leopold and Maddock's exponents: 40 m and 1.9 m at 100 m³/s), and the rock under its banks is the rock at the surface (`Worn::width_m`, `depth_m`, `bank_rock`); `Worn::stack` and `within` read the column under any cell after the wear. At 500 m that is 7.26 million cells, about 50 bytes each kept.

Meanders are not this stage's: at 500 m a river's course is its valley, and its bends belong to the played area's finer scale (stage 5).

### Water lines up

`Worn::faults` holds the rules, and `tests/water.rs` checks them on three small planets worn (n 48 to 96) and on a dry one, and on every knob's ends (`tests/knobs.rs`):

- every land cell drains, with no loop, to the sea, a lake, or a closed basin;
- a lake that spills does so through one outlet, the lowest point of its rim, and a closed lake has none;
- along every way the water's surface never rises downstream, and the ground is the water's surface wherever there is no lake;
- every river goes on into a river, a lake or the sea, or ends where its water ends, in a closed basin;
- a river's mouth touches the sea at or above its level.

These are her quibbles, and Lexi's notes 47, 69, 96, 97, 102 and 108, made impossible by construction rather than mended after. On seeds 1 to 8 at the defaults at 500 m, none is broken. The first pass of the eight seeds found four kinds of break, each mended in the rules above: coastal land sunk below the sea by a rift with no way down (seeds 2 and 8), surfaces rising 1 to 3 mm downstream by the floods' small steps (seeds 6 and 7), and, in the first build, two hollows spilling at one point (seed 1).

### Numbers

`cargo run --profile work -p isostate-globe --example wear -- --seeds 1-8 --out DIR`, the defaults, 4 December 2026; the night's notes (`build.md` in its report folder) have each command and its whole output. Heights are of the land, before the wear (the plates' heights sampled up) and after; shares are of the land, per cent; "near" is within 300 m of the worn surface; the area is stage 2's played area (240 km north to south by 168).

| seed | mean height m, before to after | median after | highest after | rock worn, mean m | closed basins | lakes (salt lakes) | lakes, of them salt, playas | largest basin km², its longest river km | near coal, iron, copper, salt | area's land near coal, near iron | Köppen A B C D E after (before) | ice, before to after |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 884 to 731 | 402 | 6,107 | 331 | 1.3 | 0.16 (0.02) | 65, 18, 33 | 29,912, 262 | 2.2, 2.5, 0.8, 1.1 | 2.7, 7.2 | 21 34 10 18 16 (17 33 14 18 17) | 7.6 to 8.9 |
| 2 | 1,015 to 794 | 612 | 5,584 | 358 | 2.3 | 0.09 (0.05) | 87, 19, 28 | 24,427, 446 | 1.0, 4.5, 0.4, 0.5 | 2.4, 1.0 | 15 30 14 30 12 (10 26 18 31 14) | 4.0 to 4.4 |
| 3 | 1,002 to 829 | 581 | 5,503 | 352 | 2.5 | 0.13 (0.07) | 81, 17, 36 | 19,846, 324 | 4.0, 4.7, 0.7, 0.6 | 6.0, 16.1 | 25 41 14 13 8 (20 39 21 14 6) | 2.9 to 3.7 |
| 4 | 906 to 798 | 634 | 5,043 | 308 | 9.6 | 1.11 (1.01) | 144, 40, 68 | 26,322, 273 | 2.8, 9.1, 0.4, 0.7 | 0.5, 7.9 | 19 49 13 15 5 (15 50 16 15 4) | 0.5 to 1.2 |
| 5 | 1,217 to 1,014 | 906 | 5,551 | 339 | 3.0 | 0.14 (0.10) | 63, 24, 33 | 37,851, 518 | 1.6, 1.5, 0.7, 1.1 | 3.6, 1.1 | 18 43 11 16 13 (14 40 16 18 13) | 4.1 to 4.7 |
| 6 | 1,160 to 1,077 | 849 | 5,640 | 416 | 14.2 | 2.34 (2.17) | 214, 51, 96 | 32,178 (closed), 80 to its salt lake | 2.1, 2.5, 0.9, 1.0 | 0.5, 0.4 | 19 47 15 9 11 (12 47 24 9 8) | 2.8 to 4.1 |
| 7 | 757 to 696 | 354 | 6,370 | 290 | 2.9 | 1.08 (0.04) | 126, 17, 46 | 25,186, 334 | 3.3, 5.9, 1.0, 1.2 | 0.0, 12.8 | 11 33 11 22 24 (9 32 12 24 23) | 10.9 to 12.5 |
| 8 | 881 to 692 | 576 | 4,904 | 298 | 0.1 | 0.06 (0.00) | 33, 0, 29 | 39,957, 615 | 3.3, 5.9, 0.7, 0.7 | 0.9, 0.2 | 12 34 11 26 18 (10 32 11 26 20) | 6.0 to 5.7 |

The rulers, the eight seeds' mean (range), beside Earth's. They are rulers, not gates: nothing was tuned to them.

| | ours | Earth, about |
|---|---|---|
| land's mean height, m | 829 (692 to 1,077); before the wear 978 | 840 (the continents) |
| land's median height, m | 614 (354 to 906); before the wear 863 | 450 |
| highest point, m | 4,900 to 6,370; before the wear 3,050 to 4,600 | |
| land draining to closed basins | 4.5 (0.1 to 14.2) | 18 |
| lakes' share of the land | 0.64 (0.06 to 2.34), most of it salt lakes on seeds 4 and 6 | 2 |
| the largest basin, km² | 20,000 to 40,000 | for land of ours (465,000 km², in five to eight pieces): Spain's Tagus about 80,000, Madagascar's Mangoky about 56,000 |
| its longest river, km | 206 to 615 (the largest basin that reaches the sea), 0.4 to 0.85 of Hack's law (1.27 A^0.6) | Tagus about 1,000, Mangoky about 560 |
| sedimentary rock at the surface | 56 (44 to 72); stage 3's rough stripping 58 | 66 |
| gneiss at the surface | 26 (11 to 44); stripping 23 | 18 to 20 |
| alluvium at the surface | 4.2 (2.9 to 5.1) | |
| land near coal, iron, copper, salt | 2.5, 4.6, 0.7, 0.9; stripping 4.0, 4.8, 0.6, 1.0 | |
| Köppen A B C D E | after 18 39 12 19 13; before 13 37 17 19 13 | 19 28 15 22 16 |
| ice today | 5.7 (1.2 to 12.5); before 4.9 | about 10 |

The worn land's mean height comes to Earth's continents' (829 m against 840), where the plates' stood 16 per cent higher. Lower land is warmer: A gains 4 points, most of it from C's tropical highlands, and B a point and a half; the young ranges, now higher, carry a little more ice. The played area holds coal and iron within 300 m on seven seeds of eight after the true wear, as after the rough stripping; seed 7's, the driest, has iron and no coal, as before. Less of the land is near coal than the rough stripping said (2.5 per cent against 4.0): the stripping bared the coal measures under every young cover, where the rivers cut through it only in their valleys.

What the played areas show (`area-03.png`, `area-08.png`): seed 3's is a wet lowland of red beds cut by a river that wanders in 45-degree steps to the coast, with a young range to the south whose flanks are combed by parallel valleys, and where the rivers cut through the cover the beds beneath show as stripes along each valley. Seed 8's is a dry plateau with few rivers, broken by a scarp to the north, and its rock is large blocks of the column's top layers with alluvium along the few valleys. Neither has a lake worth the name.

### Time and memory

Seed 1, the defaults, on the shared machine of 48 threads, by the example's own clock and the process's processor time and peak working set:

| finest grid | cells | the plates | the wear, on the clock | the wear, processor | peak memory |
|---|---|---|---|---|---|
| n 256 (2 km), the wear's 50 steps all on it | 0.39 million | 12.8 s | 3.0 s | 46 s | 266 MB |
| n 512 (1 km) | 1.57 million | 13.2 s | 8.4 s | 71 s | 401 MB |
| n 1,100 (0.46 km), the default | 7.26 million | 12.8 to 16.5 s | 12.4 to 19.9 s | 78 to 102 s | 1,166 to 1,238 MB |

The default's wear, on the eight seeds in two runs: 12.2 to 16.5 s on the clock, 77 to 119 s of processor, of which the wear at n 1,100 is 7.2 to 9.7 s; the whole planet, made and worn, 22 to 36 s on the clock and 204 to 281 s of processor, at most 1.24 GB. Most of the processor's time in a whole planet is still the plates' (about 130 to 180 s).

**Is 500 m everywhere feasible?** Yes. The whole planet made and worn at 500 m takes about half a minute on all threads of this machine and 1.2 GB at most, against the target of 3 minutes and 4 GB. There is room for many more steps on the fine grid, or for 4b's ice, before either limit.

### The same planet every time

`tests/same.rs` wears a small planet (n 48, 64 and 88) in one, five and sixteen threads and finds its fingerprint the same (`Worn::fingerprint`: the worn heights, the rock worn and laid, where each cell's water goes, its discharge, the lakes, the rock at the surface and the climate run again).

### What looks wrong (stage 4a)

- **Few closed basins and few lakes.** Closed basins drain 4.5 per cent of the land against Earth's 18, and lakes cover 0.64 per cent against Earth's 2; the two seeds with most, 4 and 6, owe it to salt lakes in dry hearts. The plates' land has hollows, most in wet country (with no wear at all, lakes are 1.7 to 1.8 per cent of the land and closed basins 0.3 to 2.4 on seeds 1 and 3), and the wear fills them with what the rivers bring or cuts them open. Earth's closed basins are tectonic and dry (rifts, ranges round high plateaus, basin and range, the wind's hollows), and most of its lakes are glacial (stage 4b).
- **Rivers run straight and short.** The longest rivers are about half as long as Hack's law gives for their basins: at 500 m a river goes from cell to cell by the steepest of eight ways, so its course is a valley's line in 45-degree steps, with no bends (meanders are stage 5's). On a long, even slope the ways run side by side, and a range's flanks are combed with parallel valleys a few km apart.
- **Young ranges stand higher than before.** The uplift keeps them sharp, and their peaks rise above the plates' (the highest points 4.9 to 6.4 km after, 3.1 to 4.6 before); the highest stand where the last era's collisions added most, and some are white with snow the year round.
- **The volcanic islands are worn low fast.** With no uplift of their own their tops fall by a half to four fifths in 16 Myr (seed 1: 911 m to 304 m on average; seed 7: 2,329 to 802); Hawaii's islands do wear that fast, but stage 3's archipelagos become low.
- **Walls between columns remain** where two neighbouring columns share no era's layer (a young cover on one, an old basement on the other): the line between them wanders now, but the rock maps still show blocks a column wide, and the river's long profile shows vertical edges under it.
- **Lakes lie on today's ice caps** (the polar south of seed 1): under ice they should be ice. Mended in stage 4b.
- **The long profile's river is the longest way, not the main stem.** On seed 1 it runs 260 km down a dry valley with almost no water and meets the main river only at its end (`profile-01.png`): the example picks the longest path from the sea, where the river a reader expects is the one with the most water. Mended in stage 4b: the profile follows the main stem.

### For stage 4b (ice and the sea's past)

- Wear by ice where the glacial maximum's ice lay: U-shaped valleys, hollows scoured below their sills, which hold most of Earth's lakes (ours are a third of Earth's 2 per cent), and the fjords of coasts in the westerlies.
- The sea 120 m lower at the glacial maximum: rivers cut down to it, and the sea since rose into their mouths (estuaries, rias, harbours). Today the wear stops at today's sea.
- Till and loess laid on the columns where the ice and the wind left them; the alluvium of 4a is laid only by rivers.
- Lakes on today's ice caps should be ice.
- Deltas: the sea's first cell takes a little load and the rest is lost; a delta built out into the sea would move the coast.
- Basins of the land's own making: ranges round high plateaus and the wind's deflation, for Earth's 18 per cent of land draining nowhere.
- The time: 4a leaves about 2.5 minutes and 2.7 GB of the target unused at 500 m.

## Stage 4b: ice and the sea's past

Built on 4 December 2026, in `src/ice.rs` (the ice's settings `Ice`, `Settings::ice`, and the sheet) and `src/wear.rs` (the phases, the carving, what the ice leaves, the sea's fall and rise, the waves). It runs inside the wear's last two grids; `ice.on = false` gives stage 4a's wear to the bit (`tests/same.rs` holds 4a's fingerprints of two small planets, taken from 4a's branch built on its own). The example `wear` with `--before` wears each planet a second time with the ice off and prints and draws the two side by side.

### The rules, and their numbers

- **The ice ages.** `ice.cycles` (4) glacial cycles over the middle grid (n 512) and the finest (n 1,100), the middle taking the odd one; in each, the first `ice.glacial_share` (0.75) of its steps are glacial and at least its last is not, so each grid ends at today's sea. At the default: two cycles of six steps on the middle grid (five glacial, one not) and two of four on the finest (three and one), glacial 16 steps of 20. On Earth the world has been glacial about four fifths of the last million years, and the short interglacials are what the sea's level of today is; the number of cycles was chosen so that each grid has at least two, since a phase that ends is what drowns the valleys and lays the moraines. A glacial phase has stage 2's colder world (`climate::glacial`: `climate.glacial_c`, 6 °C colder at the equator and 12 at the poles) run again on the land as it then stands, its runoff for the rivers; and the sea lower by `climate.glacial_sea_m` (120 m). The sea's fall is done by raising every height by it for the phase, so the routing, `drown` and the floods all see the phase's sea at 0 and the bare shelf becomes land; at the phase's end the heights go back down and `drown` floods what now lies below the sea.
- **The balance.** On the plates' grid (n 256, 2 km), from the mean ground of the fine cells in each. Each month at the ice's surface (the air's temperature lowered by the lapse rate for the height above its ground): snow below -1 °C, rain above +2, a mix between; melt of 6 mm of water for each positive degree-day, the days spread 4.5 °C about the month's mean (a smooth stand-in for the normal's integral, so a month whose mean is -3 °C still melts a little). Ice is 0.9 of water.
- **The flux.** The balance, m³ a year, summed down the ice's surface by the wear's priority flood, spread over every lower neighbour by its fall (a sheet spreads; the rivers' one way down would gather it into lines); what reaches the sea calves. Ice lies where the flux is above nothing.
- **The thickness.** Glen's law for a sheet, q = c S³ H⁵ for each metre of width, with c = 2.2e-5 m⁻³ a⁻¹ (A = 2.4e-24 Pa⁻³ s⁻¹, ice at about -10 °C, and 2A(ρg)³/5). The first build read S off the surface, H = (q / (c S³))^(1/5): on a bed as rough as 2 km cells over young ranges the surface's slope was the bed's (0.2 on average under the ice), and the ice stood 150 m thick on every knoll, never thick enough to flatten its own surface. It is now read the other way, as the slope the flux needs, S = (q / (c H⁵))^(1/3), and marched in from the ice's edge (the cells with no flux, and the sea), lowest surface first as Dijkstra's paths: each cell's surface is the lowest its neighbours' allow, a step of the slope the mean of the two thicknesses gives (found by halving), never below its bed, never more than 4 km above it, the thickness at the edge read as at least 20 m. On a flat bed this is the Vialov profile, the thickness growing as about the 3/8th power of the distance from the edge: 250 m one cell in, 600 m at 20 km, 1 km at 100 km. Four rounds a step, each half way to the new thickness and spread a little over the neighbours, and carried from step to step so ice can grow over a phase. The planet is small, so its sheets are too: the glacial sheets are 140 to 160 m thick on average on the plates' grid and 600 m at most, since no cell is more than about 40 km from an edge.
- **On the fine grid** the ice's surface is read smoothly off the plates' grid and fills the ground up to it: thick in the valleys, thin on the spurs, none on peaks that stand above it.
- **Carving** goes as the ice's sliding: 0.5 of its balance speed (its flux over its width and thickness), times the share of its base at the melting point (from the surface's mean temperature, -30 to -8 °C, or a thickness of 1 to 2.5 km; cold-based ice slides at least a twentieth), times (H_fine / H_sheet)², at most four times, so the ice in a valley's floor slides fastest and widens it into a U. 2e-5 m of rock for each metre slid (Humphrey and Raymond give 1e-4 for fast temperate glaciers; a tenth of that suited ice that is mostly cold-based); not bounded by the sea, down to 1,200 m below today's sea, and at most 1.5 km at any one place in all (the first runs carved 4 to 6 km out of a few high peaks: a trough that deepens holds thicker ice that slides faster, and nothing else stops it). The water routes over the ice's surface and leaves from its snouts; no river cuts under ice, no creep and no lake's deposit there.
- **What it leaves.** At each phase's end, till under the ground the ice covered, 30 per cent of what it carved there and at most 20 m; the other 70 per cent goes to the meltwater rivers as load, and what they drop on cells under the ice or downstream of it is outwash. A moraine ridge on the ice-free land along the phase's furthest ice, up to 30 m where the ice was fast (100 m a year or more), 0.15 of that where it crawled. Loess: in each glacial step, each cell of the plates' grid gives dust by the share of it with outwash at the surface, times 0.3 + 0.7 of its dryness (1.2 less the glacial air's aridity index, 0 to 1); the dust is carried downwind on the glacial year's mean wind, falling by e every 30 km of true ground, and laid at 20 m a Myr for a source wholly outwash, on dry ice-free land.
- **Four new rocks** in `rock.rs`, each with its row to the core's seven: till (vale: clay soils), moraine and outwash (band: gravel), loess (alluvium: the best soil). Erodibility against sandstone's 1: till 1.5, moraine 2, outwash 2.5, loess 3. The loose cover keeps its top rock, how thick, and the rock under it (`Level::kind`, `top`, `below`), so the geological map shows the till under a later loess.
- **The sea's rise.** At a glacial phase's end, the ground the sea drowns that was land when the phase began and lies less than 40 m below the sea (`ice.fill_m`) is filled back to a metre above it by the mud of the estuaries and marshes; the deeper drowned valleys, and anything the ice lay on, stay the sea's. Without this, a coastal plain worn for three phases toward a sea 120 m lower drowned whole, not along its valleys: seed 1 lost 6 per cent of its land, 26,800 km², to the sea.
- **The waves.** In every step of the two grids, each coastal cell free of ice (with the sea on one of its four sides) is lowered by the share of its width that a cliff retreats in the step, 1 km a Myr in rock of erodibility 1 (`ice.wave_km`), to 2 m below the sea at most; what they take is lost offshore. Shale and alluvium go back twice as fast, granite and quartzite at two fifths, so soft rock is cut into bays and hard rock stands out as headlands. A stack of one cell with the sea on six of its eight sides is taken, and an inlet of one cell with land on six of its eight sides, shallower than 10 m and not carved by the ice, is closed by the sand the waves drift along the shore: the coast at 500 m is drawn by its bays and drowned valleys, not by single cells.
- **Today's ice** is the same sheet from today's climate, run again on the worn land, starting from the last phase's ice. On the fine grid it fills the hollows of its own surface (to a metre above their spill), and a hollow that holds any ice is filled by it whole; a lake the routing still finds against the ice is filled too and the water is routed again. So no lake lies on today's ice, and its meltwater leaves from its snouts.

Cirques are not built as such: the ice is worked out on 2 km cells, and a cirque is a hollow of one fine cell or two at a valley's head. Some appear where the thickest ice of a head carved below its lip, as small lakes high in the ranges.

### What each cell keeps

On the finest grid, beside 4a's (`Worn`): today's ice, m (`ice_m`, `Worn::ice`, `is_ice`); the rock the ice carved in all, m (`carved_m`); whether ice ever lay on it (`ever_ice`); the last glacial phase's ice, m, and its sea (`glacial_ice_m`, `glacial_sea`); the loose cover's top rock, its thickness and the rock under it (`cover_rock`, `cover_top_m`, `cover_below`); and whether the glacial ice reached the sea and how many glacial phases there were. About 15 bytes a cell more, 110 MB at 500 m. With the ice off these are empty.

### Water lines up

Stage 4a's rules (`Worn::faults`) hold on seeds 1 to 8 at the defaults with the ice: none is broken, and none on any end of the ice's knobs. No cell of today's ice holds a lake on any seed (seed 1 had 190 cells of lake on its south polar cap at the first try, by lakes walled in by the ice's own tongues).

### Numbers

`cargo run --profile work -p isostate-globe --example wear -- --seeds 1-8 --before --out DIR`, the defaults, 4 December 2026; "before" is the same planet worn with the ice off (stage 4a). Shares are of the land, per cent. A lake "in a scoured hollow" is one most of whose cells the ice carved more than 10 m; a fjord is a group of at least three sea cells the ice carved more than 10 m; a drowned valley is a group of sea cells that were land before. The coast's crinkle is its length traced along the cells' edges at 500 m over its length traced at 2 km (the same land read on the plates' grid).

| seed | lakes, before to after | in scoured hollows (lakes) | fjords (km²) | ice today, at the last glacial maximum, ever | carved where over 1 m: median, p90 m | till, moraine, outwash, loess at the surface | land km², before to after | drowned valleys (km²) | coast at 500 m km, before to after | crinkle, before to after |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0.16 to 0.20 | 0.12 (200) | 47 (2,340) | 2.9, 9.2, 11.9 | 14, 350 | 0.61, 0.86, 0.02, 0.28 | 464,485 to 448,984 | 1,682 (13,672) | 12,850 to 28,417 | 1.025 to 1.383 |
| 2 | 0.09 to 0.77 | 0.60 (269) | 84 (5,902) | 1.4, 8.9, 10.0 | 21, 211 | 1.12, 0.42, 0.03, 0.78 | 465,425 to 447,706 | 1,469 (14,869) | 13,783 to 30,019 | 1.042 to 1.421 |
| 3 | 0.13 to 0.15 | 0.07 (196) | 23 (1,824) | 1.6, 4.7, 5.5 | 13, 239 | 0.51, 0.24, 0.00, 0.10 | 471,495 to 454,118 | 1,554 (15,711) | 13,622 to 29,786 | 1.027 to 1.358 |
| 4 | 1.11 to 0.44 | 0.08 (146) | 21 (1,371) | 0.0, 2.2, 3.3 | 44, 510 | 0.46, 0.23, 0.00, 0.05 | 471,298 to 453,852 | 1,930 (16,185) | 16,176 to 32,366 | 1.036 to 1.383 |
| 5 | 0.14 to 0.32 | 0.21 (340) | 86 (3,530) | 2.0, 7.9, 10.5 | 26, 446 | 0.94, 0.34, 0.01, 0.09 | 468,292 to 448,391 | 1,335 (16,599) | 13,030 to 30,202 | 1.028 to 1.410 |
| 6 | 2.34 to 0.66 | 0.19 (345) | 63 (1,381) | 1.4, 4.4, 6.3 | 33, 572 | 0.73, 0.44, 0.01, 0.39 | 472,254 to 458,021 | 1,625 (12,772) | 13,371 to 26,879 | 1.031 to 1.353 |
| 7 | 1.08 to 0.25 | 0.11 (234) | 28 (5,652) | 2.8, 10.1, 12.5 | 9, 178 | 0.95, 0.67, 0.02, 0.40 | 475,557 to 460,130 | 1,784 (12,838) | 15,166 to 28,151 | 1.041 to 1.366 |
| 8 | 0.06 to 0.20 | 0.15 (219) | 54 (6,379) | 1.9, 12.8, 14.7 | 11, 162 | 1.28, 0.43, 0.01, 0.13 | 473,349 to 453,599 | 1,631 (14,307) | 14,811 to 30,668 | 1.033 to 1.389 |

Every seed's glacial ice reached the sea, and every seed has fjords (21 to 86) and lakes in scoured hollows (146 to 345). The played area holds coal and iron within 300 m on all eight seeds (seven of eight in 4a). Seed 7's is the thin case: some of its land is near coal, but under 0.05 per cent of it, where 4a's had none.

The rulers, beside Earth's. They are rulers, not gates.

| | ours, the eight seeds | Earth, about |
|---|---|---|
| lakes' share of the land | 0.37 (0.15 to 0.77); 0.64 with no ice | 2 |
| of it in hollows the ice scoured | 0.19 (0.07 to 0.60), 146 to 345 lakes a seed | most of Earth's lakes |
| land under ice at the glacial maximum, today | 7.5 (2.2 to 12.8), 1.8 (0 to 2.9) | 25 to 30, 10 |
| loess at the surface | 0.28 (0.05 to 0.78) | about 10 |
| the coast's crinkle, 500 m against 2 km | 1.35 to 1.42; 1.03 to 1.04 with no ice | 1.41 for a coast of fractal dimension 1.25 (Britain's west coast) |
| land the sea took | 3.0 to 4.2 per cent | |

**Lake share before and after,** and where the ice was: on the five seeds whose dry hearts held few salt lakes the lakes rose (seed 2 from 0.09 to 0.77 per cent, most of it in its glaciated north); on seeds 4, 6 and 7 they fell, from 1.1, 2.3 and 1.1 per cent to 0.4, 0.7 and 0.25. Those were salt lakes in closed basins, and the glacial phases breached them: each glacial phase runs its climate again on the worn land, which is wetter in those basins than the plates' climate the interglacials and stage 4a use, so the basins fill, spill and cut their outlets. On seed 6 at n 512: no cycles, 2.60 per cent lakes and 16 per cent of the land closed; the cycles with neither cold nor a sea's fall, 0.53 and 8.1; the default, 0.67 and 7.0. It is the climate run again, not the ice.

What the played areas show (`area-03.png`, `area-08.png`): seed 3's is the wet lowland of 4a, its main river now ending in a drowned estuary; to the south-west a range with a small cap of ice today and a scatter of lakes in the hollows it scoured, and a lake held in the south-eastern range. Seed 8's is the dry plateau with its scarp; its southern coast is now cut by a row of drowned valleys, and the river to the west ends in an estuary.

### Time and memory

Seed by seed, by the example's clock, the wear with the ice against the same planet worn again with the ice off in the same run: on seeds 5, 7 and 8, when the shared machine was quiet, 31.6 s against 15.4, 31.6 against 15.1, and 30.2 against 13.6, so the stage adds 16 to 17 s; seed 1, 43.2 against 19.6 (24 s). Seeds 2, 3, 4 and 6 ran while other work stalled the machine (seed 4's plates took 302 s, against 10 to 16 on the quiet seeds); seeds 4 and 6 timed again on their own, 29.9 against 17.5 and 32.8 against 15.8. So the stage adds 12 to 24 s to a planet at the defaults, against the brief's 30. Of the added time, the ice itself (the sheet, the march, the carving, the loess) is 9 to 13 s; the rest is the climate run again at each glacial phase (four runs of about a second) and the routing over the ice's surface. In processor time, the wear of seed 1 at the defaults took 236 s, and with no cycles 132 s. The peak memory of a whole planet is 1.58 GB (4a's 1.24): the ice's sheet, the loose cover's three fields and the phase's three.

### Knobs

Three new knobs (the table under "Knobs for players"): the ice ages' depth, the sea's fall and the number of cycles. The ice ages' depth was once dropped as invisible (it moved only the ice that lingers); with 4b it carves the land in every glacial phase.

`--knob-ends --only ice_ages,sea_fall,ice_cycles` on seeds 1 and 3 at the default grids: none panicked, none made a field that was not a number or broke a rule of the water, and no wear took more than 1.5 times the default's on the clock or 2 times in processor time (eight cycles on seed 3: 1.10 by the clock, 1.38 in processor time when timed alone; a first run of no cycles read 9.2 times by the clock and 0.77 in processor time, a stall of the machine, and took 0.78 timed again). `knobs-ice.png` (`--knob-sheet-ice`) draws the three at low, default and high, 160 km about seed 1's largest fjord: with no ice ages or no cycles the coast is 4a's, smooth and unbroken, and the valley holds no lake; at the default a fjord coast and a row of long lakes in the troughs behind it; with the ice ages at 15 the ice over this coast is thick and cold-based and slides little, so the coast keeps more of its line and the lakes move inland (the land's lakes 0.54 and 0.52 per cent on seeds 1 and 3); with no sea's fall the fjords stay but the drowned river mouths go, and at 300 m the troughs drown deeper and further.

### What looks wrong (stage 4b)

- **The sheets are thin and small.** On a planet of 350 km no ice lies more than about 40 km from its edge, so by Glen's law its sheets are 150 m thick on average and 600 m at most, and the glacial maximum covers 2 to 13 per cent of the land against Earth's quarter. The ice carves valleys and coasts rather than burying a continent; the ice-ages knob at 15 °C brings sheets to the middle latitudes.
- **The drowned coasts are ragged at the scale of a cell.** Between the true rias and estuaries (`ria-01.png`, `ria-02.png`) the shore is a fringe of half-drowned cells and small bays, where the plain worn toward the lower sea came back only in part; the one-cell stacks and inlets are gone, but a coast of two or three cells' bays remains. The crinkle (1.35 to 1.42) is Earth's, but some of it is this fringe, and the 2 km tracing lengthened too (by 40 to 70 per cent).
- **Too few lakes and too little loess.** Lakes are 0.37 per cent of the land against Earth's 2, and loess 0.28 against about 10: the scoured hollows are one to a few cells, the outwash at the surface is a few hundredths of a per cent (the rivers carry most of what the ice gives them on to the sea), and the dust has little to blow. The dry basins' salt lakes are breached by the glacial phases' wetter climate (above).
- **Ice edges are blocky.** The ice is worked out on 2 km cells and read onto 500 m ones, so today's caps and the glacial ice have stepped edges and stray cells of ice beyond them (`range` pictures of seed 1's polar coast; `glacial-01.png`), and a band of bare ground lies between the polar ice and the coast's ice on seed 1's southern continent at the glacial maximum.
- **The fjords are wide** (5 to 10 km), since the ice that carves them is read off 2 km cells: real fjords are 1 to 5 km wide. There are no cirques as such, only small lakes high at the heads of carved valleys (`range-01.png`).
- **The comb of parallel valleys** (4a's) was not tried: a drainage that picks among the downhill neighbours would change the routing 4a shares, move its fingerprints and risk the water's lining up. After the ice ages it shows more on some lowland slopes, as dotted diagonal lines (`range-01.png`, the south-west).

### The same planet every time

`tests/same.rs` wears a small planet (n 48, 64 and 88, two cycles on the middle grid and two on the finest) in one, five and sixteen threads and finds its fingerprint the same; with the ice on, the fingerprint also eats today's ice, what the ice carved, where it ever lay, the last glacial phase's ice and sea and the loose cover's rocks. The march of the ice's thickness is a serial Dijkstra with its ties broken by the cell's number, and every parallel loop works each cell out from the state before it. `no_ice_is_stage_4a` checks that the ice off gives 4a's fingerprints of seeds 2 and 6 to the bit.

## Stage 4c: rivers that wander, ice read at 500 m, one climate through the wear

Built on 4 December 2026, in `src/wear.rs`, with four settings (`Wear::wander`, `Ice::fine`, `Ice::channel`, `Ice::one_climate`) and a fifth for a mend of the coast (`Ice::wave_base_m`). Four of stage 4b's faults were taken up: the comb of parallel valleys, the blocky edges of the ice and its wide fjords, the interglacials run on the plates' climate, and the ragged fringe of the drowned coasts. With all four off (`wander` 0, `fine` and `one_climate` false, `wave_base_m` 0) the wear is stage 4b's to the bit (a test). The example `wear` takes `--before-set name=value,...` to wear each planet again with any settings and print and draw the two side by side.

### The rules, and their numbers

- **Rivers that wander** (`wear.wander`, 1). The priority flood gave each cell the steepest of its lower neighbours already reached as its way down; on cells of a square grid that is one of eight directions, and on a long even slope every cell takes the same one, so the streams ran side by side in rows (the comb) and along the grid's diagonals. Now each cell draws its way among those lower neighbours, each weighted by its slope over the steepest's to the power 1 / `wander`, by a hash of the cell and a seed (stream 11 of the planet's seed, and the grid's size, so each grid draws its own and keeps them through its steps). At 1 the weights are the slopes, the random eight directions of Fairfield and Leymarie (1991); at 0 the steepest, as before. A cell still has one way down, to a neighbour reached before it with a lower filled surface, so the water lines up as before. The floods used only for their filled surface (the roughening, the refining, the ice's sheet, today's ice) keep the steepest way.
- **The ice read at 500 m** (`ice.fine`, on). The balance, the flux and the sheet are still worked out on the plates' grid (2 km). On each finer grid the sheet's surface is read smoothly, and a cell of the sheet with no ice gives as its surface the lowest fine ground in it and its eight neighbours, a metre lower; so the ice thins to its edge over the fine ground, on down the valleys and short of the spurs, and no fine cell is iced from bare sheet cells. A fine cell's ice is that surface less its ground, where any of the four sheet cells it is read from holds ice. Its sliding is its sheet cell's flux shared among the fine cells by their thickness to the power `ice.channel` (3), smoothed once over the iced neighbours, and divided so that the flux through each sheet cell is kept: on a flat bed the sheet's own speed, in a valley the floor fastest. Stage 4b gated the ice by the sheet's thickness read smoothly and slid it at the sheet's speed times (H_fine / H_sheet)², at most four times, which did not keep the flux.
- **One climate through the wear** (`ice.one_climate`, on). Each glacial phase already ran its colder climate on the land as it then stood; now each interglacial phase does the same with today's climate (and so does each iced grid that starts in no glacial phase), its runoff and evaporation for the rivers and lakes and its air for the ice's balance. Stage 4b's interglacials used the plates' climate, run on the land before the wear.
- **The waves break on a shallow foreshore** (`ice.wave_base_m`, 10 m). Stage 4b's waves cut every coastal cell at the full rate whatever lay before it; the mud the sea's rise had laid back to a metre above the sea (alluvium, cut 2.5 times as fast as sandstone) went in a step, so the refilled plains were eaten back into bays of two and three cells. On Earth the waves spend themselves on a shallow foreshore, and a cliff behind a wide platform or a mud flat retreats slowly. The cut is now taken in proportion to the depth of the deepest sea on the cell's four sides, all of it at 10 m or deeper: a coast facing deep water is cut as before.

Cirques are still not built: the cycles are worked out on 1 km cells for most of their time (below), and a cirque is a hollow of a cell or two.

### Water lines up

Stage 4a's rules (`Worn::faults`) hold on seeds 1 to 8 at the defaults, and at both ends of the new knob on seeds 1 and 3; no lake lies on today's ice.

### Numbers

`cargo run --profile work -p isostate-globe --example wear -- --seeds 1-8 --before-set wear.wander=0,ice.fine=false,ice.one_climate=false,ice.wave_base_m=0 --out DIR`, the defaults, 4 December 2026; "before" is stage 4b. Shares are of the land, per cent. "On the grid" is the share of the river cells (at least 2 m³/s, `Wear::river_q`) whose course eight cells on down, on the same face, runs at exactly 0, 45 or 90 degrees on the grid's face: a comb of straight rows is all of it, and a course that bends or runs at another angle counts only when its end happens to fall on one of the eight lines (more often for short, crooked courses, so the share never goes to nothing). A fjord's width is twice its area over its edges with the land (each edge a cell's width, times π/4 for the grid's steps), its median over the fjords counted one by one and its mean by area.

| seed | on the grid | lakes | in scoured hollows | closed basins | fjords (km²) | fjords' width: median, by area, p90 km | crinkle | land km² | loess | ice today, glacial max, ever |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 25.1 to 14.7 | 0.20 to 0.17 | 0.07 | 1.2 to 1.4 | 58 (1,957) | 1.4 to 1.5, 7.0 to 7.2, 3.8 | 1.383 to 1.340 | 448,984 to 450,965 | 0.34 | 2.6, 8.7, 10.8 |
| 2 | 25.8 to 14.9 | 0.77 to 0.65 | 0.53 | 0.5 to 0.5 | 108 (5,426) | 1.6 to 1.6, 9.6 to 6.7, 4.5 | 1.421 to 1.392 | 447,706 to 450,472 | 0.59 | 1.4, 8.5, 9.3 |
| 3 | 25.0 to 15.2 | 0.15 to 0.09 | 0.04 | 0.6 to 0.5 | 44 (1,856) | 1.6 to 1.4, 5.8 to 6.2, 3.7 | 1.358 to 1.344 | 454,118 to 456,238 | 0.14 | 1.5, 4.6, 5.1 |
| 4 | 27.6 to 15.1 | 0.44 to 0.40 | 0.04 | 5.2 to 4.9 | 39 (1,428) | 1.8 to 2.3, 5.8 to 7.2, 9.4 | 1.383 to 1.335 | 453,852 to 456,139 | 0.07 | 0.0, 2.1, 2.8 |
| 5 | 25.8 to 14.7 | 0.32 to 0.25 | 0.10 | 2.1 to 1.5 | 131 (3,403) | 1.5 to 1.5, 5.7 to 6.7, 3.1 | 1.410 to 1.384 | 448,391 to 450,606 | 0.12 | 1.9, 7.9, 9.7 |
| 6 | 28.1 to 15.2 | 0.66 to 2.31 | 0.06 | 6.9 to 5.2 | 101 (1,625) | 1.4 to 1.6, 4.0 to 3.8, 3.1 | 1.353 to 1.318 | 458,021 to 459,874 | 0.39 | 1.2, 4.0, 5.2 |
| 7 | 24.3 to 15.4 | 0.25 to 0.53 | 0.15 | 2.7 to 3.0 | 38 (4,788) | 2.4 to 2.3, 8.9 to 9.8, 8.7 | 1.366 to 1.319 | 460,130 to 462,613 | 0.46 | 2.5, 9.2, 11.1 |
| 8 | 24.0 to 15.5 | 0.20 to 0.27 | 0.23 | 0.2 to 0.3 | 57 (5,880) | 1.7 to 1.8, 6.2 to 6.8, 6.3 | 1.389 to 1.329 | 453,599 to 456,230 | 0.17 | 1.9, 12.7, 14.4 |

Every seed's glacial ice reached the sea and every seed has fjords (38 to 131). The played area holds coal and iron within 300 m on seven seeds of eight; seed 7's has no coal, as in 4b once its area was read again on 4b's land (4b's table said under 0.05 per cent).

The rulers, beside Earth's. They are rulers, not gates, and no rule was added to come nearer them.

| | 4b | 4c | Earth, about |
|---|---|---|---|
| river length on the grid's eight directions | 25.7 (24.0 to 28.1) | 15.1 (14.7 to 15.5) | |
| lakes' share of the land | 0.37 (0.15 to 0.77) | 0.58 (0.09 to 2.31) | 2 |
| of it in hollows the ice scoured | 0.19 | 0.15 (0.04 to 0.53) | most of Earth's lakes |
| land draining to closed basins | 2.4 (0.2 to 6.9) | 2.2 (0.3 to 5.2) | 18 |
| fjords' width, one by one: median; by area | 1.4 to 2.4; 4.0 to 9.6 | 1.4 to 2.3; 3.8 to 9.8 | 1 to 5 |
| loess at the surface | 0.28 | 0.29 (0.07 to 0.59) | about 10 |
| the coast's crinkle, 500 m against 2 km | 1.35 to 1.42 | 1.32 to 1.39 | 1.41 for a coast of fractal dimension 1.25 |
| land the sea took from stage 4a's | 3.0 to 4.2 | 2.6 to 3.8 | |

**The wander.** On every seed the share of river length on the grid's eight directions falls from a quarter to a seventh, and in the pictures the comb on the ranges' flanks and the dotted diagonal lines on the lowland slopes are gone (`flank-03.png`, `river-03.png`, `range-01.png`); the rivers branch as trees and bend. What is left of the 15 per cent is short straight reaches, a stream going down the one steep way a gorge allows. A wandering way is less steep than the steepest, so the land wears a little less: seed 1's mean height 735 m to 766 with the wander alone, the rock worn 357 m to 327.

**The fine ice** does what it is for at the ice's edge: the caps and the glacial ice end along the valleys and spurs, with no stray cells beyond (`icecap-01.png`), and the troughs come out deeper and sharper (seed 1 alone: `iso-fine`). It did not narrow the fjords. Counted one by one, they were already 1.4 to 2.4 km wide at the median in 4b, Earth's 1 to 5; it is their width by area that is 4 to 10 km, and that is the largest few, broad drowned lowlands the ice lobes scoured by a few tens of metres: 22 to 41 per cent of the fjords' water is shallower than 40 m. And of the glacial time, 2.5 Myr is on the middle grid (1 km cells) and only 0.75 on the finest, so most carving is done on cells twice as wide; a trough there is two cells, 2 km, before it is read up to 500 m. Moving the cycles onto the finest grid would change the wear's schedule and its cost, and was not tried. The fine reading also left fewer lakes in scoured hollows (seed 1 0.17 per cent with the wander alone, 0.07 with it): the 4b ice slid four times the sheet's speed in any thick fine cell and dug many small hollows; the flux kept, it digs fewer.

**One climate.** The lakes rise on seeds 6, 7 and 8 and fall on the rest. Seed 6 holds a large fresh lake in its once-closed heart (2.31 per cent of its land in lakes, against 0.66): today's climate run on the worn land is wetter there than the plates' climate run on the land before the wear, as stage 4b found the glacial phases' climate to be. Closed basins fell a little on most seeds, 2.4 to 2.2 per cent on average, Earth's being 18. What would make more, not built: ranges that rise round a plateau faster than its dry rivers can cut out (the Altiplano, Tibet, the Great Basin; our ranges rise only where the last era added crust, `wear.uplift`, and a dry river here cuts its outlet in a few steps); and the wind lowering the floors of dry basins (deflation: the Qattara Depression, the playas of the Great Basin), which would deepen a closed hollow as its dust goes to the loess. Both are causes; neither is a rule to close basins.

**The foreshore.** On seed 2 alone (`iso-waves`): land 449,051 km² to 450,472, the crinkle 1.412 to 1.392, fjords 87 to 100; the coast between the rias stands further out, with fewer notches (`ria-02.png`). With all four mends the land the sea took from stage 4a is 2.6 to 3.8 per cent, against 3.0 to 4.2, and the crinkle 1.32 to 1.39, a little below 4b's.

What the played areas show (`area-03.png`, `area-08.png`): seed 3's is the wet lowland, its rivers now dendritic, branching in every direction instead of running in rows, and the range to the south-west holds a small cap of ice and lakes in its scoured hollows. Seed 8's is the dry plateau with its scarps; its streams wander down the scarps rather than in parallel grooves, and the southern coast is cut by drowned valleys.

### Time and memory

Seed by seed, by the example's clock, the wear at 4c against the same planet worn again at 4b in the same run, when the shared machine was quiet (its plates made in 12 to 16 s): seed 1 44.9 s against 40.2, seed 2 48.4 against 38.8, seed 3 35.5 against 30.5, seed 4 41.9 against 36.9, seed 7 37.3 against 33.3, seed 8 42.2 against 36.1. So the stage adds 4 to 10 s to a planet at the defaults on all threads, against the brief's 15. Runs while other work stalled the machine read from 20 s more to 30 s less, and were timed again (seeds 3 and 7) or set aside (seed 5, whose plates took 89 s). In processor time it is dearer: 288 to 352 s for the wear against 221 to 247, 65 to 105 s more, most of it the climate run again at each interglacial (four runs of about a second by the clock, each on every thread; seed 1 with the one climate alone, 117 s more in processor time) and the fine ice's reading in each glacial step. The wander costs next to nothing: a hash and a few multiplications for each cell's way. The peak memory of a whole planet is 1.65 GB (4b's 1.58).

### The knob

"Wandering rivers" (`wear.wander`, 0 to 4, default 1). `--knob-ends --only wander` on seeds 1 and 3: nothing wrong at either end, and no wear above 1.11 times the default's by the clock or 1.07 in processor time. Seed 1 at 0: lakes 0.11 per cent, mean 730 m; at 4: lakes 0.18 per cent, mean 782 m, the rock worn 301 m against 352. `knobs-wander.png` (`--knob-sheet-wander`) draws 100 km about seed 1's played area's highest ice-free point at 0, 1 and 4: at 0 the comb of straight parallel valleys, at 1 branching rivers, at 4 fewer and more crooked ones. The other three settings were not made knobs: the fine reading and the one climate are on/off mends a player would not choose against, and the foreshore's depth moves the coast too little to see.

### What looks wrong (stage 4c)

- **The fjords' width by area is still 4 to 10 km,** from a few broad, shallow drowned lowlands, and most carving is on 1 km cells (above). Counted one by one they are Earth's.
- **Fewer lakes in scoured hollows** than 4b: 0.15 per cent of the land on average, against 0.19; the fine reading's ice digs fewer small hollows. Lakes overall are 0.58 per cent, against Earth's 2, and closed basins 2.2 against 18.
- **Dotted lines on some plateaus** (`range-03.png` to the north, `ria-02.png` at the top): rows of moraine laid along a phase's straight margin, cut by streams. The wander did not make them and does not take them away.
- **Small diamonds of today's ice on hilltops,** where a single iced cell of the sheet is read smoothly over the four around it.
- **One climate costs time:** about a second a run by the clock, but four runs and the routing again, and over a hundred seconds of processor time on seed 1.
- **Seed 7's played area has no coal within 300 m** (nor had 4b's).

### The same planet every time

`tests/same.rs`: `the_same_wear_whatever_the_threads` wears a small planet at the defaults, so with the four mends, in one, five and sixteen threads and finds its fingerprint the same; the wander's draws hang on the cell and the seed alone, and the fine ice's sums per sheet cell are taken in the cells' order. `no_ice_is_stage_4a` now sets the wander to 0 too. `stage_4c_off_is_stage_4b` checks that the four mends off give 4b's fingerprints of seeds 2 and 6 to the bit (taken from 4b's branch built on its own), and that each mend alone moves the planet.

## Deep time A: the land's shape from its history

Built on 4 December 2026, in `src/deep.rs` (the settings `Deep`, `Settings::deep`, and `Spread`, a blur folded into one pass), `src/plates.rs` (each era's wear, `deep_stretch`) and `src/wear.rs` (`deep_wear`, `fill_pits`, and what deep time changes in the 500 m wear). Her question of 4 December was what would change if the land were worn through a few cycles of plates and ice and plates again. A study the same day (its notes in the night's report folder, `globe-deep-study`) answered: rivers that wear every era of the plates give the land Earth's spread of heights, old worn ranges beside sharp young ones, and more lakes; over 500 Myr they also strip every continent to its shields and leave almost no coal, since four things that keep Earth's cover are missing (a sea that keeps its water, platform seas, forelands that sink beside ranges, and cover that wears faster than basement). So it is built in two parts: **A**, this one, the land's shape from its history, with the rock still stage 3's; **B**, later, the rock from its history. Deep time is on by default; `deep.on` false gives stage 4c's planet to the bit (a test). The example `deep` makes each planet with deep time and without, prints and draws both (its head lists what; `--worn` wears both at 500 m).

### The rules, and their numbers

- **The plates keep no height,** so the wear is kept in two things they carry. Rock worn off a column of floating crust thins it by as much, and rock laid on it thickens it, so the plates' own rule lowers the ground by 150 m for each km taken; and the worn surface's departure from the height the plates' rule gives is kept as `relief`, carried from cell to cell with the crust as its thickness is.
- **Each era's wear.** At each era's end the land as the plates leave it, with its carried relief, is worn on the plates' grid (n 256, 2 km) for the era's 50 Myr in 10 steps (`deep.steps`), by stage 4a's stream power (K 2,000 m a Myr, and stage 4c's wander), in the climate run on that land at the era's warmth (n 64). Erodibility is `deep.soft` (1, sandstone's), 0.6 on crust over 45 km (a belt's hard core). The first era's land gets stage 4a's roughening first. Thickened land no longer settles back by the plates' rule (`relax_myr`): the wear does it.
- **One climate an era** (`deep.one_climate`, on). The climate run for the era's wear is also the one written into the era's past, from which stage 3 lays its rock; only the last era's past takes today's climate on today's finer grid. The wear is laid on in one lump at the era's end, so a climate on the land before it is no less true than one on the land after it, and this takes nine of ten climate runs off deep time's cost.
- **The shelf.** What the rivers bring to the sea is spread over 30 km of sea about each mouth (`deep.shelf_km`) and laid up to 20 m below the sea (`deep.shelf_top_m`), never more than came; what the shelf has no room for is lost to the deep.
- **The rebound, on its own side of the coast.** After each step the land rises by 0.85 of the rock taken off it (`deep.rebound`), the mean over the land within 40 km (`deep.flex_km`), and the sea floor sinks by 0.85 of what was laid on it, the mean over the sea within 80 km (`deep.flex_sea_km`): the margin's crust is older, colder and stiffer. The study coupled the two at first, and on a planet this small, where every continent lies within a flexure's reach of its coast, the shelf's load pulled the land down as fast as the wear let it rise (today's median land 226 m against Earth's 450).
- **The blurs folded** (`deep::Spread`). The rebound and the shelf are means over a width, masked to the land or the sea. Each is worked out once a planet: a coarse grid of that width, each fine cell's coarse cell from its column and row, and each step's masked mean taken on the coarse grid and read back once, bilinearly from its own face. The prototype's blur found every cell's coarse cell afresh, on one thread, six times a step, and cost more than the routing. A test holds the spread within 3 per cent of a field's range of the plates' blur.
- **The carrying's pits** (`deep.pit_m`, 50 m). The plates carry the relief from cell to cell by the nearest cell, which breaks valleys into chains of pits (closed hollows deeper than a metre on 7 to 10 per cent of the land before each era's wear, on seed 1). Before each era's wear a priority flood raises each land cell toward its hollow's spill by at most 50 m, and the fill goes into the relief, so that the wear spends its steps on the land and not on mending the carrying.
- **The last 16 Myr are worn once.** The last era's wear stops short of today by the 500 m wear's years (`deep.leave_fine`): 34 Myr at the defaults. The study wore the last 16 Myr twice, once in deep time and again at 500 m.
- **The 500 m wear on a worn surface.** With deep time on, stage 4a's uplift of the young ranges is off: it stood in for what deep time now does (ranges held up by their rebound), and on top of it the young ranges rose to 8.4 km. The active rifts still sink by 4a's rule. The 500 m wear now rebounds as deep time does, on the land, over 40 km, after every step of every grid (`deep.fine_rebound`). That was the cause of the study's sunken land, not K or the steps: deep time's land wears 11 to 18 m a Myr and sinks only 2 to 3, since 85 per cent comes back, while the 500 m wear without a rebound lowered the land by all it wore, some 250 m in 16 Myr, and took the median from 480 m to 203–252. So the fine wear keeps stage 4a's K and steps.
- **The broad shape handed on** (`deep.hand_km`, 6 km). The valleys deep time wears on 2 km cells are a cell or two wide, and read smoothly at 500 m they made the uplands a field of rounded knobs 4 to 8 km across, which the 500 m wear's 16 Myr followed rather than cut anew (`deep-knobs-03.png`). Stage 4a's roughening off made no difference. So the 500 m wear starts from the worn land's mean over 6 km, three cells of the plates' grid, roughened as without deep time, and cuts its own valleys. What deep time leaves is the land's broad shape: its spread of heights, its worn old ranges, its plains and shelves.
- **The rock is stage 3's.** Its rules for each rock's kind and thickness are read from the past as before, now with deep time's heights in the record, and the 500 m wear bares it as before. The study's rock laid from the wear's own record (`rock::lay_deep`, `columns_deep`) is kept behind `deep.rock`, off, for part B; so is its sea that keeps its water (`deep.water`).
- **How long, a knob.** `deep.time` (1) scales every era's years of wear; thickened land settles by the plates' rule for the share of the era its wear does not last.

### What each cell keeps

The crust carries `relief` (m, the worn surface less the plates' height) and two running sums, rock worn and laid this era (m); at each era's end the two go into the cell's past as two numbers (`Planet::deep`, m, one pair an era), for part B, and the sums start again. `Planet::deep_log` keeps each era's books (below), `Planet::deep_before` each era's land before its wear on the film's grid. Today's heights (`Planet::height_m`) are the worn ones.

### The books

Each era, what the rivers wore off the land equals what was laid on land, on the shelf, lost to the deep and blown off dry basins as dust, to within 0.4 to 0.7 per cent (a test holds 1 per cent on two seeds). On seed 1, of 430,000 to 650,000 km³ worn an era: 210,000 to 260,000 on the shelf, 130,000 to 330,000 to the deep, 33,000 to 63,000 dust, next to nothing left on land. The dust is a fault: stage 4a's rule drops what a full lake would pass on, and a lake that fills in a 5 Myr step passes nothing.

### Numbers

`cargo run --profile work -p isostate-globe --example deep -- --seeds 1-8 --worn --eras 2,5,8,10 --out DIR`, the defaults, 4 December 2026; "without" is stage 4c. The land's heights are today's, worn at 500 m; shares are of the land, per cent; "both" is whether the played area holds coal and iron within 300 m of the surface.

| seed | mean m | median m | lakes | closed basins | sedimentary at the surface | gneiss | near coal | near iron | played area: both |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 761 to 736 | 452 to 516 | 0.17 to 0.32 | 1.4 to 1.3 | 69.1 to 73.2 | 12.4 to 7.2 | 2.0 to 3.8 | 2.5 to 2.0 | yes, yes |
| 2 | 831 to 644 | 654 to 435 | 0.65 to 0.68 | 0.5 to 0.5 | 55.3 to 66.2 | 29.2 to 18.8 | 0.7 to 2.9 | 4.5 to 4.4 | yes, yes |
| 3 | 858 to 684 | 612 to 461 | 0.09 to 0.09 | 0.5 to 0.4 | 48.6 to 67.2 | 28.5 to 14.0 | 3.8 to 4.8 | 4.7 to 3.1 | yes, yes |
| 4 | 819 to 770 | 653 to 543 | 0.40 to 0.09 | 4.9 to 2.3 | 55.2 to 63.8 | 29.6 to 20.0 | 2.6 to 3.9 | 9.2 to 7.4 | yes, yes |
| 5 | 1,063 to 685 | 953 to 510 | 0.25 to 0.25 | 1.5 to 6.1 | 44.4 to 62.3 | 43.0 to 26.7 | 1.4 to 3.0 | 1.4 to 2.2 | yes, yes |
| 6 | 1,105 to 800 | 867 to 573 | 2.31 to 0.45 | 5.2 to 2.9 | 51.2 to 66.9 | 19.9 to 9.7 | 2.0 to 3.8 | 2.5 to 2.4 | yes, yes |
| 7 | 728 to 656 | 387 to 426 | 0.53 to 2.20 | 3.0 to 8.1 | 73.1 to 75.1 | 10.7 to 9.3 | 3.2 to 3.3 | 5.9 to 5.7 | no coal, yes |
| 8 | 727 to 521 | 617 to 338 | 0.27 to 0.57 | 0.3 to 3.5 | 56.2 to 70.6 | 30.9 to 17.4 | 3.2 to 4.3 | 5.9 to 5.3 | yes, yes |

The rulers, beside Earth's. They are rulers, not gates, and no rule was added to come nearer them.

| | 4c | deep time A | Earth, about |
|---|---|---|---|
| land's mean height, m (mean of seeds) | 862 | 687 | 840 |
| land's median height, m | 649 | 475 | 450 |
| land by height, per cent: 0-200, 200-500, 500-1k, 1-2k, 2-3k, 3-4k, 4k+ (seeds pooled) | 23 19 25 24 5 2 1 | 24 28 25 18 4 1 0 | 28 20 20 18 8 4 2 |
| lakes' share of the land | 0.58 | 0.58 (0.09 to 2.20) | 2 |
| land draining to closed basins | 2.2 | 3.1 (0.4 to 8.1) | 18 |
| sedimentary rock at the surface | 56.6 | 68.2 | about 70 |
| gneiss at the surface | 25.5 | 15.4 | |
| land near coal, near iron (within 300 m) | 2.4, 4.6 | 3.7, 4.1 | |
| played areas with coal and iron within 300 m | 7 of 8 | 8 of 8 | |

`hypsometry-worn.png` draws the pooled spread beside Earth's: deep time takes a fifth of the land out of 1 to 2 km and puts it at 200 to 500 m, which brings the median to Earth's, but it thins the high land further, where 4c was already short (5 per cent above 2 km against Earth's 14).

**The land by its last collision** (mean height, m, and local relief on the 500 m grid, the most a cell's neighbours stand above or below it, m; means of seeds 1 to 8):

| last thickened | 4c: height, relief | deep time A: height, relief |
|---|---|---|
| the last era | 2,007, 169 | 1,177, 87 |
| 1 or 2 eras before | 1,448, 135 | 987, 82 |
| 3 to 5 eras before | 975, 75 | 689, 59 |
| 6 to 9 eras before | 812, 68 | 586, 62 |
| never | 643, 46 | 586, 55 |

Without deep time the old belts stand 170 to 330 m above the land that never collided, as high as the young ones' plains; with it they have worn down to it (on seeds 4, 5 and 8 the belts 6 to 9 eras old stand below it), and the shields' relief rises a little, as they are cut by rivers in every era. But the young ranges stand lower and less rugged than in 4c: 1,177 m and 87 m of relief against 2,007 and 169. 4c's young ranges were held up by stage 4a's uplift through the 16 Myr of the fine wear, and deep time takes it away (the brief's rule, and the young ranges then rose to 8.4 km); what is left of a young range is its crust's height worn for 34 Myr on 2 km cells, handed on at 6 km and worn 16 Myr more. Before the hand-off the young ranges kept their relief (seed 1: 150 m against 4c's 156), in knobs.

**Lakes and closed basins, and the pits.** On average deep time leaves as many lakes as 4c (0.58 per cent of the land, either way) and a little more land draining to closed basins (3.1 per cent against 2.2). Seed by seed they move both ways, since the land is another. With the carrying's pits left unfilled (`deep.pit_m` 0), lakes are 0.97 per cent and closed basins 3.6: the 50 m pits the fill would have mended survive the hand-off as lakes. Before the hand-off was made (the worn land handed on whole), lakes on seeds 1 to 4 were 1.18 per cent with the pits unfilled and 0.51 with them filled, against 0.30 with the hand-off and 4c's 0.33. So most of the lakes the study counted were the carrying's pits, and the rest the knobs' hollows; on the land as it is now handed on, old land gives no more lakes than 4c's.

**The rock** is stage 3's, laid on the same past with deep time's heights in it, and bared by the 500 m wear as before. More of the surface is sedimentary (68 per cent against 57), less is gneiss (15 against 26): the 500 m wear, which no longer lifts young ranges, bares fewer belts' roots. Every played area holds coal and iron within 300 m (seed 7's had no coal in 4c and in 4b).

What the played areas show (`area-03.png`, `area-08.png`, with deep time and without): the land is another, so each area lies elsewhere. Seed 3's, at 27 N 162 E, is a coast where a broad upland rises inland, valleys cut into its seaward edge and rolling hills with branching rivers to the south; 4c's was a green lowland with long rivers below a young icy range. Seed 8's, at 29 N 75 W, is a smooth upland between a lowland of small lakes and a wide shallow bay; 4c's was the dry plateau with its scarps. The old range beside a young one (`ranges-03.png`, `ranges-08.png`): the old land rolling, cut by branching rivers, and its rock a patchwork of the eras; the young range a smooth dome on seed 3 and worn to lowland on seed 8 (below).

### Water lines up

Stage 4a's rules (`Worn::faults`) hold on seeds 1 to 8 with deep time, with the pits filled and unfilled, before the hand-off and after it, and at both ends of both new knobs on seeds 1 and 3.

### Time and memory

Seeds 1 to 4, made one after another when the shared machine was quiet: deep time's own parts take 12.5 to 16.8 s by the clock (each era's climate 4.1 to 6.3 s in all, the wear 7.6 to 9.6, the heights worked out again 0.8 to 0.9), and the planet is made in 25.3 to 32.5 s against 15.7 to 18.1 without (seed 4's run without stalled). So deep time adds 10 to 17 s to a planet, against the brief's 20 (and its 15 for the cleaned wear alone, which three seeds of four meet). Of the wear's parts on seed 1: the routing 4.4 s, the stream power 2.0, the shelf 1.2, the rebound 1.9, the floods for the pits and the hollows 0.7. Before the blurs were folded, the shelf took 5.6 s and the rebound 9.2; before the one climate, deep time ran ten more climates and added 21 s on seed 2. In processor time it is dearer, 70 to 140 s, since each part is short and the threads wait on one another. The 500 m wear, with its rebound and the hand-off, takes no more by the clock (seed 1 57.3 s against 75.8 without, seed 3 58.7 against 56.4, in one run each) and up to 20 s more in processor time. The plates' peak memory rises from 250 MB to about 410 (the spreads, the relief, the record); a whole planet's peak, 2.3 GB in the wear, is unchanged.

### Knobs

Two new knobs (the table under "Knobs for players"). "Deep time" (`deep_time`, 0 to 2, default 1) sets `deep.on` and `deep.time`: 0 is stage 4c, 2 wears every era twice as long. "Stiff crust" (`stiff_crust`, 0.25 to 3, default 1) sets `deep.flex_km` and `deep.flex_sea_km` together (40 and 80 km at 1). The brief's other suggestion, how soft the world's rock is, is not a knob: in stream power a softer rock and a longer time are one number (K times t), so it would be the deep-time knob a second time; the crust's stiffness is the setting the study found to move the land most, and it is deep time's own.

`--knob-ends --only deep_time,stiff_crust` on seeds 1 and 3: nothing wrong at either end, no field that is not a number, no fault of the water. No wear took more than 1.36 times the default's in processor time. By the clock deep time at 2 read 2.1 times the default on seed 1 and 5.9 on seed 3, stalls of the shared machine: seed 3 timed again alone took 60.1 s, against 61.4 with deep time at 0. Seed 1: deep time 0, land mean 761 m, lakes 0.17 per cent; at 2, 584 m and 1.30 per cent; the stiff crust at 0.25, 771 m, lakes 0.61; at 3, 703 m, 0.55. `knobs-deep_time-stiff_crust.png` (`--knob-sheet --only deep_time,stiff_crust`) draws seed 1's largest continent at low, default and high: deep time 0 is 4c's continent, high and smooth-coasted; at 1 the continent is lower, its coasts fringed with broad shallow shelves and inland seas; at 2 more of it drowned, a large lake and a salt flat in its dry heart. The stiff crust at 0.25 leaves sharper, higher ranges; at 3 smoother ones over lower land.

### What looks wrong (deep time A)

- **The young ranges are low and smooth.** With 4a's uplift off and the worn land handed on at 6 km, the ranges the last era raised stand 1,177 m on average against 4c's 2,007, with half its relief; seed 8's has worn to rolling lowland (`ranges-08.png`), and seed 3's is a smooth dome (`ranges-03.png`). The highest points are 3.3 to 6.3 km. Deep time wears its ranges on 2 km cells, where a range's valleys cannot be cut, and nothing lifts a young range through the last 16 Myr.
- **Smooth undissected uplands.** Where the 500 m wear's 16 Myr do not reach, the handed-on broad shape stays as it was smoothed: domes and plateaus with valleys only at their edges (`area-08.png`, the middle). Handed on whole they were knobs instead (`deep-knobs-03.png`).
- **Too little high land.** 5 per cent of the land above 2 km against Earth's 14, and 28 per cent at 200 to 500 m against Earth's 20.
- **The shelf's stairs.** The shelf is laid on the 2 km grid to 20 m below the sea, so in the 500 m pictures its edge is a stair of 2 km steps (`ranges-08.png`, `area-08.png` at the top).
- **Dust.** 7 to 14 per cent of each era's wear (seed 1) leaves the books as dust: a lake that fills in a 5 Myr step passes nothing on.
- **The knob "Young ranges" moves nothing** with deep time on, since the uplift it scales is off: a dead knob at the defaults, until the young ranges are lifted again (below).

### For part B (the rock from its history)

- Lay the rock from deep time's record (`Planet::deep`, two numbers a cell an era), not from stage 3's rules, with the four things the study found missing: a sea that keeps its water (`deep.water`), platform seas, forelands that sink beside ranges, and cover that wears faster than basement; without them the study's 500 Myr stripped every continent to its shields.
- Lift the young ranges through the last 16 Myr from the plates' own thickening rate, not 4a's rule, so that they stand sharp again, and let the knob "Young ranges" scale that lift.
- Give the shelf's laying and the hand-off a finer grid, or wear the last era at 1 km, so that deep time can cut a valley and not only a basin.
- Book the dust where it goes (the loess and the sea) and let a filling lake pass on what it cannot hold.

### The same planet every time

`tests/same.rs`: `no_deep_time_is_stage_4c` makes seeds 2 and 6 with deep time off and finds the plates', the rock's and the wear's fingerprints those of stage 4c's branch (0ce4a87) built on its own; `the_same_deep_time_whatever_the_threads` makes and wears seeds 1 and 6 with deep time in one, five and sixteen threads and finds the three fingerprints the same: every sum of its books and spreads is taken in the cells' order (the sea's water was a parallel sum and is now taken in order). The earlier stages' pinned tests now set deep time off. `tests/deep.rs`: the books within 1 per cent; the pits filled (fewer hollows after the fill than carried, none left with the cap lifted); the last era's 34 Myr; no uplift of young ranges with deep time on; and the spread against the plates' blur.

## Deep time B: ranges that rise while they wear, and the rock from its history

Built on 4 December 2026, in `src/plates.rs` (`deep_stretch`, `heights`, `make`), `src/wear.rs` (`deep_wear`, the lakes' spill, the hand-off, `uplift`) and `src/rock.rs` (`lay_deep`). Part A left five faults for part B: the young ranges low and smooth, the shelf's stairs, the dust in the books, a dead knob, and the rock still laid by stage 3's rules. The first four are mended and on by default. The rock laid from its history is built, with the four things the study found missing, but stays off: on seeds 1 to 8 it bares the old basement over a third to a half of the land, against Earth's fifth (below). Each new rule has its own switch; with all of them off the planet is deep time A's.

### The rules, and their numbers

- **The ranges rise while they wear** (`deep.rise`, on). A's wear started from the plates' full height at the era's end, so a range raised over the era was worn as if it had stood there all along, and nothing lifted it while the rivers cut it. Now the continents' thickening that has not yet risen (`Crust::gain` less `Crust::risen`, km) is taken off the land the wear starts from, at the plates' own 150 m a km, and given back in equal parts before each of the wear's steps: the range rises while the rivers cut it, at the rate the plates thickened it. The rise is the plates' height, so it is neither booked as wear nor rebounded. In the last era deep time wears only 34 Myr of the 50; the rest of the era's thickening (`Planet::rise_m`) is raised by the 500 m wear through its 16 Myr at the same rate, times `deep.young` (1), the knob "Young ranges". The 500 m wear's rebound no longer spreads that uplift (it would have taken 85 per cent of it back).
- **The sea floor handed on smoothly** (`deep.hand_sea`, on). A handed the land on to the 500 m wear as its mean over 6 km, but the sea floor as it was on 2 km cells, so the shelf, laid flat to 20 m below the sea, reached the 500 m pictures as a stair of 2 km steps. The sea floor is now the mean over the sea's own cells within 6 km, kept at least half a metre below the sea.
- **Full lakes pass on what they cannot hold** (`deep.spill`, on). Stage 4a's rule drops a full lake's load beyond its level as dust, and in a 5 Myr step most lakes fill, so A lost 7 to 14 per cent of each era's wear that way. Now the lakes are filled upstream first, each in even layers to its level (a closed one to its rim), and what a full open lake cannot hold goes on down its outlet into the next lake, or the sea's shelf. What a full closed lake or a dry basin cannot hold is blown, and laid again as loess over the land within the shelf's 30 km, scaled so that none is lost.
- **The rock from its history** (`deep.rock`, off). The study's `rock::lay_deep` lays each era's column from deep time's record (`Planet::deep`, what the rivers wore off and laid on), with no rough stripping. Its clastic layers' thicknesses are the record's; stage 3's thicknesses stay only for what rivers do not carry (the shelf's limestone and chalk, the deep sea's ooze, a rift's fill and its lava). With it come four things:
  - *A sea that keeps its water* (`deep.water`): the sea's level is set each era by the water the first era's sea held, not by `land_share`, so it rises when the ocean floor is young and shallow and floods the low continents (`deep.ocean`, 1, scales that water; it is a setting and not a knob, since with the sea set each era the knob "Land" does the same).
  - *Platform seas*: these follow from the sea that keeps its water; a continent's lowland under a shallow warm sea lays limestone as stage 3's shelf does.
  - *Forelands* (`deep.foreland_km`, 100 km): the plates float each column on its own; a thickened belt's root is borne more widely, so the crust beside a belt is bowed down by the mean of the thickening round it less its own, times the rebound. It is worked out in the plates' heights from the crust as it stands, so the basin lasts while its range stands thick and comes back up as the range wears. Only the bowing down is taken. A first try that kept each era's bowing in the carried relief left seed 1 with 20 per cent of the planet as land after ten eras, against 34 without forelands, since a bowing kept for ever never came back up; a second that also raised the range by as much as the foreland sank (the two in balance) built ranges 34 km high on narrow belts. In a foreland the swamps that lay coal spread wider (a wet tropical lowland's at 0.2 of the noise against 0.35, a wet temperate one's at 0.5 against 0.7), as the coal fields of Britain and the Ruhr lie along the foot of the Variscan ranges.
  - *Cover that wears faster than its basement* (`deep.cover`, 3): each cell carries the sediment over its basement (m), which collisions that bake it, and arcs and hotspots that bury it in lava, set to none; the basement wears at gneiss's 0.5 of sandstone's, the cover three times as fast.

### What each cell keeps

The crust carries two more numbers: the thickening this era already risen (`risen`, km) and the rise left for the 500 m wear (`held`, m, handed on as `Planet::rise_m`); with `deep.rock`, a third, its cover (m). The books (`Planet::deep_log`) now also keep what full lakes passed on and what was laid as loess.

### The books

On every era of seeds 1 to 8, what the rivers wore off equals what was laid on land, on the shelf and lost to the deep within 0.35 to 0.78 per cent, with no dust (A: 33,000 to 63,000 km³ an era of dust on seed 1). What is left is a leak at the coast: the creep treats the sea's cells as standing at 0 m. `tests/deep.rs` holds the books within 1 per cent with no dust, and the spill off as A's.

### Numbers

`cargo run --profile work -p isostate-globe --example deep -- --seeds 1-8 --worn --only-deep --eras 2,5,8,10 --out DIR`, the defaults, 4 December 2026, against deep time A's run of the same. Today's land, worn at 500 m; shares of the land, per cent.

| seed | mean m | median m | top m | lakes | closed basins | sedimentary at the surface | gneiss | near coal | near iron | played area: both |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 763 | 545 | 6,104 | 0.54 | 4.0 | 73.8 | 6.2 | 3.4 | 2.0 | yes |
| 2 | 694 | 502 | 5,334 | 1.79 | 1.6 | 66.0 | 19.3 | 1.9 | 4.0 | yes |
| 3 | 719 | 520 | 3,988 | 0.53 | 2.1 | 66.1 | 13.5 | 5.2 | 3.5 | yes |
| 4 | 763 | 515 | 4,861 | 1.02 | 8.9 | 63.1 | 21.3 | 3.2 | 7.7 | yes |
| 5 | 792 | 622 | 4,058 | 2.05 | 4.7 | 60.3 | 28.2 | 2.3 | 1.9 | yes |
| 6 | 853 | 605 | 6,253 | 0.57 | 5.7 | 67.2 | 9.6 | 2.7 | 2.7 | yes |
| 7 | 702 | 477 | 4,627 | 1.25 | 8.9 | 75.9 | 9.1 | 3.0 | 5.4 | yes |
| 8 | 515 | 342 | 3,624 | 0.63 | 2.9 | 69.6 | 17.7 | 4.2 | 5.3 | yes |

The rulers, beside A's and Earth's. They are rulers, not gates, and no rule was added to come nearer them.

| | deep time A | deep time B | Earth, about |
|---|---|---|---|
| land's mean height, m (mean of seeds) | 687 | 725 | 840 |
| land's median height, m | 475 | 516 | 450 |
| land by height, per cent: 0-200, 200-500, 500-1k, 1-2k, 2-3k, 3-4k, 4k+ | 24 28 25 18 4 1 0 | 24 26 26 19 5 1 0 | 28 20 20 18 8 4 2 |
| highest point, m (mean of seeds) | 4,697 | 4,856 | |
| lakes' share of the land | 0.58 | 1.05 (0.53 to 2.05) | 2 |
| land draining to closed basins | 3.1 | 4.9 (1.6 to 8.9) | 18 |
| sedimentary rock at the surface | 68.2 | 67.8 | about 66 |
| gneiss at the surface | 15.4 | 15.6 | with granite, about 18 to 20 |
| land near coal, near iron (within 300 m) | 3.7, 4.1 | 3.2, 4.1 | |
| played areas with coal and iron within 300 m | 8 of 8 | 8 of 8 | |
| the books, off by | 0.4 to 0.7 per cent, with dust | 0.35 to 0.78 per cent, no dust | |

**The land by its last collision** (mean height, m, and local relief on the 500 m grid, m; means of seeds 1 to 8):

| last thickened | 4c | deep time A | deep time B |
|---|---|---|---|
| the last era | 2,007, 169 | 1,177, 87 | 1,380, 122 |
| 1 or 2 eras before | 1,448, 135 | 987, 82 | 1,043, 89 |
| 3 to 5 eras before | 975, 75 | 689, 59 | 750, 63 |
| 6 to 9 eras before | 812, 68 | 586, 62 | 598, 61 |
| never | 643, 46 | 586, 55 | 606, 56 |

Seed by seed (the brief's pass: the young belts clearly above the old ones in height and relief on every seed, which I read as a quarter above those 3 to 5 and 6 to 9 eras old in both): relief passes on all eight, height on six. Seed 5's young belts stand 22 per cent above its belts 3 to 5 eras old (1,137 m against 932). Seed 3's stand below them (978 against 1,258) though they have more crust under them (46 km against 42): they have been worn further below the height their crust would give them, and its last era thickened least (6.2 km a cell against 8 to 12). I did not find for certain why, and added no rule for it. In A, seeds 3, 4, 5, 6 and 8 failed. Seed 1's young range now reaches 2,040 m on average (A 1,828), seed 8's 1,093 (A 937).

**Lakes** come out nearly twice A's (1.05 per cent against 0.58, still half of Earth's 2), and land draining to closed basins more (4.9 against 3.1). I did not trace which of the three changes brings them; the young ranges' rise through the 500 m wear walls basins in as it lifts, which 4a's uplift also did.

**The rock from its history, on and off** (`rock` example, the plates' planet before the 500 m wear, the rough stripping included where it applies; seeds 1 to 8, means):

| | `deep.rock` off (stage 3's rules on deep time's past) | `deep.rock` on | Earth, about |
|---|---|---|---|
| sedimentary at the surface | 63.6 | 51.1 | 66 |
| gneiss, granite at the surface | 17.7, 3.2 | 39.3, 3.8 | together 18 to 20 |
| limestone at the surface | 12.2 | 2.2 | |
| land near coal, near iron (300 m) | 5.2, 4.8 | 2.2, 9.7 | |
| played areas with coal and iron within 300 m | 8 of 8 | 8 of 8 | |
| today's land, km² | 462,000 | 361,000 (316,000 to 441,000) | |

On seeds 1 to 8 one by one, gneiss with the rock on is 29.7 to 46.7 per cent. The rock from its history meets three of the brief's four conditions for the default (the played areas, the water lined up, and no more time: the planet takes as long within a second), and fails the fourth, that it look right: so it stays off. `geology-seeds.png` with it off and on, and `sections-01.png` (`rock-off`, `rock-on`), show it: with it on the continents are bare gneiss to their coasts, with only the last 50 Myr's cover in a few basins, where with it off the belts' folded layers and the platforms' cover lie over most of the land. `eras-01.png` with it on (seed 1 at eras 2, 5, 8 and 10, before and after each era's wear) shows the platform seas: broad shallow water over the edges and lowlands of the continents in eras 5 and 8, less in era 2 and today.

### Time and memory

Seeds 1 and 2, each made alone with deep time, A's build and B's one after the other on the shared machine: B takes 31 to 32 s by the clock against A's 22 to 27 (two runs of A), its wear 9.6 to 10.2 s against 7.2 to 8.2, and 285 to 308 s of processor time against 207 to 238. So B adds about 5 s a planet, 2 to 3 of them in the wear, where the lakes' spill and the loess's spread are new (I did not time the parts further). With `deep.rock` on the planet takes as long as with it off (32.3 s against 31.3 on seed 1, run side by side). The plates' peak memory is unchanged (285 to 306 MB). The 500 m wear was not timed apart; in the knobs' runs (below) it took 62 and 69 s by the clock on seeds 1 and 3 at the default, on a loaded machine.

### Knobs

No new knob. "Young ranges" (`uplift`, 0 to 3) is live again with deep time on: it sets `deep.young` with 4a's two settings, and scales the rise the 500 m wear gives the last era's ranges. `--knob-ends --only uplift` on seeds 1 and 3: nothing wrong at either end, no field that is not a number, no fault of the water. Seed 1 at 0: highest 5,107 m, mean 715, lakes 0.48 per cent; at the default 6,104, 763; at 3: 9,666 m, 856, 0.59. Seed 3 at 0: highest 3,956 m, mean 696; at 3: 6,226 m, 768. No wear took more than 1.2 times the default's processor time (by the clock up to 4.7 times on seed 3, with the machine loaded by other runs). `knobs-uplift.png` (`--knob-sheet --only uplift`, seed 1's largest continent at low, default and high): at 0 the young ranges are rounded ridges and the ice cap lies smooth; at 1 they stand sharper, snow on their crests; at 3 they are high walls of snow and rock round the ice cap, and a salt flat lies in a basin they wall in.

The brief asked for a knob of the ocean's volume if the sea that keeps its water made one. It does not, while that sea stays off with the rock: with the sea set each era, the knob "Land" already sets how much of the planet is sea, and an ocean knob would be the same knob twice. `deep.ocean` is kept as a setting. The cover's softness and the forelands' width sit behind `deep.rock` as well, so knobs on them would be dead at the defaults, as "Young ranges" was in A.

### What looks wrong (deep time B)

- **The rock from its history bares the shields.** With `deep.rock` on, gneiss is 30 to 47 per cent of the land at the surface, against Earth's fifth with its granite, and the sedimentary share falls to 51 on average. Deep time wears the continents by about a kilometre an era almost everywhere, the shields nearly as fast as the belts, and lays little on the land (next to nothing net, in the books); the cover a platform keeps on Earth is the work of long, slow sinking and of seas far higher than any this sea's water gives (the shallow sea over the land is 3 to 9 per cent of the planet in any era here, against the Cretaceous's third of the continents). Neither the cover's softness nor the forelands moved it much on seed 1 (gneiss 46.7 per cent with both, 48.1 with no cover, 35.5 with neither and fewer drowned lowlands). A part C would need the shields to wear slower than the belts by much more than their rock's hardness gives (a stream-power rule on 2 km cells sees too little of a belt's steepness), and seas that rise and fall with the ridges' volume.
- **The sea that keeps its water drowns land:** with it and the rock on, today's land is 316,000 to 441,000 km² against 462,000 (seeds 1 to 8). I did not trace why; the shelves the rivers build take room from the ocean, and the forelands lower the continents' edges.
- **Seed 3's young belts stand below its old ones,** and seed 5's only a fifth above (above).
- **The young ranges are still lower than 4c's** (1,380 m against 2,007): 4a's uplift raised a young range by 160 m for each km of crust added over the 16 Myr, the plates' own rate a third of that, and deep time's 2 km wear cuts no valleys into what rose before the 500 m wear.
- **The forelands are only the bowing down.** The range's own share of the balance is left out (it built impossible ranges), so the forelands lower the continents a little on the whole: with the sea set each era that only moves the sea's level, and with the sea that keeps its water it drowns some land.

### The same planet every time

`tests/same.rs`: `the_same_rock_from_its_history_whatever_the_threads` makes and wears seed 3 with the rock from its history, the sea that keeps its water, the cover and the forelands in one, five and sixteen threads and finds the plates', the rock's and the wear's fingerprints the same. The earlier stages' pinned tests set deep time off and pass. `tests/deep.rs` adds that the young ranges rise through the fine wear (a planet with `deep.young` 0 and 1).

## Stage 5a: the played area handed over

Built on 4 December 2026, in `src/flat.rs`, inside the crate: nothing in the core was touched. `flat::hand_over(&Planet, &Worn, &Area, &Frame) -> Flat` lays the played area of a worn planet onto a regular grid of the core's size, `Frame::CORE`, 120 by 84 cells of 2 km with four nodes of 500 m to a cell's side (480 by 336 nodes), as plain numbers and plain structs of the crate's own: the crate still depends on no crate of ours. `Flat::faults` checks that the water lines up, `flat::kept` measures what came across, and the example `flat` prints both for any seeds and draws the area as the core would see it (`--pictures 3,8 --out DIR`).

### How the area is laid down

- **Turned a quarter.** The area the search finds is 240 km north to south by 168 east to west; the core's map is 240 across by 168 down. The area is laid with its north to the frame's left (`Flat::north` = (-1, 0)) rather than the core's map stood on its side, so the core's W and H, its pictures, saves and the viewer's camera stay as they are. The map from the frame to the sphere is the area's own azimuthal equidistant one (`Area::point`, and its inverse `Area::flat`, new).
- **Ground, sea, rock, ice and cover** at a node are those of the planet's cell its middle lies in, not an average, so that a lake's water is level and the ground stands at the water's surface away from the lakes, as on the planet. A planet cell at the defaults is about 460 m across, a node 500 m, so a node is one cell, now and then a cell is read twice or skipped (below).
- **Riches** are each node's mean over sixteen points spread across it, each point the planet's cell it lies in, and each cell's nine riches read from its smooth column at its worn depth as `Worn::within` reads them (300 m; oil and gas 2,000 m). Every planet cell in the frame is read by at least one point (none lost on any seed), and the amount over the area is kept to the edge's sampling.
- **The water is routed again** on the flat grid by a priority flood, seeded from the sea, the closed lakes and basins, and the nodes on the frame's edge where the planet's water leaves it within 64 steps. Each node's way down is the planet's own where a neighbour popped before it lies on the planet's way down from its cell (up to eight steps on), else the steepest such neighbour. A receiver is always popped first, so no loops; the filled surface never rises in the order popped, so no river climbs. A lake is each 8-connected piece of a planet lake on the grid; its outlet is the first node of its dry rim the flood came in by, and its nodes are led across it to the outlet; a piece the flood came into from its own node on the frame's edge is led to that node.
- **The planet's ways cut in.** A planet cell's way down often runs corner to corner across the turned grid, and on the flat grid the two nodes beside that corner then dam it: in the first try, 1,386 dry nodes of seed 3 (on a coarser planet, n 128) had to be raised to the water's surface, by up to 422 m. Now each of the planet's steps between two cells in the frame is burned in as a line before the flood, and a node on the line the water could not step past (by its eight neighbours) is cut to the upper cell's water (`Flat::cut_m`). The same then raised 13 nodes, by at most 23 m; at the defaults 2 to 35 a seed (below).
- **Discharge** is the planet's runoff (its density, `water_mm` on the worn climate, read at each node), less a lake's evaporation, gathered again down the flat ways, plus the planet's discharge of every cell outside the frame that runs into a cell inside it, at the node holding that cell's middle. So water is kept by construction, and the planet's discharge at each river node is a check, not an input.
- **Rivers as lines** are traced on the flat routing as the core traces its own (`landwater::make_water`: each line from a source up the largest donor, ending at the sea, a lake, another river, a closed basin, or the frame's edge), with each point's discharge, width and depth (the planet's hydraulic geometry, 4 Q^0.5 and 0.3 Q^0.4; the core draws 11 Q^0.5) and the water's level, which never rises downstream.
- **Climate** per cell (2 km), read at the cell's middle and brought to its mean ground by the lapse rate (`area::months_here`): each month's temperature and rain, the runoff (rain less Thornthwaite's evaporation, where more: the planet's rule), and the Köppen class.

### Every field the game reads, and what fills it

The core makes its land in `landcells::generate_land` (from `sim.rs`, `init_state`): `landform::draw_design` (the island's plan), `build_relief` (the eroder), `landwater::make_water`, `landcells::make_world`. The game reads the `World` and its `Landform`; nothing else of the land. "Core rule" means the core's own rule, run as now on what the globe gives.

| core field | type | units | made in | the globe's field that fills it |
|---|---|---|---|---|
| `World::land` | bool per cell | | `make_world`: half the cell's nodes dry, one island kept, inlets narrower than a cell made land | core rule over `Flat::sea` and `Flat::lake` |
| `World::h` | f64 per cell | 0 to 1 of `h_ref` (m) | `make_world`, mean dry ground | `Flat::ground_m` / `h_ref` |
| `World::terrain` | u8 per cell | plains, hills, mountains | `make_world`: above 380 m or relief over 260 m | core rule over `ground_m` |
| `World::down`, `acc` | i64, f64 per cell | cell, cells | `make_world`: the way of each cell's largest stream | core rule over `Flat::rcv`, `q` |
| `World::river`, `navigable` | bool per cell | | `make_world`, from the flow | core rule over `Flat::q` |
| `World::coast` | bool per cell | | `make_world` | core rule over `land` |
| `World::fertility`, `pasture`, `forest_pot` | f64 per cell | 0 to 1 | `make_world`: height, slope, year's rain, soil by rock, silt, flood plain, marsh | core rule over `ground_m`, `core_rock`, `laid_m`, the sum of `rain_mm` |
| `World::rock`, `clay` | f64 per cell | 0 to 1 | `make_world`: by rock and slope | core rule over `core_rock` |
| `World::coal` | f64 per cell | 0 to 1 | `make_world`: the design's coal field, its seam's depth against the wear | `Flat::riches[Coal]` (0 to 255 grade within 300 m), summed over the cell and scaled |
| `World::ore` | f64 per cell | 0 to 1 | `make_world`: the design's ore belts, ironstone in the coal | `Flat::riches[Iron]` the same way |
| `World::jitter`, `forest0`, `town_sites` | f64, f64, cells | | `make_world`: noise from the design's seeds; the first clearing; town sites from the fields | core rule (its seed noise kept) |
| `Landform::height` | f32 per node | m against the sea; a lake's bed | the eroder, the lakes carved, the sea let in | `Flat::ground_m` (with `cut_m` in it) |
| `Landform::rock` | u8 per node | `landform::ROCK_*`, seven | the design's strata, worn | `Flat::core_rock` (`Rock::core_rock`, stage 3) |
| `Landform::lake_id`, `lakes` | u16 per node; level, area, depth, middle, outlet, outflow | m, km², m, cells, m³/s | `make_water`: hollows of 0.75 km² and more kept | `Flat::lake`, `Flat::lakes` (all of these, and `salt`) |
| `Landform::flow` | f32 per node | m³/s | `make_water`: `runoff_months` gathered | `Flat::q` |
| `Landform::wet` | u8 per node | dry, flood plain, marsh | `wet_ground`: height above the water drained to, the planed floors | core rule over the given routing (the floor from `laid_m`) |
| `Landform::rivers` | lines of x, y, width, level, flow, braided, end | cells, m, m³/s | `make_water`: traced, smoothed, meandered, eased | `Flat::rivers` (x, y, q, level, end) drawn by the core (below) |
| `Landform::oxbows` | lines | cells, m | `make_water`'s meanders | core rule |
| `Landform::outlets` | cell, area, flow | km², m³/s | `make_world` | core rule over the routing |
| `Landform::wind` | (x, y) | unit | the design | **lacks**: the planet's winds are in its climate, not carried in `Flat`; read only by `rainfall`, which is bypassed, and the viewer's header |
| `Landform::drowned` | f64 | m | `drown` | **lacks** a number: the planet's sea rose through its glacial phases; for the header only |
| `Landform::rain` | f32 per cell | mm a year | `rainfall`: the design's wind, height, the island setting `rain` | sum of `Flat::rain_mm` |
| `Landform::runoff` | f32 per cell and month | mm | `runoff_months`: rain into a soil store | `Flat::runoff_mm` (Thornthwaite, no store: not the same rule) |
| `Landform::lake`, `shore`, `lake_share`, `estuary`, `discharge`, `basin`, `stream`, `power`, `floodplain`, `marsh`, `wetness`, `slope`, `relief`, `site_kind`, `site` | per cell | | `make_world` | core rule over the above |

What the globe has that the core does not read: each month's **temperature** and the **Köppen class** (the core has no temperature at all); **rock by depth**, the column under each cell, of which the core sees only the top; **seven riches more** than coal and iron (copper, gold, lead and zinc, tin, salt, oil, gas; `Flat::riches` carries all nine); **today's ice** (`ice_m`) and the **loose cover** by kind (loess, till, moraine, outwash: folded into the core's alluvium, vale and band); twenty-one rocks folded to seven; whether a lake is **salt**; the water that **crosses the frame's edge**; and the planet's **past** (each cell's latitude and climate through the eras).

What the core makes for itself and should keep making: **meanders, oxbows, eased bends, braided reaches**, the river cut into the ground under its drawn course, **wet ground** (flood plain and marsh), estuaries and tideways, outlets, town sites, its noise for grain, and every resource field.

What the core makes that the globe replaces, so that 5b bypasses it: the island's **plan** (`draw_design`), the **eroder** (`build_relief`), the **lakes carved** and the **sea let in** (`carve_lakes`, `drown`), the **planed floors**, the **rule for which lakes stay**, **rainfall** and **`runoff_months`**, and the **flow**. And the island's dials `hills`, `rain`, `wander` and `lakes` mean nothing on the globe (the riches' five multiply as before).

### Water lines up

`Flat::faults` holds stage 4a's rules on the flat grid: every land node's water reaches the sea, a closed lake or basin, or the frame's edge, with no loops; a lake that spills does so at one outlet, the lowest point of its rim, and a closed lake (or one cut by the frame's edge) sends no water out; the water's surface never rises downstream and stands on the ground off the lakes; every river goes on into a river, a lake or the sea, or ends where its water ends, and its level never rises. Nothing wrong on seeds 1 to 8 at the defaults.

### Numbers

`cargo run --profile work -p isostate-globe --example flat -- --seeds 1-8 --pictures 3,8 --out DIR`, the defaults, 4 December 2026, on a machine shared with other work. "Water" is `Flat::faults`. Coast is the length of the land's edge with the sea traced along the nodes' sides (500 m each), over the same traced along the planet's cells' sides in the frame. Coal and iron are the amount within 300 m over the area, flat over the planet's cells in the frame. A river node is "within 10%" when its discharge is within a tenth of the planet's at its cell, and "follows" when its way down leads to the planet's way down from its cell. Nodes cut and raised are the hand-over's changes to the ground (above).

| seed | water | hand-over s: clock, one thread | land % flat, planet | coast flat / planet | cells lost | coal, iron flat / planet | river nodes within 10%, follow | river lines (to the edge) | lakes flat, planet | nodes cut (over 50 m), deepest m | raised, most m | edge land % |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | none | 0.10, 0.60 | 50.1, 50.0 | 0.973 | 0 of 188197 | 1.0122, 1.0131 | 0.900, 0.952 | 32 (14) | 0, 0 | 1233 (71), 232 | 13, 16 | 53.0 |
| 2 | none | 0.17, 0.77 | 50.8, 50.8 | 0.975 | 0 of 202907 | 1.0054, 1.0149 | 0.765, 0.851 | 63 (5) | 17, 19 | 2862 (485), 390 | 9, 18 | 64.0 |
| 3 | none | 0.12, 0.65 | 64.7, 64.7 | 1.005 | 0 of 187555 | 1.0201, 1.0143 | 0.922, 0.941 | 56 (9) | 29, 30 | 1898 (74), 298 | 35, 36 | 62.3 |
| 4 | none | 0.22, 0.70 | 71.7, 71.8 | 0.948 | 0 of 187417 | 0.9959, 1.0081 | 0.966, 0.972 | 19 (3) | 11, 12 | 1338 (201), 415 | 2, 9 | 64.4 |
| 5 | none | 0.10, 0.63 | 50.6, 50.5 | 1.034 | 0 of 181329 | 1.0133, 1.0131 | 0.941, 0.950 | 23 (1) | 2, 2 | 1251 (141), 308 | 16, 21 | 52.8 |
| 6 | none | 0.14, 0.65 | 53.6, 53.6 | 0.957 | 0 of 203443 | 1.0099, 1.0103 | 0.769, 0.791 | 21 (4) | 6, 6 | 2200 (140), 218 | 4, 22 | 48.1 |
| 7 | none | 0.13, 0.60 | 68.7, 68.8 | 0.952 | 0 of 186320 | 1.0100, 1.0100 | 0.841, 0.851 | 15 (1) | 3, 2 | 1743 (38), 157 | 13, 21 | 58.5 |
| 8 | none | 0.12, 0.64 | 77.0, 77.1 | 1.016 | 0 of 176697 | 1.0119, 1.0146 | 0.918, 0.930 | 17 (4) | 3, 3 | 1419 (95), 210 | 3, 31 | 42.3 |

Every seed lines up, keeps all its land to a tenth of a point, and reads every planet cell in the frame: none lost, none doubled in the amounts (coal and iron within 0.996 to 1.020 of the planet's, the other six found within 1.00 to 1.10, the largest on a rare one of a few hundred units; no gas lies within reach anywhere). The coast is 0.95 to 1.03 of the planet's. The discharge at the river nodes matches the planet's to a tenth on 77 to 97 per cent of them, its median ratio 1.00 to 1.02; where it does not, the flat way has left the planet's at a bend the turned grid cuts across, and the river runs a node over from the cell the check compares it with. Every lake of the planet in the frame is there but two on seed 2 and one each on seeds 3 and 4 (most likely lakes of a cell or two whose cells no node's middle falls in: there are 176,697 to 203,443 planet cells in the frame and 161,280 nodes), and seed 7's two are three (one cut in two on the grid). Two lakes each on seeds 6 and 7 run out across the frame's edge.

The first run found three faults, mended before these numbers: on seeds 6 and 7 a lake cut by the frame's edge sent water out with no outlet (the flood came into it from a node of its own on the edge; now its water is led to that node), and on seed 8 a lake spilled through the sea (now it spills over the first dry node of its rim the flood came in by, and into the sea or a lake beside it only where the planet's dry outlet fell between nodes: no lake on any seed needs that now).

The climates, in per cent of the land: what the area search promised (the plates' climate on the land before the wear), what the search's own rule reads on the same area of the worn land with the climate the wear ran on it, and what the flat grid holds; and the share of the river lines' length that the core's meanders would move (below).

| seed | lowland A: promised, worn, flat | B | lowland C | river length the core's meanders would move |
|---|---|---|---|---|
| 1 | 14.5, 25.2, 25.4 | 51.8, 50.5, 50.5 | 9.2, 11.0, 10.9 | 53.0% |
| 2 | 12.8, 31.6, 31.7 | 26.5, 26.3, 26.1 | 8.8, 10.5, 10.7 | 22.0% |
| 3 | 11.3, 13.5, 13.7 | 45.9, 46.0, 46.0 | 9.3, 10.9, 10.9 | 43.0% |
| 4 | 8.3, 10.0, 10.0 | 66.9, 62.5, 62.6 | 7.5, 8.0, 8.2 | 55.0% |
| 5 | 16.7, 22.6, 22.6 | 48.7, 52.6, 52.7 | 6.3, 5.3, 5.3 | 19.0% |
| 6 | 6.1, 12.4, 12.4 | 70.2, 72.3, 72.3 | 5.5, 5.4, 5.5 | 48.0% |
| 7 | 6.7, 0.5, 0.5 | 79.5, 88.5, 88.4 | 9.3, 10.6, 10.7 | 66.0% |
| 8 | 9.3, 14.1, 14.1 | 60.7, 67.6, 67.7 | 7.3, 8.1, 8.0 | 56.0% |

The flat grid holds what the search's rule reads on the worn land to a few tenths of a point on every seed: the hand-over keeps the climate. The gap from the promise is the wear's: a worn land is lower, so more of it is lowland, and the climate run on it is not the plates'. Lowland jungle moves most, from 6.7 per cent to 0.5 on seed 7 and from 12.8 to 31.7 on seed 2. The search should be run again on the worn land (5b, risk 4).

### Whose courses the core should draw

The globe's. The core should take `rcv`, `order`, `q` and the lakes as they come and only draw them: smooth the lines, wobble and meander them, cut its oxbows, ease the bends, and cut the ground under its drawn course a few metres down to the water. Four reasons. The globe's valleys were carved by those rivers through 3 Myr of wear, so a course the core routed for itself on the same ground would mostly find them, and where it did not it would run a river off its valley. The hand-over already lines the water up by the rules (no faults on any seed) and keeps the discharge (within a tenth of the planet's on 77 to 97 per cent of the river nodes). The core's own routing would have to flood the globe's closed basins and lakes again by its own rule (0.75 km² kept) and would lose the salt lakes and the inflow across the edge. And the core's meanders move only the drawn line, within a few widths (`landwater::meander`, where a reach carries 1 m³/s or more and falls less than 4 in 1,000: 19 to 66 per cent of the river lines' length on seeds 1 to 8, 43 on seed 3 and 56 on seed 8), so drawing over the globe's courses is what they already do over the eroder's.

The case against, which I weighed: the core's planing of valley floors and its wet ground read its own routing, and the globe's courses on cells of 460 m keep a little of the grid's eight directions (15 per cent of their length, stage 4c). Neither changes the answer: the wet ground runs on any routing, the floor can come from the globe's alluvium (`laid_m`), and the core's smoothing and meanders take the grain out of the drawn line.

### Pictures

`flat-03.png` and `flat-08.png` (the example, `--pictures 3,8`) draw the area as the core would see it, 8 pixels a cell as the core's `land_picture`: relief with rivers and lakes, the seven rocks, coal and iron within 300 m, and the Köppen class of each cell. `side-03.png` and `side-08.png` set each panel beside the core's own island of the same seed at the same scale, drawn by the core's `land_picture` (relief, geology, coal, ore).

What they show. Seed 3's area is a broad lowland plain around a deep bay, desert on the bay's shore (BWh) through steppe to a continental north (to the left: Dfa, the planet's 350 km radius puts 40 degrees of latitude across the area), a range with today's ice and its tarns to the south-west (bottom right) and the coal measures and iron of an old belt in the south-east (top right). The core's own island of seed 3 is ringed by sea, its one ore body and its coal in the middle of the island. Seed 8's is the dry plateau with its scarps, rias on its southern coast (right), coal in small fields along the scarp and next to no iron, and climates from a cool dry-summer coast in the north (Dsb) through desert to savanna in the south. Beside the core's islands the globe's areas have far fewer rivers drawn: the globe draws a river from 2 m³/s (`Wear::river_q`), the core from 0.3 (`LandParams::stream_flow`), and both areas are mostly dry. In 5b the core traces at its own threshold on the globe's flow, so the network will be as dense as the water allows. `zoom-03-mountains.png` shows the range at twice the scale: the rivers lie in their valleys, and a few dark grooves are the cuts (below).

### For stage 5b: the switch

Stage 5a2 rewrote this plan for north up, the area chosen on the worn land, the cuts mended and the frontier carried: its own section, below, is the one to follow.

- **The switch.** `LandParams::globe`, born off, with the globe's `Settings` beside it (`--set land.globe=true`, then any `globe.*` name the crate's `Settings::set` knows). Off, the island is made as now, to the bit; the core's tests and sweeps say so.
- **The adapter**, a new `crates/isostate-core/src/globeland.rs`: make the planet from the island's seed, wear it, find its area (`area::best`), `flat::hand_over`, and build from the `Flat` what `make_world` takes. A `Relief` with `z` = `ground_m`, `rock` = `core_rock`, `sed` = `laid_m`, `worn` and `coal` left at nothing; a `Design` with the frame's W and H, the seeds for the core's noise drawn from the island's seed, no ore belts and the planet's wind at the area's middle; and a `Water` built by the second half of `make_water` (below) from `sea`, `lake`, `rcv`, `order`, `q`, the lakes, and per cell the year's rain (`rain_mm` summed) and `runoff_mm`. Then `make_world` as now, and after it `World::coal` and `World::ore` from `Flat::riches` (coal and iron, each summed over a cell and scaled so that a seam the core would call good reads as its 0.18 to 1, times the island's `coal` and `ore` dials). It plugs in at `sim.rs`, `init_state`, where `generate_land` is called, and at the viewer's `island_map.rs` and `newland/on_islands.rs`, which draw islands for the new-game screen.
- **`make_water` split in two** at "height above the water each node drains to": the first half (carve, drown, plane, keep lakes, rain, runoff, flow) stays the island's; the second (`wet_ground`, the rivers traced, smoothed, wobbled, meandered, eased, oxbows, the ground cut under the course) becomes `landwater::draw_water`, called by both. The island's path must stay the same to the bit.
- **Steps bypassed** with the switch on: `draw_design`, `build_relief` and its eroder, `carve_lakes`, `drown`, the planing of floors, the rule for which lakes stay, `rainfall`, `runoff_months`, the flow; and in `make_world` the coal from the design's coal field and the ore from its belts.
- **What the game notices.** A different land: not an island but a piece of a continent cut by the frame, its north to the left, with climates from jungle to desert across it, today's ice on the high ground, salt lakes in closed basins, and rivers that run in from beyond the frame and out across it. Coal and iron where the planet's rocks put them. Rain and runoff by month from a real climate, so a dry season shows in the rivers. The island's dials `hills`, `rain`, `wander` and `lakes` do nothing; the five riches' dials work as before. A new game takes the globe's time (below) before its first year.
- **Risks, the worst first.**
  1. *The frame's edge is land*: 42 to 64 per cent of it on seeds 1 to 8. The core assumes an island ringed by sea: `make_world`'s open sea is flooded from node 0, a corner, so where the corner is land every inlet becomes land; it keeps one island and drops the rest; the fine grid's neighbours (`Grid::offsets`) step off the frame at its edge; and `landfall::site` and the towns keep 3 cells from it. My answer: the edge is a frontier, wilderness the game does not enter, as von Thünen's isolated state was a plain ringed by wilderness and not an island. Open sea flooded from every sea node on the edge, every piece of land kept, the edge's nodes their own way out, trade by sea only. That touches `landcells.rs`, `landwater.rs` (`open_sea`, the neighbours at the edge), `landfall.rs`, and the viewer wherever it draws the sea round the island.
  2. *Time*: a planet and its wear take about a minute on all threads of a quiet machine (80 to 150 s on tonight's shared one) and 1.65 GB at the peak, and a save is replayed from its seed (`save.rs`, `Game::begin_with` makes the land again), so loading a save would make the planet again, and the new-game screen draws several islands. Answer: keep each made `Flat` on disk by its seed and settings (a few MB), and make it on a thread behind the screen with its progress shown.
  3. *The cuts*: the planet's ways cut slots into the flat ground, a few of them over 200 m deep (below). The core's slopes, terrain and rock fields read the cut ground; a notch would read as a gorge. Answer: before 5b, the cut taken from the next node along the line rather than from the upper cell, or the ways sampled at the node's corners.
  4. *The climates promised*: the area search reads the planet before the wear, the hand-over the worn one, and the lowland jungle moves most (below). Answer: the search run again on the worn land in 5b, or in the wear.
  5. *North to the left*: the viewer's compass, the wind's direction, sunlight and any text saying "north" read the frame's top as north.
  6. *The wind*: the core's `Landform::wind` would come from the planet's winds at the area's middle; `rainfall` is bypassed, so only the viewer's header reads it.
- **Every core file it touches**: `crates/isostate-core/Cargo.toml` (the crate as a path dependency: our own, no new crate from outside), `src/lib.rs`, `src/landform.rs` (`LandParams::globe` and its settings), `src/params.rs` (if the switch is said there), `src/globeland.rs` (new), `src/landwater.rs` (`make_water` split, `open_sea` and the neighbours at the edge), `src/landcells.rs` (`generate_land` branching, `make_world`'s open sea and one island), `src/sim.rs` (`init_state`), `src/landfall.rs` (the harbour away from the edge), `src/save.rs` (the cache on load), `docs/rules/land.md`, tests `tests/land.rs` and a new `tests/globeland.rs`; and in the viewer `src/island_map.rs`, `src/newland/on_islands.rs` and its compass.
- **Hours**: the switch and adapter 2; the split of `make_water`, kept to the bit, 1.5; the edge as a frontier 2 to 3; coal and ore scaled, 0.5; the cache and the thread 1.5; tests, the core's gate and sweeps, pictures 1.5. About 9 to 10 hours, the edge the least sure.

### Time and memory

The hand-over takes 0.10 to 0.22 s by the clock on all threads and 0.60 to 0.77 s on one, on a machine shared with other work (riches 0.04 s, the water 0.07; seed 7's first run 1.75 s when the machine stalled): a few seconds at most, as the brief asked. The planet and its wear before it took 80 to 150 s by the clock in the runs these numbers come from, and up to 640 s in the first run when the machine was most loaded; stage 4c's quiet times put them at about a minute. A `Flat` holds about 90 bytes a node and 150 a cell, some 16 MB; the planet and its wear's peak stays 1.65 GB (stage 4c).

### What looks wrong (stage 5a)

- **Slots where the planet's ways are cut in.** 1,233 to 2,862 nodes a seed, 38 to 485 of them by more than 50 m, the deepest 157 to 415 m (seed 4). Where the planet's water runs corner to corner past a high node, that node is cut to the upper cell's water: a slot one node wide through a spur, which the core would read as a gorge. A better cut takes the level from the line between the two cells and widens the slot where it is deep, or reads the planet's ways at the nodes' corners. Not done: the water lines up, and 5b can read `cut_m`.
- **The frame's edge is land,** 42 to 64 per cent of it on every seed, and 1 to 14 river lines a seed end there; 5 to 226 m³/s run in across it. The core assumes an island (5b, risk 1).
- **The climates promised are not the climates there** (above): lowland jungle 6.7 to 0.5 per cent on seed 7. Not the hand-over's doing; the search reads the land before the wear.
- **Dry nodes the flood still raises,** 2 to 35 a seed, by up to 36 m: hollows on the flat grid the cuts did not reach, filled flat to their spill, as the planet's own flats are.
- **The discharge leaves the planet's** on up to a quarter of the river nodes on seeds 2 and 6 (within a tenth on 0.77 of them), where the flat ways follow the planet's on only 0.79 to 0.85: a river a node over from the cell it is compared with.
- **Aw and Dfb are near alike in the pictures' key** (the usual colours, Beck and others 2018): on seed 8's sheet the savanna coast and a continental strip read as one.

### The same planet every time

`tests/same.rs`: `the_same_hand_over_whatever_the_threads` lays a small worn planet's area flat in one, five and sixteen threads and finds `Flat::fingerprint` the same (every node's cell, ground, ice, cover, cuts, rocks and riches, the water's ways, discharge and lakes, the rivers' lines, each cell's climate). `tests/flat.rs`: `the_area_handed_over_keeps_the_planet` does the checks above on seeds 1 and 3 of a small planet: no faults, no cell lost, coal and iron within 3 per cent, the land within 2 points and the coast within a quarter, the climates the search promised present, water leaving the frame.

## Stage 5a2: the hand-over mended before the core reads it

Built on 4 December 2026, in `src/flat.rs` and the example and test beside it: nothing in the core or the viewer was touched, and no run of the game moves. Stage 5a left four things that would cost more to mend once the core reads the hand-over: slots cut through spurs, an area chosen on land the wear then changed, north to the left, and the frame's edge said nowhere. All four are mended here.

### The cuts

Stage 5a laid each of the planet's steps of water, from a cell to the next, on the frame as a straight line and cut every node on it the water could not step past to the upper cell's water. That made slots a node wide through spurs: 1,233 to 2,862 nodes a seed, 38 to 485 of them deeper than 50 m, the deepest 157 to 415 m. Most of those cuts were for nothing. The planet's cells (about 460 m) are smaller than the nodes (500 m), so a sixth of them lie under no node's middle; a straight line from such a cell's middle starts on a node of some other, higher cell, and 5a cut through it though no water of its own came that way.

The rule now (`Cuts::DEFAULT`, in `hand_over`):

1. **Only the cells the grid holds take part.** From each planet cell some node is read at, the planet's chain is followed down to the next such cell, or the sea, or out of the frame (then any node of the frame's edge will do), past the cells between that no node holds.
2. **The path that needs the shallowest cut.** Among the nodes within a node and a half of that chain, the path from a node of the upper cell to a node of the lower is found whose deepest cut is least, then whose lowering in all is least, then the shortest.
3. **Read again before cutting.** A node on the path that stands too high is read at another of the planet's cells that lies under it (one of its sixteen points, as the riches read them): the highest whose water lets the water pass. That is no cut: the node's square holds part of the valley's own cell, and the node now stands on it (`Flat::reread_m`). Only what is left is cut (`Flat::cut_m`).
4. **No node lowered by more than 50 m**, read again and cut together. Where the path needs more, it is cut 50 m, and the flood fills the hollow left behind it to its spill (`Flat::raised`), as the planet's own flats are filled.

Stage 5a's rule is kept as `Cuts::STAGE_5A`, to draw what it did; `hand_over_with` takes any `Cuts`, and `--compare-cuts` in the example lays the same area by five rules side by side.

What is left after the first two steps sits where the planet itself is that steep: a valley one cell wide across the grid's diagonal, its walls falling 150 to 650 m in one cell (the example prints, for the deepest, the fall from the node's cell to its lowest neighbour, and it is always a little more than the cut). On nodes of 500 m such a valley can only be a notch or a plug; with the cap it is a plug. The plugs are small, 1 to 21 nodes each, but up to 330 m deep (seed 1). The water still lines up with no faults, every cell is read, and the discharge keeps to the planet's better than in 5a, because reading again puts the rivers' nodes on the rivers' own cells.

Each seed's area laid by 5a's rule and by this one (`--compare-cuts`; the same area, chosen on the worn land, north up). Lowered: the nodes cut or read again, those by more than 50 m, the most in metres. Raised: the dry nodes the flood lifts, and the most. The rivers: the share of river nodes whose discharge is within a tenth of the planet's cell's, and the share whose way follows the planet's.

| seed | 5a: lowered, over 50 m, most | 5a2: lowered (of them cut), over 50 m, most | 5a: raised, most | 5a2: raised, most | rivers within a tenth, 5a and 5a2 | follow, 5a and 5a2 |
|---|---|---|---|---|---|---|
| 1 | 3,359, 265, 410 | 696 (106), 0, 50 | 24, 59 | 257, 332 | 0.79, 0.91 | 0.84, 0.96 |
| 2 | 4,004, 611, 406 | 772 (191), 0, 50 | 22, 103 | 332, 189 | 0.82, 0.92 | 0.84, 0.93 |
| 3 | 3,038, 244, 337 | 631 (84), 0, 50 | 15, 28 | 130, 127 | 0.79, 0.90 | 0.86, 0.98 |
| 4 | 1,564, 128, 449 | 334 (49), 0, 50 | 73, 7 | 240, 109 | 0.91, 0.95 | 0.94, 0.98 |
| 5 | 3,827, 296, 199 | 660 (108), 0, 50 | 14, 18 | 175, 83 | 0.80, 0.91 | 0.81, 0.92 |
| 6 | 2,226, 351, 419 | 430 (107), 0, 50 | 20, 109 | 306, 180 | 0.90, 0.96 | 0.92, 0.97 |
| 7 | 1,863, 69, 220 | 422 (23), 0, 50 | 10, 14 | 82, 170 | 0.87, 0.95 | 0.90, 0.99 |
| 8 | 1,170, 52, 205 | 247 (17), 0, 50 | 5, 15 | 74, 97 | 0.92, 0.98 | 0.93, 0.99 |

On every seed by both rules no faults in the water; by 5a2's, every planet cell in the frame read by some node or point (none lost), the hand-over 0.13 to 0.26 s by the clock. Five rules were tried on each seed: 5a's line; the chain with no cap; the chain read again with no cap (the rivers best, but nodes lowered up to 250 m); the chain capped at 50 m with no reading again (the rivers no better than 5a's); and the one chosen. Reading again is what makes the rivers follow; the cap is what keeps the land whole; the chain is what drops the cuts for nothing. The plugs are the price: 7 to 38 nodes a seed raised more than 50 m.

### The area chosen on the worn land

`flat::played(&Planet, &Worn) -> Option<(Area, Holds)>` runs the area search (`area::best`, unchanged) on the worn land with today's ice on it, and on the climate the wear ran on that land. 5b's adapter calls this one function. The example and the test use it; the other examples still choose on the planet before the wear, as they did.

The area moves a long way: the worn land's best area is another place on every seed, 318 to 1,040 km from the one chosen before the wear. That is no fault of either search. The wear lowers the land and the climate run on the lower land is not the plates', so the place that held the most of the least of lowland jungle, desert and temperate lowland is a different place. What it promises is now what the flat grid holds, within a point on every seed (below: lowland A, B and lowland C in per cent of the land, promised and flat, and the largest gap). On seed 7, where 5a promised 6.7 per cent of lowland jungle and laid 0.5, the promise and the grid now agree.

| seed | moved, km | lowland A, promised and flat | B | lowland C | the largest gap, points |
|---|---|---|---|---|---|
| 1 | 1,040 | 9.9, 10.2 | 70.5, 70.3 | 12.1, 12.2 | 0.3 |
| 2 | 318 | 20.6, 20.7 | 35.4, 35.5 | 16.8, 16.9 | 0.1 |
| 3 | 736 | 16.1, 16.0 | 56.1, 56.1 | 14.6, 14.9 | 0.3 |
| 4 | 633 | 10.3, 10.5 | 57.3, 57.3 | 8.3, 8.4 | 0.2 |
| 5 | 828 | 12.3, 12.3 | 52.6, 52.4 | 12.4, 12.3 | 0.2 |
| 6 | 505 | 12.8, 12.6 | 51.0, 51.0 | 8.9, 9.0 | 0.2 |
| 7 | 951 | 10.6, 10.6 | 67.3, 67.4 | 10.7, 10.8 | 0.1 |
| 8 | 1,027 | 14.5, 14.6 | 62.9, 62.8 | 13.7, 13.9 | 0.2 |

The gaps left are the frame's: the search reads the planet's cells within the area's rectangle, the grid reads them at nodes, and a cell on the edge counts in one and not the other. Moving 318 to 1,040 km on a planet of 350 km's radius (2,200 km round) is a seventh to nearly half of the way round: the two searches pick different coasts, not the same place nudged.

### North up

The hand-over's frame is now the core's map stood on its side: `Frame::CORE_GLOBE`, 84 cells across by 120 down, the same cells of 2 km and nodes of 500 m (336 by 480 nodes), and `Frame::default()`. The area lies on it as it lies on the planet, north up (`Flat::north` = (0, -1)), so the sun, the wind, the compass and every "north" in the game are right with no turning. `Frame::CORE`, the core's 120 by 84 with the area turned a quarter, still works (the test lays seed 1 on it). The core's W and H are settings already.

What in the core and the viewer assumes a landscape map or 120 by 84, read on 4 December 2026 and changed nowhere:

| place | what it assumes | what 5b does | hours |
|---|---|---|---|
| `params.rs` (W 120, H 84) | the only literal 120 and 84 in the core, the viewer and the generators | the switch sets W 84, H 120 itself, where `land.globe` is read, so a saved game (replayed from its rules and its `--set` lines, `save.rs`) gets the same frame | 0.25 |
| the viewer's `island_map.rs` (the new-game screen's map, 360 by 252 pixels) | one scale across (360 / W) and another down (252 / H): a portrait map would be squashed to half its height | one scale, the smaller, and the map centred in the picture; `start_page.rs` sizes the picture from the same two numbers | 0.5 |
| the opening view (`main.rs`, the land's bounds) and the standard pictures (`shots.rs`) | nothing: both frame the land's bounds, the distance the larger of its width and 1.5 times its depth | look at the pictures; perhaps a nearer start, since a portrait land opens further out (189 cells against 126) | 0.5 |
| text that says where (`note.rs`, `pick.rs`: "km east and km south of the north-west corner", bearings), the sun's direction | north at the top of the map | nothing: right with north up (wrong had the area been turned) | 0 |
| `landfall.rs`, the sea's floor beyond the map, the camera's bounds, `newland` | W and H as numbers | nothing for north up (the frontier is its own risk, below) | 0 |
| tests and sweeps | `tests/atlas_ideas.rs` sets its own 48 by 36; golden tests and sweeps run the game's rules, switch off | nothing | 0 |
| a minimap | there is none | | 0 |

About an hour and a half in all, well under three: so north up is the hand-over's default and 5b's plan below is written for it, and 5a's risk 5 (north to the left) is gone.

### The frontier

5a found the frame's edge is land on 42 to 64 per cent of its length, and the answer for 5b stands: the edge is a frontier, wilderness the game does not enter, as von Thünen's isolated state was a plain ringed by wilderness. The `Flat` now carries what 5b needs for it, in `Flat::frontier` (`Frontier`):

- `nodes`, every node of the frame's edge once, clockwise from the top-left corner, and `kind`, each `EDGE_SEA`, `EDGE_LAKE` or `EDGE_LAND` (`Frontier::land_share` counts the lakes as land);
- `inflow`, the water that runs in from beyond the edge: each node where it comes in (the planet's discharge of every cell outside the frame that drains to a cell inside, at the node holding that cell's middle, as 5a gathered it), its nearest node of the edge, its discharge in m³/s, and the river line it starts, if any;
- `outflow`, the water that runs out: each node of the edge whose water leaves the area (`END_EDGE`), its discharge and its river line.

The pictures draw it: a dark dashed band along the edge where it is land, a green square where water of 0.3 m³/s or more runs in and a red one where it runs out, larger for more.

On seeds 1 to 8 (1,628 nodes of edge on every seed; the water in and out in m³/s, with the nodes of 0.3 m³/s or more):

| seed | land, per cent of the edge | lakes on it, nodes | in: m³/s, nodes of 0.3 or more, the most | out: m³/s, nodes of 0.3 or more, the most |
|---|---|---|---|---|
| 1 | 63.0 | 3 | 202.6, 32, 80.4 | 87.6, 11, 60.6 |
| 2 | 62.9 | 0 | 290.4, 23, 73.9 | 15.9, 8, 3.8 |
| 3 | 44.5 | 0 | 132.8, 18, 23.2 | 155.4, 16, 53.5 |
| 4 | 48.8 | 0 | 104.2, 11, 43.4 | 139.1, 16, 62.0 |
| 5 | 50.4 | 0 | 72.4, 18, 40.2 | 22.5, 9, 5.6 |
| 6 | 45.4 | 1 | 68.6, 12, 21.4 | 61.4, 8, 32.5 |
| 7 | 56.8 | 0 | 75.0, 10, 44.9 | 30.3, 14, 5.5 |
| 8 | 42.4 | 0 | 35.0, 16, 14.0 | 29.2, 20, 5.5 |

A river of 40 to 80 m³/s running in across the frontier, as on seeds 1, 2, 4, 5 and 7, is a large river: the core's islands have none so big. 5b should draw such a river's line from the edge and give it a name of its own.

### The pictures' rivers

The pictures now draw the rivers from 0.3 m³/s, the core's least stream (`LandParams::stream_flow`), so that they sit fairly beside the core's islands: `Flat::rivers_at(q, &Wear)` traces the lines again at any threshold, as the core traces its own (`Flat::rivers` stays traced at the planet's 2 m³/s, for the checks). `--river-q 2` draws as 5a did. Savanna (Aw), near alike the continental Dfb in the usual colours, is drawn violet.

### Pictures

`flat-03.png` and `flat-08.png` (the example, `--pictures 3,8`) draw each area north up as the core would see it, 8 pixels a cell, in the four panels of 5a, the rivers from 0.3 m³/s and the frontier over them. `side-03.png` and `side-08.png` set each panel, half size, beside the core's own island of the same seed (the core's `land_picture`: relief, geology, coal, ore). `atlas-1-8.png` (`--atlas`) has every seed's area, relief and rivers, small. `zoom-03-before.png` and `zoom-03-after.png` (`--zoom auto`) show 36 cells of seed 3 about 5a's deepest cut, by 5a's cuts and by these, the nodes lowered 10 m or more tinted red and those raised tinted blue.

What they show. Seed 3 is a coast running north and south with a dry plateau inland to the south-west and a rough range below it; seed 8 lies at 19 degrees south, a long coast to the west, tropical in the north, a desert plain in the middle crossed by rivers from the wetter hills inland, temperate in the south. Beside the core's islands both are larger in land, rougher in the hills and drier, and the frontier runs down a whole side. Seed 3's close view: 5a's cuts are red specks all over the range, nodes notched through every spur; with 5a2's they are a few, most along the rivers' own lines, and a few blue plugs where a canyon was narrower than a node. The atlas shows the eight areas: every one a coast, the frontier on the land's sides; seed 2's is two shores across a sound, the land in two pieces, and seed 7's has a piece of another shore in its north-east corner, so 5b must keep every piece of land, not one island. The diagonal stripes on the dry plateaus of seeds 3 and 8 are the planet's cells read at nodes (below).

### For stage 5b: the switch (rewritten)

What changes from 5a's plan: the area is `flat::played`; the frame is `Frame::CORE_GLOBE` and the switch sets W 84 and H 120; the edge is a frontier read from `Flat::frontier`; the cuts need nothing more from the core; and the risk of north to the left is gone.

- **The switch.** `LandParams::globe`, born off, with the globe's `Settings` beside it (`--set land.globe=true`, then any `globe.*` name the crate's `Settings::set` knows). On, it sets W 84 and H 120 in the same place. Off, the island is made as now, to the bit; the core's tests and sweeps say so.
- **The adapter**, a new `crates/isostate-core/src/globeland.rs`: make the planet from the island's seed, wear it, `flat::played`, `flat::hand_over(.., &Frame::CORE_GLOBE)`, and build from the `Flat` what `make_world` takes, as 5a's plan says (a `Relief` from `ground_m`, `core_rock` and `laid_m`; a `Design` with the frame's W and H, the core's noise seeds, no ore belts, the planet's wind at the area's middle, which now needs no turning; a `Water` from `sea`, `lake`, `rcv`, `order`, `q`, the lakes, the year's rain and `runoff_mm`). Then `make_world`, and `World::coal` and `World::ore` from `Flat::riches`.
- **`make_water` split in two** at "height above the water each node drains to", as 5a's plan says, the island's path the same to the bit.
- **The frontier.** The frame's edge is wilderness: no town, road, farm or works on a cell that touches it; the open sea flooded from every sea node of the edge (`Frontier::kind`), not from node 0; every piece of land kept, not one island; an edge node's water leaves the map (`END_EDGE`) and what runs in is already in `Flat::q`. Trade with the world goes by sea, as now. The water that runs in across the frontier is a river from nowhere on the map: the viewer may draw its line from the edge. Landfall's harbour must be on the sea, at least 3 cells from the frontier.
- **Steps bypassed** with the switch on, as 5a's plan says (`draw_design`, `build_relief`, `carve_lakes`, `drown`, the planing, the lakes' rule, `rainfall`, `runoff_months`, the flow, the design's coal and ore).
- **What the game notices.** A piece of a continent ringed by a frontier of wilderness and by sea, north up, its climates as the search promised them (within a point), today's ice on the high ground, salt lakes, rivers that run in across the frontier and out; coal and iron where the planet's rocks put them; rain by month from a real climate. The island's dials `hills`, `rain`, `wander` and `lakes` do nothing.
- **Risks, the worst first.**
  1. *The frontier* (5a's risk 1, unchanged in kind): `make_world`'s open sea from node 0, its one island, `Grid::offsets` at the edge, `landfall::site`, and the viewer's sea round the island all assume an island. Now the `Flat` says which edge node is what, so the work is in the core: flood the open sea from the edge's sea nodes, keep every piece of land, mark the frontier's cells, keep towns and works off them.
  2. *Time* (5a's risk 2, unchanged): a planet and its wear take about a minute on all threads, and a save is replayed from its seed. Keep each made `Flat` on disk by its seed and settings; make it on a thread behind the new-game screen.
  3. *The plugs left by the cuts* (new, smaller than 5a's slots; since stage 5a3 much smaller again, and `fine` stays 4: see "For stage 5b: the switch (what 5a3 changes)" below): where the planet's valley is narrower than a node and its walls fall more than 50 m, the flat grid fills the hollow behind instead of cutting a slot (below). The core reads a small flat there, as it would read a filled hollow of its own. If the managing session prefers the planet's canyons kept, `Cuts { deepest_m: f64::INFINITY, ..Cuts::DEFAULT }` keeps them as notches no wider than a node; or the core's `LandParams::fine` at 5 (nodes of 400 m, finer than the planet's cells) would read every cell and need almost no cut.
  4. *The wind* (5a's risk 6): only the viewer's header reads `Landform::wind`; from the planet's winds at the area's middle, north up, no turning.
- **Every core file it touches**: `crates/isostate-core/Cargo.toml` (the crate as a path dependency), `src/lib.rs`, `src/landform.rs` (`LandParams::globe`), `src/params.rs` (W and H with the switch), `src/globeland.rs` (new), `src/landwater.rs` (`make_water` split, `open_sea` and the neighbours at the edge), `src/landcells.rs` (`generate_land` branching, `make_world`'s open sea, every piece of land, the frontier's cells), `src/sim.rs` (`init_state`), `src/landfall.rs` (the harbour off the frontier), `src/save.rs` (the cache on load), `docs/rules/land.md`, tests `tests/land.rs` and a new `tests/globeland.rs`; and in the viewer `src/island_map.rs` (one scale), `src/start_page.rs` (the map's picture), `src/newland/on_islands.rs` (a globe island among its cases), and a look at `main.rs`'s opening view.
- **Hours**: the switch and adapter 2; the split of `make_water`, kept to the bit, 1.5; the frontier 2 to 3; coal and ore scaled 0.5; north up in the viewer 1.5 (the table above); the cache and the thread 1.5; tests, the core's gate and sweeps, pictures 1.5. About 10.5 to 11.5 hours, the frontier the least sure. North up adds an hour and a half to 5a's plan and takes away the turning 5a's plan would have needed in the wind, the compass and every "north" (5a's risk 5, which had no hours of its own).

### What looks wrong (stage 5a2)

- **The plugs.** Where the planet's valley is a cell wide across the grid's diagonal and its walls fall more than 50 m, the flat grid now fills the hollow behind the 50 m cut instead of cutting a slot: 7 to 38 nodes a seed are raised more than 50 m, the most 83 m (seed 5) to 331 m (seed 1). They are small pieces of 1 to 21 nodes, flat on top; the core would read a little level floor in a canyon. Risk 3 of 5b's plan says the two ways out.
- **Small lakes are lost**: seed 1 has 10 of the planet's 13 in its area, seed 3 has 9 of 10; the other seeds have all, and seed 6 has two more than the planet (21 against 19; not looked into, likely a lake parted by a node of higher ground). On seeds 2 and 6 one lake each stands at another level than the planet's, by 29.5 m and 4.4 m; not looked into, likely the lake's outlet node read again or cut, so that the flood levels the lake at another spill. A lake of a cell or two whose cells no node's middle falls in is not on the grid (5a saw the same, a lake or two short on some seeds). Its water still runs on.
- **The globe's dry areas still look thinly watered** beside the core's islands, even with the rivers drawn from 0.3 m³/s: most of their land is steppe and desert (B 35 to 71 per cent), where the planet's runoff is a few millimetres a year, while the core's islands are wet all over. That is the climate, not the hand-over; but a player used to the islands will notice it.
- **Diagonal stripes on the dry plateaus** (seeds 3 and 8, the close view shows them best): each node reads the one planet cell under its middle, and the planet's cells (about 460 m, a different lattice) beat against the nodes' 500 m in stripes a few nodes apart. Only the relief shows them; the core's shading would too. A node that took the mean of its sixteen points' heights would not stripe; the cuts read single cells, so it waits for 5b.
- **The side pictures pair the climate with the core's ore**: the core draws no climate, so the fourth row sets the globe's Köppen panel beside the core's ore.
- **The frontier is drawn faintly** in the pictures (a dashed band two pixels wide): enough to read here, not a design for the game.

### The same planet every time

`tests/same.rs` is unchanged: `the_same_hand_over_whatever_the_threads` still finds `Flat::fingerprint` the same in one, five and sixteen threads, and the fingerprint now takes in what was read again (`reread_m`) and the frontier. The cuts are found one way of the planet after another in the planet's own order, so the threads cannot change them. `tests/flat.rs`, `the_area_handed_over_keeps_the_planet`, now lays seeds 1 and 3 of a small planet on the north-up frame from `flat::played`, and checks also that no node is lowered by more than 50 m, that lowland A, B and lowland C on the flat grid are the promised within a point, that the frontier holds every node of the edge once with its kind, and the water in and out across it as the checks count it, and that the core's landscape frame still takes the area turned. Coal and iron are held within 6 per cent there, not 3: the small planet's cells are 5.7 km, and the frame's edge cuts them.

## Stage 5a3: the ground read smoothly, on deep time's land

Built on 4 December 2026, in `src/flat.rs` and the example and test beside it: nothing in the core or the viewer was touched, and no run of the game moves. Since deep time A the planet's land is deep time's by default, so everything here is measured on it, beside 5a2's numbers on 4c's land. Stage 5a2 left the dry plateaus striped, two lakes standing off the planet's level and two lakes in two pieces each, and it asked whether nodes of 400 m would be worth their cost. All of it is answered here.

### The ground

Stages 5a and 5a2 read each node's ground from the one planet cell under its middle. The planet's cells (about 460 m) lie at an angle to the nodes (500 m), so the ground stepped from cell to cell in diagonal stripes a few nodes apart, and on slopes in a chequer.

The rule now (`Ground::Smooth`, in `Rules::DEFAULT`, which `hand_over` uses):

1. **Dry ground is read smoothly.** A dry node's height is the planet's water surface read bilinearly between the four cell middles round the node's middle, on the cube face's own grid (`Grid::stencil`, smooth across the cube's edges): a lake's cell gives its level, a sea cell 0 m, a dry cell its ground.
2. **Water keeps its own cell.** A node under the sea or a lake keeps its nearest cell, so that a level stays flat; so does a node on a river's cell (the planet's 2 m³/s or more), so that the river keeps its valley's floor and its course. Without this the first runs lost the rivers: a valley's floor read a share of its walls, and the share of river nodes whose discharge is within a tenth of the planet's fell from 0.98 to 0.87 on seed 8.
3. **Rock, cover, ice and riches** are read as before, at the nearest cell and the sixteen points.
4. **5a2's cuts run on it**, with three changes that only smooth ground needs. The planet's ways are laid upstream first (the reverse of the planet's own order), and each way starts at the nodes where the water above came in, at their level, rather than at the cell's lowest node: on smooth ground a cell's nodes no longer stand at one height, and a way laid from the wrong node left a little dam inside its own cell. The lower end of a way is any node holding one of the cell's sixteen points, not only a node its middle lies in. And a node may be read again at its own cell, which on smooth ground is lower than the mean it stood on.

5a2's rule is kept, to the bit, as `Rules::STAGE_5A2`; `hand_over_by` takes any `Rules`, and `--ground nearest` and `--compare-ground` in the example draw and count either.

### The measure

`Flat::speckle(&Worn, 20.0, 1.0)` takes each dry node's departure from the mean of its four side neighbours, on land the hand-over neither cut, read again nor raised, off the planet's rivers (nor beside any such node). It gives the root mean square and the share more than a metre off over all that land, and apart over the land the planet has gentle: where a node's cell and its eight neighbours are all dry and their surfaces span less than 20 m. There the planet is smooth at its own scale, so roughness at a node's scale is the reading's. Beside it, the planet's own departure on those same cells, each from its own four neighbours.

On deep time's land, seeds 1 to 8: gentle land, root mean square in metres, by the nearest cell (5a2), smooth (5a3), smooth on nodes of 400 m, and the planet's own; then all the measured land, the same three.

| seed | gentle: nearest | smooth | smooth, 400 m | the planet's own | all land: nearest | smooth | smooth, 400 m |
|---|---|---|---|---|---|---|---|
| 1 | 3.21 | 2.28 | 1.43 | 2.36 | 20.3 | 13.0 | 9.2 |
| 2 | 2.58 | 1.55 | 1.07 | 1.52 | 25.8 | 16.0 | 11.6 |
| 3 | 2.55 | 1.55 | 1.10 | 1.74 | 12.7 | 7.8 | 5.7 |
| 4 | 2.89 | 1.84 | 1.27 | 2.02 | 14.2 | 8.9 | 6.4 |
| 5 | 2.99 | 1.94 | 1.32 | 2.30 | 13.2 | 8.2 | 6.0 |
| 6 | 2.21 | 1.43 | 0.96 | 1.52 | 14.2 | 9.3 | 6.6 |
| 7 | 3.05 | 1.63 | 1.16 | 1.93 | 10.3 | 6.4 | 4.7 |
| 8 | 3.88 | 2.49 | 1.62 | 2.47 | 29.5 | 19.4 | 14.2 |

Read smoothly, the ground departs from its neighbours about as much as the planet does from its own (2.3 against 2.4 m on seed 1, 2.5 against 2.5 on seed 8): that is the land's own curve. Read from the nearest cell it departed by half again as much, and the excess was the stripes. The share of gentle nodes more than a metre off falls from 0.34 to 0.66 by the nearest cell to 0.24 to 0.57. In the close view of seed 3 (`zoom-03-before.png` and `zoom-03-after.png`, the same 36 cells and the same light) the stripes across the plateau are gone, and so is the chequer on the slopes below it.

### The lakes

5a2 left, on 4c's land, a lake on seed 2 standing 29.5 m above the planet's and one on seed 6 4.4 m above it, and two of seed 6's lakes each in two pieces. Deep time's land showed a third fault of the same family. The causes:

- **Lakes raised by a plug.** In both, the lake's outlet is held by a node, but further down its way out the planet's valley is narrower than a node and falls more than 50 m; 5a2's cap cut 50 m there, the flood filled the hollow behind to its spill, and the lake rose with the hollow.
- **Lakes in pieces.** Seed 6's two lakes narrow to a neck one cell wide across the grid's diagonal, where the nodes read the dry cells on either side, so each lake was laid as two pieces, both at the planet's level.
- **A valley at the frame's edge.** On deep time's land seed 6 has a lake at 2.4 m in a coastal valley that runs along the frame's edge to a sea beyond it. The frame's edge let water out only where the planet's way left the frame before it reached the sea, so this valley had no way out and the flood filled it to its walls: by 5a2's rule the lake stood 191.7 m high.

The mends. On smooth ground every way carries the level of the lowest lake its water has come through, and no node on it is left above that level, however deep it must be cut: below a lake the 50 m cap gives way, so a lake is never raised by a plug, and a notch is cut instead (on 4c's seed 2, one node by 54.7 m). A dry node one of whose sixteen points lies in a lake, and which touches two pieces of that lake, is read at the lake's cell, so a neck one node wide is joined (`Flat::joined`). And, by both rules, water that reaches a sea beyond the frame leaves across the edge there (`END_EDGE`).

On deep time's land every lake on every seed now stands at the planet's level, to the centimetre. On 4c's land seeds 2 and 6 have none moved (5a2: 29.5 and 4.4 m). What is left: a lake whose neck is two nodes wide is still laid in pieces (seed 7 has 21 lakes on the flat grid against the planet's 19, seed 8 17 against 16, 4c's seed 6 21 against 19; by 5a2's rule 27, 18 and 21); and a lake of a cell or two that no node's middle falls in is not on the grid (4c's seed 2, a lake of one cell at 2,471 m; the example now names such lakes). Its water still runs on.

### Numbers, on deep time's land

Seeds 1 to 8 at the defaults, handed over by 5a3's rule. Riches: coal and iron over the area, flat against planet. Rivers: the share of river nodes whose discharge is within a tenth of the planet's cell's, and the share whose way follows the planet's. Climates: the largest gap, in points, between lowland A, B and lowland C as the search promised them and as the flat grid holds them. Lowered: nodes cut or read again (of them cut), and the most in metres; none by more than 50 m on any seed. Raised: dry nodes the flood lifts, those by more than 50 m, and the most. Lakes: on the flat grid, the planet's in the frame, and those off the planet's level. Time: the hand-over on all threads and on one, in seconds.

| seed | faults, cells lost | coal, iron | land, flat and planet | coast km, flat and planet | rivers: within a tenth, follow | climates, points | lowered (cut), most | raised, over 50 m, most | lakes | time, s |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0, 0 | 1.013, 1.010 | 0.528, 0.528 | 1,149, 1,111 | 0.965, 0.992 | 0.3 | 1,289 (181), 50 | 34, 0, 24 | 4, 4, 0 | 0.28, 0.78 |
| 2 | 0, 0 | 1.008, 1.010 | 0.513, 0.512 | 2,052, 2,046 | 0.856, 0.965 | 0.2 | 1,393 (214), 50 | 81, 0, 31 | 1, 1, 0 | 0.38, 0.97 |
| 3 | 0, 0 | 1.012, 1.016 | 0.637, 0.638 | 1,082, 1,070 | 0.928, 0.991 | 0.2 | 1,555 (203), 50 | 40, 0, 23 | 2, 2, 0 | 0.26, 0.68 |
| 4 | 0, 0 | 1.012, 1.009 | 0.826, 0.827 | 1,407, 1,346 | 0.988, 0.995 | 0.2 | 1,946 (307), 50 | 62, 0, 13 | 6, 6, 0 | 0.31, 0.74 |
| 5 | 0, 0 | 1.014, 1.015 | 0.674, 0.673 | 1,160, 1,130 | 0.969, 0.993 | 0.1 | 1,631 (225), 50 | 47, 0, 36 | 1, 1, 0 | 0.41, 0.86 |
| 6 | 0, 0 | 1.009, 1.012 | 0.681, 0.681 | 2,289, 2,217 | 0.991, 0.996 | 0.2 | 1,696 (189), 50 | 37, 0, 12 | 5, 5, 0 | 0.31, 0.68 |
| 7 | 0, 0 | 1.010, 1.008 | 0.719, 0.720 | 1,086, 1,037 | 0.947, 0.974 | 2.5 | 3,220 (227), 50 | 79, 0, 15 | 21, 19, 0 | 0.28, 0.68 |
| 8 | 0, 0 | 1.002, 1.009 | 0.540, 0.540 | 1,486, 1,416 | 0.941, 0.995 | 0.3 | 1,277 (253), 50 | 47, 0, 43 | 17, 16, 0 | 0.40, 0.85 |

Beside 5a2's numbers on 4c's land (its table above): there, 247 to 772 nodes were lowered and 74 to 332 raised, 7 to 38 of them by more than 50 m and the most 83 to 331 m; the rivers within a tenth 0.90 to 0.98 and following 0.92 to 0.99; and four seeds had a lake lost, moved or in pieces. Here more nodes are lowered (1,277 to 3,220), nearly all of them read again by a few metres, since on smooth ground a valley's node stands a little above its own cell's water; no node is raised by more than 50 m on any seed, the most 43 m; the rivers keep to the planet's as well or better (within a tenth 0.86 to 0.99, following 0.965 to 0.996); every lake is at its level. By 5a2's rule on the same land: 213 to 823 nodes lowered, raised up to 179 m (5 to 36 nodes over 50 m on six seeds), the rivers within a tenth 0.82 to 0.99 and following 0.92 to 0.99, seed 6's lake 191.7 m high (133.5 m once the edge is mended, the rest a plug's), and 27 lakes on seed 7's grid against 19. On 4c's land 5a3's rule raises at most 3 nodes a seed by more than 50 m (the most 81 m, seed 6), against 33 and 38 by 5a2's on seeds 2 and 6.

The hand-over takes 0.26 to 0.41 s on all threads, a tenth of a second more than by 5a2's rule on the same land: the smooth reading, and the ways laid one at a time from where the water came in. Still nothing beside the planet's minute.

Seed 7's climates are 2.5 points off what the search promised (lowland A 17.8 promised and 16.8 laid, B 58.7 and 61.2; hot desert 12 and 17 per cent of the land), and the same by 5a2's rule on this land: not the ground's doing. Not looked into; on the other seven the gap is 0.1 to 0.3 points.

### Nodes of 400 m, or 500 m

The example lays every seed a third way, smooth on five nodes to a cell's side (`--compare-nodes 5`; nodes of 400 m, 420 by 600). Beside the 500 m of the default (raised: nodes by more than 50 m, and the most in metres):

| seed | gentle rms, 500 m and 400 m | lowered, 500 and 400 | raised, 500 and 400 | rivers within a tenth, 500 and 400 | follow, 500 and 400 | lakes, 500 and 400 | faults at 400 m |
|---|---|---|---|---|---|---|---|
| 1 | 2.28, 1.43 | 1,289, 1,443 | 0 (24), 0 (35) | 0.965, 0.964 | 0.992, 0.993 | 4, 4 | 0 |
| 2 | 1.55, 1.07 | 1,393, 1,727 | 0 (31), 1 (57) | 0.856, 0.963 | 0.965, 0.991 | 1, 1 | 1 |
| 3 | 1.55, 1.10 | 1,555, 1,712 | 0 (23), 0 (12) | 0.928, 0.917 | 0.991, 0.995 | 2, 2 | 0 |
| 4 | 1.84, 1.27 | 1,946, 2,161 | 0 (13), 0 (18) | 0.988, 0.982 | 0.995, 0.999 | 6, 6 | 0 |
| 5 | 1.94, 1.32 | 1,631, 1,710 | 0 (36), 0 (14) | 0.969, 0.976 | 0.993, 0.994 | 1, 1 | 0 |
| 6 | 1.43, 0.96 | 1,696, 1,826 | 0 (12), 0 (28) | 0.991, 0.992 | 0.996, 0.998 | 5, 5 | 0 |
| 7 | 1.63, 1.16 | 3,220, 4,038 | 0 (15), 0 (14) | 0.947, 0.914 | 0.974, 0.985 | 21, 23 | 0 |
| 8 | 2.49, 1.62 | 1,277, 1,352 | 0 (43), 0 (45) | 0.941, 0.931 | 0.995, 0.996 | 17, 18 | 0 |

At 400 m the hand-over takes 0.33 to 0.50 s and the `Flat` holds 28.0 to 28.3 MB, against 0.26 to 0.41 s and 19.3 to 19.6 MB. The fault on seed 2 is one node where the water's surface rises downstream; not looked into.

What 400 m would cost the game, read in the core and the viewer on 4 December 2026, changing nothing:

| place | what it assumes | what `fine` 5 needs |
|---|---|---|
| the core's `LandParams::fine` and `landform::build_relief_to` | "even, 2 to 8": the fineness is forced even (`P.fine.clamp(2, 8) & !1`), and the eroder's coarse grid has half of it | the rule changed to let 5 through with the globe on (the eroder is bypassed then), the island's path kept to the bit; a quarter of an hour |
| the core's per-node arrays (`Landform`: height, rock, lake, flow, wet; about 12 bytes a node) | nothing | 161,280 nodes become 252,000, 1.9 MB become 3.0; the routing, the wet ground, the rivers and the lakes take about 1.6 times as long |
| the viewer's `world::VRES` (8 vertices a cell, 250 m) and `newland/ground.rs` | a whole number of vertices to a node: `tide_side` and `smooth_narrow_shores` take `VRES / fine`, and 8 / 5 is 1 in whole numbers, so a node's middle vertex is misplaced | VRES 10 (a mesh 1.56 times as large, every frame) or those two rewritten in fractions; an hour or two, and the shores looked at again |

**The recommendation: stay at 500 m (`fine` 4) for 5b.** The stripes were the reading, not the size of the nodes: read smoothly, nodes of 500 m depart from their neighbours no more than the planet does from its own. What 400 m adds is a third less departure on gentle land, and that is the land's curve seen over a shorter step, not detail: the planet's cells are 460 m, so nodes finer than that only interpolate between them. The rivers are no better on most seeds (on seed 2 they are, 0.96 against 0.86 within a tenth; on seeds 3, 7 and 8 a little worse), and lakes split more. Against that it costs a change in the core's rule for `fine`, the viewer's mesh or two of its shore functions, half as much memory again in the `Flat` and the core, and on seed 2 a fault and a plug over 50 m where 500 m has neither. If the game later wants finer ground than the planet has, `fine` 8 (nodes of 250 m) is the step both the core and the viewer already take, and the detail would have to come from somewhere other than the planet's cells.

### For stage 5b: the switch (what 5a3 changes)

5a2's plan stands, with these changes:

- The hand-over reads the ground smoothly by default; the adapter needs nothing more for it, and `Flat::ground_m` is what the core's relief takes.
- **Risk 3, the plugs, is much smaller.** On deep time's land, now the default, no node is raised by more than 50 m on any seed (the most 43 m), and no lake stands off the planet's level; on 4c's land at most 3 nodes a seed are raised by more than 50 m. Below a lake a way may be cut a little more than 50 m. The way out it named through `fine` 5 is dropped (above); `Cuts { deepest_m: f64::INFINITY, ..Cuts::DEFAULT }` is still there if canyons are wanted as notches.
- The frontier's outflow now also counts the water that runs along a valley to a sea beyond the frame (`Frontier::outflow`, `END_EDGE`): the core lets it leave there, as at every other `END_EDGE` node.
- The hours are unchanged.

### Pictures

`zoom-03-before.png` and `zoom-03-after.png` (`--zoom 20,50,56,86`) show the same 36 cells of seed 3 on deep time's land, the plateau and the range below it, read from the nearest cell (5a2) and smoothly (5a3), at the same camera and light; red tints nodes lowered 10 m or more, blue those raised. `atlas-1-8.png` has every seed's area on deep time's land, north up. `flat-03.png` and `flat-08.png` are 5a2's four panels, and `side-03.png` and `side-08.png` set them beside the core's own islands of the same seeds, as before.

What they show. In the close view the plateau's diagonal stripes are gone and the slopes below it are no longer chequered; the red specks are nodes read again, along the rivers and a few on the range, and one or two small blue ones are nodes raised in the range's foot. In the atlas every plateau is smooth (seeds 3 and 5 show it best, which 5a2's rule striped on this land), the rivers lie in their valleys, and seed 6's coastal valley at the frame's foot is a lake at the planet's 2.4 m running out to the edge. Seed 7's two white lakes are salt. Beside the core's islands the globe's land is still larger, drier and rougher in its ranges, and now smooth where the planet is smooth.

### What looks wrong (stage 5a3)

- **Lakes in pieces where the neck is two nodes wide**: seed 7 has 21 on the flat grid against 19, seed 8 17 against 16. Joining wider necks would read more dry nodes as lake; left for now, since each piece stands at its level and spills as the lake does.
- **Many nodes read again**: 1,277 to 3,220 a seed, most by a few metres along the rivers (red in the close view). That is the smooth ground meeting the planet's water, not cutting; only 181 to 307 a seed are cut.
- **Seed 7's climates** are 2.5 points off the promise, by either rule (above).
- **The small test planet** (cells of 5.7 km) has river cells eleven nodes across, read flat; its gentle land is nearly all river cells, so `tests/flat.rs` measures the land only, and the gentle land is measured on the real planet.
- **The dry areas** still look thinly watered beside the core's islands, as 5a2 said; that is the climate.

### The same planet every time

`Flat::fingerprint` takes in nothing new (`Flat::raised_m` and `Flat::joined` are kept out of it), so `tests/same.rs` is unchanged and still finds the hand-over the same in one, five and sixteen threads: the ways are laid in the planet's own order, the necks joined in passes over the nodes in their order, and the smooth reading is each node's own. `tests/flat.rs` now also checks that every lake on the flat grid stands at the planet's level to the centimetre, that 5a2's rule still hands over with no faults, and that the measured land departs from its neighbours less than a fifth as much as by 5a2's rule.

## Knobs for players

Her note of 3 December: "make sure to identify interesting tunable parameters that players can mess around with. It's absolutely fine if extreme values or combos of values make some weird globes". The start page's globe (stage 6) is to show them. They are in `src/knobs.rs` (`KNOBS`): twenty-five, twelve from stages 1 and 2, five from stage 3, two from stage 4a, three from stage 4b, one from stage 4c and two from deep time A, each with a player's name, the settings it moves, a default and a range. `Knob::set` clamps a value into the range, rounds a whole knob, and takes a value that is not a number as the default, so a knob can make a strange planet but never a broken one. Every knob at its default leaves the settings as they were, to the bit (a test). `examples/globe.rs` takes them as `--knob radius=600,rain=2`, and any setting at all by its name as `--set climate.tilt_deg=40` (`Settings::set`, unclamped, for tuning).

Two settings are new, for knobs the sky did not have: `Sky::warmth_c`, today's world against Earth's at the equator (twice it at the poles), which every era's warmth and the glacial maximum's are read against; and `Sky::rain`, which multiplies every month's rain. At their defaults, 0 and 1, they change nothing.

Seed 1 at each knob's ends is drawn in `knobs.png` (the example `knobs`, `--sheet`); the shares of land in Köppen's groups and the ice are from the same runs. A knob's ends are where the planet is strangest and still whole.

| knob | settings it moves | default | range | what its ends make (seed 1) |
|---|---|---|---|---|
| Planet size, km | `radius_km`; below 350 km also `n`, the plates' grid, in proportion (256 at 350 km), and the land's share up to its least | 350 | 150 to 1,500 | 150: half the ball is land (the least it keeps, below), an area spans 90 degrees, a fifth of the land under ice. 1,500: many small continents, and an area crosses only 9 degrees, so one climate to a game |
| Land, share | `land_share` (the sea's level), at least 150,000 km² | 0.30 | 0.10 to 0.90 | 0.1: scattered continents in a world ocean, more of it tropical (A 26 per cent). 0.9: the sea sinks to the old ocean floor, the land stands up to 10 km, and half of it is under ice |
| Continents, share | `continental_share` | 0.36 | 0.05 to 0.85 | 0.05: the old continents stand as high icy plateaus among raised ocean floor. 0.85: low, flat continents and narrow seas |
| Plates | `plates` | 7 | 2 to 20 | 2: one long continent, dry at heart (B 47). 20: many small blocks; polar land 20 per cent on seed 1 and 28 to 42 on seeds 2 to 4 (at 30 plates, three fifths) |
| Plate speed, times | `speed_min_km` and `speed_max_km` together (50 and 140 km an era at 1) | 1 | 0.2 to 3 | 0.2: the first continents barely part. 3: they cross the ball and pile into high belts, two thirds of the land polar |
| Age, eras of 50 Myr | `eras` | 10 | 1 to 12 | 1: the first supercontinent just broken into rafts. 12: gathered and broken again |
| Hotspots | `hotspots` | 4 | 0 to 40 | a subtle knob: more hotspots thicken the crust they pass and shift the coasts a little |
| Supercontinents | `supercontinents` (0 lets the seed choose) | 0 | 0 to 2 | 1: one land breaking up, drier (B 53). 2: two lands far apart |
| Axial tilt, degrees | `climate.tilt_deg` | 23.4 | 0 to 90 | 0: no seasons, caps of ice and tundra (E 41). 90: wild seasons, much of the land continental (D 38) and almost no ice |
| Warmth, °C | `climate.warmth_c` (new), and with it every era's and the glacial maximum's | 0 | -20 to +20 | -20: a snowball, every scrap of land polar and four fifths under ice. +20: a hothouse desert (B 75), no ice, and the best area near 60 degrees |
| Rain, times | `climate.rain` (new) | 1 | 0.1 to 4 | 0.1: four fifths desert, the rest polar. 4: the deserts gone (B 4), forest and wet tropics |
| Sky squeeze | `climate.squeeze` | 1 | 0 to 1.5 | 0: Earth's distances on the small ball, every coast maritime, almost no D and more tundra. 1.5: even small lands dry at heart |
| Islands, times | `volcano` (stage 3) | 1 | 0 to 2 | 0: hardly an island, the planet of stages 1 and 2 to the bit. 2: long chains of high volcanic islands off the trenches and over the hotspots |
| Coal, times | `rock.coal`: how much of the swamps of the wet tropics lay coal, and how rich | 1 | 0 to 3 | 0: no coal at all. 3: coal under every wet tropical lowland and foreland of the past |
| Ore, times | `rock.riches`: how much of the noise's range lays iron, copper, gold, lead, zinc and tin, and how rich | 1 | 0 to 3 | 0: no metal ore. 3: ore through most old shields, granites and belts |
| Oil, times | `rock.oil`: which black shales give oil, and how many layers up it rises | 1 | 0 to 3 | 0: no oil or gas. 3: every black shale gives it, risen up to seven layers |
| Wear, times | how long the rivers have worked (`wear.myr_coarse`, `wear.myr_mid`, `wear.myr_fine`, 12, 3 and 1 Myr at 1; stage 4a; the ranges are lifted no higher for it), with `rock.wear` (0.3 at 1) and `rock.strip` | 1 | 0 to 3 | 0: the plates' land as they left it, smooth and high (mean 884 m), young sediment over everything, lakes 1.8 per cent of the land in its hollows. 3: deep valleys, low land (mean 472 m, median 146), the old basement and the belts' roots bared |
| Young ranges, times | with deep time (the default), `deep.young`: how fast the last era's ranges rise through the 500 m wear's 16 Myr, times the plates' own rate of thickening (deep time B); without it, `wear.uplift` and `wear.uplift_max` together (10 m a Myr for each km of crust the last era added, at most 120, at 1; stage 4a) | 1 | 0 to 3 | With deep time, 0: the young ranges rise no further and wear down where they stand (seed 1's highest 5.1 km, mean 715 m). 3: they rise three times as fast into sharp walls (highest 9.7 km, mean 856 m). Without it, 0: highest 4.2 km, mean 589 m, no lake left; 3: the highest 9 to 10 km on seeds 1 and 3 |
| River load, times | `wear.deposit`: how much of what rivers carry they drop where they slow (stage 4a) | 1 | 0 to 3 | 0: rivers carry everything to the sea and cut bare rock (alluvium 1.6 per cent of the dry land). 3: broad plains of alluvium along the rivers (18.6 per cent); the heights barely move, so its row of the sheet is drawn as rock |
| Ice ages, °C | `climate.glacial_c`: how much colder an ice age is at the equator (twice it at the poles), for the glacial maximum's climate and every glacial phase of the wear (stage 4b) | 6 | 0 to 15 | 0: no colder phases, only today's ice, though the sea still falls: no fjords, the lakes fewer than with no ice at all (0.07 per cent on seeds 1 and 3). 15: thick cold-based ice over the cold coasts, lakes 0.5 per cent of the land |
| Sea's fall, m | `climate.glacial_sea_m`: how far the sea falls in an ice age (stage 4b) | 120 | 0 to 300 | 0: the sea at one level, the fjords kept and the drowned river mouths gone. 300: the troughs and valleys drowned deeper and further inland |
| Ice-age cycles | `ice.cycles`: glacial and interglacial phases in turn over the wear's last two grids (stage 4b) | 4 | 0 to 8 | 0: today's climate and sea throughout, only today's ice and the waves, a coast as 4a's. 8: a glacial phase in nearly every other step, the cost 1.4 times the default's in processor time |
| Wandering rivers | `wear.wander`: how freely each stream picks its way down among the lower neighbours, weighted by their slopes (stage 4c) | 1 | 0 to 4 | 0: every stream takes the steepest way, straight valleys in rows down every slope (the comb of stages 4a and 4b). 4: streams wander almost at random downhill and gather into fewer, more crooked rivers |
| Deep time | `deep.on` and `deep.time`: how long the rivers wear every era of the plates, as a share of each era's 50 Myr (deep time A) | 1 | 0 to 2 | 0: stage 4c, the plates' land worn only for its last 16 Myr, high, old belts standing above the shields, no lowland shelves (mean 761 m on seed 1). 2: every era worn twice as long, low land (584 m), broad shallow shelves and inland seas, a large lake in a dry heart (lakes 1.3 per cent) |
| Stiff crust | `deep.flex_km` and `deep.flex_sea_km` together (40 and 80 km at 1): how widely the land rises as it is worn, and the shelf sinks under its load (deep time A; nothing with deep time at 0) | 1 | 0.25 to 3 | 0.25: each range rises under its own wear and stands sharper and higher. 3: the rebound is shared across a continent, ranges wear down over lower land (mean 703 m against 771) |

Three more were tried and dropped, since a player could not see them move the planet: how much of a collision piles up (`belt_keep`; the belts are held to 65 km of crust, so the highest peak moved from 3.8 to 4.3 km), the monsoons' strength (`climate.monsoon`, 0 to 5: the groups moved by a point) and the ice ages' depth (`climate.glacial_c`, 0 to 15: the ice today moved from 7.5 to 7.7 per cent, since the glacial ice lingers only where today's summers stay below 3 °C). The last came back with stage 4b, whose ice carves the land in every glacial phase: it is now the knob "Ice ages".

The settings for tuning (every bell's width and threshold, the steps, the eras' length, the arcs, rifts and welds, the swells, the hotspots' strength, every one of Earth's distances in the sky, the ITCZ's swings, lift and lee, the currents, the ice's thresholds, the draw of the eras' warmth) stay settings and are not knobs. So do the grids' sizes, which set the cost and not the planet.

### Safe at the ends

The example `knobs` (its head lists its modes) makes each knob alone at its two ends on seeds 1 to 4 at the default grid, a dozen planets with every knob drawn at random (each at its low end, its high end or anywhere between, a third of the time each), and the sheets. A run fails if it panics, if any field is not a finite number or the past has a record unset (`knobs::faults`), if it holds no area of 240 by 168 km that is half land (a later stage could not place a game), or if it takes more than three times the default. `tests/knobs.rs` turns every knob to both ends on a small grid and checks the same fields.

None panicked or made a field that was not a number. What failed, and the mends:

- **No area to play** with land at 0.03 (no seed of four) and 0.06 (one of four), and on a planet of 150 km with a tenth of land. The land knob starts at 0.10 (an area on 12 seeds of 12), and a planet keeps at least 150,000 km² of land, about four areas (`knobs::least_land`): 0.53 of a planet of 150 km, 0.30 of one of 200 km.
- **A small planet was slow,** 1.9 to 2.6 times the default: the plates' rules are in km, and on cells of 0.86 km a belt spans more than twice as many cells. Below 350 km the plates' grid shrinks with the planet, so its cells stay about 2 km (`knobs::plates_n`); a planet of 150 km is now made in 7 to 9 s.
- **No squeeze was slow:** with Earth's distances the climate's tracers ran their cap of 400 steps a month. They now go at most once round the planet in January and half round in later months; at the default they need 159 and 76 steps of 256 and 128, so the default planet is the same to the bit.
- **Many eras beside no squeeze** were 3.1 times the default in processor time (15 eras with every costly knob at its end). The eras end at 12: the costliest corner is then 2.6 times.
- **Many plates beside the fastest speed** made little use of the processor's threads: 30 plates at 3 times the speed, with 12 eras and nine tenths land, took 54 s by the clock against the default's 17 (seed 12), though less processor time than the default. The plates end at 20: the same planet then takes 24 s.

**At 500 m, worn (stage 4a).** The example `wear` with `--knob-ends` makes and wears each knob alone at its two ends on seed 1 (all nineteen) and the wear's three on seeds 1 and 3, at the default grids; `knobs-wear.png` (`--knob-sheet`) draws the wear's three at low, default and high. None panicked, none made a field that was not a number or broke a rule of the water (`knobs::worn_faults`), and no wear took more than 2.2 times the default's on the clock (land at 0.9, the most land to wear; 1.45 times in processor time). Two ends built absurd peaks, and are mended: the wear at 3 lifted seed 1's highest to 14.4 km, since the ranges rose three times as long (now the lift is spread over the wear's years, `wear.lift_myr`); and the young ranges at 3 built a spire of 20.7 km on seed 3, where a dry basin's whole load was laid in its playa's lowest cell (now laid up to its lowest neighbour, the rest blown away): 9.0 km now.

The shared machine stalls now and then for minutes, so a run read as slow by the clock was timed again on its own, and the costliest corners were measured by processor time. Every knob at its default leaves the settings as they were, and the default planet's fingerprint on seeds 1 to 4 is the same as before the knobs, to the bit.

### Strange planets

`strange.png` holds four of the twelve random planets. The strangest is the fourth (seed 10): a planet of 1,500 km, nine tenths land, 8 °C warmer than Earth and with a wet sky, whose land is four fifths polar and two thirds under ice. Turning the land up lowers the sea to the old ocean floor, so the continents stand 5 to 10 km above it and their tops are cold whatever the warmth; only the valleys between them are tropical or desert. The others: a hot desert of raised ocean floor with the old continents as ice-capped tables (seed 1); a small planet lying on its side at -20 °C, whose ice is on its uplands while the tilted sun keeps lowland summers above freezing (seed 5); and a hothouse on its side, one young continent round a single inland sea, banded with cold-wintered continental climates (seed 8).

What surprised me: more land, more plates and faster plates all make the planet colder, through the height of the land; the tilt at 90 degrees takes the ice away almost everywhere (each pole has a summer under a high sun); and a large planet is quicker to make than the default, as its cells are coarser.


## Stage 5b: the game on a piece of a globe

Built on 4 December 2026, behind a switch born off: `land.globe`, turned on by the island's settings' `globe=1` (docs/rules/land.md, "Stage 5b: a piece of a globe", says the rule). Off, nothing moves: the core's tests pass, the gate's two sweeps against main's (`merged-game-f6-m` and `merged-landfall-f6-m`, main at c5f7c09c3) find 0 of 1,282 and 0 of 1,269 facts differing, and the golden hashes are as they were. On, a game is played on the area of planet N where island N would have been, north up, 84 cells by 120, its outer ring a frontier.

### What was built, against the plan above

- **The switch and the adapter**, as planned (`crates/isostate-core/src/globeland.rs`). The planet is the island's number, so island 3 is planet 3: there is no seed of its own to choose. The knobs ride in the island's settings text, `globe=1,rain=1.5,land=0.4`; with `globe=1`, a name the knobs and the island share (rain, coal) is the knob's. The island's hills, rain, meanders and lakes are refused on the globe, in words; its ore, stone, clay, woods, people and towns still act.
- **`make_water` split** at the height above the water: its second half is `landwater::draw_water`, the island's path the same to the bit.
- **Water that goes no further**: a closed lake or basin, or the frontier's own water, drains to itself, and the river that ends there ends `RiverEnd::Land`. Rivers from beyond the frontier come in with the planet's discharge.
- **The frontier** is the map's outer ring of cells: land that keeps its woods and nothing else, which no way may enter, so no town's market reaches it. The open sea is flooded from every water cell of the map's edge, every piece of land is kept, and water the flood misses is sea if three cells or more. The first towns and landfall's harbour already keep three cells off the edge.
- **Coal and iron** from the planet's rock columns (`Flat::riches`), a cell's mean over its dry nodes, times 4 (`COAL_SCALE`, `IRON_SCALE`), cut at the island's 0.18 and 0.15. Not calibrated beyond a look: see the numbers.
- **The climate carried**: `Landform::climate`, a `globeland::Months` (temperature, rain and runoff by month, Köppen class, latitude, for every cell), kept out of saves and run files. For a catalogue of climates: for cell `c`, `m.season(c, tilt_deg)` with `m = world.landform.climate` (`globeland::season`, since stage 5c1; this line named `isostate_globe::Climate::of` until then, which is the catalogue's own and not the globe crate's).
- **The cache**: the area a planet hands over, kept as `planet-<island>-<hash>.bin`, 9.5 to 9.7 MB, the hash of the format, the island, every setting the knobs make and (since 15 December 2026, in the version's place) a key of the code that makes a planet, taken at build time (docs/RELEASING.md, "How a planet is named"). The viewer keeps it in `<saves>/planets`; elsewhere `ISOSTATE_GLOBE_CACHE` or the temporary folder. Read back in 0.01 s, the same land to the bit; a saved game is played again from it, and made again if it is gone. One planet at a time in a program.
- **The wait**: a planet took 63 to 74 s by the clock on seeds 1 to 8 (the work build, a busy machine). The planet crate is built at full speed in the viewer's dev build too (`[profile.dev.package.isostate-globe]`). Its progress is a line of its own (`isostate_globe::progress`): "the plates, era 3 of 5", "the rivers' wear, grid 2 of 3".
- **The start page**: World (Island, or Piece of a globe) heads the Land group. On the globe nine knobs take the place of the island's hills, rain, meanders, lakes and coal: planet size, land, warmth, rain, young ranges, deep time, stiff crust and wandering rivers, and the planet's coal under Riches. Each has steps inside its range, a number can be typed, and its tooltip says what it does in three short sentences, its range, the planet's own value and its name in `--island`. Every other knob is reachable by name on the command line (`globe=1,tilt=40`) and kept with the page's choices. The small map draws the area north up at one scale (2.1 pixels a cell) at the left, the whole planet at the top right with the area outlined, and a line under it: where the area lies ("27° N, 160° E, on a planet of 350 km radius"), or while the planet is made, how far that has gone. Begin waits on the page until the planet is kept, saying so at the foot; Escape lets it go. The map's thread makes the planet, so it is not made twice.

### Numbers: eight areas played

Seeds 1 to 8 at the defaults, the game's rules, six families, the settled start and landfall, 1750 to 2050 (`sweep --island globe=1 --end-year 2050 --standing`), beside today's islands under the same (`reports/go/globe-5b/globe` and `island`). No run failed its money check or panicked; a run took 100 to 110 s, as an island's does.

First the land, before any run (`examples/globe_land.rs`): land cells, the share that is mountains by the core's rule, fertile cells (over 0.5), the mean height of the land, coal and ore cells, river lines (those ending on the land), and the area's place.

| seed | where | land | mountains | fertile | mean height | coal, ore cells | rivers (on land) |
|---|---|---|---|---|---|---|---|
| 1 | 25° N, 74° E | 5,435 / 5,783 | 73% / 11% | 647 / 4,221 | 547 / 107 m | 882, 248 / 526, 688 | 157 (14) / 215 |
| 2 | 27° S, 136° E | 5,155 / 5,852 | 66% / 10% | 838 / 4,164 | 604 / 110 m | 297, 116 / 378, 538 | 224 (11) / 239 |
| 3 | 27° N, 160° E | 6,626 / 5,847 | 72% / 10% | 1,239 / 4,283 | 793 / 103 m | 513, 216 / 269, 437 | 208 (18) / 242 |
| 4 | 25° S, 106° W | 8,672 / 5,845 | 54% / 10% | 2,211 / 4,162 | 614 / 106 m | 371, 367 / 370, 526 | 204 (28) / 226 |
| 5 | 25° N, 46° W | 5,384 / 5,807 | 61% / 11% | 885 / 4,202 | 643 / 110 m | 184, 105 / 457, 641 | 181 (9) / 226 |
| 6 | 23° N, 14° W | 5,206 / 5,815 | 60% / 10% | 1,047 / 4,368 | 578 / 95 m | 905, 253 / 492, 662 | 313 (26) / 238 |
| 7 | 19° S, 3° E | 6,167 / 5,824 | 47% / 11% | 1,890 / 4,180 | 374 / 108 m | 968, 605 / 439, 642 | 88 (10) / 236 |
| 8 | 19° S, 86° E | 5,185 / 5,793 | 76% / 10% | 257 / 4,128 | 668 / 112 m | 270, 505 / 427, 567 | 247 (21) / 227 |

(globe / island; the planet's Köppen groups on its land are 13 to 33 per cent A, 22 to 67 B, 16 to 41 C, under 10 D, under 4 E; no ice on any area.)

Then the runs, globe / island:

The settled start:

| seed | people 1800 | 1900 | 2000 | 2050 | towns 2050 | real wage 1900 | 2050 | output a head 1900 | 2050 | coal 1900 | iron ore 1900 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 142k / 171k | 359k / 586k | 619k / 1,240k | 427k / 957k | 9 / 15 | 3.22 / 2.94 | 9.58 / 7.84 | 10.1 / 9.8 | 25.8 / 20.7 | 706k / 867k | 12,659 / 28,068 |
| 2 | 166k / 180k | 504k / 602k | 1,118k / 1,239k | 881k / 947k | 7 / 22 | 2.98 / 3.23 | 7.49 / 4.28 | 9.8 / 10.9 | 19.6 / 12.4 | 1,040k / 902k | 23,652 / 43,846 |
| 3 | 158k / 166k | 484k / 584k | 910k / 1,115k | 606k / 900k | 12 / 13 | 4.41 / 2.98 | 10.10 / 7.83 | 12.0 / 9.9 | 24.3 / 20.5 | 900k / 703k | 26,718 / 36,119 |
| 4 | 166k / 167k | 489k / 523k | 878k / 978k | 729k / 810k | 11 / 16 | 4.28 / 3.16 | 12.60 / 8.92 | 13.0 / 9.3 | 29.1 / 19.8 | 933k / 751k | 29,089 / 29,491 |
| 5 | 151k / 167k | 394k / 535k | 752k / 907k | 588k / 710k | 10 / 12 | 3.19 / 3.33 | 11.66 / 10.58 | 10.9 / 10.5 | 30.6 / 27.6 | 597k / 871k | 15,509 / 40,218 |
| 6 | 164k / 179k | 566k / 648k | 1,111k / 1,260k | 877k / 998k | 15 / 22 | 3.86 / 3.18 | 4.25 / 4.00 | 12.5 / 10.7 | 11.1 / 10.9 | 1,311k / 1,037k | 45,214 / 46,893 |
| 7 | 165k / 168k | 567k / 597k | 1,134k / 1,240k | 907k / 988k | 19 / 20 | 4.17 / 3.11 | 7.14 / 5.45 | 14.4 / 9.3 | 20.2 / 13.4 | 1,733k / 862k | 45,943 / 44,911 |
| 8 | 103k / 173k | 218k / 557k | 247k / 1,162k | 147k / 901k | 13 / 17 | 3.47 / 2.84 | 10.58 / 6.63 | 14.9 / 9.9 | 35.5 / 18.2 | 220k / 831k | 6,761 / 27,972 |

Landfall:

| seed | people 1800 | 1900 | 2000 | 2050 | towns 2050 | real wage 1900 | 2050 | output a head 1900 | 2050 | coal 1900 | iron ore 1900 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 42k / 45k | 341k / 504k | 1,617k / 2,058k | 1,619k / 1,845k | 14 / 20 | 1.80 / 1.11 | 2.46 / 1.25 | 8.5 / 8.8 | 9.5 / 7.8 | 864k / 1,009k | 20,050 / 38,038 |
| 2 | 43k / 52k | 505k / 571k | 2,754k / 3,073k | 2,088k / 2,754k | 9 / 13 | 1.33 / 1.22 | 0.48 / 1.03 | 7.4 / 8.4 | 2.5 / 6.4 | 1,244k / 1,025k | 32,967 / 37,308 |
| 3 | 24k / 61k | 206k / 749k | 796k / 3,757k | 769k / 2,902k | 18 / 14 | 1.60 / 1.12 | 2.22 / 0.42 | 6.6 / 8.5 | 7.4 / 2.9 | 246k / 956k | 9,654 / 43,906 |
| 4 | 29k / 59k | 256k / 598k | 1,133k / 2,455k | 980k / 2,224k | 20 / 16 | 1.86 / 1.17 | 1.02 / 1.27 | 7.6 / 9.1 | 3.2 / 8.1 | 490k / 942k | 16,730 / 39,062 |
| 5 | 35k / 51k | 372k / 621k | 1,818k / 2,947k | 1,453k / 2,421k | 18 / 18 | 1.46 / 1.09 | 0.63 / 0.88 | 8.0 / 7.8 | 3.2 / 5.4 | 511k / 957k | 18,647 / 44,579 |
| 6 | 46k / 54k | 542k / 525k | 3,087k / 2,208k | 2,455k / 2,156k | 13 / 14 | 1.57 / 1.29 | 0.65 / 1.54 | 8.5 / 9.5 | 3.0 / 9.2 | 1,549k / 1,097k | 38,395 / 37,080 |
| 7 | 50k / 53k | 528k / 545k | 2,709k / 2,276k | 2,745k / 2,085k | 13 / 16 | 1.55 / 1.32 | 1.53 / 1.73 | 8.7 / 9.0 | 7.0 / 9.3 | 1,814k / 1,137k | 29,483 / 34,870 |
| 8 | 17k / 64k | 104k / 729k | 374k / 3,587k | 384k / 3,115k | 16 / 14 | 1.67 / 1.15 | 3.23 / 0.97 | 6.4 / 8.6 | 10.1 / 5.5 | 98k / 1,429k | 2,955 / 51,316 |

Towns founded after the start, settled (`run` on each seed): 1 to 14 a seed, none on the frontier; the nearest stands two cells from it (seed 7, 1917). The first towns stand on dry upland as well as the coast: the opening view of seed 3 shows Nordale amid farms and a colliery town, Bramhope, founded in its first November.

### What the numbers say

- **It plays.** Sixteen runs to 2050 on eight planets, nothing failed, towns founded, coal and iron worked from the planet's own seams, the wage and output a head rising through the nineteenth century on every seed. On the settled start the globe holds 61 to 95 per cent of the island's people in 1900 (seed 8 39), and on six seeds of eight a higher real wage and output a head: fewer people on less good land, each better off. At landfall the colony is smaller in 1900 on seven seeds, larger on one; by 2050 seeds 6 and 7 hold more people than their islands.
- **The land is the trouble, and it is the core's reading of it, not the planet.** The core reads height in metres tuned to an island whose land stands 95 to 112 m on average, mountains above 380 m or 260 m of relief, fertility falling from 150 to 560 m, woods from 380 to 760 m. A piece of a globe stands 374 to 793 m on average, like Spain or Mexico, so 47 to 76 per cent of it is mountains by that rule (the island 10), and 6 to 53 per cent as many cells are fertile. Seed 8 (76 per cent mountains, 257 fertile cells) is where it shows: 218,000 people in 1900 against 557,000, and only 147,000 in 2050. A high plateau with rain is farmed on Earth; the rule should read the climate the cell has (`Landform::climate`: its growing season and its rain) and its slope, not its height above the sea. That is 5c's, before the globe is the default; no rule was added here to bring the numbers in line.
- **Coal and iron**: at 4 times the planet's grades, coal comes out within a factor of two of the island's (1900: 220k to 1,733k a year against 703k to 1,037k), and iron ore lower, two thirds of the island's on the mean (6,761 to 45,943 against 27,972 to 46,893). Iron's scale could be doubled; not done, since the core's iron is also the coal measures' ironstone, which the planet does not lay, and the measure wants the land's fault mended first.
- **Rivers**: 88 to 313 lines against the island's 215 to 242, 9 to 28 of them ending on the land in a closed basin or the frontier; navigable cells far fewer (17 to 128 against 101 to 194), since a river on high ground is steep.

### Pictures

In `.claude/night/shots/go/globe-5b/`: `start-globe-3.png` (the start page with the knobs, the small map and the planet beside it), `globe-1.png` to `globe-8.png` (the small maps of the eight areas three times as large, each with its planet and the area outlined; the viewer's ignored test `globe_maps` writes them), `open-globe-3.png` and `open-globe-8.png` (the opening views: Nordale among farms, Easthaven by an inlet), `town-globe-3-1900.png` and `town-globe-3-2000.png` (Nordale in 1899 with its railway, 476,000 people on the area, and in 1999 with towers, 916,000).

### What looks wrong (stage 5b)

- The height reading above, the worst.
- The small map shaded everything above 1,300 m white, as it does the island's tops, which on a piece of a globe was a third of the land on some seeds and read as ice where there is none (`start-globe-3.png`). Its colours are now spread two and a half times as high on the globe, which mends most seeds, but seed 3's spine, 2,500 m and more, is still drawn white (`start-globe-3.png`, `globe-3.png`). The map should colour a cell by its climate, as the planet's own picture does, not by its height; the planet's ice is not drawn on the area.
- The planets kept are never pruned: each new knob setting adds 9.6 MB to `<saves>/planets`.
- The settled start's 135,000 people are laid on any area whatever its land; on seed 8 they shrink to 103,000 by 1800.
- Nothing in the game yet says where the area lies or what the frontier is, but the start page's line under the map.

### For 5c

The economy to read the climate and the slope (fertility, woods, the mountains' cost), then the globe the default with the gate's areas chosen by what they cover, as the plan for 5c says; the iron scale looked at again after; the planets' folder kept to the newest few.

## Stage 5c1: the land read by its climate and its slope

Built on 4 December 2026, behind the same switch (`land.globe`), so nothing off it moves: the island's path through `landcells::make_world` is the same to the bit (`make_world` is now `make_world_in(.., None)`), the golden hashes of both starts did not move, and the gate's two sweeps find no fact differing. docs/rules/land.md, "Stage 5c1", gives the rule; this section says what it was for and what it found.

### Why

5b showed that the game plays on a piece of a globe, and that the core read its land wrongly. The core's land rules read height in metres tuned to an island whose land stands about 100 m on average: mountains above 380 m, fertility falling from 150 to 560 m, woods from 380 to 760 m. A piece of a globe stands 374 to 793 m on average, so 47 to 76 per cent of it was mountains and it had 6 to 53 per cent as many fertile cells. On the island those height rules stand for two things, the cold (the growing season shortens with height) and the roughness (steep land is hard to plough and to cross). On the globe both are known directly, from the cell's months and its slope.

### The rule

- **One function for a place's year**: `globeland::season(latitude, temperatures, rain, tilt)`, and `Months::season(c, tilt)` for a cell. It gives the four numbers the catalogue of living things asks of a place (the coldest month's mean, the warmest's, the degree-days over 5 °C, and the year's wetness, its rain over Thornthwaite's evaporation, as the catalogue defines it), with the year's rain, its evaporation and the water the plants use beside them. The evaporation is the globe crate's own (`isostate_globe::climate::thornthwaite`), on the planet's tilt. The catalogue can call it when it reads the globe.
- **Corn land**: the island's fall with height and its rain term give way to the year's growth against the island's: Lieth and Box's Thornthwaite Memorial model (1972), a year's growth from the water the plants use and give back (month by month the lesser of the rain and the evaporation), over the same of England's year (Central England's months, 1961 to 1990, 9.5 °C, and 800 mm), times how far the corn ripens (none below 600 degree-days over 5 °C, all from 1,100; barley and oats want about 1,000). A cell with the island's year keeps the island's corn land; the soil and its pattern, the slope's limit on the plough, the flood plain's silt and the marsh are the island's. The brief leaned to Lieth's Miami model, the lesser of a temperature term and a rain term. Its rain term reads the year's rain alone, so that 800 mm at 25 °C (a savanna) counts as wet as 800 mm in England. The areas lie at 19 to 27 degrees and a fifth to two thirds of their land is dry by Köppen, so the Memorial model, which reads warmth and water together through what the plants can use, is the better simple reading here. Nothing was fitted.
- **Dry land by a river**: the share of a cell on its river's flood plain uses all the water its warmth would take up, whatever the rain, so the Nile's valley is corn land in a desert.
- **The island's limits in rain** (sodden land from 1,000 to 2,200 mm, grass from 650 to 1,500, woods from 550 to 1,200) are read on the rain that would be as wet at England's evaporation: the cell's wetness times England's 626 mm.
- **Mountains** (what the core reads the flag for: no people, no new town, no farm land, the dearest ground to cross and to build on, no canal) where the relief inside the cell is over 260 m, as on the island, or the ground's mean slope is over 0.2, where the island's plough gives up, or the warmest month is under 10 °C, the tree line, where no corn ripens. Hills where the relief is over 50 m, as on the island. Height above the sea is not read. (A slope for hills, 0.05, was tried: it added a handful of cells to the relief's.) Every reader keeps to the flag; no way's cost reads slope here.
- **Woods** where trees grow (the warmest month from 9 to 11 °C, the year not arid: none under a wetness of 0.2, all from 0.65) and more where corn does not pay (steep or poor), in place of the island's band of height.
- **Grass**, which read height too, reads the warmest month at England's 6.5 °C a km for the island's cool uplands and bare tops, and none grows in a desert.

### Numbers: eight areas again

The land first (`examples/globe_land`, seeds 1 to 8), 5c1 / 5b / the island:

| seed | mountains | hills | fertile cells (over 0.5) | woods (over 0.5) |
|---|---|---|---|---|
| 1 | 783 / 3,951 / 631 | 3,946 / 1,334 / 1,466 | 2,626 / 647 / 4,221 | 3,809 / 2,527 / 5,589 |
| 2 | 1,437 / 3,416 / 573 | 3,224 / 1,665 / 1,673 | 1,713 / 838 / 4,164 | 3,780 / 2,802 / 5,668 |
| 3 | 926 / 4,773 / 575 | 3,750 / 1,323 / 1,409 | 2,155 / 1,239 / 4,283 | 3,174 / 2,738 / 5,628 |
| 4 | 784 / 4,708 / 603 | 5,167 / 3,337 / 1,543 | 2,301 / 2,211 / 4,162 | 3,478 / 4,809 / 5,656 |
| 5 | 755 / 3,286 / 637 | 4,027 / 1,878 / 1,472 | 1,656 / 885 / 4,202 | 3,197 / 2,954 / 5,615 |
| 6 | 1,838 / 3,145 / 610 | 2,674 / 1,693 / 1,182 | 1,818 / 1,047 / 4,368 | 4,018 / 2,997 / 5,650 |
| 7 | 189 / 2,909 / 636 | 3,268 / 2,436 / 1,464 | 2,260 / 1,890 / 4,180 | 1,785 / 3,825 / 5,641 |
| 8 | 1,803 / 3,950 / 606 | 2,942 / 1,221 / 1,609 | 876 / 257 / 4,128 | 2,931 / 2,371 / 5,584 |

Mountains are now 3 to 35 per cent of the land (5b 47 to 76, the island 10 to 11): most on seeds 6 and 8, whose land has more than 260 m of relief inside a cell on a third of it. Hills are 51 to 75 per cent (the island 20 to 29): the planet's land is rougher inside a 2 km cell than the island's. Fertile cells are 1.0 to 4.1 times 5b's and 21 to 62 per cent of the island's. The year's corn climate on the land has its median at 0.49 to 1.18 of England's, lowest on the dry seeds 4 and 7 (a median wetness of 0.37 to 0.39), and the slope cuts the rest. The warmest month is under 10 °C on 0 to 3.4 per cent of the land.

Then the sixteen runs to 2050 (`sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --island globe=1 --end-year 2050 --standing`), 5c1 / 5b / the island. No run failed.

The settled start:

| seed | people 1800 | 1900 | 2000 | 2050 | towns 2050 | real wage 1900 | 2050 | output a head 1900 | 2050 | coal 1900 | iron ore 1900 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 169k / 142k / 171k | 616k / 359k / 586k | 1,248k / 619k / 1,240k | 969k / 427k / 957k | 17 / 9 / 15 | 3.73 / 3.22 / 2.94 | 9.43 / 9.58 / 7.84 | 17.1 / 10.1 / 9.8 | 34.3 / 25.8 / 20.7 | 1,897k / 706k / 867k | 30,279 / 12,659 / 28,068 |
| 2 | 171k / 166k / 180k | 551k / 504k / 602k | 1,128k / 1,118k / 1,239k | 896k / 881k / 947k | 13 / 7 / 22 | 3.46 / 2.98 / 3.23 | 3.70 / 7.49 / 4.28 | 10.8 / 9.8 / 10.9 | 9.9 / 19.6 / 12.4 | 1,213k / 1,040k / 902k | 33,466 / 23,652 / 43,846 |
| 3 | 162k / 158k / 166k | 559k / 484k / 584k | 978k / 910k / 1,115k | 810k / 606k / 900k | 17 / 12 / 13 | 3.28 / 4.41 / 2.98 | 5.36 / 10.10 / 7.83 | 11.2 / 12.0 / 9.9 | 15.9 / 24.3 / 20.5 | 1,719k / 900k / 703k | 49,681 / 26,718 / 36,119 |
| 4 | 171k / 166k / 167k | 601k / 489k / 523k | 1,153k / 878k / 978k | 900k / 729k / 810k | 18 / 11 / 16 | 3.52 / 4.28 / 3.16 | 5.82 / 12.60 / 8.92 | 10.7 / 13.0 / 9.3 | 14.4 / 29.1 / 19.8 | 1,247k / 933k / 751k | 49,752 / 29,089 / 29,491 |
| 5 | 161k / 151k / 167k | 555k / 394k / 535k | 1,055k / 752k / 907k | 825k / 588k / 710k | 12 / 10 / 12 | 3.05 / 3.19 / 3.33 | 8.33 / 11.66 / 10.58 | 10.6 / 10.9 / 10.5 | 23.2 / 30.6 / 27.6 | 763k / 597k / 871k | 28,470 / 15,509 / 40,218 |
| 6 | 174k / 164k / 179k | 650k / 566k / 648k | 1,263k / 1,111k / 1,260k | 1,004k / 877k / 998k | 23 / 15 / 22 | 3.29 / 3.86 / 3.18 | 5.49 / 4.25 / 4.00 | 11.3 / 12.5 / 10.7 | 16.0 / 11.1 / 10.9 | 1,651k / 1,311k / 1,037k | 45,963 / 45,214 / 46,893 |
| 7 | 168k / 165k / 168k | 587k / 567k / 597k | 1,125k / 1,134k / 1,240k | 917k / 907k / 988k | 23 / 19 / 20 | 2.97 / 4.17 / 3.11 | 6.68 / 7.14 / 5.45 | 11.5 / 14.4 / 9.3 | 19.5 / 20.2 / 13.4 | 1,920k / 1,733k / 862k | 36,636 / 45,943 / 44,911 |
| 8 | 156k / 103k / 173k | 444k / 218k / 557k | 757k / 247k / 1,162k | 582k / 147k / 901k | 11 / 13 / 17 | 3.02 / 3.47 / 2.84 | 10.22 / 10.58 / 6.63 | 8.7 / 14.9 / 9.9 | 25.0 / 35.5 / 18.2 | 548k / 220k / 831k | 17,823 / 6,761 / 27,972 |

Landfall:

| seed | people 1800 | 1900 | 2000 | 2050 | towns 2050 | real wage 1900 | 2050 | output a head 1900 | 2050 | coal 1900 | iron ore 1900 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 30k / 42k / 45k | 341k / 341k / 504k | 1,219k / 1,617k / 2,058k | 1,082k / 1,619k / 1,845k | 20 / 14 / 20 | 1.43 / 1.80 / 1.11 | 2.17 / 2.46 / 1.25 | 7.9 / 8.5 / 8.8 | 9.7 / 9.5 / 7.8 | 867k / 864k / 1,009k | 14,317 / 20,050 / 38,038 |
| 2 | 61k / 43k / 52k | 819k / 505k / 571k | 3,988k / 2,754k / 3,073k | 2,664k / 2,088k / 2,754k | 9 / 9 / 13 | 1.07 / 1.33 / 1.22 | 0.56 / 0.48 / 1.03 | 7.6 / 7.4 / 8.4 | 4.1 / 2.5 / 6.4 | 1,864k / 1,244k / 1,025k | 62,402 / 32,967 / 37,308 |
| 3 | 49k / 24k / 61k | 504k / 206k / 749k | 2,102k / 796k / 3,757k | 1,872k / 769k / 2,902k | 17 / 18 / 14 | 1.28 / 1.60 / 1.12 | 0.80 / 2.22 / 0.42 | 8.3 / 6.6 / 8.5 | 4.2 / 7.4 / 2.9 | 1,414k / 246k / 956k | 32,432 / 9,654 / 43,906 |
| 4 | 43k / 29k / 59k | 425k / 256k / 598k | 1,034k / 1,133k / 2,455k | 764k / 980k / 2,224k | 20 / 20 / 16 | 1.35 / 1.86 / 1.17 | 0.68 / 1.02 / 1.27 | 5.0 / 7.6 / 9.1 | 2.1 / 3.2 / 8.1 | 1,091k / 490k / 942k | 33,088 / 16,730 / 39,062 |
| 5 | 48k / 35k / 51k | 660k / 372k / 621k | 2,527k / 1,818k / 2,947k | 1,825k / 1,453k / 2,421k | 15 / 18 / 18 | 1.02 / 1.46 / 1.09 | 0.53 / 0.63 / 0.88 | 7.6 / 8.0 / 7.8 | 3.9 / 3.2 / 5.4 | 1,114k / 511k / 957k | 41,684 / 18,647 / 44,579 |
| 6 | 58k / 46k / 54k | 695k / 542k / 525k | 2,862k / 3,087k / 2,208k | 2,626k / 2,455k / 2,156k | 16 / 13 / 14 | 1.30 / 1.57 / 1.29 | 1.49 / 0.65 / 1.54 | 9.6 / 8.5 / 9.5 | 9.1 / 3.0 / 9.2 | 1,989k / 1,549k / 1,097k | 39,132 / 38,395 / 37,080 |
| 7 | 61k / 50k / 53k | 804k / 528k / 545k | 3,380k / 2,709k / 2,276k | 2,738k / 2,745k / 2,085k | 13 / 13 / 16 | 0.88 / 1.55 / 1.32 | 1.15 / 1.53 / 1.73 | 5.7 / 8.7 / 9.0 | 6.4 / 7.0 / 9.3 | 2,614k / 1,814k / 1,137k | 60,882 / 29,483 / 34,870 |
| 8 | 47k / 17k / 64k | 401k / 104k / 729k | 1,473k / 374k / 3,587k | 1,196k / 384k / 3,115k | 13 / 16 / 14 | 1.30 / 1.67 / 1.15 | 1.86 / 3.23 / 0.97 | 8.4 / 6.4 / 8.6 | 10.0 / 10.1 / 5.5 | 590k / 98k / 1,429k | 19,793 / 2,955 / 51,316 |

### What the numbers say

These are rulers, not gates; what follows is the model's own answer.

- **The land holds people as an island's does.** On the settled start every area holds 80 to 115 per cent of its island's people in 1900 (5b: 39 to 95). Seed 8, 5b's worst, holds 444,000 in 1900 and 582,000 in 2050, where 5b's held 218,000 and 147,000; its island holds 557,000 and 901,000. At landfall the colony in 1900 is 341,000 to 819,000 (5b: 104,000 to 542,000; the islands 504,000 to 749,000), larger than its island on four seeds of eight.
- **Fewer fertile cells, as many people.** The globe has a fifth to three fifths of the island's fertile cells and feeds as many: its corn land is spread thinner over more ground (5,155 to 8,672 land cells against about 5,800), and a hill is not a mountain, so it is farmed. The real wage in 1900 on the settled start is within a tenth of the island's on seven seeds of eight (seed 1, with its coal, 27 per cent above).
- **5b's lead in the wage and in output a head is mostly gone**: 5b's fewer people each had more land. Output a head in 1900 is above the island's on six seeds, about the same on seed 2 and below on seed 8.
- **The written check** (`--standing`): the settled start meets 15 of 29 (5b 15, the island 17), landfall 13 of 25 (5b 12, the island 12), the colony's 24 15 (5b 15, the island 14). Landfall's people in 1900 average 581,000, above the colony's band of 100,000 to 500,000, as the island's own 605,000 is.
- **The settled start's 135,000 people.** They are laid on any area whatever its land. Should they follow its yield? In principle yes, as the island's are shared among its towns by the farmland round each. But with the land read rightly every area carries them and grows, to 156,000 to 174,000 by 1800 (the islands 166,000 to 180,000), where 5b's seed 8 shrank to 103,000. So the model's answer is that the number fits every area. I would not tie it to the yield until an area is found where it does not fit; then it should scale with the area's corn land over the island's (fertility summed over the land below the mountains), not with its land.

### Iron, looked at again

5b found iron ore in 1900 at two thirds of the island's on the mean, and asked for a second look once the land was mended. On the settled start iron ore in 1900 now averages 36,500 a year against the island's 37,200 (17,800 to 49,800 against 28,000 to 46,900); at landfall 38,000 against 40,800. The shortfall was the land's, fewer people and so fewer works, not the scale, so `IRON_SCALE` stays at 4. Coal at the same scale now comes out higher: 1,370,000 a year in 1900 on the mean against 853,000 (548,000 to 1,920,000). Coal was not asked about here; its scale is for 5c2.

### The small map, the planets kept, the line in the game

- **The small map by climate.** A piece of a globe's land is coloured by its climate: each cell the colour of the biome the globe draws its Köppen class as (`globeland::biome_colour`, the globe crate's `Biome::colour`), blended between cells, shaded as before, and white where the planet has ice. The island's map is as it was. Seed 3's white spine is now drawn as what it is, a cold desert (`globe-3.png`).
- **The planets kept.** The viewer's folder of planets keeps the four last made or played (`globeland::PLANETS_KEPT`), about 38 MB: a game's planet and three tried beside it on the start page. Every turn of a knob makes a new planet of 9.6 MB, so eight are 77 MB on a tight drive, and one pruned is made again in a minute when it is asked for. Reading a kept planet marks it played. A folder the environment names (`ISOSTATE_GLOBE_CACHE`, as the sweeps and the gate use) is never pruned, so a sweep over eight seeds keeps all eight.
- **A line in the game.** In a game on a piece of a globe the card's name at the top left has a tooltip: "Piece of a globe", where the area lies ("19° S, 86° E"), the planet's radius, and that the edge of the map is the frontier, a new term of the glossary (`data/words.toml`).

### Pictures

In `.claude/night/shots/go/globe-5c1/`: `globe-1.png` to `globe-8.png` (the eight small maps by climate, each with its planet), `start-globe-3.png` (the start page on seed 3, its spine a desert), `open-globe-8.png` (seed 8's opening view: Halsea among farms by its lakes) and `town-globe-8-1900.png` (the same in 1899, with its railway), `before/land-8-fertility.png` and `after/land-8-fertility.png` (seed 8's corn land under 5b's reading and this one's: the wet north and the plateau farmed, the dry south pale).

### What looks wrong (stage 5c1)

- Hills are half to three quarters of every area's land: the relief inside a 2 km cell is more than the island's everywhere, and a hill costs 1.7 times lowland to cross. It is the planet's ground as laid down at 500 m; whether its relief at that scale is the planet's or the hand-over's has not been looked at.
- Wet tropical lowland reads at up to twice England's corn land (the Memorial model's growth at 2,500 mm and 27 °C), cut off at a fertility of 1. Leached tropical soils are not in the model: the soil is the rock's.
- Seed 1's coal makes its output a head in 1900 nearly twice the island's.
- The tooltip is on the card's name only, and no picture of it was taken: a picture with nobody at the window cannot hover.

### For 5c2

The globe the default, and the checks and the gate moved onto globe areas: the gate's areas chosen by what they cover, the golden hashes of both starts taken again on them, the written check's bands read on them. With that: the coal scale looked at, now that coal runs 1.6 times the island's; the planet's relief inside a cell looked at before hills are half the land; and the catalogue of living things reading `globeland::season`.

## The globe's water in the game

Tried in the game on the one ground (the water and ground's stage 1), the globe's water had four faults: round pools of sea in the land, many waterfalls, rivers stopping short of the map's edge, and rivers drawn as beads from the middle distance. Each was measured on planets 1 to 8 (the game's settings, `globe=1`) beside islands 7, 2 and 3, by two probes: `cargo run --profile work -p isostate-core --example globe_water -- 1-8` (the core's water) and the viewer's ignored test `globe_water` (newland/globe_water_tests.rs; the white water as drawn). Every change in the core is on the globe's path only: the island's path is the same to the bit.

### Pools of sea

- **The fault.** Pieces of the drawing's sea that reach no open water: 1, 8, 0, 2, 4, 5, 0 and 4 on planets 1 to 8, of 32, 250, 0, 4, 11, 29, 0 and 1,540 nodes; planet 8's largest 1,115 nodes (279 km²). Every node of them was the planet's own sea; none was land under the tide.
- **The cause.** The planet's `Worn::sea` is every node at or under sea level when it is sampled up, joined to the ocean or not. A hollow of the planet's ground below sea level is kept as sea, and the drawing fills it at sea level, a round pit of salt water in the land.
- **The mend** (`globeland::Mended`, `pockets`). The area's sea is flooded from the map's edge, corner to corner, as the drawing's is; what the flood does not reach is a closed lake at the height of the ground round it (the lowest of its dry neighbours, never under the sea), its own outlet none and its water fresh. 0 pools are left on every planet, and 1, 8, 0, 2, 4, 5, 0 and 4 lakes are made of them. Planet 8's are a pond of a node at 5.7 m, 55 m deep; one of two nodes at 2.9 m; and two big lakes, 105 km² at 0 m (134 m deep) and 279 km² at 0.1 m.
- **The drawing.** A lake in a deep pit was drawn as a dry pit with a small pond at its bottom: the one ground put a lake's smooth shore halfway between a lake node and the dry node beside it, and with 55 m between them that was halfway up the pit's side. A lake's shore now stands where the ground between the two nodes meets the lake's level (one_ground.rs `shore_reach`), so the pit is filled to its rim. The islands' lakes move out to their rims by a few metres (`i7/lake-before.png` and `lake-after.png`).

### Waterfalls

- **The fault.** The viewer drew 27, 58, 36, 16, 25, 131, 3 and 101 falls on planets 1 to 8, against 4 on island 7, 4 on island 2 and 4 on island 3; 15, 27, 12, 6, 24, 31, 3 and 32 of them at a river's mouth.
- **The causes.** Two, one in each place.
  - In the viewer, white water was judged in the drawn heights. The drawing stretches the first metre and a half above the sea (`units`), so a river's last half metre into the sea was steep there and drawn as a fall: island 7's three falls at its mouths were drops of 0.2 to 1.1 m, island 3's four all under a metre. White water is now judged in metres (rivers.rs `drop_and_run`): 4 m or more, falling more than one in eight.
  - In the core, a river's last point on the land stood at its node's fill while the sea's point is at 0: rivers met the sea from up to 21, 29, 1, 38, 3, 5, 2 and 4 m. The last 2 km of a river that reaches the sea are now eased down to the sea's level (`globeland::to_the_sea`, the ground cut under them): no river stands more than 2.5 m above the sea within 250 m of its mouth on any planet, and a river joining another is eased to the main's lowered level.
- **Rapids.** A stretch falling more gently than one in three is drawn as rapids, short broken patches of white down the water, and only a steeper one as a waterfall's sheet (rivers.rs `rapids`, `sheer`). The planet's highland streams are steep: what was a white streak across a river in the middle of a slope is broken water down it.
- **After.** White water on planets 1 to 8: 12, 31, 24, 10, 1, 101, 0 and 70, of them falls 0, 0, 1, 0, 0, 5, 0 and 6 and the rest rapids; at a mouth none but one on planet 8. Island 7 keeps 1, its 62 m fall over 161 m (39 per cent); island 2 keeps its 3 (206 to 270 m); island 3 has none. Island 7's other three were the shore's stretch, not falls. The core's steps of 4 m or more between neighbouring points are as many as before (1,279 against 1,296 on planet 1, 7,228 against 7,244 on planet 8): the planet's ground is steep, and they are its slopes, not faults of the hand-over. Steps flat for a kilometre either side, the mark of a hand-over fault, are 1, 3, 0, 0, 0, 4, 0 and 2: too few to mend where the levels are laid, and left.

### Rivers to the map's edge

- **The fault.** Every river that runs out across the frontier stopped 250 m short of the map's edge, and those coming in began 250 to 750 m inside it: a river leaving the map ended in a dark round pool with a mud rim.
- **The cause.** The core's line of a river that ends on the land ends at its last node's middle, and one coming in starts at its first.
- **The mend** (`globeland::to_the_edge`). A river whose last node lies where the planet's water leaves the map gets a last point on the map's edge, its level falling on as its last 500 m fell; one whose first node takes the planet's inflow gets a first point on the edge, its level rising as its first 500 m rose. Out and in: 14 and 8, 11 and 14, 17 and 6, 28 and 8, 9 and 10, 26 and 17, 10 and 8, 21 and 6 rivers, every one now 0 m from the edge. Their water and their far thread run to the edge with them, and beyond it is the sea's sheet, so the water reads as going on. No skirt was needed.

### Banks from the middle distance

The reeds along a river are drawn as clumps a few tens of metres across; from the middle distance on they were a string of pale beads either side of a narrow river. They now fade out as their band narrows to a few pixels (terrain.wesl `beds_and_banks`), and the bank there is the mud's even line (`i7/confluence-mid-before.png`, `-after.png`).

### Checks

`tests/globeland.rs` on the small planet: no node of sea that does not reach the open sea; every river that runs out across the frontier or comes in over it at the map's edge; no point of a river within 250 m of the sea more than 3 m above it. With the globe off nothing changes: the core's tests, both gate sweeps 0 facts differing, the golden hashes unmoved.

### What is left

- **The walls by Halsea.** The sea's narrow inlets by Halsea seemed to stand above the ground beside them. They are sea joined to the open sea, at its level; what reads as a wall is the inlet's steep underwater side seen through the clear sea from a low view (from above it is a band of shallows). The planet's sea floor drops tens of metres within a node of the shore. Not mended here; the second pass below lays a shelf.
- A river carried to the edge turns at its last node straight for the nearest edge, an elbow of up to 250 m. (Mended in the second pass.)
- A lake made of a pocket has no outlet: the planet's water that filled it goes nowhere on the map. (Mended in the second pass: it spills or stands closed.)
- The one ground's water leans more than a metre across a triangle at 9,819 of planet 8's 128,530 (the steep mountain streams, and a few at mouths): listed by the ignored test `leaning_water`.

### A second pass

Three faults left by the first pass, and one in taking pictures, measured on the same planets 1 to 8. Every change in the core is again on the globe's path only (`globe=1`); with the globe off the game is the same to the bit.

#### The walls in the bays

- **The fault.** Garsea's bay (planet 3) and Halsea's inlets (planet 8) seen low: the sea's floor rises as a wall a node off the shore, seen through the clear shallows.
- **Measured** (`cargo run --profile work -p isostate-core --example coast_floor -- islands 1-8` and `-- globe 1-8`): the sea's depth at nodes 1, 2, 3 and 4 off the shore, medians, nodes 500 m apart. Islands 1 to 8: 1.3–1.7, 3.6–4.5, 9.6–13.4 and 15.6–18.5 m; one node off, deeper than 5 m at 6 to 10 per cent of the coast. Planets 1 to 8: 37–69, 90–135, 120–293 and 186–495 m; one node off, deeper than 5 m at 71 to 91 per cent, deeper than 10 m at 67 to 88.
- **The cause** is the land: the planet's sea floor, sampled from cells 2 km wide, drops tens of metres within a node of the shore where an island's shelves. The drawing makes that a wall: `units` draws the first 10 m under the sea at 60 m to the metre, so 50 m of depth half a node out is a face of some 65 degrees, and the sea is half clear over its shallows, so a low view sees the face. The drawing does what it should with a shelving floor (an island's floor one node out is drawn at 15 degrees), so it is left as it is.
- **The mend** (`globeland::shelf`). The sea's floor by the coast is laid as the waves lay it: Dean's equilibrium profile, depth A·x^(2/3) with x the distance from the shore (A = 0.10, sand of 0.2 mm), to the depth the waves stop moving the sand (10 m), then the inner shelf at 1 in 100 until it meets the planet's floor. Within about a kilometre of a river's mouth the grain is the river's silt (A = 0.063, 0.1 mm), gentler. Where the planet's floor is already shallower it is kept. Distance from the shore is a chamfer flood through the sea, the shore half a node out from the last land node. 1 in 20 was tried first and left 33 and 68 m three and four nodes out, still a wall drawn; inner shelves run 1 in 100 to 1 in 1,000, and the islands' fall about 1 in 80.
- **After.** Planets 1 to 8: 4.0, 9.7, 14.6–16.5 and 21.6 m at nodes 1 to 4 (34–36 m at 6, 47–49 m at 8); one node off, deeper than 5 m at 23 to 28 per cent of the coast and deeper than 10 m nowhere. Halsea's inlet seen low is a shallow bay where it was a pair of walls.

#### A river's heading at the map's edge

- **The fault.** A river carried to the map's edge turned at its last node straight for the nearest edge: an elbow.
- **Measured** (`--example globe_water -- 1-8`): ends whose last kilometre turns more than the river's own bends do (and more than 10 degrees): 6, 4, 7, 9, 4, 15, 4 and 9 on planets 1 to 8, the median turn 39 to 49 degrees.
- **The mend** (`globeland::to_the_edge`, `carry`). The river goes on along its own heading, the chord of its last (or first) 500 m. If the edge is within 3 km that way it runs straight to it; if not, it turns toward the edge no faster than its own bends turn (at least 10 degrees in 500 m), after running out straight. A line shorter than 500 m, a river born in the edge's row, runs straight out. Its level falls (or rises) on along the way as its last 500 m did, and the ground is cut under the new stretch.
- **After.** 0 such ends on every planet; the median turn of the last kilometre 5 to 14 degrees. 9, 11, 9, 11, 8, 14, 7 and 7 rivers are too short to judge. In and out alike.

#### Pocket lakes that spill or dry

- **The fault.** A lake made of a pocket of the planet's sea was filled to its rim with no outlet: the water running into it went nowhere, and none was taken by the air.
- **The mend** (`globeland::Mended`, `Pocket`). For each pocket: the water running in (the flow of every node that drains into it, m³/s); the rain and the evaporation at its middle (`globeland::season`, Thornthwaite's, over the year); and its sill, the lowest way out of its catchment, found by a priority flood from the pocket over the drawing's ground. At the sill the lake's surface takes rain and gives up evaporation. If what runs in is more than the air takes from a lake at the sill, it **spills**: its level is the sill's, its outlet is the sill's node, its water runs out down the land from there, carrying what runs in less what the air takes, and it is fresh. If not, it is **closed**: its level is where the lake's area makes the air take what runs in (never above the sill, never under its bed), it has no outlet, and it is salt.
- **Counted.** Spilling and closed on planets 1 to 8: 1 and 0, 6 and 2, 0 and 0, 2 and 0, 4 and 0, 5 and 0, 0 and 0, 3 and 1. Planet 8's biggest pocket spills at 130.6 m, 483 km², 11.2 m³/s in and 4.1 out; its closed one stands at 235.3 m, 57 m under its sill, where 60 mm of rain falls and 928 mm would be taken from open water. One of planet 2's closed lakes would stand below the sea, and is drawn at 0.
- A closed lake is marked salt in the area (`AreaLake::salt`); nothing in the game or the drawing reads that yet.

#### Pictures from high ground

A view asked for by place (`--view`) already stood on the ground's height; on high ground the camera, 1.8 to 2.5 cells back at 30 or 40 degrees, was inside the hill behind it. The view now looks down more steeply, 2 degrees at a time, until the line from the camera to the place clears the ground by 0.05 of a cell, and says so. Planet 8's fall at (76.93, 40.95) is seen at 45 to 79 degrees from its four sides.

#### Checks

`tests/globeland.rs` on the small planet: no river's last kilometre at the map's edge turns more than its own bends do (or 10 degrees); every pocket either spills (level at the sill, its outflow running away without coming back, every node of the lake draining to the outlet) or stands closed (no outlet, salt, the air taking what runs in or the lake at its sill); and a planet with two pits dug in it, one under its wettest river and one in a desert, has one that spills and one that stays closed. With the globe off nothing changes: the core's tests, both gate sweeps 0 facts differing, the golden hashes unmoved.

#### What is left

- **Lakes' floors.** A pocket lake's floor is the planet's coarse floor still: from a low view it has the bays' old walls under its water. The shelf could be laid in lakes too, from their own shores.
- **Where a river meets the sea.** A blue slab where Garsea's river comes into its bay, and where a river comes into Halsea's inlet: the river's water and the sea's meet at a step.
- The shelved sea reads paler far out, and the shallow bays are blotched with foam over their whole width.
- A closed lake is drawn, and used, as a fresh one.
- A steep stream on a fall's slope is drawn as a doubled line.

## Stage 5c2: the globe the default

Built on 4 and 5 December 2026 on the globe's water in the game, with its second pass and main's births' rule of 4 December merged in, and held: it lands when the designer has played on the globe and said yes to the move. docs/rules/land.md, "Stage 5c2", gives the rules as they stand; this section says what was decided, what the gate's areas are and what was found. The land's leftovers were measured before those two merges; every other number below is of the tree with both in it.

### What moved

- **A piece of a globe is the land as it comes.** `land.globe` is on in the game's rules (`GlobeParams::game()`), the planet is the seed, and the map is 84 cells across and 120 down. A new game, a run and a sweep that say nothing of the land are on the planet of their number.
- **The island maker is switched off, not cut.** `--island globe=0` plays it from either command line, on its own map of 120 by 84 (`params::island_params()`), and the start page's World row has it as its second chip, "Island", beside "Piece of a globe", which is first and chosen. The old island (`--old-land`) is `params::old_land`: the land off and the island's map with it, since the map's size is a number of the rules and switching the land off alone would have left an old island 84 by 120.
- **The settings say only what is not as the land comes**: nothing on the globe, `globe=0` for the island maker. A name both lands have (`rain`, `coal`, `wander`) is the globe's knob unless the same words say `globe=0`.
- **Saved games are layout 4.** An older save on the new land that does not say `globe` was made on the island maker's island, and is played again there. A save on the globe made before this stage loads and says its land has moved (the hills, the coal and the corn land below).
- **The wait is said.** `run` and `sweep` say on standard error which planets have still to be made and in which folder, and the viewer's terminal says it of a new game. The start page shows the wait as stage 5b left it, with the era being made. Two programs never make one planet at once: a lock in the folder gives each its turn, so the core's eighty test programs, run side by side, make each planet once.

### The land's leftovers

5c1 left four questions. Each was measured alone on planets 1 to 8, both starts to 2050.

- **Hills are read from slope.** A cell is hills where its ground's mean slope is over 0.05 (`HILL_SLOPE`), and the island's 50 m of relief inside a cell is no longer read on the globe. The planet's ground is steep, and the hand-over is faithful to it: 53 to 71 per cent of an area's land slopes more than 1 in 20, against 29 per cent of an island's. But 50 m of relief across a 2 km cell is a tilt of 1 in 40, a plateau's flank and no hill. What a hill costs says where the line is: a carter pays 1.7 times lowland, and a team that draws a fifteenth of its load on the level pays that on a gradient of 1 in 21; the plough has lost a twentieth of its ground at 1 in 20. Hills are now 32 to 57 per cent of the land (they were 51 to 75; the islands have 20 to 29).
- **Coal's scale is 2, not 4.** Coal ran 1.6 times the islands' for two reasons multiplied: 1.27 times as many coal cells, which is the land's, and a field 1.47 times as rich on them, which was the scale's (at 4 a quarter to a third of the coal cells stood at the field's most, against none to 8 per cent on an island). At 2 the planet's cells are graded as an island's are. Coal in 1900 on the settled start is then 1.08 times the islands' on the mean, 0.4 to 1.7 times by area. The scale was chosen by the field's shape, not by the output. Iron's stays at 4, as 5c1 left it after looking at its output; its field was not set beside the island's by shape.
- **No year is better for corn than England's.** Wet tropical lowland read at up to twice England's corn land, cut off only after slope and soil had been multiplied in, so the surplus growth paid for steep and poor ground. The cap now sits on the climate itself (`CORN_BEST` = 1). The reason is what farming before 1900 got from such land: the growth stands in the forest and not in the soil, grain keeps badly in wet heat, and where the tropics fed more people than England it was on ground a river waters, which the flood plain's silt already counts. A rule for leached soils was not written.
- **The settled start's people do not follow the corn land.** It was tried (135,000 times the area's corn land over the islands'), and it mended nothing: with 135,000 on every area the first fifty years are an island's on all eight, the poorest included, so no area starts crowded. What the rule did was make a smaller country that stayed smaller and was sometimes poorer, because growth here leans on the size of the market: planet 2 had 321,000 people and a real wage of 1.95 in 1900, against 578,000 and 3.21 with 135,000 at the start. It was left out. `globeland::corn_land` stays as a ruler for the probe.

Together the three that were kept leave a piece of a globe poorer corn land than an island by about a third on the mean, and that is the land's honest difference: these areas are a third to two thirds dry and steep.

### The gate's eight areas

The gate ran islands 1 to 8, which are alike. Eight areas of a globe can be chosen to differ, so that a change is tried on unlike lands. Planets 1 to 40 were looked at as they come (`examples/globe_areas` prints what each area covers), and three knobs.

- Every area as it comes lies at 19 to 31 degrees of latitude, so each has tropical, dry and temperate land together (Köppen's A 10 to 39 per cent of the land, B 19 to 67, C 13 to 41) and they differ in which leads, and in D (none to 25 per cent) and E (none to 11).
- No planet as it comes has an ice sheet on its area. Five degrees colder, the picker moves the area to the equator; at a radius of 250 km there is still none; at 220 km planet 12 has ice on 0.27 per cent of its land. So one of the eight is made with a knob, which also takes a knob through the gate.
- Nine planets of 39 have fewer than 40 coal cells and six have more than 600. Corn land runs from 0.34 to 1.01 of the islands' mean.

The eight are `globeland::GATE_AREAS`, and `sweep --seeds gate` runs them:

| planet | what it is for | where | land % | coast cells | A | B | C | D | E | greatest river in, m³/s | mountains % | hills % | corn land over the islands' | coal cells | ore cells | highest, m | lakes, km² |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 6 | temperate and wet, a great river coming in | 23° N 14° W | 52 | 617 | 33 | 22 | 41 | 0 | 3 | 117 | 35 | 44 | 0.50 | 693 | 253 | 4,059 | 23 |
| 7 | dry, with coal and ore | 19° S 3° E | 61 | 299 | 14 | 67 | 16 | 3 | 0 | 74 | 3 | 32 | 0.79 | 730 | 605 | 1,080 | 1,366 |
| 22 | tropical | 21° N 121° W | 62 | 467 | 33 | 43 | 24 | 1 | 0 | 69 | 18 | 42 | 0.74 | 75 | 378 | 1,717 | 73 |
| 11 | cold winters, rich ground | 27° S 158° E | 75 | 345 | 27 | 32 | 24 | 16 | 0 | 48 | 11 | 40 | 0.89 | 283 | 101 | 2,973 | 852 |
| 12, `radius=220` | ice in sight, the longest coast | 20° N 103° W | 56 | 827 | 27 | 37 | 22 | 10 | 4 | 10 | 37 | 53 | 0.42 | 428 | 178 | 4,498 | 241 |
| 21 | a long coast, rivers coming in, rich ground | 25° S 33° E | 66 | 818 | 17 | 61 | 19 | 2 | 0 | 91 | 13 | 47 | 0.98 | 71 | 338 | 1,829 | 13 |
| 13 | mostly inland, the most coal | 23° S 66° E | 85 | 199 | 16 | 58 | 18 | 9 | 0 | 9 | 8 | 47 | 0.96 | 1,409 | 361 | 1,890 | 47 |
| 23 | poor ground, high and bare, next to no coal | 21° S 85° W | 54 | 510 | 26 | 37 | 26 | 0 | 11 | 1 | 46 | 43 | 0.34 | 8 | 58 | 4,858 | 5 |

Planet 31 has more cold land than 11 (D 25 per cent) but two coal cells and seven of ore; with 23 it would have made two areas of eight that never industrialise, and the gate would have tried the years after 1900 on six. Planet 34 is more tropical than 22 (A 39 per cent) but low and full of coal, as 7 is.

The water's second pass moved one of the eight much. A pocket of the planet's sea now fills to its sill, and planet 11's fills a branching valley: a lake of 720 km² where there was a pond. Its hills went from 49 per cent of the land to 40 and its corn land from 1.00 of the islands' to 0.89, the valley floors being the best of it. Planet 7's great lake, 1,346 km², was there before. So the eight also cover a land with a great lake, twice.

Played, both starts to 2050, no run failing:

| | 6 | 7 | 22 | 11 | 12 | 21 | 13 | 23 |
|---|---|---|---|---|---|---|---|---|
| people in 1900, settled | 498,000 | 491,000 | 438,000 | 481,000 | 346,000 | 340,000 | 449,000 | 193,000 |
| people in 2050, settled | 692,000 | 736,000 | 681,000 | 675,000 | 458,000 | 275,000 | 664,000 | 108,000 |
| real wage in 1900 over 1750 | 5.2 | 6.5 | 4.7 | 5.6 | 4.5 | 4.5 | 6.0 | 2.0 |
| first railway | 1816 | 1816 | 1838 | 1817 | 1845 | 1894 | 1833 | 1913 |
| railway in 1900, km | 1,654 | 1,904 | 1,437 | 2,203 | 1,394 | 659 | 2,186 | none |
| share of hands on the land, 1900 | 0.27 | 0.25 | 0.28 | 0.25 | 0.30 | 0.26 | 0.26 | 0.47 |
| the electric drive found | 1932 | 1914 | 1914 | 1915 | 1921 | 1945 | 1922 | 2027 |
| the lorry found | 1948 | 1937 | 1958 | 1955 | 1953 | never | 1957 | never |
| people in 1900, landfall | 346,000 | 366,000 | 356,000 | 471,000 | 311,000 | 460,000 | 449,000 | 112,000 |

The gate reads its planets from a folder of its own that is never pruned, and so do the core's tests; only the viewer's folder is kept to four. A run on a piece of a globe reads its kept planet in well under a second, and the gate's four sweeps cost what they cost on the islands (224 seconds for the eight areas and 227 for the eight islands, each set run with nothing beside it; the machine was shared with other work that night, and a sweep that met it took three times as long).

**One thing the move weakens.** The standing check asks that the mean of the eight lie inside the reference's least to greatest across its eight. The islands are alike (people in 1900 from 448,000 to 553,000) and these areas are chosen to differ (193,000 to 498,000), so once the reference is a sweep of these areas its band is three times as wide, and a rule that moved every area by a tenth would pass. The comparison's count of facts differing and the golden hashes still bite. The better ruler on unlike areas is area by area, each area's fact against the same area's in the reference; it was made the day after ("The checks, mended", below).

### The checks

- **The core's tests are on the globe.** A test that plays "island 7" now plays planet 7's piece. Where a test holds a history it was set again on a planet and its numbers read there: the towns grow by 15 per cent in fifty years on planet 7 where island 7's grew by 40, it founds four towns where the island founded five, digs three canals for five. Tests of the island maker itself say `globe=0` (the land's own tests, the island's settings, the small atlases). The tests of the port's old island call `params::old_land`.
- **Five cases are held back on the island maker's island**, each because the case is one history's coincidence: landfall's first pits that raise more than they can pay, the town a lorries' bill puts below nothing, Engel's curve moving the works' hands by a point, two workings of fifty hands in island 3's third year, and the first trunk road's bill. The last three were first set on planets, and the merge of the water's second pass, which moved every planet's history, broke them again. With them it took the share of the canals' cells that are busy in their best year below what a test asked (two thirds on planet 7 now, for four fifths), found two built courses that trim their own formation when graded again, and showed that the books' test in single precision was too tight for a town given its stock in the year it is founded. The merge of main's births' rule then moved four more bounds a little on planets, each read again there: a town's wage in its first two years (4.05 times the middle town's on planet 4, where three was the bound), iron's output steadied by a fifth where a tenth is asked now, care's hands paid 0.46 of what it sells for and not half, and the chronicle's news eleven items more than without it and not ten. A test that holds one history's coincidence will break with every mend of the planet's land or water, and with every rule that moves the game. The island maker's land no longer changes, so a rule's own mechanism is better held there, and the land as it comes by the golden hashes and the gate's sweeps.
- **The tests take no longer.** `python crates/isostate-core/run_tests.py` ran in 308 seconds on the final tree with the planets kept (82 programs, 567 tests passed, 13 ignored), 381 before births' rule was merged, where the water's second pass took 513 the same night and stage 5c1 401; the same run met with other work on the machine took 697. The run is as long as its longest test, the switches thrown one by one in a running game, which is not the land's. The first run on a machine makes the eleven planets the tests play on, one after another, and took 1,305 seconds.
- **The golden hashes of both starts were taken on planet 7**, on the merge of both. The island maker's island 7 keeps its own in `golden_island.txt` and `golden_island_landfall.txt`, with two tests that run when asked for by name.
- **Off is still that day's game.** With `--island globe=0` the gate's two sweeps find no fact of 1,282 and none of 1,269 differing from main's, and the island maker's twelve hashes of the economy, the books and the news are main's: measured before the merges, and again after each (after births' rule, none of 1,279 and none of 1,271). The run file's two hashes moved because its header now says `"island": {"globe": false}`; the 189 MB of arrays under the header are the same to the byte.

### The checks, mended (5 December 2026)

Three things the move left weak were mended before the landing, in one piece.

- **The standing check reads area by area.** Where the reference is a sweep of the same areas (every run now says its land in `facts.json`), each area's fact is set against the same area's, as a share of it, and the mean of the eight moves, the areas' shared move, is held to a tolerance written down for each fact from the island maker's islands' own half-spread over their mean (4.9 per cent for the people of 1800, 10.9 for 1900's, 19 years for the first railway). That is as strict on the areas as the mean inside the least to greatest was on the islands, and it is the same measure. Tried on real sweeps: the eight areas against themselves pass; every area's people a tenth up or down fails; four nudges that alter nothing pass 48 of 48; births' rule, which the old reading passed 12 of 12 on the areas, is caught on the people of 1850 and 1900 and the townsfolk's share; the water's second pass, a mend of the land, passes. The old reading is printed beside every fact, and is the one used, and said to be, where the reference is of other seeds, as it is at this stage's own landing. An area with next to nothing of a fact (planet 23's railway) is measured against a quarter of the areas' mean. [standing.md](../rules/standing.md), "The twelve, area by area", has the tolerances, why the shared move and not a count of areas, and what worries me (planet 21's railway of 1894 is one history from being none in 1900).
- **A rule's mechanism is tested on the island maker's island again, and a guard on the land as it comes.** The histories set on planets a day earlier (the towns' growth, the chronicle's foundings and stories, the canals dug and their busy cells, the woods' lead, the grader's courses, the ground's three cases, iron's swing, care's pay) are back on the island maker's frozen island with main's own numbers, so a mend of the globe no longer moves them. What stays on a piece of a globe holds on any land and reads no count from one history: money conserved, the books balancing, a price within its year's bounds, no wage running away, a switch that moves nothing when off, a save that comes back the same; and the golden hashes and the gate's sweeps hold the land as it comes. The rule is in the rules' README, "Where a test is played". The core's whole test set takes no longer for it: 306 seconds with the planets kept (82 programs, 569 tests passed) against 346 for the tree before, minutes apart on the same machine; the run is still as long as its longest test, the switches thrown one by one.
- **The planets' lock is one a planet**, a `.making` file beside the planet's own, so a first run makes its planets side by side and two programs still never make the same one at once. The core's tests with an empty folder, ten planets to make, ran in 796 seconds where one after another took 1,305: less than the four minutes hoped for, since a planet's making already uses every thread and planets made side by side share the machine (about eighty seconds a planet either way).

With the land off (`--island globe=0`) the gate's two sweeps still find no fact differing from main's (0 of 1,279 and 0 of 1,271), and the gate's eight areas none from this stage's own sweeps of them (0 of 1,266 and 0 of 1,268); no golden file moved. Main's stage 4b of the ground (the builder's search carries the level) was merged the same night, and all four golden files were taken again on the merge: 1750 to 1900 held on both lands and both starts, 1901 to 2050 moved, the island maker's economy, books and news are main's (twelve hashes of twelve), and the four sweeps found none differing again, the island maker's against main's new references. The picture is `.claude/night/shots/go/globe-5c2-checks/the-twelve-area-by-area.png`.

### The written check on the eight

Bands from history are rulers here, not gates. The eight areas meet 14 of the written check's 29 where the eight islands meet 15, and the colony's check 15 of 24 where the islands meet 13. Of the old twelve, five means lie outside the islands' spread: people in 1800, 1850 and 1900, the townsfolk's share and the railway's length in 1900. Each is the land's difference, and most of it is three areas:

- **Fewer people.** 405,000 in 1900 on the mean against the islands' 483,000. Five areas hold 438,000 to 498,000, about the islands' range; the three with poor ground or little coal hold 193,000 to 346,000.
- **Planet 23 does not industrialise.** With eight coal cells and a third of an island's corn land its first railway comes in 1913 and the electric drive in 2027; nearly half its hands are still on the land in 1900, and it has 108,000 people in 2050 where it had 193,000 in 1900.
- **Planet 21 has rich ground and little coal**, and shrinks after 1900: 340,000 people then and 275,000 in 2050, its first railway in 1894, no lorry. The lorry wants oil made on the island, and 21 makes next to none and 23 none.
- **The first railway** comes in 1846 on the mean, for a band of 1820 to 1835 that the islands miss too (1839); without planets 21 and 23 it is 1828.
- **Two bands are missed that the islands meet**: grain's price between towns before 1900 (0.163 for 0.150 or less: the areas are longer, and a third to a half hills) and the hands on the land in 1850 (0.368 for 0.220 to 0.350).
- **Two are met that the islands miss**: no year of hunger from 1770 to 1900, and the railway's length a thousand people in 1900.
- The years after 1900 miss the same bands on the islands as on the areas (a town's wage over the year before, grain's price between towns, a town's prices over its city's): those are the game's, and not the globe's. No area has a year of hunger after 1900. People in 2050 are 1.25 times 1900's for a band of 1.5 to 2.3; only planet 7 is inside it.

### Pictures

In `.claude/night/shots/go/globe-5c2/`: `start-page.png` (the start page with the island's settings open: "Piece of a globe" chosen, its knobs, planet 7's small map and its planet) and `start-page-island.png` (the same with "Island" chosen, and the line it writes, `--island globe=0`); `globe-6.png`, `-7`, `-22`, `-11`, `-12`, `-21`, `-13` and `-23` (the small maps of the gate's eight, each with its planet and the area outlined; the viewer's ignored test `globe_maps` writes them); `area-<planet>-1750.png` and `area-<planet>-1900.png` for each of the eight (the opening view at the start and in 1900: Cranness on its great river, Melgate, Sunbrook, Carbourne by its lakes, Cragmouth on its bays, Elmford, Etherpit, Sunwater among its hills with no railway); `family-7-open.png` (the family's card at the opening on planet 7); and `standard/` (the gate's twelve standard pictures on planet 7: `island-1900.png` is the whole piece, with its great lake).

### What looks wrong (stage 5c2)

- **The ground does not show the climate.** Planet 7 is two thirds dry and its fields and woods are drawn as England's (`area-7-1750.png`, `standard/island-1900.png`). The small map colours a cell by its climate; the ground, the crops and the trees do not.
- **The words still say "island"** of a piece of a globe: "Island 12" at the head of the window, "making island 7" in the terminal, "Island settings" on the start page. They are the language pass's to choose.
- **Pale streaks lie over the sea from the map's edge** in the whole-piece view (`standard/island-1900.png`, at the left and right edges): long thin level bands running out from where the land meets the frontier.
- **Roads cross bays on long bridges in 1750** (`area-12-1750.png`, three at Cragmouth), and by 1900 the railway crosses the same water.
- **Cranness's great river is pinched to a neck** at the town's bridge and swells again below it (`area-6-1750.png`).
- **Pale blank lots stand by the towns in 1900** (`area-7-1900.png`, `standard/town-1900.png`: grey rectangles south of Melgate with nothing on them).
- **A bare grey hilltop with a ring drawn on it, and pale zigzag lines in the hills** at Sunwater (`area-23-1750.png`).
- **Planet 23's small map has a white top** (`globe-23.png`): the polar climate is drawn white, where the probe counts no ice sheet. It reads as ice.
- **A course found again on its own levels trims its formation** on a planet's steep ground: 2 of 391 built courses on planet 5, 691 m³ of 76,000 and 440 of 2.9 million (`tests/courses.rs` prints it on planet 5 and holds that none does on the island maker's island). The grader's fault, small.
- **Engel's curve does little on a piece of a globe**: it moves the works' hands by a third of a point on planets 7 and 4, and the budget by less than a tenth of a point on planet 3, where the island maker's island 3 moves both by more than a point.
- **A young town's wage runs to four times the middle town's** on planet 4 (Fairborough, founded in 1757, in February 1759). On the island maker's island 4 no town passes three. `tests/people.rs` allows five in a town's first two years.
- **Two areas of eight shrink after 1900** (planets 21 and 23, above). That may be what the model honestly says of a land without coal or oil; nothing was changed to move it.

### What is left

- **The landing waits** for the designer's yes after she has played on the globe. At the gate the landing wants `REANCHOR` only if main has moved the game since, and `MOVED_STANDING` for the five means above and the three that lie nearest the edge of their bands (the real wage in 1900 over 1750, the first railway's year, the towns in 1900), since the reference is still the islands'.
- **The standing check's landfall tolerances** want a look before the colony's twelve are ever required at the gate: the islands' colonies were alike in ways the areas are not (the first railway within three years on all eight).
- **A young town's wage** is the one bound still read from a planet's history (five times the middle town's in a town's first two years, on planet 4); it will want a look at each mend of the globe.
- **The catalogue of living things reading `globeland::season`**, left from 5c1.
- **Iron's scale by the field's shape**, as coal's was set.
- **The ground, the crops and the trees by climate.**
- **A rule for leached tropical soils**, if the cap on the climate proves too blunt.
- **The README's pictures** are still of the island maker's island 7.

## Before 0.3.0

Built on 5 December 2026. 0.3.0 is the first version whose land is a piece of a globe, and these are the faults a new player met in the first minutes ("What looks wrong (stage 5c2)" and "A second pass", above). Each cause was found before it was mended. Pictures, before and after at the same cameras, in `.claude/night/shots/go/release-look/`.

### Pale streaks over the sea from the map's edge

**Cause.** The sea's shader and the ground's read the shore's texture with a clamping sampler, so past the map's edge they read the edge's last texel on out to the world's end. Where the edge is land that says "land", and no sea is drawn beyond it: what looks like sea there is the deep floor's plane with no water over it. Where a river carried to the edge or an inlet meets it the texel says "sea", and the sea's sheet is drawn in a strip as wide as that water straight out to the world's end, pale over the river's shallow bed. Those strips are the streaks.

**Mend.** None of this piece's: a contributor's change makes the shore beyond the edge the sea's and lays ground under it (note 122 on `contrib/lexi`, 4f89811b). It was tried laid over this tree before it landed (`lexi-122/whole-7.png` beside `before/whole-7.png`), landed on main the same evening, and is in this branch by merge: no streak is left (`merged/whole-7.png`).

### Roads across bays in 1750

**Cause, in the simulation.** The course search refuses standing water, but took a square for the sea only where the smooth surface through the land's nodes stands at the tide or under. With the second pass's shelf the first node in the sea is 4 m down, 250 m off the shore, and the surface stays above the tide most of the way out to it: the search's sea was a strip far narrower than the nodes' sea, which is the sea drawn. Of 76.1 km of road over water on the gate's eight at the opening the search knew 29.6 km for water. **Mend:** `courses.nodes_sea` (docs/rules/courses.md, "The sea's squares"): a square is the sea's also where its nearest node is under the sea. Links crossing 100 m or more of water fell from 99 to 50 on the eight, and the road over water from 76.1 km to 36.9 km, every metre of it now water to the search: the links whose places lie a bay apart with no way round.

**Cause, in the picture.** Every stretch of a course over standing water was drawn as a stone causeway (a long, low bridge of stone on arches since a contributor's note 117, in this branch by merge), whatever its length and year. **Mend:** a road is carried over water only as far as the builders of its year carried one (`network::water_span`: 373 m to 1792, Westminster Bridge's length; 1,062 m to 1877, the West Boston Bridge's; any length from 1878, the first Tay Bridge), measured on the water as drawn. Over more it is a ferry: the road ends at the water's edge on each shore, with a landing stage and a boat. Cragmouth (planet 12 made with `radius=220`) had two stone bridges over its bay in 1750 and has two ferries (`cragmouth-1750.png`, `cragmouth-ferry-1750.png`).

**Left.** The simulation still carts across such water at dry land's price. The rule is the crossings' to make (docs/rules/crossings.md, "Lakes and tideways"): a ferry's charge, and a bridge no longer than the year's span at a bridge's price. It moves haulage on every land, so it wants a measured piece of its own. The island maker's islands, now only the tests' frozen island, have the same fault in their search and are left frozen.

### The dark blue step where a river meets the sea

**Cause.** The one ground's water reads its own depth from the drawn heights, twenty times over (`COLOUR_DEPTH`: inland a metre of water is drawn a twentieth as deep as a metre of sea). The drawn heights are themselves stretched some twenty times in the first metres either side of the tide (`ground::units`). A river's last reach stands at the sea's level over a bed under it, so its depth was read twenty times twice: a few metres of water read as the open sea's darkest blue, up to the sea's shore, where the pale shallows of the second pass's shelf begin. The ground painted the bed under it by the same depth, as the deep sea's floor.

**Mend.** Within a few metres of the tide the water's own depth is read in metres and drawn as a depth inland is (`one_ground::own_depth`), for the water's colour and for the bed the ground paints (`bed_depth`); and over its funnel a river reads no deeper for its width. Garsea's river (planet 3) now goes from its own blue to the bay's over its last 500 m (`garsea-mouth.png`, `garsea-mouth-top.png`).

### Closed lakes: ridges under their water, and falls lying on them

**Cause of the ridges.** A lake that was a pocket of the planet's sea (`globeland::Mended`) kept the planet's coarse sea floor, which the sea itself had lost to the shelf: 37 to 691 m down a node or two from the shore on planets 1 to 8, drawn as walls under the water. **Mend:** `globeland::lake_shelf`: such a lake's floor is a shelf from its own shore, as the sea's is (the sand's profile under the lake's level), and the lake's depth is said of that floor.

**Cause of the falls.** A river's line goes on under the lake it runs into, down the lake's floor, and its own level falls there as the floor does; the white water was laid wherever a river's level falls steeply, on the lake's level water. **Mend:** no fall is laid where a lake's water is drawn (`rivers::falls_on`, `off_lakes`); a fall's foot may be the lake's edge. Planet 8's closed lake at 71.5, 83.9: `lake-8.png`.

### Foam over the whole width of a shallow bay

**Cause.** The surf's bands and the froth are told by the water's depth alone, and the floor of a bay a node or two wide, laid between nodes 500 m apart, is drawn under a metre deep from side to side. **Mend:** both also end 60 to 120 m out from the sea's smooth shore (sea.wesl, `by_shore`): waves break on a shore. Garsea's bay has a white rim and clear water (`garsea-mouth.png`).

### Cranness's river pinched at its bridge

**Cause.** It is the sea: two waters a kilometre wide whose nodes meet only corner to corner. The shore's field opened such a corner by a swell 0.75 of a node across and seven tenths deep, which its smoothing left as a neck some 40 m wide, and the road crosses where the water is narrowest. **Mend:** the swell reaches 1.1 nodes at the sea's full depth (`shore::WIDE_WAY`); the two nodes of land on the corner's other diagonal are held dry as before. The neck is some 200 m wide (`cranness-top-1750.png`).

### A ring on a bare hilltop

**Cause.** It is a contour line: the ground's shader draws faint contours on open hillsides, each 0.07 of the step between two contours wide, measured in height. On a hilltop's near-level ground that share of a step is a band tens of metres across, drawn as a dark ring round the summit (Sunwater's hill, planet 23, at 46.0, 37.3). **Mend:** a contour's line is also no wider than three pixels of the screen (terrain.wesl, `contour_width`), so it is a line at any slope (`sunwater-ring.png`).

### What moved in the played game

**The sea's squares** move no fact of the played century on either start: the gate's eight areas swept with the switch off and on give the same 1,590 facts each to 1900. Past 1900 the trunk road's bill reads the courses, and `run.bin` carries them, so the golden files' four for 1901 to 2050 moved on both starts and the three for 1750 to 1900 held.

**The lakes' shelf** moves the land itself where an area has such a lake by ground that is used: the relief and slope of a cell are read from the heights, and a cell by a pocket lake no longer has the planet's sea floor in it. Five of the gate's eight areas move from 1750 (planets 6, 11, 12, 13 and 23: farm land at the opening by under a square kilometre in a thousand or two, and the century after it as any nudge moves it; the people of 1900 by -1.4 to +4.1 per cent). Planets 7, 22 and 21 hold in every fact. The standing check to 2050 reads the eight inside, twelve of twelve; the island maker's islands do not move in any fact; the colony's check meets 17 of 24 where it met 15.

### What is left

- **Ferries and bridges over standing water in the simulation** (above).
- **A ferry's boat lies moored at its landing** and nothing is seen crossing: the carters' rounds keep off a road a ferry carries that year (`trains::road_routes`), since a cart on the water with no boat under it is no sight. A boat that goes over with a cart on it is a piece of its own.
- **Planet 23's small map is white at the top:** the planet's own map colours the polar climate white (`isostate-globe`, `climate.rs`); the globe's line to change.
- **The zigzag lines in the hills at Sunwater** are roads: a course over ground steeper than a cart's limit climbs in short hairpins, since nothing prices a corner, and it is drawn as it is kept (docs/rules/courses.md, "What is left" and "Zigzags": the game should ease it when it draws it). Seen at 48.6, 36.0 on planet 23 (`before/sunwater-zigzag.png`); not mended here.
- **Not looked into:** the pale blank lots by towns in 1900, a steep stream drawn as a doubled line.
- **A closed lake is still drawn and used as fresh.**

## The lowland's rulers (10 December 2026)

The planet's land is upland almost everywhere. Of the land people farm in 1800 on the gate's eight areas, a fifth of the links between neighbouring cells of 2 km step more than 53 m (1 in 37.7), where the lowlands the economies of 1750 to 1900 grew on step so in 0 to 7 per cent of theirs. Two causes stand out in how the land is made. The arcs build several times the crust Earth's do: 4 km³ for each km² of ocean floor that goes down, where Earth's arcs add about 2.5 km³ a year (Scholl and von Huene 2009, a USGS abstract) as about 3 km² of floor goes down, some 0.8 km³ a km². And the rivers' load builds nothing on land: it is laid under the sea or taken off the planet, so no delta or coastal plain forms. This section is the first of four steps that mend both from their causes, each born asleep, and measure them together before the globe's model 2 is switched on once.

### Three of the plates' numbers made settings

Three numbers in `plates.rs` became settings, each at the value the code had:

- `arc_bump_m`, 1,200: a height given to the arcs active in an era, at the middle of the arc's bell, on top of what their crust holds up. It is not isostatic, and in deep time it stands under each era's wear and goes when the arc moves on.
- `rough_m`, 350: the roughness laid on the heights after the 12 km smoothing (noise 90 km across with octaves down to about 6 km, moving with the crust).
- `crust_noise_km`, 5: how far the continents' first crust departs from its 34 km (noise 250 km across, about 750 m of height either way).

With `swell_m` (500) they are the three heights that come from numbers rather than causes; `arc_yield_km` (4) was a setting already. A kept planet's name is made from its settings written out (the core's `globeland::cache_path`), so a new setting always written would rename every planet. Each of the three is therefore written only when it is not today's value (serde's `skip_serializing_if`), and every planet keeps its name and its land: the small planet's three fingerprints are held to main's in `tests/lowland.rs`, and planet 1 at full size gave the same plates, rock, worn land and handed-over area, to the bit, as before (af20e9d67c1e2bc3, e33a8b2af03fd23b, 4b4dc21f455b130e, dc2ff9bec780f185). The names of planets 1 to 8 and the gate's eight are unchanged.

### The rulers

`cargo run --profile work -p isostate-core --example lowland -- --cache DIR --out DIR --arms "today:;arcs:arc_yield_km=0.8,arc_bump_m=0"` measures, for planets 1 to 8 and the gate's eight, each arm's planet against Earth (the example's head says how each ruler is taken). An arm is a set of the globe's settings. The example makes each arm's planet, keeps its played area in a folder of the arm's own under the name the game gives the planet as it comes, and plays the game there to 1800 (the game's rules, the settled start, six families), so that the farmed land is the game's own. It changes nothing of the game's.

| ruler | where | Earth |
|---|---|---|
| land under 200 m, under 500 m; median; over 2 km | the whole worn planet, ice left out | 28 / 56 %, 417 m, 11 % (all land); 30 / 60 %, 376 m, 6 % (without Antarctica and Greenland) |
| low links over 53 m | links between two cells both under 200 m, on the played area | real lowlands 0 to 1 %; the Pennines' valley floors 12 % |
| level cells, best 40 km square | cells whose four links all step 20 m or less; the 20 by 20 cells with most | Kantō plain 100 %, Po 98, Midlands 66, Paris 53, Bohemia 36, Saxony 13, Wales 2, Pennines 1, Swiss plateau 1 |
| level links at 9 km | points 9 km apart over the played area, stepping under 36 m (8 m a 2 km) | the regions round Paris 71 %, the Ruhr 62, the Midlands 55, Saxony 50, the Pennines 44, the Po 36, Kantō 36, Bohemia 32, Wales 28, Switzerland 16 |
| broad tilt | the mean step between 10 km means, over links of land farmed or built on in 1800 | lowlands 1 to 4 m, Bohemia 9, Saxony 8, the Pennines 16 |
| lived-on links over 53 m | links of land farmed or built on in 1800 | lowlands 0 to 7 %, uplands 34 to 50 % |
| copper and gold within 300 m, limestone and chalk at the surface, islands of 50 to 5,000 km², the young ranges' height | the whole planet | none: what an arm may lose, set against today |

Earth's heights are ETOPO1, NOAA's one arc-minute grid of the ice's surface, read at 20,000 points of an equal-area lattice through OpenTopoData's public service. The squares and the regions are SRTM version 3 at 3 arc-seconds, read the same way at 500 m and taken in cells of 2 km as the game takes its own. They are rulers, not targets: no number of the making is to be chosen to bring the land to them.

### The first measure: the arcs at Earth's yield, then the noises off

Three arms on the sixteen areas (planets 1 to 8 and the gate's eight, 14 planets), measured through the whole making and played to 1800:

- **today**, the planet as it comes;
- **arcs**: `arc_yield_km` 0.8 (Earth's, above), `arc_bump_m` 0, and `rock.arc_km` 0.4 in place of 2, so that an arc needs a fifth of the gain it needed to lay granite, copper and gold;
- **quiet**: the arcs, and the three noises off (`swell_m`, `rough_m`, `crust_noise_km` at 0).

Means of the eight planets (the whole planet) and of their played areas, link shares pooled; planets 1 to 8 first, the gate's eight after the stroke:

| | today | arcs | quiet | Earth |
|---|---|---|---|---|
| land under 200 m | 23.6 / 20.6 % | 27.9 / 25.8 | 34.0 / 29.1 | 28 to 30 |
| land under 500 m | 49.3 / 45.2 % | 56.8 / 54.2 | 68.9 / 59.5 | 56 to 60 |
| median height | 513 / 572 m | 423 / 453 | 325 / 410 | 376 to 417 |
| land over 2 km | 6.0 / 6.7 % | 2.9 / 2.5 | 1.6 / 2.7 | 6 (11 with the ice sheets) |
| highest point | 4,831 / 5,364 m | 4,335 / 4,539 | 3,717 / 3,817 | |
| low links over 53 m | 15.9 / 20.8 % | 12.5 / 12.4 | 5.9 / 5.1 | 0 to 1 |
| level cells, best 40 km square | 32 / 28 % | 47 / 63 | 72 / 60 | Kantō 100 ... Saxony 13 |
| level links at 9 km | 18.8 / 19.2 % | 27.6 / 30.6 | 42.9 / 37.5 | 16 to 71 |
| lived-on links over 53 m, 1800 | 21.7 / 17.7 % | 12.4 / 11.8 | 9.1 / 9.1 | lowlands 0 to 7 |
| broad tilt, lived on, 1800 | 20.4 / 19.0 m | 14.3 / 14.0 | 11.5 / 11.7 | lowlands 1 to 4, Pennines 16 |
| copper / gold within 300 m | 0.64 / 0.29 % ; 0.94 / 0.46 | 1.18 / 0.46 ; 2.12 / 0.85 | 1.03 / 0.42 ; 2.18 / 0.86 | |
| limestone and chalk at the surface | 16.8 / 13.9 % | 15.7 / 13.8 | 12.3 / 10.4 | |
| islands of 50 to 5,000 km² | 44 / 42 | 32 / 18 | 20 / 18 | |

What it says:

- **The arcs at Earth's yield do most of the work, and alone bring the planet's heights to Earth's**: under 200 m, under 500 m and the median each fall inside or beside Earth's band. They cut the rough low links by a fifth to two fifths (still far above the lowlands'), cut the farmed land's rough links by about two fifths and its broad tilt by 30 per cent, and raise the level land by about half.
- **The noises off take the land further,** past Earth's share under 200 m on planets 1 to 8 (34 against 28 to 30 per cent). Its farmed land tilts less than the Pennines' (11.5 m against 16), still three to ten times the lowlands'.
- **Mountains go.** Land over 2 km falls from Earth's 6 per cent to 2 or 3, and the highest points by 500 to 1,500 m: the arcs were standing in for the Andes' shortening, which nothing yet makes.
- **What is lost:** island arcs (44 to 32 and 20 on planets 1 to 8, 42 to 18 on the gate's) and, with the noises, a quarter of the limestone at the surface. Copper and gold are not lost but nearly doubled, though `rock.arc_km` was scaled by the same fifth as the yield; why is not yet known.
- **Each arm is a different planet,** not the same one lowered: the first crust and the arcs move the welds and the splits, so the continents lie elsewhere and the played area is found elsewhere. The comparison is between spreads of planets, not place by place.

The steps after this one add the rivers' load (`wear.delta`, `deep.delta`, `ice.river_fill`), which builds plains that this measure has none of, and measure all the arms together before model 2 is switched on.

### A delta's front in the 500 m wear (`wear.delta`, off)

Today the 500 m wear drops almost everything its rivers wear. On planet 1 its three grids wear 193,600 km³ of rock and bring 182,000 km³ to the sea; the sea's first cell keeps 9,000 km³ (filled to 1 m under the sea, over the ocean floor too) and the other 173,000 km³ leave the planet unbooked, as does all that the waves cut. The second step of the four puts a delta's front in its place, born off.

**The rule.** Where a river reaches the sea, its load builds the sea floor up to the sea plus the river's flood depth (one bankfull depth, 0.3 Q^0.4 m, the wear's own hydraulic geometry: 1.9 m at 100 m³/s), nearest the mouth first, with a front sloping down from that top at 3 degrees, the continental slope's mean (1 to 10; `wear.front_deg`), to where it meets the sea floor: its foot. The front's surface is a cone from the mouth, measured along the sea, with its top cut flat at the flood height. Its apex is raised until the cone holds the step's load; a large load makes a flat top running out from the mouth (land: a delta plain), a small one only a mound under the sea. Each step's mouths are built after the drainage, in the order of their cells, so that the result does not hang on the order the rivers were met, or on the number of threads. Next step the river runs across its new plain to the new coast, and the plain behind rises with it, as a graded river's must.

**The deep.** What reaches the ocean floor deeper than the ice age's fall of the sea (`climate.glacial_sea_m`, 120 m under the sea of the moment) is not laid: it passes the front's foot to the fans of the ocean floor, and is booked to the deep. That depth is where the shelves of the ice ages end, as Earth's shelves break near 140 m, and it uses a number the planet already has. Two other ways were tried and dropped. Every cell over ocean floor as the deep: the ocean crust begins at the coast on these planets, so the front built less than today's first cell. And everything laid, fans included: the cone into 3 to 4 km of water is 60 to 80 km across and is searched again for each mouth at every step, which on planet 1 would have taken an hour.

**The waves.** With the delta on, what the waves cut is laid the same way from the deepest sea beside the cut cell, with its top at the 2 m under the sea the waves cut to: a wave-built terrace in front of the wave-cut platform. With the foreshore rule of stage 4c a terrace in front of a cliff slows its cutting.

**The books.** `Worn::books` holds a line for each grid of the wear and one for the flats filled at the end, in km³: rock worn, loose cover kept on land (laid less what the front laid, net of what the rivers cut out of it again, so it can fall below 0), brought to the sea, on the front, to the deep, and dust (what lakes and dry basins could not hold, which the 500 m wear also dropped unbooked). They are kept with the delta off too: then the front is the first cell and the deep what it dropped. On every grid of the small test planet, brought to the sea equals the front and the deep together to a millionth (`tests/lowland.rs`). The globe's `wear` example and the core's `lowland` example print them.

**Asleep.** `wear.delta` is written into a planet's settings only when on, and `wear.front_deg` only when not 3, so no kept planet is renamed: the small planet's fingerprints are main's, the names of planets 1 to 8 and the gate's eight are unchanged, and the game's sweeps on both starts differ from main in no fact. With the delta on a planet takes about 40 s more to make (88 against 130 s for planet 1 on a quiet machine).

**What it does.** Planets 1 to 8 and the gate's eight, today and with the delta, through the whole making and played to 1800 as in the first measure (`lowland --arms "today:;delta:wear.delta=true"`). The plates are the same in both arms, and so is the played area on planets 1 to 8, 11 and 13; on 12, 21, 22 and 23 the search finds another place, since the climate run on the new land is not the same:

| | today | delta | Earth |
|---|---|---|---|
| land, share of the surface | 32.7 / 32.3 % | 34.9 / 34.3 | 29 |
| land under 200 m | 23.6 / 20.6 % | 25.8 / 22.0 | 28 to 30 |
| land under 500 m | 49.3 / 45.2 % | 53.0 / 49.2 | 56 to 60 |
| median height | 513 / 572 m | 459 / 510 | 376 to 417 |
| land over 2 km | 6.0 / 6.7 % | 5.3 / 5.9 | 6 |
| low links over 53 m | 15.9 / 20.8 % | 14.0 / 15.9 | 0 to 1 |
| level cells, best 40 km square | 32 / 28 % | 31 / 35 | Kantō 100 ... Saxony 13 |
| level links at 9 km | 18.8 / 19.2 % | 21.0 / 20.8 | 16 to 71 |
| lived-on links over 53 m, 1800 | 20.5 / 17.3 % | 19.1 / 18.2 | lowlands 0 to 7 |
| broad tilt, lived on, 1800 | 19.1 / 18.9 m | 17.4 / 17.2 | lowlands 1 to 4 |
| limestone and chalk at the surface | 16.8 / 13.9 % | 16.0 / 13.1 | |
| books, km³ (planets 1 to 8): worn, to the sea | 179,100, 168,500 | 157,500, 139,700 | |
| on the front (today: the first cell), to the deep | 10,500, 158,000 | 14,600, 125,000 | |

(Means of the planets, link shares pooled; planets 1 to 8 first, the gate's eight after the stroke. The 1800 games were played under the game's rules before the height in metres was switched on, in both arms alike.)

What it says:

- **The front keeps a tenth of what reaches the sea; nine tenths still go to the deep.** On these planets the ocean floor deepens fast beyond the coast, so most mouths reach the deep within a few cells. It is still half as much again as the first cell kept, and none of it is laid as towers over the ocean floor.
- **The land grows by about 2 points of the surface and stands lower:** the median falls by about 55 m, land under 500 m rises by 4 points (Earth's is 3 to 11 points higher still), and under 200 m by 1.4 to 2.2.
- **Where a bay lies between ranges, the rivers fill it.** Planet 8's bay becomes a plain running up between its two ranges, and its played area goes from Saxony's flatness (6 per cent level in the best square) to Bohemia's (46); its farmed land's rough links fall from 39 to 17 per cent. Planets 3 and 7 gain likewise in place.
- **On planets 2 and 6 the lowland gets rougher:** the plain by the coast stands about 50 m higher and the rivers have cut into it, so their best squares fall from 18 and 40 per cent to 0 and 1. Why is not yet known; a likely cause is that the plain behind an advancing coast rises at the slope the rivers carry their load on, which for small streams is steep (0.02 over the root of their area in km²).
- **Taken together the played areas move little:** low links over 53 m fall by 2 and 5 points, level links rise by 2, the broad tilt by 2 m. The arcs (above) did more; the deltas add plains on top of whatever land the plates make, and the last step measures them together.

### A delta's front in deep time (`deep.delta`, off)

Deep time's rivers wear every era of the plates ("Deep time A", above). What they bring to the sea is spread over 30 km of sea about each mouth (`deep.shelf_km`) and laid up to 20 m under the sea (`deep.shelf_top_m`); what the spread has no room for is lost to the deep. So no era ever builds land at a coast: the shelf stops 20 m short of the sea. The third step of the four puts the 500 m wear's front (above) in its place, born off.

**The rule.** With `deep.delta` on, each mouth's load in each step of an era's wear builds its front as in the 500 m wear: up to the sea plus one bankfull depth of the rivers reaching that mouth, nearest the mouth first, with a front at `wear.front_deg` (3 degrees) down to its foot. The mouths are built in the order of their cells. What full lakes pass down their outlets to the sea joins the front of the mouth it reaches. The shelf's spread, its depth and the loss to the deep are then not read for the rivers' load; `deep.shelf_km` is still the width over which the dust of dry basins is laid as loess.

**The deep.** The front ends, and what it would lay is booked to the deep, where the sea floor lies more than the ice age's fall of the sea (120 m) under the era's sea over crust that does not float, as in the 500 m wear, so that both wears end their shelves at one depth. In deep time it also ends over a trench's trough. The plates' heights pull the riding plate down by up to 2,500 m within 60 km of a trench, a depth held by the plate going down and not by the crust beneath. The first build let the front fill those troughs. Deep time carries the worn surface's departure from the plates' heights with the crust, as relief, so a trough filled with 2.5 km of sediment kept its fill after the trench had moved on, and a later collision lifted it higher still: planet 6 had 137 cells over 7 km before its 500 m wear and a top of 11.5 km (52 cells and 8.8 km with the delta off). With the trough as the deep it has 25 cells over 7 km and a top of 7.7 km. Earth's trenches take most of what reaches them down with the plate, or scrape it into a wedge.

**The books.** Each era's line (`deep::Stretch`) keeps its meaning with the delta on: worn, kept on land, on the front (`shelf_km3`), passed to the deep, and dust, in km³. They balance to within 0.4 to 0.6 per cent an era, as they do today (`tests/lowland.rs` holds 1 per cent on the small planet, every era). On planet 1, of 420,000 to 670,000 km³ worn an era, the front keeps 30,000 to 48,000 where the shelf kept 200,000 to 305,000; nine tenths go to the deep, as in the 500 m wear. Deep time's wear takes about 5 s more on the clock (planet 1: 12.7 against 17.5 s; these numbers from before the trough was made the deep).

**Asleep.** `deep.delta` is written into a planet's settings only when on: the small planet's fingerprints are main's, the names of planets 1 to 8 and the gate's eight are unchanged, and the game's sweeps on both starts and on the gate's eight differ from main in no fact.

**What it does.** Deep time's own land, before the 500 m wear, stands much lower with the delta: on planets 1 to 6, 17 to 23 per cent of it is under 200 m, against 5 per cent on planet 1 without; planet 1's median falls from 643 to 516 m (the globe's `deep` example, measured before the trough was made the deep). Through the whole making and played to 1800 (`lowland --arms "today:;delta:wear.delta=true;deltas:wear.delta=true,deep.delta=true"`), on planets 1 to 8 and the gate's eight:

| | today | delta | deltas | Earth |
|---|---|---|---|---|
| land, share of the surface | 32.7 / 32.3 % | 34.9 / 34.3 | 31.2 / 30.6 | 29 |
| land under 200 m | 23.6 / 20.6 % | 25.8 / 22.0 | 25.6 / 20.6 | 28 to 30 |
| land under 500 m | 49.3 / 45.2 % | 53.0 / 49.2 | 52.2 / 47.2 | 56 to 60 |
| median height | 513 / 572 m | 459 / 510 | 472 / 546 | 376 to 417 |
| land over 2 km | 6.0 / 6.7 % | 5.3 / 5.9 | 5.7 / 7.8 | 6 |
| low links over 53 m | 15.9 / 20.8 % | 14.0 / 15.9 | 20.5 / 15.8 | 0 to 1 |
| level cells, best 40 km square | 32 / 28 % | 31 / 35 | 20 / 34 | Kantō 100 ... Saxony 13 |
| level links at 9 km | 18.8 / 19.2 % | 21.0 / 20.8 | 16.4 / 16.7 | 16 to 71 |
| lived-on links over 53 m, 1800 | 20.2 / 17.4 % | 19.0 / 18.2 | 25.7 / 20.9 | lowlands 0 to 7 |
| broad tilt, lived on, 1800 | 19.2 / 18.8 m | 17.4 / 17.2 | 20.8 / 17.9 | lowlands 1 to 4 |
| copper, gold within 300 m, planets 1 to 8 | 0.64, 0.29 % | 0.64, 0.29 | 0.59, 0.23 | |
| limestone and chalk at the surface | 16.8 / 13.9 % | 16.0 / 13.1 | 14.4 / 11.3 | |
| islands of 50 to 5,000 km² | 44 / 42 | 44 / 42 | 37 / 31 | |

("Delta" is the 500 m wear's front alone, "deltas" both fronts. Means of the planets, link shares pooled; planets 1 to 8 first, the gate's eight after the stroke. All three arms were played under the same game rules, those of main on 10 December with the height in metres on.)

What it says:

- **Deep time's deltas build land, but little of it reaches the played world.** Deep time's land is a fifth lower at its median, yet after the 500 m wear the planets hold no more land under 200 m than with the 500 m front alone (25.6 against 25.8 per cent; 20.6 against 22.0), and the land is about 3.7 points of the surface smaller, near Earth's 29.
- **The broad shelves go.** Today's spread laid every mouth's load thinly over 30 km to 20 m under the sea, which built platforms along the coasts, and the 500 m wear's front then filled them into plains. The front keeps its load by the mouth and sends nine tenths past the shelf's edge, so the coasts between the mouths face deep water (the pale shallows in the planets' pictures are fewer), and the 500 m front has less to fill. Earth's shelves are spread along their coasts by the waves and the sand they drift alongshore, which neither wear has.
- **The played areas get rougher on planets 1 to 8 and stay about as they were on the gate's eight.** Each arm with deep time's delta is a different planet (deep time's wear goes into the crust), and the search finds its played area elsewhere: on planets 6 and 13 in high ground (best squares 0 and 4 per cent), on 12, 21 and 22 on a plain (44, 62 and 89 per cent). Taken together it does less than the 500 m front alone.
- **What is lost:** islands fall by a sixth to a quarter (why is not yet looked into), limestone at the surface by about 2 points, gold within 300 m by a fifth on planets 1 to 8. Land over 2 km rises on the gate's eight (5.9 to 7.8 per cent): likely the relief deep time carries with the crust, which still lifts some basins filled over continental crust (planet 6's highest cell after the mend had 4 km laid in a basin and then three collisions), if less than before the trough was made the deep.

So deep time's front, as built, is not yet a case for model 2. It may become one with the fourth step, if the ice-age sea stands low only while the ice is large (a sea 120 m down for most of the 500 m wear's years lets the rivers cut the plains deep time built), or with a shelf spread along its coast by the waves. It should be measured again among the last step's arms rather than switched on on these numbers.

### The drowned valleys filled by their rivers, and the ice-age sea's sawtooth (`ice.river_fill`, `ice.sawtooth`, off)

Two things in the ice ages ("Stage 4b", above) undo plains. At each glacial phase's end, ground the risen sea drowns less than 40 m deep is raised to a metre above it at once (`ice.fill_m`): mass from nothing, and the only thing that made today's few flats. And the sea stands 120 m down through every glacial step, 16 steps of the 500 m wear's 20, which is 3.25 of its last 4 Myr, so the rivers cut every plain by the coast down toward a sea that low. On Earth the sea stood that low only near each glacial maximum. The fourth step of the four makes a switch for each, born off.

**The river fill.** With `ice.river_fill` on, nothing is raised at a phase's end. The risen sea floods the valleys the rivers cut, and each river now reaches the sea at the head of its drowned valley; that is its mouth, and the delta's front (above) fills the sea nearest its mouth first, up to the sea plus the river's flood depth. So each drowned valley is filled from its head by its own river's load, as the bay-head deltas of the last 7,000 years have filled Earth's (Stanley and Warne 1994, *Science* 265). It asks for `wear.delta`: without the front the drowned valleys stay drowned. No other pass was added: one that handed each river's load to its valley at the moment of the rise would count the load twice, since the front lays it in the next step.

**The sawtooth.** With `ice.sawtooth` on, the sea falls as the world's ice grows. In a glacial phase of g steps it stands k / g of its fall (`climate.glacial_sea_m`, 120 m) below today's in the k-th step, its whole fall only in the last (the glacial maximum), and it comes back at once at the phase's end: ice sheets grow slowly and melt fast, the sawtooth of the sea-level record of the last million years. With the game's schedules (on the middle grid two phases of five glacial steps, on the finest two of three) the sea stands 24, 48, 72, 96 and 120 m down, and 40, 80 and 120, so it stands at its whole fall for 0.75 of the last 4 Myr instead of 3.25, and 60 m below today's on average instead of 97.5. The fall is the world's ice, not this planet's (the glacial sheets of a planet of 350 km hold some thousands of km³ of ice, a few millimetres over its million km² of sea), so it is a schedule and not read off the planet's own sheets. The glacial phase's climate is still the glacial maximum's throughout; only the sea is graded. The ice's carving floor and the bed of the ice's empty cells read the sea of the step.

**Asleep.** Both are written into a planet's settings only when on. With both off the arithmetic is the old one, to the bit: the small planet's fingerprints are main's (`tests/lowland.rs`), the names of planets 1 to 8 and the gate's eight are unchanged, and the game's sweeps on both starts and on the gate's eight differ from main in no fact. `tests/lowland.rs` also holds each switch, with the front, moving the worn land and not the plates or the rock, the books balancing to a millionth, and the sawtooth's falls on the game's two schedules.

### The arms measured together

Seven arms on planets 1 to 8 and the gate's eight (14 planets), each through the whole making and played to 1800 under the game's rules of 11 December, with one program (`lowland --arms ...`):

- **today**, the planet as it comes (each played area the kept one, to the bit);
- **arcs**: `arc_yield_km` 0.8, `arc_bump_m` 0, `rock.arc_km` 0.4 (the first measure's);
- **quiet**: the arcs and the three noises off (`swell_m`, `rough_m`, `crust_noise_km` 0);
- **shore**: the 500 m wear's front, the river fill and the sawtooth (`wear.delta`, `ice.river_fill`, `ice.sawtooth`);
- **deltas**: the shore and deep time's front (`deep.delta`): all three steps of the rivers' load;
- **arcshore**: the arcs and the shore;
- **all**: the quiet arm and the deltas;
- **quietshore**: the quiet arm and the shore (all but deep time's front), measured after the rest, when they showed deep time's front to be the arm that cost.

Means of the planets, link shares pooled; planets 1 to 8 first, the gate's eight after the stroke:

| | today | arcs | quiet | shore | deltas | arcshore | all | quietshore | Earth |
|---|---|---|---|---|---|---|---|---|---|
| land, share of the surface | 32.7 / 32.3 % | 31.9 / 31.7 | 31.4 / 31.6 | 34.7 / 34.1 | 30.9 / 30.3 | 32.8 / 32.3 | 29.1 / 29.1 | 32.0 / 32.2 | 29 |
| land under 200 m | 23.6 / 20.6 % | 27.9 / 25.8 | 34.0 / 29.1 | 25.3 / 21.5 | 25.0 / 19.9 | 29.4 / 25.4 | 34.3 / 26.9 | 34.9 / 29.5 | 28 to 30 |
| land under 500 m | 49.3 / 45.2 % | 56.8 / 54.2 | 68.9 / 59.5 | 52.8 / 48.9 | 51.8 / 46.9 | 58.4 / 55.8 | 67.2 / 55.7 | 70.2 / 60.9 | 56 to 60 |
| median height | 513 / 572 m | 423 / 453 | 325 / 410 | 463 / 513 | 478 / 552 | 401 / 431 | 330 / 456 | 312 / 392 | 376 to 417 |
| land over 2 km | 6.0 / 6.7 % | 2.9 / 2.5 | 1.6 / 2.7 | 5.4 / 6.0 | 5.8 / 7.9 | 2.7 / 2.3 | 1.5 / 3.1 | 1.5 / 2.6 | 6 |
| highest point (mean) | 4,831 / 5,364 m | 4,335 / 4,539 | 3,717 / 3,817 | 4,790 / 5,328 | 4,725 / 5,163 | 4,291 / 4,516 | 3,392 / 3,550 | 3,688 / 3,773 | |
| low links over 53 m | 15.9 / 20.8 % | 12.5 / 12.4 | 5.9 / 5.1 | 13.4 / 16.7 | 15.6 / 14.5 | 7.4 / 7.8 | 5.3 / 6.4 | 3.7 / 2.5 | 0 to 1 |
| level cells, best 40 km square | 32 / 28 % | 47 / 63 | 72 / 60 | 33 / 30 | 35 / 39 | 65 / 61 | 65 / 56 | 68 / 65 | Kantō 100 ... Saxony 13 |
| level links at 9 km | 18.8 / 19.2 % | 27.6 / 30.6 | 42.9 / 37.5 | 21.4 / 19.5 | 17.1 / 18.9 | 31.4 / 28.4 | 39.6 / 36.0 | 46.4 / 43.5 | 16 to 71 |
| lived-on links over 53 m, 1800 | 20.2 / 17.4 % | 12.6 / 11.9 | 8.7 / 9.0 | 20.1 / 19.2 | 23.1 / 19.9 | 9.9 / 12.6 | 15.0 / 13.2 | 9.6 / 10.4 | lowlands 0 to 7 |
| broad tilt, lived on, 1800 | 19.2 / 18.8 m | 14.6 / 14.0 | 11.0 / 11.6 | 17.6 / 17.4 | 19.3 / 17.5 | 12.5 / 13.7 | 14.0 / 13.7 | 11.5 / 12.2 | lowlands 1 to 4 |
| copper, gold within 300 m | 0.64, 0.29 ; 0.94, 0.46 % | 1.18, 0.46 ; 2.12, 0.85 | 1.03, 0.42 ; 2.18, 0.86 | as today | 0.59, 0.23 ; 0.99, 0.48 | as arcs | 1.14, 0.44 ; 2.19, 0.93 | as quiet | |
| limestone and chalk at the surface | 16.8 / 13.9 % | 15.7 / 13.8 | 12.3 / 10.4 | 16.2 / 13.2 | 14.5 / 11.4 | 15.0 / 13.6 | 11.6 / 10.0 | 12.0 / 10.0 | |
| islands of 50 to 5,000 km² | 44 / 42 | 32 / 18 | 20 / 18 | 44 / 42 | 37 / 31 | 32 / 18 | 12 / 12 | 20 / 18 | |
| books of the 500 m wear, planets 1 to 8, km³: worn, on the front, to the deep | 179,100, 10,500, 158,000 | 105,400, 5,900, 93,300 | 86,200, 5,300, 76,300 | 157,000, 14,700, 124,400 | 148,100, 15,600, 123,800 | 92,900, 7,200, 76,900 | 68,200, 4,300, 61,100 | 74,200, 5,200, 62,100 | |

What it says:

- **The river fill and the sawtooth change little on their own.** The shore arm is the 500 m front of the second step with the two switches added; set beside that front alone (the table of `wear.delta`, above), the means move by half a point or less: under 200 m 25.8 to 25.3 and 22.0 to 21.5 per cent, low links 14.0 to 13.4 and 15.9 to 16.7, the best square 31 to 33 and 35 to 30. Measured apart, each with the front, they pull a little opposite ways. The river fill alone leaves the land a little higher (median 459 to 466 m and 510 to 516) and the farmed land a little rougher (lived-on links over 53 m 19.0 to 20.7 and 18.2 to 19.6 per cent): in the one interglacial step of each cycle the rivers fill less than the 40 m refill made from nothing. The sawtooth alone leaves the land a little lower (median 456 and 508 m, low links 13.0 and 15.6 per cent) and the farmed land as it was. The interglacials are one step in four or six of the schedule, so the rivers have little time at today's sea to fill their valleys; that, more than either rule, is why so little moves.
- **The arcs and the shore together come nearest Earth's heights,** each of under 200 m, under 500 m and the median inside or beside Earth's band on both sets (29.4 / 25.4 %, 58.4 / 55.8 %, 401 / 431 m). The front does more on the arcs' land than on today's: with the arcs it cuts the rough low links from 12.5 to 7.4 per cent and lifts the best square from 47 to 65, where on today's land it moved them by a point or two. The arcs' land stands lower, so more of it lies within the reach of a plain graded from the sea. The farmed land of 1800 steps over 53 m on a tenth of its links and tilts 12 to 14 m a link: still above the lowlands' 0 to 7 and 1 to 4, near the Pennines' 16 for the tilt.
- **Deep time's front still costs more than it gives.** The deltas arm against the shore: land 34.7 to 30.9 per cent of the surface, the lived-on links over 53 m 20.1 to 23.1 per cent on planets 1 to 8, islands 44 to 37 and 42 to 31, limestone down 2 points, land over 2 km up on the gate's eight (6.0 to 7.9). The ice-age sea standing lower only at the maxima did not change that verdict.
- **All of them** brings the land's share to Earth's 29 per cent exactly and makes the most level land after the quiet arm, but loses the most: islands 44 to 12, a third of the limestone, land over 2 km to 1.5 per cent and the highest points to 3.4 km. Its farmed land is rougher than the quiet arm's (15.0 against 8.7 per cent), deep time's front again.
- **What is lost**, against today: in arcshore, island arcs (44 to 32 and 42 to 18) and the mountains over 2 km (6 to 2.7 per cent: the Andes by their cause, held in the study's order of work, are what would bring them back); limestone by one to two points; copper and gold are not lost but nearly doubled, as in the first measure.
- **Without deep time's front, the quiet arm with the shore makes the levellest land of any arm**: rough low links 3.7 and 2.5 per cent, near the real lowlands' 0 to 1, level links at 9 km 46 and 44 per cent, its farmed land as level as the quiet arm's. But it overshoots Earth's heights on planets 1 to 8 (under 500 m 70 against 56 to 60 per cent, the median 312 m against 376 to 417), as the quiet arm did before the rivers were given their load: the overshoot is the noises', not the front's or the sea's.

**Which arms should make model 2.** My reading is the arcshore arm: the arcs at Earth's yield with no lift that is not isostatic, the 500 m wear's front, the river fill and the sawtooth (`arc_yield_km` 0.8, `arc_bump_m` 0, `rock.arc_km` 0.4, `wear.delta`, `ice.river_fill`, `ice.sawtooth`). It is the one arm whose heights fall inside Earth's band on planets 1 to 8 and just beside it on the gate's eight, overshooting on neither; it halves the rough low links and doubles the best square against today; its farmed land of 1800 steps over 53 m on a tenth of its links where today's does on a fifth; and it loses only the island arcs and half to two thirds of the land over 2 km, which the Andes by their cause would give back. The river fill and the sawtooth change little in the means, but each replaces a rule that made or kept ground by number (mass raised from nothing; a sea held 120 m down for 3.25 Myr) with one by cause, at no cost in time. Deep time's front should stay off until the shelves are spread along their coasts. The noises are a later question: with them off the land is the levellest, but lower than Earth's, and more than a quarter of the limestone and more than half the islands go. Switching model 2 on is the designer's decision, after the pictures.

Pictures: `areas.png`, a row a planet and a column an arm, each played area at 500 m with a band every 50 m and the best 40 km square in red; `places.png`, every arm's land drawn over today's played area, so that the same ground is seen in each (in the arms that move the plates it is different ground: the continents lie elsewhere); `planets.png`, each planet whole.

## The lowland made the game's, 14 December 2026

The arcshore arm of the section above is now the game's land. `GlobeParams::game()` turns `arcshore` on, which lays its six settings: the arcs at Earth's yield (`arc_yield_km` 0.8, `arc_bump_m` 0, `rock.arc_km` 0.4), the 500 m wear's front (`wear.delta`), rivers filling their drowned valleys (`ice.river_fill`) and the ice-age sea's sawtooth (`ice.sawtooth`). `Default` keeps it off, so that parameters written before it read back as the land they were played on. From 11 to 14 December the switch was the experimental rules' first line; it has left the set, so the experimental rules no longer change the planet (`island_map::planet_of` adds " experimental" to a planet's name only while a line of the set is the land's, and the planet's own view's `--experimental` only begins a game under those rules).

Every planet and its played area are new. A planet's name is made from its settings, so the lowland's planets are kept under new names beside the old ones. A save now says which land it stood on (`"lowland"`, the save's layout 5); a save of an earlier layout stood on the lowland only if it was begun under the experimental rules (`Save::on_lowland`). Two saves made on planet 7 before the change, one under each set of rules, replay to the bit after it, each on its own planet.

### The land is the arm that was measured

The rulers of the section above, taken again by the `lowland` example on the game's land (one arm, `today:`), give the means of the arcshore arm to the digit: on planets 1 to 8 land under 200 m 29.4 per cent, under 500 m 58.6 (58.4 measured on 11 December), the median 401 m, over 2 km 2.7 per cent, the highest point 4,294 m (4,291); on the gate's eight 25.4, 56.0 (55.8), 431 m, 2.3 and 4,519 m (4,516). The two that move do so on planet 7 alone (under 500 m 62.0 against 60.5 per cent, its top 4,359 m against 4,335). The cause is the libm maths of the section "The same planet everywhere": the planets of 11 December were made in the system's own sines and exponentials. The commit before libm, given the arm's six settings, makes planet 7 with all 31 of its land's rulers equal to 11 December's to the bit. Under libm the last bits differ, and a planet's history carries them further on 7 than on the rest, where the rulers agree to three or four figures.

### What it moved in the game

On the gate's eight to 2050, set beside the same eight on libm's planets without the lowland:

- **Settled.** People in 1900 fall 6 per cent (407,700 to 382,100) and in 2050 5 per cent. Towns in 1900 fall from 10.6 to 9.5 and in 2050 from 14.5 to 10.6; the last town is founded in 1894, not 1932. The real wage over 1750 rises from 5.3 to 5.6 in 1900 and from 22 to 25 in 2050. Railways in 1900 are 3 per cent longer, and the first opens in 1838, not 1842. Canals carry seven times the tonne-kilometres of 1860 and reach more collieries (0.75 lines to 2.75), as a lowland with its rivers in drowned valleys should.
- **Landfall.** People in 1900 fall 3.5 per cent and in 2050 rise 9. Towns fall a sixth on both dates. Railways in 2050 are 18 per cent longer, with 40 lines to farms where there were 15.
- **Checks.** Every run finished on both starts, and every one kept its books. Against main's reference the standing check holds 9 of its twelve facts (12 of 12 by the mean); without the lowland it held 12. The colony's check is 15 of 24 (14 before); the written check 12 of 29 settled (13 before) and 13 of 25 from landfall (12 before).

The three facts outside their tolerance are each moved by one or two areas, which lie on new ground. The real wage in 1900 (+21 per cent shared) and the share in towns (+10) are lifted by area 23, which was high and bare and is now a low plain (mountains 46 per cent of its land to 2): its wage rises 70 per cent and its towns' share 54. Railway km in 1900 (+40 per cent shared) is lifted by area 21, whose track goes from 310 to 1,780 km, and 22 (+46 per cent), while five of the eight build 11 to 23 per cent less and 23 none by 1900.

Planet 7, the game's first, now lies in the dry belt at 21° N with two thirds of its land arid. No motor vehicle is found there by 1970, no tractor by 1955 and no lorry by 2050, so the tests that waited for those on planet 7 were moved to planets where they come (5, 4 and 3), each with a comment saying why.

### The gate's eight on the new land

The area the game plays on a planet is the one that crosses the most climates, and on a new planet it lies elsewhere: planet 6's moved from 23° N 14° W to 25° S 48° E. So the gate's eight areas are new ground, and five of them no longer have what `GATE_AREAS` names them for (measured with the `globe_areas` example):

| area | named for | before the lowland | on the lowland | holds |
|---|---|---|---|---|
| 6 | temperate and wet, a long coast, a great river coming in | temperate 41 % of the land, rain 919 mm, coast 623 cells, river 116 m³/s | temperate 16 %, dry 66 %, rain 393 mm, coast 209, river 24 | no |
| 7 | dry, with coal and ore | dry 67 %, coal 748 cells, ore 610 | dry 67 %, coal 216, ore 1,070 | yes |
| 22 | tropical | tropical 33 % | tropical 23 % (11 and 13 have more) | weakly |
| 11 | cold winters, rich ground | cold-winter 15 %, fertility 0.49 | cold-winter 11 % (the most of the eight), fertility 0.56 (the most) | yes |
| 12, radius 220 | ice in sight | ice on 0.27 % of the land | no ice | no |
| 21 | a long coast, rivers coming in, rich ground | coast 809, river 85 m³/s, fertility 0.55 | coast 154, river 4, fertility 0.27, mountains 35 % | no |
| 13 | mostly inland, the most coal | land 85 % of the map, coal 1,409 (the most) | land 51 %, coal 178 | no |
| 23 | poor ground, high and bare, next to no coal | mountains 46 %, highest 4,858 m, coal 8 | mountains 2 %, highest 1,385 m, coal 31 | no |

The list is left as it is here: choosing again is a change of the gate's own. Of planets 1 to 24 on the lowland (12 left out at its own size), those that serve best are 15 for area 6 (temperate 35 per cent and rain 732 mm, the most of them, a river of 45 m³/s), 3 for 21 (coast 575 cells, 223 rivers coming in, fertility 0.50), 17 for 13 (land 77 per cent of the map and coal 1,149 cells, the most of them) and 18 for 23 (coal 24 cells, ore 42, fertility 0.35, the poorest of them but 21); none of them is both high and without coal. For area 12, planet 4 at radius 220 has ice on 0.32 per cent of its land and tundra on 15 per cent (planets 1 to 6 at that size measured; 4 alone has ice).

### What is left

- **The high mountains.** Land over 2 km is 2.3 to 2.7 per cent, against Earth's 6, and the highest points stand at 4.3 to 4.5 km where they stood near 5. The Andes by their cause, in the study's order of work, are what would bring them back.
- **The gate's areas**, chosen again on the new planets.
- **Planet 7** as the game's first planet: dry and slow to industrialise. Whether another number should open the start page is a question of the game's, not of the land's.

## The high mountains by their cause (15 December 2026)

The lowland took the top off the land: over 2 km fell from 6.0 and 6.7 per cent to 2.7 and 2.3 (planets 1 to 8, the gate's eight), against Earth's 5.9 without its ice sheets. Its arcs had been standing in for something the plates never made: where ocean goes down under a continent, the riding plate's crust was thickened by the arc's magma alone, never shortened. This section measures where the high land comes from, adds the shortening by its cause (`shorten`, a setting of the plates, off), and measures it. It stays off: it gives the mountains back, but takes the lowland with them.

### The rulers

The `lowland` example now measures land over 1 and 3 km beside over 2 km, on the whole planet and on the played area. Earth's, from the same ETOPO1 points: 19.9, 5.9 and 3.1 per cent of land without Antarctica and Greenland, 25.7, 11.0 and 5.0 with them. It also splits the land over 1, 2 and 3 km by the cause of its crust: each era's gain (`Era::gain_qkm`) by the era's mark, weighed by the plates' settling since (`relax_myr`), and the cause with the most: a collision belt, an arc on a continent (an Andean margin), an arc on crust an arc made from the ocean or on the ocean floor (an island arc), a hotspot, a bell's fringe (gain in an era marked otherwise), or none (less than 1 km weighed). It does so on the worn land and on the plates' land before the 500 m wear, the ice left out of both.

### Where the high land comes from

Means of the planets, as shares of all their land (worn):

| | over 1 km | over 2 km | over 3 km |
|---|---|---|---|
| before the lowland, planets 1 to 8 | 24.9 % | 6.0 | 1.1 |
| of which belt / Andean arc / hotspot / fringe / none | 11.8 / 1.1 / 1.1 / 1.6 / 9.2 | 3.9 / 0.3 / 0.3 / 0.3 / 1.2 | 0.9 / 0.0 / 0.0 / 0.0 / 0.1 |
| the lowland (the game's), planets 1 to 8 | 16.3 | 2.7 | 0.6 |
| of which belt / Andean arc / hotspot / fringe / none | 8.0 / 0.7 / 1.1 / 0.5 / 6.0 | 2.2 / 0.1 / 0.2 / 0.1 / 0.2 | 0.55 / 0.01 / 0.01 / 0 / 0 |
| before the lowland, the gate's eight | 28.5 | 6.7 | 1.7 |
| the lowland, the gate's eight | 18.5 | 2.3 | 0.5 |

Island arcs hold none of it (under 0.1 everywhere). Before the 500 m wear the land over 2 km is 6.5 and 2.9 per cent on planets 1 to 8.

- **The continental arcs held little of the 6 per cent themselves**: 0.3 points before the lowland, 0.1 on it. They held it at one remove. Of the 3.3 points lost, 1.7 are the belts' and 1.0 had no cause over 1 km: the arcs' five-fold magma made thicker margins and more floating crust, and a collision piles up the crust it meets, so thinner margins make lower belts.
- **The wear takes little**: 0.2 to 0.5 points of the land over 2 km, the same with or without the lowland. The high land is lost in the plates, not in the wear, so nothing here calls for keeping high plateaus by their dryness.
- **The belts stand as young belts do**, holding two thirds or more of the land over 2 km. What the planet lacks is mountains of the margins' own.

### The rule

**A riding continent shortens over its trench** (`Settings::shorten`, with `shorten_share` 0.14, `shorten_km` 165 and `shorten_width_km` 80; all off as the game comes and written into no planet's settings, so every kept planet keeps its name). At a trench cell where ocean goes down under floating crust, the riding plate's velocity in the plates' own frame (each plate's `spin`, the frame the hotspots stand still in) is set against the convergence of the two plates. If the riding plate moves toward the trench, the share of the floor going down there that its margin's shortening matches is 0.14 times that motion over the convergence (at most 1); a plate moving away from its trench (the Marianas) does not shorten. The volume is that share, times the floor going down (`trench_area`), times the riding crust's thickness: the collision belt's arithmetic. Each trench's volume (the pair of plates) is spread over a bell 165 ± 80 km behind the whole trench, on the riding plate's floating crust, held to the arcs' 70 km cap. A trench whose crust behind does not reach the bell's middle folds nothing.

**Its sources.**

- The share, read directly from Heuret and Lallemand (2005, *Physics of the Earth and Planetary Interiors* 149, 31-51), Table 1: in North Chile (19° to 27° S) the back-arc's shortening against South America's motion toward the trench in the hotspot frame, Vd / Vup, is 9.3/43.6, 6/47.9, 4.7/46.6, 5.8/46.9 and 5.5/45.1 mm a year, a mean of 0.137, taken as 0.14 (the present day: GPS of the 1990s and the hotspot frame's motion of the last few Myr). Checked against Colombia (0.21, 0.07 and 0.33, mean 0.20) and Juan Fernández (0.12, 0.11). Their finding, read directly: back-arc deformation follows the upper plate's motion in that frame, compression where it advances and spreading where it retreats (the Mariana upper plate retreats at 30 to 84 mm a year and spreads at 15 to 38). Over a longer span, from memory: some 300 km of shortening at 20° S since about 40 Myr ago (Kley and Monaldi 1998; McQuarrie 2002), about 8 mm a year, as the GPS gives.
- That shortening, not the arc's magma, built most of the central Andes' crust: read through a summary (Allmendinger and others 1997, *Annual Review of Earth and Planetary Sciences* 25, and later work at the Puna): 70 to 90 per cent of the thickening.
- The belt's place and width, from memory (the central Andes at about 21° S): the arc stands about 290 km behind the trench, the crust is thicker than 60 km from about 260 to 600 km, its root's middle about 430 km. So the bell's middle is 1.5 arc distances behind the trench and its half-width 0.7, scaled to this planet by its own arc (`arc_km` 110 km): 165 and 80 km.

**The booking.** Shortening is folding, not magma. The fold is kept apart from the arcs' gain while an era runs, and booked at its end: where the era's mark is not an arc's, it joins the era's gain and the cell is marked a belt's (where the bell weighed more than 0.3), so the rock folds and the forelands take their coal; where the mark is an arc's, the record keeps the arc's magma alone, so copper and gold do not move from folding. Deep time's rise reads gain and fold together. The era's log books the belts', the arcs' and the folding's crust.

**A fault found and mended before it was measured.** The first build spread each trench cell's volume over its own nearest cells, as the arcs do. A trench is several cells deep in a step, and every cell behind it is nearest its back row, so on planet 1 2.15 of the 2.21 million km³ asked for was dropped. Spreading each trench's volume over the bell behind the whole trench folds 1.96 million, beside the belts' 2.52 million and the arcs' 1.79 million. The arcs have the same fault (a front-row trench cell's magma is laid on the trench cell itself, not 110 km behind); it is not mended here.

### What it does

Planets 1 to 8 and the gate's eight, made with the lowland and with the lowland and the rule, played to 1800 (`lowland --arms "fold:shorten=true"`). Means; planets 1 to 8 first:

| | before the lowland | the lowland (the game's) | with the rule | Earth |
|---|---|---|---|---|
| land under 200 m | 23.6 / 20.6 % | 29.4 / 25.4 | 24.4 / 22.4 | 28 to 30 |
| land under 500 m | 49.2 / 45.1 % | 58.6 / 56.0 | 51.8 / 52.0 | 56 to 60 |
| median height | 514 / 572 m | 401 / 431 | 480 / 483 | 376 to 417 |
| land over 1 km | 24.9 / 28.4 % | 16.3 / 18.5 | 23.4 / 22.7 | 19.9 |
| land over 2 km | 6.0 / 6.7 % | 2.7 / 2.3 | 5.3 / 4.5 | 5.9 |
| land over 3 km | 1.1 / 1.6 % | 0.6 / 0.5 | 1.1 / 1.1 | 3.1 |
| highest point | 4,837 / 5,366 m | 4,294 / 4,519 | 4,523 / 4,639 | |
| low links over 53 m | 15.9 / 20.8 % | 7.4 / 7.8 | 9.8 / 9.7 | 0 to 1 |
| level cells, best 40 km square | 32 / 28 % | 65 / 61 | 42 / 58 | Kantō 100 ... Saxony 13 |
| level links at 9 km | 18.9 / 18.4 % | 31.4 / 28.4 | 28.1 / 26.1 | 16 to 71 |
| lived-on links over 53 m, 1800 | 19.9 / 16.7 % | 9.6 / 11.6 | 15.7 / 13.0 | lowlands 0 to 7 |
| broad tilt, lived on, 1800 | 19 / 18 m | 12 / 13 | 14 / 14 | lowlands 1 to 4 |
| copper, gold within 300 m | 0.6, 0.3 ; 0.9, 0.5 % | 1.2, 0.5 ; 2.1, 0.8 | 1.4, 0.6 ; 2.0, 0.9 | |
| limestone and chalk at the surface | 16.9 / 13.9 % | 15.0 / 13.6 | 14.2 / 11.4 | |
| islands of 50 to 5,000 km² | 44 / 41 | 32 / 19 | 30 / 21 | |
| young ranges' height | 1,284 / 1,296 m | 1,501 / 1,437 | 1,617 / 1,573 | |

- **The mountains come back**: land over 2 km nearly doubles to 5.3 and 4.5 per cent, near Earth's 5.9, and over 3 km to 1.1 (Earth 3.1). On the gate's areas the forelands' coal comes back (area 13, "the most coal", from 178 cells to 1,118; area 7 from 216 to 845), and area 21 has ice in sight.
- **The lowland goes with them**: under 200 m, under 500 m and the median all leave Earth's band, the rough low links rise by a third and the best square on planets 1 to 8 falls from 65 to 42 per cent. Land over 1 km overshoots Earth's (23.4 against 19.9). The folded crust raises the whole side of a continent behind its margin by a few hundred metres to a kilometre: broad plateaus, not narrow ranges.

So the shortening stays off: by the brief's own measure, mountains won by losing the lowland are not a pass.

### What is left

- **The bell's width.** The plates move at Earth's speeds scaled by the planet's radius (1/18), and the collision belts' 40 km half-width is near that scale; the shortening's bell was scaled by the arc instead (0.38), and on a planet of 350 km it spreads its volume over much of a continent. A bell scaled as the belts are would put the same volume into ranges about half as wide and twice as high, and might leave the plains. That is a number to choose by a stated scale before a run, and to measure again.
- **The arcs' front rows** lay their magma on the trench's edge, not under the volcanoes (above). Mending it moves every planet.
- The split counts the folded margins as belts (they are marked so), so it cannot show the rule's own share; the era's log does.

## The fold's second try (15 December 2026)

The first try at the margins' shortening spread its volume over a bell 165 ± 80 km behind the trench, scaled by the planet's arc, and raised whole sides of continents. This try chose the bell's scale before any run, from how the globe scales its other widths, mended the arcs' own spreading fault first, and ran the shortening once. Both stay off: the game's land is unchanged.

### The bell's scale, chosen before the run

The globe shrinks some things by its radius (350 km against Earth's 6,371: 1/18.2) and keeps others at their true size, and the split follows a rule. What is set by depth keeps its true size: the arc stands where the slab going down reaches about 100 km of depth, so `arc_km` (110 km) is near Earth's 100 to 300; the crust's thickness, the heights and the settling time are Earth's. What the plates' motion carries is Earth's divided by 18: the plates move 50 to 140 km an era, the continents are 400 to 550 km across, and a collision belt's half-width (`belt_km`, 40 km) is near Tibet's 600 / 18 = 33. That is why the belts stand as high as Earth's: their volume a km of boundary is the convergence times the crust, an eighteenth of Earth's, spread over an eighteenth of Earth's width.

The shortened belt takes both. Its width is the shortening's: a band thickened from 35 to 70 km of crust is as wide as the shortening that made it (the central Andes' 340 km band took some 300 to 350 km), and the shortening here is Earth's / 18, so the half-width is the Andes' 205 km / 18.2 = 11 km. Its place is the arc's: the Andes' thick crust begins at the arc, where the arc's heat weakens the crust behind it (260 km behind the trench, the arc at 290), a matter of depth, so its front scales with the planet's arc to 99 km, and its middle is half its 19 km band further on. So `shorten_km` is 108 and `shorten_width_km` 11 (they were 165 and 80).

### The arcs' fault, mended behind a switch

Each trench cell's arc magma was spread over the cells nearest it. A trench is several cells deep in a step, and every cell behind it is nearest its back row, so the front rows' magma fell on the trench cells themselves: on planets 1, 7 and 3 under the lowland, 93, 94 and 92 per cent of the arcs' crust was laid within 40 km of the trench's edge, not under the volcanoes 110 km behind it. `arc_whole` (a setting of the plates, off) pools each trench's yield, by its pair of plates, and lays it over the arc's bell behind the whole trench, as the fold already did: 1.1 to 1.4 per cent within 40 km. The volume is the same within 2 per cent. The era's log books the arcs' crust at the trench's edge (`arc_edge_km3`) and what the fold asked for (`fold_asked_km3`).

### What they do

The lowland example (`lowland --arms "arcs:arc_whole=true;fold2:arc_whole=true,shorten=true"`), planets 1 to 8 / the gate's eight:

| | the lowland (the game's) | the first try | the arcs mended | the arcs mended and the fold | Earth |
|---|---|---|---|---|---|
| land under 200 m | 29.4 / 25.4 % | 24.4 / 22.4 | 27.9 / 24.1 | 24.2 / 21.7 | 28 to 30 |
| land under 500 m | 58.6 / 56.0 % | 51.8 / 52.0 | 56.7 / 54.0 | 50.8 / 47.8 | 56 to 60 |
| median height | 401 / 431 m | 480 / 483 | 422 / 453 | 490 / 541 | 376 to 417 |
| land over 1 km | 16.3 / 18.5 % | 23.4 / 22.7 | 18.4 / 19.7 | 24.4 / 26.6 | 19.9 |
| land over 2 km | 2.7 / 2.3 % | 5.3 / 4.5 | 3.4 / 3.3 | 6.3 / 6.1 | 5.9 |
| land over 3 km | 0.6 / 0.5 % | 1.1 / 1.1 | 0.7 / 0.7 | 1.5 / 1.3 | 3.1 |
| highest point | 4,294 / 4,519 m | 4,523 / 4,639 | 4,404 / 4,513 | 5,001 / 4,883 | |
| level cells, best 40 km square | 65 / 61 % | 42 / 58 | 67 / 58 | 52 / 58 | Kantō 100 ... Saxony 13 |
| copper, gold within 300 m | 1.2, 0.5 ; 2.1, 0.8 % | 1.4, 0.6 ; 2.0, 0.9 | 6.4, 2.8 ; 7.7, 3.6 | 6.6, 2.7 ; 8.3, 3.6 | |

- **The fold stays off.** The narrow bell makes ranges where the first made plateaus (the highest points near 5 km, over 3 km 1.5 per cent), but land over 1 and 2 km passes Earth's and the lowland leaves Earth's band on all three of its rulers. The width was not what spread it: the volume is, 1.8 to 2.0 million km³ on planet 1, three quarters of the collision belts', and a range 20 km wide stands on a shoulder several times wider once the heights are smoothed, lifted and worn.
- **The arcs' mend stays off.** Alone it takes the lowland just out of its band (under 200 m 27.9, the median 422 m) and multiplies copper and gold by five: the lowland's arcs were measured on the fault, nine tenths of their crust under the sea at the trench's edge, and `rock.arc_km` (0.4 km, scaled down with the yield) lays the arc's granite, copper and gold wherever an era's arc gain passes it, which is now the whole of the arc's bell.

So the land's model 3 (`GlobeParams::shorten`) lays the mended arcs and the fold on the lowland, and is in no game.

### What is left

- **The fold's volume**, not its width: a share of 0.14 of the riding plate's motion gives the margins three quarters of the belts' thickening on a planet whose margins advance over their trenches 85 per cent of the time.
- **The arcs' rock against their mend**: `rock.arc_km` read again against Earth's arcs, and the lowland measured again with the arcs where the volcanoes stand.
- **Land over 3 km** stays at a half of Earth's or less in every arm.

## The gate's eight chosen again (15 December 2026)

Since the lowland became the game's land, five of the gate's eight areas no longer had what `GATE_AREAS` names them for ("The gate's eight on the new land", above). They are chosen again here on the lowland's planets, by the same words, from planets 1 to 11 and 13 to 40 as they come and 1 to 6 at a radius of 220 km (`examples/globe_areas`; the scans of 1 to 25 are the lowland's landing's, 25 to 40 this one's). The fold of the section above stays off, so this is the land the game has.

| what it is for | was | is | what the new one has |
|---|---|---|---|
| temperate and wet, a long coast, a great river coming in | 6 (dry 66 %, temperate 16, rain 393 mm, coast 209 cells, river 24 m³/s) | 11, 27° N 26° E | temperate 30 %, rain 660 mm, coast 466 cells, a river of 163 m³/s coming in, the largest of the 39 |
| dry, with coal and ore | 7 | 7, kept | dry 67 %, coal 216 cells, ore 1,070; it is the game's first planet |
| tropical | 22 (tropical 23 %) | 33, 27° N 92° E | tropical 38 %, the most of the planets as they come |
| cold winters, rich ground | 11 (cold winters 11 %, fertility 0.56) | 5, 27° N 116° E | cold winters 18 %, mean fertility 0.50, corn land 0.78 of an island's |
| ice in sight (radius 220 km) | 12 (no ice) | 4 at radius 220, 40° S 172° E | ice on 0.32 % of the land, tundra 15 %, cold winters 32 %; the only one of 1 to 6 at that size with ice |
| a long coast, rivers coming in, rich ground | 21 (coast 154 cells, a river of 4 m³/s, fertility 0.27) | 3, 31° N 5° W | coast 575 cells, the longest of the 39, 223 rivers coming in, fertility 0.50 |
| mostly inland, the most coal | 13 (land 51 % of the map, coal 178 cells) | 17, 27° N 114° W | land 77 % of the map, coal 1,149 cells, the most |
| poor ground, high and bare, next to no coal | 23 (mountains 2 %, highest 1,385 m, coal 31 cells) | 39, 25° S 171° E | coal 6 cells, mountains 16 % and hills 61 %, corn land 0.48 of an island's, fertility 0.36 |

- **11 moves to the great river** because it has one: 163 m³/s coming in, where the next is 87. Its cold winters were the most of the old eight but few (11 per cent); 5 has more, on ground nearly as rich.
- **The tropical area** could have been planet 6 at radius 220 (41 per cent), but a second knob would take a second planet of another size through the gate for one point of difference; 33 is the most tropical as it comes.
- **Poor, high and bare** has no perfect answer on the lowland: no area as it comes is both high and coal-less. Planet 21 is the highest and barest (mountains 35 per cent, tundra 9, top 4,648 m, the poorest ground) but holds 357 coal cells, and would industrialise; 39 has next to no coal and the roughest ground of the rest (three quarters mountains and hills) and poor corn land, so it keeps what the area is in the gate for, a land that has little to industrialise with. Its highest point is 2,102 m, so "high" is the weakest of its words.
- The ice area's planet is made at radius 220 km, as planet 12's was, so the gate still takes a knob through.

The gate makes the five new planets and the new radius-220 planet once, in its own folder (about two minutes each). The golden hashes do not move: they are taken on planet 7, which keeps its place. The picture is `.claude/night/shots/go/globe-mountains-2/boards/gate-eight.png`, each area's small map as the start page draws it, old beside new.
