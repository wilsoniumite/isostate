# Deposits from the planet's history

Matter lays its deposits from the planet the game plays on: the rock under every place, what the
crust went through in each era, the climate then and now, and the rivers. This page is for whoever
builds piece 4 of [goods.md](goods.md), "Ores from the planet". It says what `crust.rs` and
`deposits.rs` do, what they read, what the core receives today, and which of goods.md's claims hold.
All of it is in `crates/isostate-matter`, which the game does not run. The crate's entry page is
[matter.md](matter.md).

## What the core receives today

Since 18 December 2026 (goods.md, piece 4) the core depends on matter for its deposits. As a region is
handed over, `crust::region` lays every rule under each 500 m node, read at the sixteen points the globe
reads its riches at (`Flat::read_points`), each point the column of the worn planet's own cell under it:
for each type laid within a working's reach (`crust::reach_m`: the globe's `NEAR_M`, a well's `DRILL_M`),
the greatest intensity at the point, its depth below the ground and whether it shows; a node keeps their
mean, the least depth and the share that shows, as the globe keeps coal and iron. Placers are laid on the
nodes from the gold and tin the rivers bring down. The region's file keeps them (`Area::deposits`,
`FORMAT` 4). The core folds the types into the grounds of `deposits.toml` (`globeland::build`): a field
for each ground (`World::ores`) and each ground node by node (`prospect::Deposits`). Coal and iron come
out as before, since the crust's coal and iron are the globe's grades.

What follows is how it stood before.

The core did not depend on `isostate-matter`. Its land came from the globe alone
(`crates/isostate-core/src/globeland.rs`, `globeland/planet.rs`):

- `isostate_globe::flat::hand_over` reads, for each 500 m node of the played region, the globe's nine
  riches (`Rich`: coal, iron, copper, gold, lead and zinc, tin, salt, oil, gas) within a mine's reach
  (`NEAR_M`, 300 m; oil and gas `DRILL_M`, 2,000 m), 0 to 255, with the depth to each one's first layer
  (`top_m`) and the part that shows at the surface (`shown`).
- The core's `Area` keeps two of the nine: `coal` and `iron`, with `coal_top_m`, `iron_top_m`,
  `coal_shown` and `iron_shown`. The other seven are dropped.
- `build_portably` turns them into the two fields the game reads, one number for each 2 km square:
  the mean over the square's dry nodes, over 255, times `COAL_SCALE` (2) or `IRON_SCALE` (4), times the
  `riches` settings, kept where it passes 0.18 (coal) or 0.15 (ore) and capped at 1. These are
  `World::coal` and `World::ore`. The frontier ring is zeroed.
- `prospect::Deposits` keeps coal and ore node by node in the `Landform`. No rule reads it yet
  ([prospecting.md](prospecting.md)).

So today the region has a coal field and an ore field, and nothing says which ore.

## What matter reads

| File | What it holds |
|---|---|
| `data/deposits.toml` | The 64 deposit types. Each has a way of working it (`method`: open pit, underground, placer, quarry, well, brine, sea, bog), a range of depth, a typical tonnage, the element it is worked for, a `share` of that element's crust within the range, its valuable minerals and gangue by weight, water pumped, and for the four coals a split by depth (`depth_share`). Every row carries its source code and read mark; the comments on each line give the reading and its arithmetic. |
| `data/crust.toml` | The constant k of each type: the metal in a tonne of fully enriched rock. Written by `crust_planets --calibrate`. 63 entries: sea water has none. |
| `data/minerals.csv` | The minerals' formulas, so that an ore's grade follows from its mix. |
| `data/SOURCES.md` | The works read for `deposits.toml`, under its own heading. |

## deposits.rs: the types and the generic endowment

`deposits::ores` cuts each type into ores: three grades (`GRADES`: rich at twice the typical grade with
an eighth of the metal, typical with a quarter, lean at 0.4 times with five eighths) in each band of
depth its range overlaps (`DEPTHS`: 0-100, 100-500, 500-1,500, 1,500-3,000 and 3,000-6,000 m). The
richer grade scales the valuable minerals together, never past nine tenths of the rock.

Without a planet, each ore's tonnage is the generic endowment: the crust of the band on the world's
land (land × thickness × 2.7 t/m³) × the element's crustal abundance × the world's abundance factor ×
the type's share × the grade's share. A type with `depth_share` spreads its metal by that split; the
others spread it evenly over each metre of the range (`check_depth_share` refuses a split that does
not cover the range or sum to one). Sea water has a share of nought and is taken as unbounded.

## crust.rs: deposits laid from the planet

