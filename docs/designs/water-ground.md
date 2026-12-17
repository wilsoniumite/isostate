# The water and the ground as one

4 December 2026. A probe: pictures and measures of how the water and the ground meet today, three whole designs weighed and one chosen, and a prototype of the chosen design's heart in the viewer, behind a setting that is off (`ISOSTATE_ONE_GROUND=1`). Nothing here changes the game with the setting off, and nothing in the core has changed. What lands, and when, is decided after the pictures have been seen. Stage 1 was built the same night and is on (section 12): `ISOSTATE_ONE_GROUND=0` draws the ground as it was.

The question, as it was put: rivers do not quite work. There is a seam between the thin rivers and the wide water, and the wide rivers are hamstrung by the grid. Asked to start this probe, the answer was to think outside the box, to do it well even if it takes time or more changes to the core, and that the road worry (that roads, houses and carts ask the grid how high the ground is and, beside a bank cut to fit the water, would disagree with the ground drawn) was a worry there too. So the drawn ground and the ground every rule reads must agree, and a measure must show it.

## In short

The water is one field and the ground is one function of it. Every water (each river as its line and its width, each lake as a smooth shore round the core's nodes, the sea as its smooth shore) gives a distance from its own edge, and the three are joined by a smooth minimum, so a river meets the sea, a lake or another river with a rounded join and nowhere a seam. The ground is the land as laid through the core's nodes, and then, by that field, a channel under the water, a bank rising from its edge, and the land as laid beyond. The mesh keeps today's 250 m squares, and cuts any square the water's edge or the bank's top runs through along those lines, so a bank lies where the river's width puts it at any angle. Everything the viewer places reads that mesh, so a road, a house or a cart cannot stand off the ground it is drawn on. The core owns the function (stage 2): it is where the rules that price a road, site a bridge or call a square wet read the ground, so the core's ground and the drawn ground are one thing. Roads, railways and canals later become features of the same function, laid after the water, and the earth a builder's way pays for is the earth the player sees moved.

## 1. Today, seen

The pictures are in the night's folder (`shots/go/water-ground/`), on island 7 in 1850 (the game's island) and island 2 (the great river's bend), each at a close and a middle camera, today's and the one ground's at the same camera. What they show:

- **A river's mouth** (island 7, 39.4, 73.3, by Granness). The river is a bright ribbon at its own width; the estuary is a pale sheet of the sea's water. The ribbon runs on into the sheet, narrower than it, and stops: the seam is a width step of some 150 m and a change of colour, and for 616 m in all (over 23 mouths) two waters lie over each other.
- **A river out of a lake** (island 7, the lake by Sandmere, 26.9, 55.6). The lake's sheet is made of the mesh's squares, so its shore has square notches, and the river's ribbon begins at the edge of one. The sheet lies shallow over the fields round its edge, and the fields show through it.
- **A great river's bend in the lowland** (island 7 at 24.0, 46.5; island 2 at 35.9, 45.5). From above, a ribbon in a pale strip of trench; in the section across it the trench is a flat floor some 500 m wide, its walls on the squares' lines, whatever the river's width (`section-*.png`). In the mesh seen from above the river crosses the squares and their diagonals at any angle, and the squares round it are all brought down (`mesh-*.png`).
- **A stream in the hills and a confluence** (island 7, 101.6, 53.5 and 75.9, 71.5). Thin ribbons with a green bank strip, joined at the confluence by overlap.
- **A road beside a river and over it** (by Granness, at the mouth): the turnpike crosses the river on a bridge; the road's ribbon is draped every 160 m over the bilinear ground, and the bridge stands where the core put the crossing.

## 2. Today, measured (and the one ground beside it)

`ISOSTATE_WATER_MEASURE=1` (or `=DIR` for pictures) measures whatever is drawn, today's ground or the one ground, by the same rules (`newland/water_measure.rs`). Island 7, played to 1850 with the game's rules; island 2 beside it where given.

**The joins**, walked along each river's line every 4 m, 800 m either side of the join (but not past the line's end):

| | today | the one ground |
|---|---|---|
| into the sea (23 mouths): mouths with a gap of 10 m or more | 14 | 0 |
| ... gap in all | 2,372 m | 0 |
| ... water drawn twice over | 616 m | 0 |
| ... the largest step in width 20 m apart: median, most | 92 m, 156 m | 48 m, 72 m |
| into a lake (4): water drawn twice over | 1,916 m | 0 |
| out of a lake (5): drawn twice over; width step median, most | 12 m; 76 m, 244 m | 0; 4 m, 8 m |
| into another river (37): gaps, drawn twice | 0, 0 | 0, 0 |

