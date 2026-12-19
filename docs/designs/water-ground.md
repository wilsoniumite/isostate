# The water and the ground as one

A design for how the water and the ground meet, so that the ground drawn and the ground every rule reads agree. Stage 1, the viewer's half, is built and on. The game is played on a region of a generated planet; the land's shape itself is not to be designed again (the road's "Not on the road, on purpose"), so what is left here is how water and ground are kept as one, and the uses of water.

The question, as it was put on 4 December 2026: rivers did not quite work. There was a seam between the thin rivers and the wide water, and the wide rivers were hamstrung by the grid. The road worry went with it: roads, houses and carts asked the grid how high the ground was and, beside a bank cut to fit the water, disagreed with the ground drawn.

## In short

The water is one field and the ground is one function of it. Every water (each river as its line and width, each lake as a smooth shore round the core's nodes, the sea as its smooth shore) gives a distance from its own edge, and the three are joined by a smooth minimum, so a river meets the sea, a lake or another river with a rounded join and no seam. The ground is the land as laid through the core's nodes, then, by that field, a channel under the water, a bank rising from its edge, and the land as laid beyond. The mesh keeps its 250 m squares and cuts any square the water's edge or the bank's top runs through along those lines, so a bank lies where the river's width puts it, at any angle. Everything the viewer places reads that mesh, so a road, a house or a cart cannot stand off the ground it is drawn on.

**The rule: whatever is drawn reads the mesh; whatever is priced reads the function.** The mesh is flat between its vertices and the function is not, so a road that read the function over a ground drawn from the mesh would float or sink by metres on a steep bank. The core has no mesh and prices over the function; a price does not need centimetres.

## What is built

**The core's water** (`landwater.rs`). On the planet's land the planet routes the water and holds discharge and lakes (`globeland.rs`, `globeland/planet.rs`); the core then draws the rivers on it (`landwater::draw_water`): each river a line from the source down with a width, a level and a flow at every point (`River`), on the course the planet's water wore, smoothed and eased (`meander`, `ease_bends`); wet ground and marsh per node (`wet_ground`); what each river runs into (`RiverEnd`: the sea, a lake, a bigger river, or `Land` where it dries away or leaves across the frontier); and each lake with its level and its outlet (`Lake::outlet`). The ground under each river's new course is cut down to its water, but never a lake's shore below the lake. Since 19 December 2026 the core lays no meanders of its own on the planet's courses (`land.wander` 0); only a game saved before then keeps them, with its oxbows. Every way reads a cell's height through one function, `landcells::way_heights`, in metres above the old ceiling (`land.metres`, [rules/land.md](../rules/land.md), "What a way reads of the height"). The crossings read the nodes smoothly (`crossings::Fine`, `metres_at`, `footing`, `lake_beside`).

**The viewer's one ground: stage 1** (`newland/one_ground.rs`, on unless `ISOSTATE_ONE_GROUND=0` or `off`, which draws the old ribbons and lakes' sheets).

- *The field and the function*: rivers (`River`), lakes (`LakeShore`) and the sea's shore (`newland/shore.rs`) joined in `Water::at`; the ground in `Water::ground`; a river that reaches the sea widens into a funnel (`FLARE`, `FLARE_REACH`). The bank rises no steeper than `SLOPE` and reaches to the valley's foot at three times `BANK`, beyond which the ground is as laid. Rivers narrower than `MIN_HALF` allows are drawn at 24 m.
- *The mesh* (`OneGround::build`): squares cut along the water's edge, the bank's top and the valley's foot, found on a raster `SUB` to a square. Slivers under a square metre are left out and named (`OneGround::slivers`).
- *One answer to whoever asks*: `world::height_at`, `world::water_dist` and `terrain::mesh_height` read `OneGround::height` and `OneGround::water`, so the drawn and the asked ground are one thing. The ground is drawn in chunks from the same mesh (`terrain::one_chunks`).
- *One water* (`OneGround::water_mesh`): rivers, lakes and their joins with the sea as one mesh in the sea's material, each vertex carrying the depth its colour reads and the water's span (`own_depth` in `sea.wesl`; `RIVER_TONE` for rivers too narrow to have a vertex in their middle). Lakes deepen to their middles; the ground under inland water is painted as a bed, and banks as wet earth, reeds and sedge in the fen's colours (`beds_and_banks` in `terrain.wesl`).
- *Waterfalls* are found as before (`rivers::falls`) and laid on the water drawn (`rivers::falls_on`).
- *The far thread*: a river narrower than a pixel or so fades into a thread made from the same field, so there is no gap and no doubling.
- The one ground is built as the game is prepared, never in a frame, so the view does not wait for it.

The viewer still adjusts the core's lines in two places (`newland/ground.rs`): `keep_crossings` puts a drawn line back on the core's where a way between two cells would cross it a different number of times, and `join_mouths` meets a river that flows into another where that one is drawn. Its bends are drawn as the core grew them.

## Today, measured

`ISOSTATE_WATER_MEASURE=1` (or `=DIR` for pictures) measures whatever is drawn, the old ground or the one ground, by the same rules (`newland/water_measure.rs`): each river's join with the sea, a lake or another river, walked along its line for gaps and water drawn twice over; the bed across each river, how far it is cut below the ground as laid; and every height the scenery asks of `world::height_at` set against the ground drawn there. On the one ground the joins have no gap and no doubling, and every asked height is the drawn one, both by construction. The measure should be run again on a region before stage 2 is begun, since it was made on the old island.

What must stay true, learned there:

- A bank that reaches as far as the height above the water asks, at a gentle slope, cut valley sides back into broad troughs and lowered a fifth of the dry nodes. The bank stops at the valley's foot; mending a valley that does not come down to its river is the land's work, not the bank's.
- The one ground only cuts: it never stands over the ground as laid through the core's nodes (a test at every vertex). Raising land in the drawing that the core prices lower would be a disagreement of its own.
- A lake's shore is an outline round the core's lake nodes, smoothed as the sea's. The ground's own contour at the lake's level was tried and wandered wherever the ground round a lake is nearly flat, leaving the outflow short of the lake.

## Who asks the ground

In the viewer, everything that places a thing asks `world::height_at` or `water_dist`: roads and their bridges and fords (`network.rs`), the railway's profile (`rails.rs`), houses, works, yards and trees (`scatter.rs`), streets and plots (`scatter/towns/`), pits and fences, carts, trains and boats, the meeting places (`newland/middles.rs`), and the camera and cursor. All of them read the one ground's mesh.

In the core, the ground is read from the nodes: the crossings (`crossings.rs`), the courses of roads and railways (`courses.rs`, `finder.rs`), each square's tenants (`squares.rs`), each cell's slope, wetness, shore and river flags (`landcells.rs`), and the navigable water (`transport.rs`).

So the core reads one surface (the nodes, smoothly) and the viewer another (the one ground's mesh), which agree at every vertex and are close between. They differ where the one ground cuts a channel the nodes do not have. Stage 2 closes that.

## What was decided

Four whole designs were weighed: the one ground in the viewer alone (A); the core owning the field and the function, the viewer sampling it and cutting its mesh along it (B); a ground displaced on the graphics card with a twin on the processor (C); and one triangulation of the whole ground with every feature's edges as breaklines (D). **B is chosen.** A leaves the core pricing a ground the player never sees: a bridge sited on water the drawing has moved. C moves the work into every frame and doubles the function in a shader and a twin that must agree at every pixel. D makes every change of a feature a change of the whole triangulation. B is A with the function moved to where the rules live, and A is its first stage.

Three choices within it, each Claude's against the brief it was given:

- The viewer's rules read the mesh and only the core reads the function, for the reason in "In short".
- The mesh is cut along contours of the one joined field, not along each feature's own edge, so edges cannot cross and every join is round without a rule for each kind of join.
- The trench is not mended in the drawing alone. Where the land does not honour its rivers, the honest mend is in the core's land.

**Roads, railways and canals become features of the same function**, laid after the water: a way's line with a formation as wide as the way, a ruling grade, and cuttings and banks on either side; a bridge a span, the water under it left as it was. Then a road's vertices stand on its formation, the carts and the houses by the road read the mesh with the road in it, and the earth a builder's way pays for in the core is the earth the player sees moved. Nothing built so far has to be undone for it: the field takes one more term, the function one more profile.

## Stages

| stage | what | state |
|---|---|---|
| 1 | the viewer's one ground, drawn and asked | built, on |
| 2 | the core's one function: a ground file in the core holding the field and the function in metres; crossings, courses and squares read it; the viewer's one ground samples it | not built |
| 3 | the core owns the drawn line: `keep_crossings` and `join_mouths` gone, the sea's smooth shore made in the core | in part: the bends are no longer damped in the drawing |
| 4 | the land honours its rivers, nodes carved along them | skipped: the planet's land is worn by its own water, and `draw_water` cuts each course down to its water |
| 5 | ways as features: formations, cuttings, banks, bridges as spans, priced as drawn | not built |
| 6 | a finer mesh near the camera, sampling the same function: streams at their true width, a closer camera | not built |

Stage 2 moves what the core's rules read, so it lands as one change, read beside a run on the same planets. Stage 5 goes with the road's "The slice" and "Edit physics", which need the earth moved to be the earth priced.

## Water's uses

The road's "Water: irrigation, reservoirs, dams" reads what the core already holds: each river's flow and fall along its line, runoff by month for every cell (the regime a reservoir evens out), the flood plain and marsh (where a flood goes and what drainage would win), and each lake's outlet (where a dam would stand). A dam or a reservoir is a work with a builder, a cost and a year, like a canal ([ways.md](ways.md), part 2), and a reservoir that holds water is a new water in the field: a lake whose level a builder set. Irrigation draws on a river's flow and makes dry land bear, so it belongs with crops from the climate ([goods.md](goods.md)). Canals already find their feeding from higher water (`ways::fed`, [rules/canals.md](../rules/canals.md)).

## What still looks wrong

- At a mouth the colour still changes, from the river's blue to the sea's pale shallows, across the funnel. No step and no line.
- Narrow rivers have one tone across their width: no vertex in their middle. Stage 6 mends it.
- The banks are the fen's colours, not the look's `water.river_bank`; the reeds can read as a grey-green blotch on a field beside a lake.
- A waterfall is a ramp of water under its white ribbon: the level steps at the mesh's vertices.
- Where a river's line runs over land lower than its water, the water's edge stands a little over the ground beside it.
- Small closed loops (a pool or an islet under some 16 m) are left out of the cutting.
- A river that comes in or leaves across the frontier is cut to the map's edge; how that looks from a low camera has not been checked.
- A river carried into a lake is carried in from either end that lies near the lake's shore; the core's line knows its end (`RiverEnd::Lake`), and stage 2 should read it.