`crust::lay` holds one rule for each type. It reads a place's `Ctx`: the layers below today's surface
after the rivers' wear (`beds_at`), the crust's kind and age, its eras, the Köppen class, warmth,
rain and aridity, height, distance from the sea, the loose cover, past ice, three numbers of noise, and
the gold and tin brought down from upstream. It returns `Laid` deposits: a type, a range of depth and
an intensity from 0 to 1. Nothing is placed by hand. Two kinds of rule:

- **The globe's nine riches, given compositions.** Copper in an arc's granite is porphyry copper;
  iron in the old shields is banded iron; coal in the coal measures is a seam whose rank follows its
  age and what has folded and baked it, with ironstone between the seams; lead and zinc in limestone
  are galena with silver and sphalerite with cadmium; tin is lodes and placers below them; salt is a
  marine evaporite or an inland flat.
- **Rules of matter's own** for what the globe does not lay: bauxite and nickel laterite under a hot
  wet climate, chromite and magnesite in ophiolites, nickel sulfide and native copper in rift basalts,
  uranium at old unconformities, rare earths in carbonatite and tropical clay, lithium in pegmatites
  and young salt flats, phosphorite, nitrate, peat, borates, and the bulk rocks (limestone, dolomite,
  sand, fireclay) from the rock at the surface.

**How much.** A deposit's metal is x × the rock's volume within the type's range (`in_bands`) × 2.7 t/m³
× k × the element's abundance factor. `crust::calibrate` sets each k so that planets 1 to 8 together
hold what `deposits.toml`'s share gives each type over their land. The eight on average are the
generic world, and each planet differs from it by its geology: an element can differ between planets
by a factor of ten to fifty. `crust_planets --gate` prints these books for each planet.

**Abundance changes grade, not tonnage.** If the rock round a deposit holds k times as much of an
element, the ore is k times as rich in the same body of rock. The generic rule does the reverse
(more ore at the same grade), so in the generic world plentiful mithril costs the same hours a
kilogram, and on a planet it is rich ore, and cheap.

**The game's land.** `crust::game_land` lays the six lowland settings (`ARCSHORE`) on the globe's
default. Matter does not depend on the core, so the settings are copied, and
`tests/deposits.rs` (`the_crust_s_planets_are_made_on_the_game_s_land`) reads the core's file to hold
the two copies the same.

**A whole planet.** `crust::planet` lays every rule over the planet's grid and returns a `PlanetCrust`:
each type's rock, metal and cells, each element's tonnes, and a map coloured by `FAMILIES`.

## The region handed over: sites_land.rs

`sites_land::Land::from_planet` (or `from_flat`) takes the region the game takes (`flat::played`,
84 by 120 squares of 2 km) and keeps, for each square, its ground, sea, lakes, rivers (discharge,
fall, widest span), climate and deposits. The deposits are read at four points a square, 1 km apart,
and kept as `CellDeposit`: type, band of depth, the middle of the band's overlap, intensity × rock,
and the host rock's permeability. A `Land` is saved to bytes (`to_bytes`, `from_bytes`).
`crust_planets --lands DIR` writes one for each planet, and `history --land FILE` plays matter's own
run on it (`history::region_from_land`).

## goods.md's claims, checked

goods.md, piece 4: "Matter's `crust.rs` lays 64 kinds of deposit from the planet's own history,
already measured against Earth, in under a second."

- **64 kinds.** `deposits.toml` has 64 types and `lay` has rules for 63 of them. The 64th is sea water,
  which is the sea and unbounded. Say 63 kinds laid, and the sea.
- **Measured against Earth.** Calibrated to Earth, more exactly. The k are set so that eight planets on
  average hold the shares `deposits.toml` reads from Earth's sources. No planet is compared with
  Earth's actual deposits, and each planet differs from the average by its history.
- **Under a second.** When it was last timed, laying a whole planet took 0.4 s and handing a region over
  with its deposits under a second (0.7 MB). That was not timed again for this page. But the rules need
  the planet itself (`Planet`, `Worn` and the strata), and the core keeps only its `Area`. Making a
  planet takes about a minute. That is why goods.md says kept regions are made once again.
- **Depth and richness for every node.** `sites_land` reads squares of 2 km at four points, not 500 m
  nodes. Reading every node is the same rules at more points. The richness of each node is x × rock ×
  k, and its depth the band.
- **Which crate.** The core would have to depend on `isostate-matter` (the rules need `Data`: the types,
  the minerals and the k), or the rules and their data move out of it. Claude's view: depend on it.
  The rules are written against matter's types, and k is calibrated on them.

## Readings from their sources

The rows of `deposits.toml` were first written from memory. The oil and gas fields, the four coals,
the four iron ores and the sixteen types the 1993 grade-tonnage data cover have since been read
against their sources. The values, the arithmetic and the source of each are on the rows' own lines,
and `data/SOURCES.md` names each work in full. These rules were fixed before any source was opened,
and hold for any further reading:

