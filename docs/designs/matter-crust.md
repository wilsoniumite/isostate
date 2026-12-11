# Matter, stage 2s: the crust from the planet

A proof of concept beside the game, in `crates/isostate-matter`, used by nothing in it. Stage 1
(`matter.md`) grew a production tree from the elements up, with a generic endowment: each deposit
type's metal was its element's crustal abundance × the land × a share. This stage puts the deposits
where the game's planet says they are, lays out the played area's sites, prices haulage between them
from the ground, and lets one linear programme say where each works stands. Her words are on
`matter.md`; the third note, which started all of this, asked to "tease out both if this creates good
emergent behavior, has edges that easily explode, and what it means for computation and design of the
core".

## What this stage built

**Deposits from the planet** (`src/crust.rs`, `data/crust.toml`). The crate depends on
`isostate-globe` (its only new dependency, a path within the repository). For every point of a planet
the rules read the rock column the globe laid (21 rocks, each layer with its era, its folding, whether
it was worn away), the globe's own riches (coal, iron, copper, gold, lead and zinc, tin, salt, oil,
gas), the plate's kind and history (continent, arc, ocean floor thrust up), the climate now and in the
layer's era (Köppen class, temperature, rain, aridity, ice), the height and the distance from the sea.
From these they lay all 64 of stage 1's deposit types, the 55 the globe has no rich for included: an
arc's granite with copper gives porphyry copper (and, far from the trench, molybdenum porphyries and
silver veins); an arc's volcanic pile gives massive sulfides and epithermal gold; a young arc's ash in
a dry basin beryllium tuff; ophiolites chromite, magnesite and, under a hot wet sky, nickel laterite;
granite at the surface under a hot wet sky ion-adsorption clay; limestone under the tropics bauxite;
evaporites in dry basins of their era; placers downstream of gold and tin (along the flow of the
played area's rivers); peat where it is cold and wet now, nitrate where it is warm and dry; borates
in lake beds by volcanic springs. Each deposit is an intensity × the rock it occupies (tonnes); the
metal is intensity × rock × k, one constant a type, calibrated so that over planets 1 to 8 each type
holds what stage 1's share gives it (`crust_planets --calibrate`). Laying a whole planet takes 0.4 s
(making and wearing it, the globe's work, 95 to 770 s).

**The played area handed over** (`src/sites_land.rs`). The game's frame (84 × 120 cells of 2 km) with
the globe's fine field: ground, sea, lakes, rivers (discharge, fall and width), climate by cell, and
each cell's deposits by type and band of depth (stage 1's five bands, to 6 km), with the host rock's
permeability.

**Sites** (`src/sites.rs`): 30 to 100 places where works may stand, chosen as a prospector, a harbour
master, a millwright and a farmer would: the cells richest in some deposit against its type's average,
the coastal cells where big rivers meet the sea, the cells with the most discharge × fall, the cells
with the best farmland within 10 km, the rest spread. Each has a district (the land nearest it by a
pack animal's cost), its deposits, forest and farmland by climate, its water's usable fall, and a
stand-in for people: 135,000 as on the settled island, shared by farmland's yield. Links join sites
whose districts touch, and harbours within 150 km by sea.

**Mining by depth** (`sites_solve::mining`): a pit to 300 m that strips a tonne of waste more for each
50 m; a shaft below that hoists the ore the whole depth; water let in by the host rock's permeability
and the rain, pumped from the depth it comes in at. Work is g × height × mass. Richness falls as stage 1
cuts it: each deposit at three grades (rich a small share, lean the most) in each band of depth, so the
programme takes the rich shallow ore first.

**Haulage as a price of a course** (`src/haul.rs`). A course is what a finder hands over: its length,
its metres up and down, its steepest step, the rivers it crosses (each a bridge by its span). Five
modes, at the core's own numbers: the pack animal (the core's carriage `HANDS`, 2 km of open lowland
the unit), the cart (the road's 0.45 of it), the canal (`docs/rules/canals.md`: 0.13 of it, locks
at 0.079 cells a metre), the railway (0.07, stations 0.4), the sea (0.22, ports 0.6). Climbing is work
against gravity where the core has a penalty: a load drawn against a rolling resistance c_r pays, for
a metre climbed, what 1/c_r metres of level cost; the core's slope penalty is c_r = 0.094, taken for
the pack animal, a cart on a road rolls at 0.03 and a train at 0.002. Climbing and the traction share
of the level cost (seven tenths for beasts, half for the train) go with g; a canal's locks cost time,
which gravity does not change. One knob prices climbing at nought, so the roughness's share can be
read. The search (`haul::search`, Dijkstra on the
area's cells) is a named stand-in for the core's finder; `haul::build_hours` is the seam where stage
2's templates of earthworks and bridges will price building the way, and returns nothing yet.

**The spatial programme** (`src/sites_solve.rs`, `src/sites_lp.rs`). Each site's deposits become ores
of their own (`S12 porphyry copper ore, rich, 250 m`), so the rows that mine, crush and concentrate
them stand at their site; the chemistry downstream is shared. The candidates: stage 1's cost recursion
over the area as one place picks each good's cheapest row, the chain to each basket element is traced
back, and again with the forest and each family of deposits taken away, so the second-best ways stay
in. Those rows stand at every site, with its own forest, farmland, falling water and wind. Haulage
moves what the ground and the world's sites give and the basket's metals, both ways along every link,
by the cheapest mode. A supply from abroad at a hundred times the area's mean hours a kg stands at each
demand: never taken while the area can make the good, it gives the simplex a feasible start and
measures what the area cannot make. A sparse revised simplex of the crate's own solves it (product
form of the inverse, reinversion every 120 pivots, Harris's ratio test, Bland's rule after a stall,
geometric scaling, a crash basis). It agrees with stage 1's dense simplex on 20 random programmes of
the menu's shape and on stage 1's own element programmes to 1e-15, at a hundredth of the time.

## What was measured

**The crust's books.** Every type with a share was laid on planets 1 to 8 together; by planet 61 to
63 of the 63: planet 2 has no gas field because the globe laid no gas there, planet 8 no beryllium
tuff (its rule wants a young arc's ash under a dry sky, and planet 8 has none). The gate's other
planets lay 62 or 63. Each element's metal against what stage 1's generic share gives it, by planet:

| planet | Fe | Cu | Pb | Zn | Sn | Au | Ag | Al | Ni | U | Mo | C |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 0.39 | 0.90 | 1.79 | 1.06 | 1.63 | 0.85 | 0.48 | 0.85 | 1.27 | 0.61 | 0.80 | 1.60 |
| 2 | 1.23 | 0.59 | 0.40 | 0.34 | 0.83 | 0.22 | 0.97 | 0.99 | 1.30 | 1.03 | 0.42 | 0.34 |
| 4 | 2.34 | 0.65 | 0.87 | 0.87 | 0.77 | 0.38 | 0.08 | 0.98 | 0.45 | 1.55 | 0.20 | 0.52 |
| 6 | 0.21 | 2.12 | 1.60 | 2.70 | 1.11 | 2.35 | 1.28 | 1.22 | 1.04 | 0.99 | 2.51 | 1.80 |
| 7 | 2.27 | 0.53 | 0.56 | 1.29 | 0.96 | 1.20 | 0.35 | 0.72 | 0.10 | 1.57 | 0.40 | 0.95 |
| 22 | 4.97 | 2.55 | 0.17 | 1.29 | 2.00 | 2.79 | 5.25 | 0.75 | 1.28 | 1.48 | 3.40 | 0.45 |
| 23 | 2.80 | 1.55 | 0.35 | 0.16 | 0.56 | 1.03 | 1.14 | 0.84 | 0.10 | 1.27 | 1.81 | 0.12 |
| 12, radius 220 km | 0.28 | 2.05 | 2.14 | 2.27 | 1.73 | 2.28 | 3.60 | 1.93 | 0.26 | 1.00 | 2.54 | 3.25 |

(the full table, all fourteen planets and every element, is what `crust_planets -- --seeds 1-8 --gate` prints). Planets differ by a
factor of ten to fifty in an element, as their histories differ: planet 22's iron is five times the
generic, planet 11's a tenth. Against the crust itself (abundance × the crust to 6 km under the land),
every element's deposits hold a few parts in 10⁵ to 10³ of it, as they should, but one: helium, whose
gas fields hold 1.1 to 2.2 times the crust's helium on four planets of fourteen (see what exploded).

**The played areas.** The gate's eight areas hold coal, iron and copper on seven (area 21 has no
copper within 1500 m), lead and zinc on all eight. Their deposits by family are drawn in
`deposits-<area>.png`.

**The programme's size and time** (60 sites, to 1500 m, the "+ chemistry" step of stage 1's ladder,
the basket a head a year 150 kg of iron, 3 of copper, 3 of lead, 2 of zinc, 0.3 of tin, all modes):