(A river widening into a lake shows a step of hundreds of metres in both: that is the lake itself, not a seam.)

On island 2 the same: into the sea (30 mouths) 18 with a gap, 5,780 m of gap and 672 m drawn twice over today, none of either on the one ground; into its lake 204 m drawn twice over today, none on the one ground. The worst mouth today, at 95.2, 49.6, is a river that stops 300 m short of its estuary over dry ground; on the one ground it runs on into it (`pics-2-today/mouth-close.png` and `pics-2-one/mouth-close.png`).

**The bed.** Across each river every 200 m above the tide (6,545 places), the trench is the ground drawn more than half a metre below the ground as laid through the nodes:

| | today | the one ground |
|---|---|---|
| water drawn across: median, 90% | 16 m, 40 m | 20 m, 40 m |
| trench across, 90% | 660 m | 172 m |
| trench over the river's own width, 90% | 41.8 times | 9.8 times |
| how far it reaches past the water's edge each side, 90% | 488 m | 68 m |
| its stray (90th less 10th percentile) | 488 m | 68 m |

Island 2 (6,924 places): the trench across, 90%, 684 m today and 184 m on the one ground; past the water's edge, 90%, 512 m and 76 m. In the section across its great river (`section-0.png` of each) today's trench is a flat floor some 500 m wide with the water standing on it as a block; the one ground's is a channel at the river's width with banks rising from it.

At half the places neither lowers the ground at all: there the river already runs at the level of the land. Where the one ground lowers it, it is a bank no steeper than one in two (`SLOPE`) that comes down to the water and reaches no further than the valley's foot, 180 m from it, beyond which the ground is the core's. A first bank reached as far as the height above the water asked, at one in six: the island tests with the setting on caught it lowering a fifth of the dry nodes, by 114 m on average, valley sides cut back into broad troughs. The core's land has valley sides steeper than one in two at 500 m, and a bank that fights them cuts away what the core prices. That is stage 4's work, not the bank's.

**The road worry.** Every height the year's scenery asks of `world::height_at` was recorded and set against the ground drawn at the same spot (`terrain::mesh_height`):

| asked of the ground (island 7, 1850) | how far from the ground drawn: median, 90%, 99%, most | more than half a metre |
|---|---|---|
| the scenery (1,149,329 asks: houses, works, trees, yards, farmsteads), today | 0.05, 0.56, 3.71, 52.3 m | 11.0% |
| the roads and the railway (52,093), today | 0.06, 0.72, 5.45, 26.9 m | 13.4% |
| the carters' rounds (50,249), today | 0.05, 0.67, 5.51, 14.2 m | 12.6% |
| all of them, the one ground | 0, 0, 0, 0 | 0% |

Nought on the one ground by construction: the ground asked is the mesh drawn. Today's gap is the bilinear surface that is asked against the two triangles a square that are drawn, the lake's depth told under its sheet, and the trench. Two askers went round `height_at` and read the vertex grid itself: the rails' `lie`, which every line's profile reads, and the roads' `water_top`; and the parcels of the field system were made from the grid before the one ground was set on the ground. On the one ground all three read it now. The roads' own vertices (draped every 160 m and lifted) sink under the ground drawn at 1.21% of them today and 1.00% on the one ground: chords between drape points, and the road's cross slope over a bank now as steep as one in two, which section 6 (ways as features) mends; with the first, gentler banks it was 0.65%, bought by cutting the valley sides away (below). The railway's: 0.08% today and one vertex in 121,608. The yards' and lanes': 0.11% and 0. The carts' points stray from the ground under them by 4.47 m at the 99th percentile today and 0.20 m on the one ground. Island 2 tells the same: 11.2%, 12.6% and 18.0% of the heights asked more than half a metre off today, none on the one ground; the roads' vertices under the ground 1.29% and 0.97%.

**The ground's cost** (a dev build, as the viewer is run, island 7): today's ground takes 618 ms in all (the land laid 124 ms, the rivers and their bed 132 ms, the lakes 31 ms) and has 646,753 vertices and 1,290,240 triangles. The one ground adds 300 to 500 ms (312 ms in the last run) and has 802,041 vertices (+24%) and 1,600,816 triangles (+24%). It is built where the ground is built, off the frame, so the view does not wait for it. The frame time is in section 9.

**The mesh and the function between the vertices.** The mesh stands at the function at every vertex (a test) and is flat between them. Read at 113,513 spots on land, the mesh is within 0.06 m of the function at half of them, 0.63 m at 90%, 2.9 m at 99%, 23 m at the worst (island 2: 30 m), on a steep bank between the cuts at 60 m and 180 m from the water. This is what the core would be told if it read the function while the viewer reads the mesh (section 4). (With the first banks, which reached as far as the height asked, the worst was 162 m.)