- **The top of a range** is the shallowest depth a well or pit sunk for the deposit drew from in the
  first decades of working it. A seep at the surface does not count. So oil starts at 21 m (the Drake
  well of 1859) and gas at 8 m (Hart's well at Fredonia, 1821).
- **The share is what is in place**, counting what was produced, what is known and what is yet to be
  found. Where a source gives only what can be recovered, it is taken as given and the line says so.
  Gas's share is recoverable gas, for want of a figure for gas in place.
- **The coals' range** is the depth to which the share's source counted. Averitt's world figure
  rests on the World Power Conference's survey: hard coal to 1,200 m, lignite and brown coal to
  500 m. Sub-bituminous coal goes with lignite, a judgement the line states.
- **The coals' split by depth** is Averitt's United States coal by thickness of overburden, applied to
  every rank. It leans shallow, since deep coal was the least explored.
- **The coals' share** is the world's original coal in the ground, split by rank as the United
  States's is (an estimate). Its carbon is reckoned from Averitt's heat by rank against the heat of
  matter's own coal.
- **A grade from the 1993 data** is its matched set's median, applied by scaling the minerals that hold
  the chief element together. A cell within 5 per cent of its source stays. Which set a type matches
  was decided from Bulletin 1693's description and written on the line first. Banded iron is the
  taconite (27 per cent iron), the rock as worked in open pits, and not the enriched ore.

`examples/open_check` sets the deposits' cells beside the snapshot in `data/open/`. Twenty cells were
written from that snapshot, so they agree with it by construction and are no evidence.

## Haulage and sites

Stage 2s also asked where works would stand on a region, as a linear programme over 30 to 100 sites.
The code is kept and tested (`tests/crust.rs`); the example that ran it, `crust_sites`, is only in the
tag `v0.6.0`.

- `sites::place` chooses the sites as a prospector, a harbour master, a millwright and a farmer would.
- `haul.rs` prices a course from its quantities alone: length, metres up and down, steepest grade, and
  the rivers bridged, for five modes at the core's own path costs. Climbing costs what 1/c_r metres of
  level way cost. `haul::search` stands in for the core's finder, and `haul::build_hours` is the seam
  for the cost of building a way. It returns nothing yet.
- `sites_solve.rs` builds the programme, with each site's deposits as ores of their own and mining by
  depth (`mining`: a pit to 300 m, then a shaft, water by the host rock's permeability and the rain).
  `sites_lp.rs` is a sparse revised simplex of the crate's own.

What it found, in brief. Copper, lead and tin were smelted at their mines, since lean ore is heavy
and the metal light. Charcoal iron went to its fuel. Works came out many and small, because a linear
programme has no economies of scale. At half gravity the canals lost most of their traffic, because
locks cost time and gravity does not change that. Every run took seconds to minutes, so the programme
is a ruler to check a world against, never a rule for each tick. One region in eight defeated the
home-made simplex. A spatial cost recursion (a good's price at a site is the least of making it there
and hauling it from a neighbour) would give the same choices in milliseconds; this is Claude's
proposal, untested.

## What must stay true

- Change a type's `depth_m` or `share` and k must be calibrated again:
  `cargo run --profile work -p isostate-matter --example crust_planets -- --seeds 1-8 --calibrate crates/isostate-matter/data/crust.toml`.
  Only the types whose range or share changed should move.
- The planets matter calibrates on must be the game's land. The test above fails if the lowland
  settings drift.
- Deposits smaller than a ten-thousandth of the region's largest of their type are left in the ground
  (`sites_solve::area_ores`). Scraps ten orders of magnitude apart made the programme's basis
  ill-conditioned.
- A simplex that loses feasibility to rounding must never report its basis as optimal. The sites'
  solver checks its true sides and says so.

## What is left

- Piece 4 of [goods.md](goods.md) is built (above). Left of it: a deposit's tonnage (only its intensity
  reaches the mines), the grade of a ground's ore by its type (one card stands in for all the types of a
  ground), and the bulk rocks (limestone, sand, fireclay), which the quarry and the clay pit still read
  from the surface rock.
- Helium: the gas field is 0.3 per cent helium, so its fields hold up to twice the crust's helium on
  some planets. A typical field's 0.05 per cent would mend it.
- Oolitic ironstone's share was never read. Its range was widened to 500 m, so it holds 2.5 times
  the iron it did.
- Oil and gas by depth before working, gas in place, and a typical field's size found no open source.
  Matter's own run burns crude raw for heat in 1870, where history refined it for lamps.
- The coals' split by rank is one country's, applied to the world.
- `crust::in_bands` keeps a bed lying wholly above a type's range at its own thickness (meant for
  placers), so a deep type can hold slivers above its range.