| area | links (by sea) | ores | rows | columns | non-zeros | pivots | solved, s | books: worst column / of those that run | worst shortfall | from abroad, t |
|---|---|---|---|---|---|---|---|---|---|---|
| 6 | 346 | 3150 | 9596 | 26830 | 76039 | 37880 | 64 | 4e-13 / 4e-13 | 2e-11 | 350 |
| 7 | 228 | 2808 | 8024 | 19099 | 56269 | 24709 | 35 | 8e-7 / 2e-12 | 1e-10 | 160 |
| 22 | 293 | 2895 | 6825 | 20385 | 57584 | 27581 | 29 | 2e-13 / 2e-13 | 5e-11 | 14 |
| 11 | 191 | 3033 | 6998 | 15793 | 47825 | 45002 | 198 | 1e-13 / 2e-13 | 5e-11 | 0 |
| 12, radius 220 km | 327 | 3138 | 8059 | 23410 | 65481 | 54609 | 361 | 7e-13 / 7e-13 | 9e-11 | 24 |
| 21 | 318 | 2250 | 5044 | 14625 | 40583 | 12184 | 7 | 1e-12 / 2e-12 | 6e-11 | 230 |
| 13 | 179 | 3465 | 9954 | 19782 | 62354 | 59605 | 136 | 1e-13 / 3e-13 | 3e-9 | 0 |
| 23 | 319 | 2295 | 5679 | 19583 | 53565 | lost | — | — | — | — |