## 3. The inventory: who asks the ground, and who shapes the water

The road worry's whole scope. "Grid" says which surface each reads.

### The viewer: who asks

| where | function | asks | of |
|---|---|---|---|
| `world.rs` | `height_at` | the height, a lake's depth below its water, the sea side of the smooth shore | the vertex grid, bilinear, then `Laid::asked` |
| `world.rs` | `water_dist` | the distance to the nearest river's edge or lake | the rivers' segments (`WaterIndex`), the lakes' chamfer on the vertex grid |
| `world.rs` | `flood_at`, the summer snow line, the cells' mean heights, the dry test of a meeting place | height, the floodplain | vertex grid |
| `terrain.rs` | `mesh_height`; the chunks' colours (`flood_at`, the marsh) | the drawn surface | the mesh, two triangles a square |
| `network.rs` | `drape`, the roads' crossings, bridges (`roadway_at`), fords, the sea test; `water_top` | height every 160 m, under the tide; the standing water's surface | `height_at`; `water_top` the vertex grid itself, with `Laid::lake_over` |
| `rails.rs` | the line's profile, cuttings and banks, stations' stands, the wet test, viaducts, the sea test | height, water distance, a lake's surface | `height_at`, `water_dist`; `lie`, which every line's profile reads, the vertex grid itself, with `Laid::lake_over` |
| `scatter.rs` | houses, works and their level platforms, farmsteads, flags, trees, yards, the wet and shore tests | height at a footprint's corners, water distance | `height_at`, `water_dist` |
| `scatter/towns.rs`, `towns/kept.rs`, `kept/lots.rs`, `kept/estates.rs` | streets, plots, closes, backs, the dry test of a lot, rings round a square | height, water distance | `height_at`, `water_dist` |
| `scatter/pits.rs`, `fences.rs`, `plan.rs` | pits clear of water, fences on dry land, the plan's levels and slopes | height, slope by differences, water distance, flood | `height_at`, `water_dist`, `flood_at` |
| `carts.rs`, `traffic.rs`, `trains.rs`, `boats.rs` | carts on the ribbons and over bridges, traffic, trains, boats in the sea | height | `height_at` |
| `newland/passing.rs` | where a carter may pass: the sea, the flood | height and its neighbours, flood | `height_at`, `flood_at` |
| `newland/middles` (via `world`) | each cell's meeting place on dry, level ground | height, water | `height_at`, `water_dist` |
| `cursor.rs`, `game.rs`, `hand_tab.rs`, `overlay.rs`, `tips.rs`, `main.rs`, `script.rs`, `frames.rs`, `probe.rs`, `showcase/stage.rs` | the camera's target, the cursor's ray, the picture tools | height, the drawn surface | `height_at`, `mesh_height` |
| `rivers.rs` | the ribbons' falls | the river's level | the river line |

### The viewer: who shapes the water

| where | function | makes or moves | on |
|---|---|---|---|
| `newland/ground.rs` | `rivers` (`damp_bends`, `keep_crossings`, `join_mouths`) | the drawn river: its bends damped to 65% of the core's, put back where a way would cross it a different number of times, its mouth joined to the sea | the core's lines |
| `newland/ground.rs` | `bed` | the trench: every vertex of the squares a river lies in brought to just under it | the vertex grid |
| `newland/ground.rs` | `smooth_sea_floor`, `smooth_narrow_shores`, `open_straits`, `level_under_drawn_sea`, the lakes' sheets and surfaces | the sea's floor, narrow water, straits, the lakes as sheets of squares | the vertex grid |
| `newland/shore.rs` | `shore_laid`, `narrow_water` | the sea's smooth shore, 16 to a cell | the core's nodes, the ground as laid |
| `rivers.rs` | `ribbons` | the river water drawn, above the tide only | the drawn lines |
| `terrain.rs` | `spawn_sea`, the lakes' sheets | the sea plane and the sheets | the shore's field, the sheets |
| `terrain.wesl`, `sea.wesl` | the shore's edge, the far rivers' thread (`river_far`) | the edge drawn per pixel; the thread far off | textures |

### The core: who asks

