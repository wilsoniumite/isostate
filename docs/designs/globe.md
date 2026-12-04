# A globe of our own

3 December 2026. The line as agreed with Stella that day, and what its first two stages built. Her words are at the foot of `docs/BACKLOG.md` ("3 December 2026, on a globe made as Dwarf Fortress makes its world") and the agreement is that file's section "A globe of our own (her notes of 3 December)". Stages 1 (the plates) and 2 (climate) are built, in the crate `crates/isostate-globe`; nothing else on this page is, and nothing of it is reached by the core or the viewer yet.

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
- for **each era** three bytes (`Era`): the **latitude** it sat at by the era's end, in whole degrees; **what was happening** there in the era, the most telling of nothing, rift, ridge, shelf (continent under less than 600 m of sea at the era's end), trench (within 40 km of the trench's edge on the plate that stays up), arc, collision, hotspot; and its **height** against that era's sea, in hundreds of metres. Crust made in a later era has the eras before it marked "unmade", at the latitude where it was made. Stage 2 adds a fourth byte, the climate (below).

Stage 1 kept 30 bytes of past for each of the 393,216 cells of a planet at the default grid (11.8 MB); with the climate, 40. Stage 3 will read the rock's latitude, whether it was land, shelf or deep sea, and whether it was in a rift, an arc or a belt, era by era.

The film's frames (the start and each era's end, heights and plates) are kept on a grid of at most 256 a side.

### The same planet every time

The same seed and settings give the same planet to the bit, whatever the number of threads: every parallel loop works out each cell's answer from the state before the step, every sum is taken in one order, and the distances over the grid (Dijkstra's way) break ties by cell. `tests/same.rs` makes two planets in one, five and sixteen threads and compares a fingerprint of every field, every cell's past and every frame.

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
- **A seam at the cube's edges.** `Grid::sample` is off by up to a fifth of a cell's step near a face's edge (the next face's cells are not quite where the weights assume); inside a face, a twentieth. Not visible at the plates' scale; worth mending before stage 4 reads 500 m fields across edges.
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

## Knobs for players

Her note of 3 December: "make sure to identify interesting tunable parameters that players can mess around with. It's absolutely fine if extreme values or combos of values make some weird globes". The start page's globe (stage 6) is to show them. They are in `src/knobs.rs` (`KNOBS`): twelve, each with a player's name, the settings it moves, a default and a range. `Knob::set` clamps a value into the range, rounds a whole knob, and takes a value that is not a number as the default, so a knob can make a strange planet but never a broken one. Every knob at its default leaves the settings as they were, to the bit (a test). `examples/globe.rs` takes them as `--knob radius=600,rain=2`, and any setting at all by its name as `--set climate.tilt_deg=40` (`Settings::set`, unclamped, for tuning).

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

Three more were tried and dropped, since a player could not see them move the planet: how much of a collision piles up (`belt_keep`; the belts are held to 65 km of crust, so the highest peak moved from 3.8 to 4.3 km), the monsoons' strength (`climate.monsoon`, 0 to 5: the groups moved by a point) and the ice ages' depth (`climate.glacial_c`, 0 to 15: the ice today moved from 7.5 to 7.7 per cent, since the glacial ice lingers only where today's summers stay below 3 °C).

The settings for tuning (every bell's width and threshold, the steps, the eras' length, the arcs, rifts and welds, the swells, the hotspots' strength, every one of Earth's distances in the sky, the ITCZ's swings, lift and lee, the currents, the ice's thresholds, the draw of the eras' warmth) stay settings and are not knobs. So do the grids' sizes, which set the cost and not the planet.

### Safe at the ends

The example `knobs` (its head lists its modes) makes each knob alone at its two ends on seeds 1 to 4 at the default grid, a dozen planets with every knob drawn at random (each at its low end, its high end or anywhere between, a third of the time each), and the sheets. A run fails if it panics, if any field is not a finite number or the past has a record unset (`knobs::faults`), if it holds no area of 240 by 168 km that is half land (a later stage could not place a game), or if it takes more than three times the default. `tests/knobs.rs` turns every knob to both ends on a small grid and checks the same fields.

None panicked or made a field that was not a number. What failed, and the mends:

- **No area to play** with land at 0.03 (no seed of four) and 0.06 (one of four), and on a planet of 150 km with a tenth of land. The land knob starts at 0.10 (an area on 12 seeds of 12), and a planet keeps at least 150,000 km² of land, about four areas (`knobs::least_land`): 0.53 of a planet of 150 km, 0.30 of one of 200 km.
- **A small planet was slow,** 1.9 to 2.6 times the default: the plates' rules are in km, and on cells of 0.86 km a belt spans more than twice as many cells. Below 350 km the plates' grid shrinks with the planet, so its cells stay about 2 km (`knobs::plates_n`); a planet of 150 km is now made in 7 to 9 s.
- **No squeeze was slow:** with Earth's distances the climate's tracers ran their cap of 400 steps a month. They now go at most once round the planet in January and half round in later months; at the default they need 159 and 76 steps of 256 and 128, so the default planet is the same to the bit.
- **Many eras beside no squeeze** were 3.1 times the default in processor time (15 eras with every costly knob at its end). The eras end at 12: the costliest corner is then 2.6 times.
- **Many plates beside the fastest speed** made little use of the processor's threads: 30 plates at 3 times the speed, with 12 eras and nine tenths land, took 54 s by the clock against the default's 17 (seed 12), though less processor time than the default. The plates end at 20: the same planet then takes 24 s.

The shared machine stalls now and then for minutes, so a run read as slow by the clock was timed again on its own, and the costliest corners were measured by processor time. Every knob at its default leaves the settings as they were, and the default planet's fingerprint on seeds 1 to 4 is the same as before the knobs, to the bit.

### Strange planets

`strange.png` holds four of the twelve random planets. The strangest is the fourth (seed 10): a planet of 1,500 km, nine tenths land, 8 °C warmer than Earth and with a wet sky, whose land is four fifths polar and two thirds under ice. Turning the land up lowers the sea to the old ocean floor, so the continents stand 5 to 10 km above it and their tops are cold whatever the warmth; only the valleys between them are tropical or desert. The others: a hot desert of raised ocean floor with the old continents as ice-capped tables (seed 1); a small planet lying on its side at -20 °C, whose ice is on its uplands while the tilted sun keeps lowland summers above freezing (seed 5); and a hothouse on its side, one young continent round a single inland sea, banded with cold-wintered continental climates (seed 8).

What surprised me: more land, more plates and faster plates all make the planet colder, through the height of the land; the tilt at 90 degrees takes the ice away almost everywhere (each pole has a summer under a high sun); and a large planet is quicker to make than the default, as its cells are coarser.