Seven of the eight solve. **Area 23 does not**, at 30, 45, 60, 75 or 100 sites, to one band or two, with
the sea or without: the simplex loses its feasibility to rounding within 1,600 to 5,200 pivots, at every
tie-breaking it restarts with, and stage 1's dense solver at 30 sites stops at its limit of 40,000
pivots. Taking copper out of the basket mends it (iron alone: 5,545 pivots, 0.7 s; iron, lead and zinc:
10,814 pivots, 4 s, books 4e-14); iron and copper alone fail. Area 23's copper is porphyry, lean and
enormous (single sites' ore capped at 3.7 × 10⁹ kg) beside a forest the iron cannot do without and
almost no coal. What in its rows defeats the simplex was not found (throwing trace by-products away and
leaving rows no plausible running could fill both left it failing). The solver now says so: a basis
whose true sides leave a demand short is never reported optimal.

Times are on a machine running three or four of these at once; area 22 alone solved in 21 s. At 30
sites area 22 is 4,631 × 9,941 (6 s), at 100 sites 9,578 × 33,446 (99 s, books 4e-13); area 13 at 100
sites 13,745 × 28,856 (801 s, books of those that run 2e-13). Time grows somewhat faster than the
square of the sites.

The candidates by the recursion take milliseconds; building the programme under a second.

**Location patterns, as ratios** (weighted by each making site's share; "own concentrate" is the
share of the concentrate a making site uses that it made from its own district, "own fuel" likewise,
"bought where made" the share of the make its own people buy):

| area | iron: sites making | largest share | own concentrate | own fuel | bought where made | copper: sites making | own concentrate | own fuel | lead: own concentrate | tin: own concentrate |
|---|---|---|---|---|---|---|---|---|---|---|
| 6 | 18 | 0.31 | 0.66 | 0.79 | 0.21 | 17 | 0.93 | 0.16 | 0.78 | 0.43 |
| 7 | 15 | 0.18 | 0.53 | 0.95 | 0.27 | 8 | 1.00 | 1.00 | 1.00 | 1.00 |
| 22 | 35 | 0.18 | 0.52 | 0.67 | 0.56 | 24 | 0.97 | 0.12 | 0.99 | 1.00 |
| 11 | 20 | 0.23 | 0.69 | 0.84 | 0.24 | 29 | 0.35 | 0.61 | 0.90 | 0.99 |
| 12, r 220 | 19 | 0.25 | 0.81 | 0.84 | 0.18 | 33 | 0.91 | 0.69 | 0.88 | 1.00 |
| 21 | 21 | 0.28 | 0.93 | 0.86 | 0.30 | (none) | | | 1.00 | |
| 13 | 18 | 0.22 | 0.49 | 0.93 | 0.10 | 34 | 0.83 | 0.62 | 0.77 | 0.85 |

Each area needs 20,250 t of iron a year (135,000 people × 150 kg) and makes all of it at home. The full tables (zinc, tons made, metres climbed into each works) are what `crust_sites` prints for each area.

**Half gravity and climbing at nought** (the same sites and deposits; hours are the programme's whole
labour a year; "climbed" is the metres a tonne of ore concentrate and of fuel climbs on its way):

| area | hours, Earth | at half g | climbing at nought | roughness's share | concentrate climbed, m a tonne: Earth / nought | fuel climbed | canal t-km: Earth / half g / nought |
|---|---|---|---|---|---|---|---|
| 6 | 3.42e6 | +3.7 % | 3.17e6 | 7.3 % | 784 / 499 | 605 / 1014 | 426,000 / 97,000 / 1,310,000 |
| 7 | 2.04e6 | +5.6 % | 2.00e6 | 2.1 % | 82 / 179 | 304 / 398 | 171,000 / 13,000 / 531,000 |
| 22 | 1.82e6 | +0.7 % | 1.67e6 | 8.0 % | 17 / 544 | 169 / 594 | 145,000 / 12,500 / 854,000 |
| 11 | 1.37e6 | (lost) | 1.18e6 | 13.6 % | 90 / 407 | 157 / 397 | 235,000 / — / 751,000 |
| 21 | 1.97e6 | +0.0 % | 1.91e6 | 3.0 % | (no ore hauled) | 136 / 397 | 79,000 / 0 / 440,000 |
| 13 | 1.45e6 | −3.4 % | (not finished) | — | 118 / — | 94 / — | 473,000 / 5,000 / — |

Area 12 (radius 220 km) at half gravity and climbing at nought, and area 13 climbing at nought, ran
for 25 to 90 minutes without an answer and were stopped (on a machine running three programmes at
once; the same area on Earth took 6 minutes). Area 23 has no base to set them against.

## What emerged

- **Copper, lead and tin are smelted at their mines.** In five areas of six with copper, 0.83 to 1.0
  of it is made from the making site's own concentrate (area 11, 0.35, is the exception), and lead
  and tin mostly likewise: their ores are lean, and the
  programme hauls the metal, not the rock. No rule says so; the weights do (Weber's weight-losing
  materials).
- **Iron goes to its fuel.** In five areas of seven iron's works use their own fuel more than their own
  ore (own fuel 0.67 to 0.95, own concentrate 0.49 to 0.69; in areas 12 and 21 the two are near
  equal): at the "+ chemistry" step the fuel is charcoal, which takes
  more tonnes than the ore, so the ore travels to the forest, as the charcoal ironworks of the
  eighteenth century stood in the woods and drew their ore from miles off. Where climbing costs
  nothing (area 6) the iron moves to its ore instead (own concentrate 1.00, own fuel 0.63): the
  ground's relief decides which of the two heavy inputs stays put.
- **The light world loses its canals.** At half gravity the canals carry a fifth to a hundredth of
  what they carry on Earth, or nothing (area 6: 430,000 t-km to 97,000; area 22: 145,000 to 12,500;
  area 13: 473,000 to 5,000; area 21: 79,000 to none): a canal's locks cost time, which gravity does
  not change, while the railway's and the cart's climbing and traction halve.
- **Half gravity is not cheaper.** Three areas of five take 1 to 6 per cent more hours, one the same,
  one 3 per cent fewer, though hoisting, pumping and hauling all cost less: stage 1's coal washing and
  gravity concentration (jigs and tables) settle in proportion to g, so their hours double, and every
  lean ore and all the coal go through them. That is the likeliest cause; the programme was not taken
  apart row by row to prove it.
- **Roughness's share.** With climbing priced at nought the area's hours fall by 2 to 14 per cent, and
  what is hauled mostly climbs two to five times as far (area 22: concentrates 17 m a tonne to 544,
  fuel 169 to 594): priced, the hills turn haulage aside. The canals carry three to six times as much,
  since their locks are climbing too.
- **Works are many and small.** A linear programme has no economies of scale: iron is made at 15 to 35
  of 60 sites, lead and zinc at up to 47, the largest site making a fifth to a third. Real industry
  gathered; this one is cottage industry with good transport. A scale effect (a fixed cost a works,
  a programme in whole numbers, or a cost falling with size) is what the core would need for towns of
  works to form.
- **No mill stands at falling water.** At "+ chemistry" the programme never draws work from falling
  water (its share of all work is nought in every area): the work the basket needs is small, and the
  engines and horses that burn the fuel already there are cheaper. The pattern asked for, mills at
  power, did not appear; it may at an earlier step, or for a basket that needs more work.
- **An isolated state lacks things.** Area 21 has no copper at all; area 6 can make only 51 of its 405
  tonnes of copper a year from what its ground holds within 1500 m; area 7 a quarter of its zinc. The
  supply abroad names the shortfall rather than the programme failing.

## What exploded

- **Area 23, and area 11 at half gravity, are not solved.** The simplex loses its feasibility to
  rounding on them: on area 11 at half gravity a basic variable fell to −6 × 10¹⁷ and the solver ran
  1.1 million pivots to its limit before it learnt to stop; area 23's copper defeats it at every site
  count tried (see above). Until a late check, both would have been reported "optimal" on a basis
  whose true sides leave a whole demand short; now the solver stops when a basic variable falls below
  nought by a part in a million, starts again twice with the ties broken a hundred and ten thousand
  times harder, and reports a failure if all three lose it. Area 11 at half gravity lost it all three
  times.
- **The simplex's feasibility.** The first spatial programme, and the area-as-one-place programmes
  used to find candidates, lost feasibility: a basic variable fell to −1.4 × 10⁶ at the 250th pivot
  (Bland's ratio test passing over entries under a part in 10⁷ of the column's largest, with the
  scaled right-hand sides at 10¹³ against absolute tolerances of 10⁻¹¹), and a "solution" smelted
  hematite with no mine running. Five patches (relative pivots, normalised sides, a guard on small
  entries, prices on phase one's columns) moved the trouble about without curing it. What cured it
  for seven areas of eight was to leave the hard problems out: candidates by the recursion, which cannot
  make anything from nothing, and a crash basis from the supply abroad, so that phase one never runs.
  Every solution reported here is checked by its own books (no column profits at the prices and rents
  by more than 10⁻⁶ of its cost, mostly 10⁻¹³) and by a balance of every good at every site (the
  largest shortfall against throughput 10⁻¹⁰ or less).
- **Phase one in haulage's cycles.** Without the crash, phase one priced every column touching a
  demand alike and wandered among degenerate cycles of hauls (a to b, b to c, c to a sum to nought)
  for 700,000 pivots with every artificial still in.
- **Knock-outs as programmes.** Taking a deposit type away by capping its sites at nought made each
  knock-out degenerate; at 60 sites every one stalled past 80,000 pivots against 11,500 for the
  whole.
- **Hauling every good.** With every material good hauled both ways along every link, neither solver
  finished at 30 sites (the sparse 670,000 pivots, stage 1's dense 40,000 in 220 s). Only what the
  ground gives, wood and the basket's metals are hauled; a chain of works stands together.
- **One element the area lacks** made the whole basket infeasible. The supply abroad names it instead.
- **Helium.** Stage 1's gas field is 0.3 per cent helium (the richest fields'); with gas calibrated
  to its share of the crust's carbon, the gas fields hold up to 2.2 times the crust's helium. Helium
  in gas is made by uranium and thorium throughout the crust and gathered; the crustal abundance is
  what is left in the rock, a poor ruler for it. The mend belongs to stage 1's `deposits.toml` (a
  typical field's 0.05 per cent), not here.
- **Scraps of deposits** (ten orders of magnitude below the area's largest of their type) made the
  programme's basis ill-conditioned; deposits under a ten-thousandth of the largest are left in the
  ground.

## What it means for the core

- **Deposits by rule are cheap and fit the globe.** Laying a planet's 64 types takes 0.4 s; handing a
  played area over with its deposits under a second, 0.7 MB. The core's mines could be placed this way
  from the globe's rock with no cost worth counting, and the planets differ as their histories do.
- **The spatial programme is not a per-tick mechanism.** At 60 sites it has 5,000 to 9,600 rows,
  15,000 to 27,000 columns and solves in 7 to 360 s (on a loaded machine; area 22 alone in 21 s);
  at 100 sites 33,000 columns in about 100 s; time grows a little faster than the square of the
  sites. It is a ruler to measure a world against, run once a year of game time at most.
- **A home-made simplex is the fragile part.** Each of the hard instances here broke a different
  piece of a careful sparse simplex (feasibility lost to absolute tolerances, phase one lost in
  degenerate cycles, Bland's rule on tiny pivots), and one area in eight, and one variant in five, is
  still beyond it. If the core is to solve programmes like this, it
  should use a proven solver (HiGHS or Clp, a dependency), or keep the programme out of the loop.
- **What the core could run instead** (my proposal): a spatial cost recursion. Stage 1's recursion
  already takes milliseconds and cannot make goods from nothing; over sites it becomes a shortest-path
  problem in goods × sites: a good's price at a site is the least of making it there (its row's inputs
  at that site's prices, plus rent) and of hauling it in from a neighbour (the neighbour's price plus
  the course's price). That is Bellman–Ford over 60 sites × a few hundred goods, a few milliseconds, it
  gives every site's prices and every works' choice of where to stand, and it is exactly the
  cost recursion of Leontief and Sraffa. The programme stays as the check on it where joint products
  and capacities bite.
- **Haulage as a price of the course's quantities** works as designed: the finder's course (length,
  metres up and down, bridges by span) is all the price needs, gravity enters once, and the one knob
  for climbing gives the roughness's share. When stage 2's templates price earthworks and bridges,
  `haul::build_hours` is where they plug in, and the core's finder can hand over the same quantities.
- **Scale** has to come from somewhere other than the linear programme (see what emerged).

## Pictures

Written by `crust_planets` and `crust_sites` into the folder given with `--out` (none is kept in the
repository): the deposits of each whole planet by family
(`crust-planet-<n>.png`), of each played area (`deposits-<area>.png`), and each area's sites with
what they make most, their mines and the flows between them along their courses
(`sites-<run>-<area>.png`, the runs `base`, `half` for half gravity and `noclimb` for climbing at
nought).