| where | function | asks | of |
|---|---|---|---|
| `crossings.rs` | `Fine`, `metres_at`, `node_at`, `lake_beside`, `footing`, meeting places, the crossings' table | height (Catmull-Rom through the nodes), lake and wet per node, the river lines | the 500 m nodes |
| `courses.rs`, `finder.rs` | the roads' courses: `priced`, the grade, the wet and the rivers' charge, the bridges' search | height along a course, wet, lake, rivers | `metres_at`, nodes |
| `squares.rs` | the tenants of each square: water, wet, slope, the rivers' book | height and slope by differences, lake, wet | `metres_at`, nodes |
| `landcells.rs` | each cell's slope, wetness, lake share, shore, estuary, river and navigable flags | aggregates of the nodes | nodes to cells |
| `land.rs`, `sim.rs` | ports from the shore; a cell's water flag | `lf.shore` | cells |
| `transport.rs` | navigable estuaries and lakes | `lf.lake`, `lf.estuary` | cells |
| `island.rs`, `university.rs` | lakes for the record; a site by water | cells | cells |

### The core: who shapes the water

| where | function | makes |
|---|---|---|
| `landwater.rs` | routing, `meander`, `ease_bends`, oxbows, the lakes, `wet_ground`, lowering a lake's shore | the river lines with width, level and flow at each point; the lakes and their levels; wet and marsh per node |
| `landform.rs`, `landcells.rs` | the heights at the nodes, the sea, the record's layers | the nodes |

So the core reads one surface (the nodes, smoothly) and the viewer another (the vertex grid, bilinear, with a trench cut and lakes laid as sheets), and the viewer moves the core's river and then moves it back where a road would notice. These are two truths, and they are the problem's root: the drawing is only where it shows.

## 4. The questions, weighed

**1. One ground for everything. Yes, with one change.** A base surface through the nodes, and features laid on it in a fixed order (water, then the brush, then the ways), each with its own cross-section, is the design. The change: the viewer's rules read the *mesh*, not the function. The mesh is linear between its vertices and the function is not, and they differ by up to 3 m at the 99th percentile (section 2): if a road read the function and the ground were drawn from the mesh, the road would float or sink by that much, which is the road worry again. So the rule is: **whatever is drawn reads the mesh; whatever is priced reads the function.** The core prices a course over the function (it has no mesh, and need not); the viewer places the road on the mesh. They agree exactly at every vertex and to within the measure above between, and a price does not need centimetres.

**2. Who owns water's shape. The core.** The core keeps each river as a line with a width at every point, meandered and with its bends already damped to the amplitude wanted (note 21: less amplitude, not fewer turns), each lake as an outline round its nodes, and the coast as the sea's smooth shore, which moves into the core from `shore.rs`. Then crossings, bridges, mills, ports, wet ground and the drawing read one shape, and `damp_bends`, `keep_crossings` and `join_mouths` go. The globe's area (its stage 5, not yet built) hands the core a land of nodes, rivers with discharge and width, lakes and a sea, which are the same inputs; the function does not care which made them.

**3. The mesh. (a), cut along the contours of the one field.** The squares stay; a square crossed by the water's edge (distance 0), the bank's top (60 m) or the valley's foot (180 m) is cut along those lines, found by marching squares on a raster sixteen to a square (some 16 m), thinned to within 4 m, and its pieces cut into triangles. Cutting along contours of the *joined* field, not along each feature's own polyline, is the step past the brief: a river's edge and the sea's cannot cross each other, a join is rounded by the smooth minimum for free, and a feature added later only changes the field. (b), a finer mesh near the camera, becomes needed for streams narrower than about 24 m drawn at their true width (the raster cannot hold both banks apart below that, so `MIN_HALF` draws them at 24 m), for a camera closer than some 300 m, and for the brush's terraforming finer than a square. (c), a whole-ground triangulation with breaklines, is weighed as design D below.

**4. Water at its true width, the estuary a funnel. Yes.** A river that reaches the sea widens over its last 500 m (`FLARE`) into the sea's water; a lake's shore is a smooth outline round the core's lake nodes, made as the sea's is. Not the ground's own contour at the lake's level, as the brief leant: tried first, it wandered wherever the ground round a lake is nearly flat (half a metre above the level near the outlet by Sandmere), and left the outflow 300 m short of the lake. The lake's outline is the core's, the ground under it is carved to it.

**5. Roads, railways and canals as features. Designed now (section 6), not built.**

**6. Better.** Two things none of the above covers:

- **The trench is a symptom.** The ground as laid through the nodes ignores the rivers' levels: a node beside a river stands at its own height, and the smooth surface between stands over the water, so something must cut down to it. Today that is the trench; on the one ground it is a bank as wide as the height asks. Better still is to make the land itself honour its rivers: carve the nodes along each river so that the valley comes down to the water (drainage enforcement, as hydrological terrain models do it). Then the banks are low everywhere and the one ground's channel is a few metres, not a hillside. It belongs in the core's `landwater.rs`, it moves the golden hashes, and it is a stage of its own (stage 4).
- **The water's level is a field too.** A river's level is its line's; a lake's its own; across a join the two are blended by the same weights as the distance, so a river falls into a lake or the sea without a step in its surface. Waterfalls (`rivers::falls`) become steps of that field, drawn as today.

## 5. Three whole designs, side by side

| | A: the viewer's one ground | B: the core's one function (chosen) | C: a ground on the card with a twin | D: one triangulation with breaklines |
|---|---|---|---|---|
| what it is | the prototype: the field and the function in the viewer, from the core's data as it is | the field and the function in a new core file; the viewer samples it and cuts its mesh along it | a clipmap round the camera displaced in the vertex shader by the function, the water baked into distance textures; a CPU twin for queries | a constrained Delaunay triangulation of the whole ground with every feature's edges as breaklines, as GIS terrain does |
| the drawn and the asked ground agree | in the viewer, exactly | in the viewer exactly; the core within the mesh's error (section 2) | to the twin's tolerance, and only where the texture's texels are fine enough | exactly, in the viewer |
| the core and the drawing agree | no: two truths remain (the core prices ground that is not drawn) | yes | yes if the twin is the core's | no, unless the core triangulates too |
| the seam, the trench | gone | gone | gone | gone |
| cost | +24% vertices, +0.3 s at a build | the same, and the function in the core's courses' search (section 8) | a frame's worth of work every frame, distance textures of 4 m texels for the whole map (60,000 by 42,000) or clipmapped too | a global retriangulation whenever a feature changes; a dependency or a robust triangulator of our own |
| up close, streams of a few metres | no (24 m at least) | no, until (b) | yes | yes, at a cost in vertices |
| a road built in 1820 | a new field term, the squares it crosses cut again | the same | a texture write | the whole region retriangulated |
| the view never waits | yes: built off the frame | yes | at risk: the frame does the work | yes if chunked; hard |
| hours to land | 8 to 12 | 30 to 40 in all (stages 1 to 3) | 40 to 60 | 30 to 50 |

**B is chosen.** A alone answers the viewer's half of the road worry and leaves the core reading a ground the player never sees: a road the core prices across a meander is drawn across a different one, a bridge is sited on water the drawing has moved. C is the right shape for a far future of terraforming at a metre, but it moves the work into the frame, doubles the function (a shader and a twin that must give the same numbers at every pixel) and needs distance textures far finer than the map. D is the most exact and the least local: every change of a feature is a change of the whole triangulation, and a robust constrained triangulator is a large piece of code or a new dependency. B is A with the function moved to where the rules live; A is its first stage, and C's finer mesh near the camera is B's stage 5, sampling the same function.

## 6. How roads fit, and the globe

**A road is a feature of the same function**, laid after the water and the brush: its line with a formation as wide as the way, a ruling grade, and a cross-section of a level formation with cuttings and banks at one in one and a half on either side; a bridge is a span, its deck drawn and the water under it left as it was. Its distance field is the line's; the ground is the water's ground, then the formation where the road's field is inside its width, and the side slopes out to where they meet the ground. The squares it crosses are cut along its formation's edges and its slopes' toes as they are along the water's. Then:

- the road's vertices stand on its formation, so none can be under the ground (today 1.21% are);
- the earth the builder's way prices in the core ("one cost of ground", its stage 3) is the volume between the ground before the road and after it, which is the earth the player sees moved;
- the carts, the houses by the road and the fences read the mesh with the road in it.

Nothing in the prototype has to be undone for this: the field takes one more term, the function one more profile, the cutting one more set of contours. The order of the terms is the order of building: the land, the water, the brush, the ways.

**The globe.** The globe's area, when its stage 5 lays it flat and hands it to the core, gives nodes, rivers as lines with discharge and width, lakes and a sea. These are what `Fine` already asks, and what the function reads. The globe needs nothing of this design but that; this design needs nothing of the globe.

## 7. What moves into the core, and what stays

**Into the core:**

- A new file, `isostate-core/src/ground.rs`: the field (the rivers' capsules from the lines, each lake's smooth outline from its nodes, the sea's smooth shore) and the function, in metres: `Ground::metres(x, y)`, `Ground::water(x, y) -> Option<(level, kind)>`, `Ground::wet(x, y)`. Built once from the `Landform` (it reads what `Fine` reads), kept beside it, never recorded (it is made again from the record).
- `crossings.rs`: `Fine` gains the function, or `metres_at` becomes the base term of it; `footing`, the meeting places and the crossings' table read the function and its water.
- `courses.rs`: a course is priced over the function's height and water; a river is crossed where its water is.
- `squares.rs`: a square's water, wet and slope from the function.
- `landcells.rs`: the cells' slope and wetness aggregated from the function (or left on the nodes, which is cheaper and what the economy is tuned to; weigh it at stage 2).
- `landwater.rs`: the bends damped in `meander`/`ease_bends` to the drawn amplitude (stage 3); the valleys carved to the rivers (stage 4).
- `shore.rs`'s making of the sea's smooth shore moves to the core (stage 3), so the coast is one outline for the core and the drawing.

**Stays in the viewer:** the cutting of the squares and the mesh (`newland/one_ground.rs`), the water's mesh and its material, the banks' paint, the far thread, the measure. The viewer's `world::height_at` and `water_dist` read the mesh.

**The core's files, for timing against the order toward a stable core:** new `ground.rs`; changed `crossings.rs`, `courses.rs`, `squares.rs`, `landwater.rs`, `landcells.rs` (perhaps), `lib.rs`, `params.rs` (the switch), and `shore` moved in. All of stage 2 sits behind a switch born off, so the golden hashes do not move until it is switched on, which is an announced move with a sweep.

## 8. Stages, with hours, and what each shows the player

| stage | what | files | hours | what the player sees |
|---|---|---|---|---|
| 0 | this probe: pictures, measures, the design, the prototype behind its setting; the viewer's tests pass with it off and on | viewer: `newland/one_ground.rs`, `one_ground_tests.rs`, `water_measure.rs`; small hooks in `world.rs`, `terrain.rs`, `network.rs`, `rails.rs`, `newland/ground.rs`, `main.rs`; `on_islands.rs` asks the lakes and the ground of what is drawn | done | nothing, the setting is off |
| 1 | the viewer's one ground finished and switched on: one water material with depth for rivers, lakes and the sea's join (in the prototype the lakes are drawn in the sea's material as their sheets were, and the rivers in the ribbons' flat colour, so where a river meets the sea or a lake the outline is one and the colour still changes); the sea's shore a cut of the mesh; waterfalls; the banks painted; the far thread meeting the near water; the last squares not covered once; the eight islands' pictures and tests | viewer only | 10 to 14 | rivers at their own width, joined to the sea and the lakes without seams; no trench; lakes with smooth shores; every road, house and cart on the ground drawn |
| 2 | the core's one function, behind a switch born off: `ground.rs`; crossings, courses and squares read it | core: `ground.rs`, `crossings.rs`, `courses.rs`, `squares.rs`, `params.rs`, `lib.rs`; viewer: `one_ground.rs` samples it | 12 to 16 | at first nothing; switched on, the roads' courses and bridges are priced on the water drawn: a road no longer pays for a crossing the drawing does not show |
| 3 | the core owns the drawn line: bends damped in the core, `damp_bends`, `keep_crossings` and `join_mouths` gone, the coast's smooth shore made in the core | core: `landwater.rs`, `shore` moved in; viewer: `newland/ground.rs` loses three functions | 6 to 8 | every ford and bridge stands on drawn water, every mill on its river |
| 4 | the land honours its rivers: nodes carved along the rivers | core: `landwater.rs`, `landform.rs` | 6 to 10 | valleys that come down to their rivers; low banks; no hillside cut to reach the water |
| 5 | ways as features: formations, cuttings, banks, bridges as spans, priced as drawn | core: with "one cost of ground" stage 3 (`courses.rs` and the builder's way); viewer: `network.rs`, `rails.rs`, `one_ground.rs` | 12 to 20 | roads and railways that cut and bank through the land, the earth moved seen |
| 6 | a finer mesh near the camera, sampling the same function | viewer: `terrain.rs`, `one_ground.rs` | 10 to 20 | streams at their true width of a few metres; a closer camera; the brush's terraforming |

## 9. The frame time

Island 7, a dev build with no window (`--script`, `sample:10` at the great river's bend and over the lake by Sandmere), the frames' work:

| | at the bend: middle, 99th in a hundred | over the lake: middle, 99th |
|---|---|---|
| today | 3.7 ms, 21.6 ms | 3.7 ms, 6.2 ms |
| the one ground, first run | 3.9 ms, 7.2 ms | 2.8 ms, 12.4 ms |
| the one ground, again | 3.2 ms, 6.5 ms | 4.0 ms, 7.0 ms |

The same within the noise of the machine: the extra triangles are 24% of the ground's, drawn in the same chunks, and the water is two meshes instead of the ribbons and the sheets. A frame-time test with a window, on a quiet machine, belongs to stage 1 before the setting is turned on.

## 10. Risks

- **The golden hashes.** Stage 2 changes what the core's rules read; behind a switch born off it moves nothing, and switching it on is a deliberate move with a sweep of eight seeds under both rules.
- **The function's cost in the core's search.** The courses' search asks the height many thousand times a year; a river's distance is a bucketed segment search. If it is slow, the search reads the function sampled once on the 125 m grid it already uses (`courses.rs` samples the nodes on half-node grids), which is still the one function.
- **The cutting's robustness.** Marching squares with saddles resolved by the middle, chains closed along the square's edge, faces split, ears clipped: on three islands one square in 40,000 is covered more than once (where three cut lines meet in a square), and 19 small closed loops (a pool or an islet under 16 m) are left out. Both are named at every build, and a test holds them to a handful.
- **Vertices.** +24% on island 7; the cuts at 60 m and 180 m could be dropped where the bank is low, which would halve it.
- **The sea's depth.** The sea's shader reads depth from the heights texture (nearest); the one ground's sea floor is today's, so it is unchanged, but the river's channel near the sea is a new depth it will read.
- **Merges.** The sea's shore and narrow water have been worked over in many rounds of notes; stage 3 moves `shore.rs`'s making into the core and must carry every one of those rules with it.
- **The shore's stretch.** The drawn height is `units(metres)`, which stretches the first metres above the tide; a cross-section stated in metres is bent by it near the sea. The function works in metres in the core and the viewer draws it through `units`, as today.
- **The one ground only cuts.** It never stands over the ground as laid through the core's nodes (a test, at every vertex). So where a river's line runs over land lower than its water (a metre or more at a tenth of the rivers' points), the water's edge stands a little over the ground beside it; and where a river joins another at a different level, the water drawn at the join stands between the two (on island 3 a step of 8 m smoothed over 40 m). A fall, or the land raised to its river by the core (stage 4), is the mend; the viewer raising land the core prices lower would be a disagreement of its own.
- **The sea's smooth shore and the land.** On the sea's side of the smooth shore the one ground is brought down to the tide, and the shore is smoothed where the core's nodes are not: of 92,489 dry nodes on island 2, 61 are drawn more than a step (5.9 m) under their height, the worst 229 m, a headland the smooth shore cuts. Today the mesh stands there and the shader draws the sea over it. Stage 3, the shore made in the core, mends both.
- **Steep banks and roads.** The banks stop 180 m from the water and are as steep as one in two, so a road crossing one is tilted more: its vertices under the ground drawn are 1.00% (today 1.21%). Ways as features (stage 5) lay the road's own formation.
- **A river carried into a lake** is carried in from either end that lies within 600 m of the lake's shore; one that ends in another river that near a lake would be carried in wrongly. The core's line knows its end (`End::Lake`), and stage 2 reads it.

## 11. What I argued against in the brief

- **That every rule should read the function.** The viewer's rules read the mesh, and only the core reads the function: the mesh and the function differ between vertices (section 2), and only reading the mesh makes the drawn and the asked ground the same thing.
- **That the mesh be cut along each feature's own edge.** It is cut along the contours of one joined field instead, so edges cannot cross and joins are round without a rule for each kind of join.
- **That a lake's shore be the ground's contour at its level.** Tried, it wandered and stood back from the outlet; a lake's shore is an outline of the core's lake, smoothed as the sea's.
- **That the trench be mended in the drawing alone.** The trench is the land not honouring its rivers; the honest mend is in the core's land (stage 4), and the one ground's banks are the drawing's half of it.

## 12. Stage 1, built

Built the same night on its own branch, in the viewer alone; the core is untouched, so no sweep or golden hash can move (the sweeps of eight seeds under both starts: every fact the same). The setting is now on unless `ISOSTATE_ONE_GROUND=0` (or `off`); the viewer's tests pass both ways. The pictures, today's and stage 1's at the same cameras, are in the night's folder (`shots/go/water-ground-1/`: `today-N` against `s1d-N`, and `s1e-7` taken with the setting left unset).

What was done:

- **One water.** The rivers, the lakes and their joins with the sea are one mesh (`OneGround::water_mesh`), drawn in a clone of the sea's material with a new switch (`own_depth`): each vertex carries the depth its colour reads and the water's span (a river's half width, or 1 for a lake), so `sea.wesl` reads them in place of its heights texture. A river narrower than a square has no vertex in its middle, so its depth is nought from bank to bank and would read as the beach's pale shallows; a river therefore reads a set depth (`RIVER_TONE`, a little more as it widens), near the ribbons' blue, and a lake its own depth twenty times over, as the lakes' sheets did; across a join the span goes from one to the other by the smooth minimum's reach. At the sea's shore the colour's depth goes over, across a mouth's 500 m, to the depth the sea reads there, and the span to 1, so the line between the two meshes has one colour, and the mouth froths as the sea beside it. The sea's line of foam along its shore is not drawn across a mouth (a third byte of the shore texture: how near the inland water is). Rivers have no foam, surf or whitecaps; lakes keep the sea's.
- **Lakes as lakes.** They deepen to their middles (some 8 m more than a river's channel, over 500 m in from the shore; the one ground still only cuts), and the ground under all inland water is painted as a bed by depth, so no field shows through a lake.
- **Banks.** From the water's edge, wet earth for 6 to 10 m, then reeds and sedge in clumps to some 20 to 55 m, fewer on steep banks and none on built ground (`beds_and_banks` in `terrain.wesl`, read from a second UV channel of the one ground's chunks: the distance from the inland water and the depth under it). The colours are the fen's from the look file (`marsh_reed`, `marsh_sedge`, `heath_brown`, `mud`); the look's `water.river_bank` is not in the ground's paint, and adding it would touch `look.rs`.
- **Waterfalls.** Found as before (`rivers::falls`) and drawn as before, laid on the water drawn there (`rivers::falls_on`): the level field steps where the river's line steps, so the island 3 confluence with its 8 m step has its fall.
- **The far thread.** Its texture is made from the one ground's field (rivers carried into lakes, the mouths' funnels), as wide as the river or as wide as before, whichever is wider; both shaders compute the same ratio of a pixel to the river's width, so the water fades out exactly as the thread fades in, between 1.4 and 0.7 pixels across. No gap and no doubling, by construction; inside a lake there is no thread.
- **Squares covered once.** Every square not covered once was a sliver of 0.2 to 0.4 mÂ² turned over where three cut lines meet (a crossing two squares share is placed by the first). Slivers under a square metre are left out as the mesh is built and named (`OneGround::slivers`). On the eight islands, before: one such square on seven islands and three on island 5; after: none, with 1, 2, 4, 5, 4, 4, 1 and 1 slivers left out. Their neighbour lies over that square metre, and a height asked at the sliver's corner reads up to 5 cm off. The test now asks for none.

The frame time, with a window, island 7 in 1850, a dev build with no vsync, the clock paused, ten seconds at each camera; today and the one ground in turn, twice. The time from one picture to the next, middle and 99th in a hundred, in ms:

| | calm (the opening view) | at the great river's bend (24.0, 46.5) | over the lake by Sandmere (28.5, 57.0) |
|---|---|---|---|
| today, first | 6.7, 9.3 | 6.0, 8.7 | 5.3, 6.6 |
| the one ground, first | 4.9, 6.2 | 5.0, 6.9 | 5.2, 6.9 |
| today, second | 6.9, 9.0 | 6.8, 8.7 | 7.1, 8.3 |
| the one ground, second | 7.0, 9.0 | 6.6, 8.8 | 6.1, 7.9 |

The machine was not quiet (other runs of the core were going), and the calm view alone moves by 40% between rounds, more than any difference between the two grounds: the same within the noise, and nothing to mend. The one ground is built as the game is prepared, before the first frame (some 300 to 450 ms on island 7), never in one.

What still looks wrong:

- At a mouth the colour still changes: the river's blue goes over to the sea's pale shallows. No step and no line now, but across the funnel's 500 m (island 2's mouth, `s1d-2/mouth-close.png`).
- Narrow rivers have one tone across their width: no vertex in their middle, so no deeper middle. A finer mesh near the camera (stage 6) gives them one.
- The banks are the fen's colours, not the look's `river_bank`; the reeds can read as a grey-green blotch on a field beside a lake (by the Sandmere outlet).
- A fall is a ramp of water under its white ribbon: the level steps at the mesh's vertices, so the step is spread over the triangle it lies in.
- The trench is still the land's (stage 4): where a river's line runs over land lower than its water, the water's edge stands a little over the ground beside it.
- 19 small closed loops (a pool or an islet under 16 m) are still left out on island 7.

A river entering at the map's edge (the globe's areas, 40 to 80 m³/s) is not tried. Nothing in the cutting should break: the field's buckets are clamped to the map, a river's line can begin anywhere, and its width is the core's strength as now. What would look wrong: the channel is cut to the map's edge, so the land's side shows a notch with the water's sheet ending in the air over it, and the far thread stops at the edge; a river whose first point lies within 600 m of a lake would be carried into it from that end; and the mouth's funnel and the shore texture know only the island's own sea, so a river leaving the area at its edge into land beyond would be drawn as ending, not going on.
