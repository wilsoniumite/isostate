# Matter, stage 4: computation, the bridge to the game's content, and the core

A proof of concept beside the game (`crates/isostate-matter`), used by nothing in it. Stages 1, 2 and 2s
([matter.md](matter.md), [matter-principles.md](matter-principles.md), [matter-crust.md](matter-crust.md))
grew a menu of ways of making things from the elements, the templates and the planet's crust. This page
asks what it would take for the core to run on that menu: what it costs to compute, how far its numbers
are from the game's hand-written content, what the core would change, and what to do first.

Her words that started it are on [matter.md](matter.md). The part that bears here: "tease out ... what it
means for computation and design of the core ... If we can do this and want it, it should be done soon
since it may change significant parts of the core."

**In one sentence:** make matter's card of structures the first consumer, a table a step that the
core's way-finder reads to price tunnels and viaducts. Leave generated content, and the markets it
would need, to come after the order toward a stable core's step 5, because the bridge shows that
matter's numbers and the game's are one to two orders of magnitude apart.

## What this stage built

- **The bench** (`src/bench.rs`, `src/bench_market.rs`, `examples/bench.rs`) builds menus of eight sizes, from
  1,238 rows to 221,177. It grows them by the number of deposit types (4, 16, all 64), by stage 2's
  templates, and by sites: each site is a copy of the menu, a deposit is missing at two sites in five, and
  hauls along a ring carry elements, materials and nature's goods at a cart's 0.156 hours a tonne-km
  over 30 km.
  - The island has 40,000 km² and 135,000 people. Its demand is stage 2s's basket a head (iron 150 kg,
    copper 3, lead 3, zinc 2 and tin 0.3 kg a year). Anything can also be bought abroad at 100 times the
    island's price.
  - For each size the bench times:
    - building the menu;
    - the cost recursion to its fixed point;
    - the programme cold;
    - next year's programme cold and warm (demand up 2 per cent and jittered by 5 per cent, capacities down
      by 1.5 to 4.5 per cent);
    - an iterative market like the game's.
  - It also records the peak memory.
- **A warm start for the sparse simplex** (`sites_lp::solve_warm`, at the end of `sites_lp.rs`). Last
  year's basis is reinverted, and the dual simplex wins back feasibility; phase one is skipped.
- **A repair.** A feasibility lost to rounding in the middle of a solve, or found lost at the final
  basis with the true sides, is now won back by the same dual simplex (`MATTER_NO_REPAIR` turns it off).
  The bound at which a demand left short marks a solve as lost rose from 10⁻⁶ to 10⁻⁴ of the demand.
  Stage 1's whole menu ended optimal three times, short by 9×10⁻⁶, and was thrown away each time.
- **The bridge** (`examples/core_bridge.rs`) sets the game's sixteen goods and their methods in
  `data/content.toml` beside what matter makes of the same things, at the know-how of 1750 and of 1900.
- **The ways' card measured** (`examples/core_card.rs`):
  - the price of every structure on the template grid, at each of the six steps;
  - what building and reading that table costs;
  - the 5b railway courses of the gate's eight areas, priced on it.

Commands, all with `cargo run --profile work -p isostate-matter --example`:

```
bench -- size <s1-4types|s1-16types|s1-all|s1-all-x4|s2|s2-x2|s2-x5|s2-x10> --rounds 300 --csv bench.csv
bench -- curves --csv bench.csv --out <dir>
core_bridge -- --out <dir>
core_card -- [--set g=4.905] --out <dir>
```

The bench's options:
- `--single`: rows of one output only.
- `--theta`: logit shares in the market.
- `--no-credit`: no credit for by-products.
- `--keep-walls`: keep the rows near their wall.

Its environment:
- `MATTER_BENCH_NO_NEEDS=1`: no needs basket.
- `MATTER_BENCH_JITTER`: next year's roughness.
- `MATTER_BENCH_PEOPLE`.

## Computation

`bench size <name> --rounds 300 --csv bench.csv`, one process a size, this machine. For s2 and its
copies, `MATTER_BENCH_NO_NEEDS=1` (see below).

| size | sites | goods | menu rows | menu MB | build | recursion | programme (rows+caps × cols) | cold | next year cold | next year warm | peak MB |
|---|---|---|---|---|---|---|---|---|---|---|---|
| s1-4types | 1 | 302 | 1,238 | 1.4 | 0.015 s | 0.08 ms, 5 sweeps | 169 × 390 | 0.009 s, 778 pivots | 0.006 s | 0.3 ms, 0 pivots | 11 |
| s1-16types | 1 | 665 | 2,455 | 2.9 | 0.021 s | 0.10 ms | 473 × 944 | 0.008 s, 457 | 0.006 s | 0.6 ms, 4 dual pivots | 14 |
| s1-all | 1 | 1,596 | 5,167 | 6.0 | 0.041 s | 0.31 ms | 1,579 × 3,295 | 0.11 s, 2,307 | 0.10 s | 3.7 ms, 0 | 20 |
| s2 | 1 | 2,243 | 21,553 | 22.7 | 0.16 s | 8.5 ms, 10 sweeps | 1,579 × 3,295 | 0.19 s, 2,307 | 0.17 s | 5.3 ms, 0 | 45 |
| s1-all-x4 | 4 | 6,384 | 20,677 | 11.1 | 0.086 s | 5.8 ms | 4,368 × 10,356 | **failed** (lost, 1.7 s) | | | 32 |
| s2-x2 | 2 | 4,486 | 43,115 | 15.1 | 0.20 s | 32 ms | 2,179 × 5,100 | 0.28 s, 2,447 | 0.26 s | 11 ms, 0 | 64 |
| s2-x5 | 5 | 11,215 | 110,611 | 38.4 | 0.27 s | 86 ms | 5,452 × 13,129 | **failed** (2.7 s) | | | 94 |
| s2-x10 | 10 | 22,430 | 221,177 | 76.7 | 0.35 s | 163 ms | 10,874 × 26,167 | **failed** (4.6 s) | | | 147 |

*The picture `matter-4-timings.png` (written by `bench -- curves` into its `--out` folder, not kept in the repository) draws these against the menu's rows on logarithms both ways; a programme that did not solve is drawn hollow.*

What the timings say:

- **Building the menu grows with its rows and stays cheap.** A third of a second for 221,000 rows. A
  world can be built again from its seed and data on every load, and need not be saved.
- **The recursion is milliseconds and grows about linearly.** It takes 8.5 ms on stage 2's whole menu
  and 163 ms on ten copies of it, with 5 to 10 sweeps to its fixed point. It never failed.
- **The programme, cold, solves within a second up to 5,100 columns** (s2-x2: 43,115 menu rows, 0.28 s).
  Beyond that the home-made simplex loses feasibility, at four sites with hauls (10,356 columns), at five
  and at ten. That is the same wall stage 2s found at area 23.
- **A warm start pays where the solve works.** Next year is solved in 0 to 4 dual pivots and 0.3 to 11 ms,
  against 0.1 to 0.26 s cold: 20 to 70 times faster, with the same objective to the last digit. With a
  rough year (`MATTER_BENCH_JITTER=0.5`, demand ±25 per cent) s1-all took 7 dual pivots and 0.004 s,
  against 1,993 pivots and 0.08 s cold. At jitter 1.5 the cold and the warm solves both failed.
- **Memory** is 11 to 147 MB at the peak. The menu itself is about 1 kB a row.

What failed, and what it says:

- **The needs basket breaks the programme.** With stage 2's needs of the era as demand (houses, clothes,
  fuel, engines), s2 fails in both simplexes. The hours run to 10¹⁷ to 10²¹, and leaving out the
  1,666 rows nearest their wall does not mend it. The likely cause is coefficients spread over eleven
  orders of magnitude (a boiler's share is 1.6×10⁻⁸ a megajoule). The s2 rows above therefore carry
  the metals basket alone, and their programme is the same 3,295 columns as s1-all's. Only the menu
  and the recursion grow.
- **A small demand of every element breaks it too.** Asking for 0.01 kg a head of every element sent the
  sparse simplex and the dense one to their limits: the dense one stopped at 40,302 to 40,816 pivots
  after 42 to 131 s.
- **Capacities nobody will reach** (sides up to 10¹⁴) broke both simplexes. The bench now lifts the caps
  of deposits holding a thousand times the island's demand.

### The market

The game's markets move each good's price by its excess demand, a month at a time, and each works
backs the method with the best return at the prices it sees. `bench_market` does that on the same
programme:
- merit order, capped by each site's room;
- prices following cost;
- shortage raising a price;
- surplus with idle works letting it fall (free disposal);
- Ricardian rents on full sites.

It counts the rounds until prices and hours are within 1 per cent of the programme's.

| menu | rounds | prices within 1 per cent | weighted price error at the end | time a round |
|---|---|---|---|---|
| s1-all, rows of one output (`--single`, 3,291 rows) | 300 | iron from round 26; copper and tin never | | 0.03 ms |
| s1-all, whole (5,167 rows) | 300 | none of the five metals | 0.78, hours 6.3 times off | 0.2 ms |
| s1-all, logit shares (`--theta 0.3`) | 300 | tin at round 299; none other | | 2.4 ms |
| s2 | 300 | none | 0.78 | 0.33 ms |
| s2-x2 | 200 | none of the ten (five metals at two sites) | 0.93 | 8.5 ms |

The time is no obstacle: a round a month for 3,600 months costs 1 to 30 s a run. Convergence is the
obstacle, for two reasons that are the design's:

- **Joint production.** Copper and tin come out of ores that yield more than one thing (chalcopyrite and
  bornite give copper and sulphur, tin placers give heavy minerals). A market that sets each good's price
  from the cost of its own works has no cost to follow for a co-product, so their prices decay to nought
  as soon as they are in surplus. With credit for by-products, a row's cost depends on its co-products'
  prices, and those depend on that row, so they chase each other.
- **Capacity.** When a cheap deposit is full, the price is set by the next maker, which is often abroad.
  The rent that would ration the deposit has no signal in a cost-following market, because the
  alternative it is measured against lies downstream.

The programme is right about both by construction (its duals are the prices and rents). A month's
market of the game's kind is not. That is not a defect of this bench. The game's markets have neither
problem today, since each method makes one good and no site is full. They would meet both the moment
content came from matter.

### At the game's scale

The game runs 50 to 200 towns, 300 years, 3,600 months. From the measures above:

| what | how often | cost | what to cache |
|---|---|---|---|
| build the menu | once a world, on load | 0.15 to 0.35 s, 23 to 77 MB | nothing; rebuild from seed and data |
| the recursion, one world | once a step (six steps, 1750 to 2000) or once a year | 3 to 9 ms a solve; 300 years yearly is 2 s a run | a step's prices: 2,243 numbers, 18 kB |
| the recursion over regions (ten copies) | once a year | 0.16 s; 300 years is 49 s a run | each region's prices |
| the recursion per town (200 towns) | — | about 3 s and 1.5 GB by the copies' slope: not affordable | — |
| the programme, one world, warm | once a year | 5 to 11 ms; cold 0.2 to 0.3 s | last year's basis |
| the programme over sites or towns | — | fails beyond about 5,000 columns with this simplex; 7 to 360 s at 60 sites (stage 2s) | — |
| a month's market of many goods | every month | 0.3 to 8 ms a round | — |

- **What a turn costs.** On a recursion's prices cached by step, a month of the game pays nothing for
  matter: it reads a table. Yearly regional prices cost 0.16 s a year, about 13 ms a month on
  average. A programme a year is affordable only for one world, or with a proven solver.
- **Per-town menus are the thing not to do.** Towns should differ by the price of what is hauled in,
  which is the spatial recursion stage 2s proposed: goods × towns, Bellman–Ford, a few milliseconds.
  They should not differ by copies of the menu.

**The largest menu that solves within a second:** s2-x2, 43,115 menu rows and 5,100 programme columns,
0.28 s cold and 0.011 s warm.

**A year's solve at game scale:**
- one world on the recursion: 3 to 9 ms;
- regions (ten) on the recursion: 0.16 s;
- the programme: 5 to 11 ms warm on one world, and not solvable over towns without a proven solver.

## The bridge

`core_bridge -- --out <dir>` writes the table as markdown and CSV, and draws it.

**Units.** (Since 11 December 2026 every good has one, [units.md](units.md), and the bridge reads it; the
table below is at the units it took before.) No good of the game had a physical unit ([ladders.md](ladders.md), "The game's unit of
steel"). Here a unit was taken to weigh its content `weight` in tonnes, as stage 2s did for haulage, and
a hand-month is 208 hours. The game's land goods have no recipe: their hours are the labour's share of
the base price over the base wage, (1 − α) p / w. The game's heat is bought as coal at 2.4 units of heat a
unit.

On each side the method or row chosen is the one with the fewest full-chain hours known by the date.
The ratio is matter's full-chain hours a unit over the game's. "Agrees at" is the unit's weight that
would make the two equal.

| good | unit | 1750: the game's method | the game's h | matter's row | matter's h | ratio | agrees at | 1900: the game's method | the game's h | matter's row | matter's h | ratio | agrees at |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| grain | 1 t | land, α 0.28 | 60 | wheat by plough and sickle | 269 | 4.5 | 222 kg | land | 60 | wheat by reaper and thresher | 87 | **1.45** | 691 kg |
| wool | 0.6 t | land, α 0.4 | 75 | keep sheep | 2,427 | 32 | 19 kg | land | 75 | keep sheep | 1,386 | 19 | 32 kg |
| timber | 1.6 t | land, α 0.3 | 47 | cut wood | 14 | 0.31 | 5.2 t | land | 47 | cut wood | 14 | 0.31 | 5.2 t |
| stone | 2.2 t | land, α 0.25 | 37 | quarry limestone | 0.3 | 0.01 | 281 t | land | 37 | quarry limestone | 0.3 | 0.01 | 310 t |
| clay | 2 t | land, α 0.25 | 25 | dig fireclay | 0.3 | 0.01 | 197 t | land | 25 | dig fireclay | 0.2 | 0.01 | 207 t |
| iron ore | 1.8 t | land, α 0.3 | 47 | mine ironstone, 50 m | 2.9 | 0.06 | 29 t | land | 47 | mine ironstone | 2.8 | 0.06 | 30 t |
| coal | 1.6 t | land, α 0.3 | 52 | mine bituminous coal, 50 m | 2.6 | 0.05 | 33 t | land | 52 | mine bituminous coal | 2.5 | 0.05 | 34 t |
| charcoal | 0.9 t | charcoal_burning | 156 | burn wood to lump charcoal | 90 | **0.58** | 1.6 t | charcoal_burning | 156 | the same | 90 | **0.58** | 1.6 t |
| iron | 1 t | charcoal_furnace | 488 | cast iron, cupola | 39 | 0.08 | 12.7 t | hot_blast | 104 | blast furnace, coke, hot blast | 28 | 0.27 | 3.8 t |
| steel | 1 t | none known | — | blister steel by cementation | 185 | — | — | bessemer | 236 | 0.25 % carbon by electric arc | 31 | 0.13 | 7.6 t |
| tools | 0.4 t | smithy | 489 | an iron implement | 100 | 0.20 | 2.0 t | tool_factory | 75 | a steel implement | 82 | **1.09** | 368 kg |
| cloth | 0.3 t | hand_loom | 277 | cloth of flax | 8,006 | 29 | 10 kg | textile_mill | 121 | cloth of flax | 307 | 2.5 | 118 kg |
| bricks | 1.6 t | brickworks | 92 | brick, clamp or kiln | 28 | 0.31 | 5.2 t | continuous_kiln | 41 | the same | 26 | **0.65** | 2.5 t |
| machinery | 1.2 t | millwright | 4,482 | cast iron, shaped | 121 | 0.03 | 44 t | engineering_works | 186 | 0.25 % steel, shaped | 98 | **0.53** | 2.3 t |
| rails | 1.3 t | forge_rails | 1,162 | wrought iron by finery, shaped | 186 | 0.16 | 8.1 t | steel_rolling | 241 | 0.45 % steel, shaped | 116 | 0.48 | 2.7 t |
| services | 4 t | services | 208 | no counterpart | | | | services | 208 | | | | |

*The picture `matter-4-bridge.png` (written by `core_bridge` into its `--out` folder, not kept in the repository) draws each ratio on a logarithm with the band of a factor of two shaded. The full table, with direct inputs
and the full chain's ore, coal, timber, clay and stone, is in the bridge's `bridge.md`.)*

**Within a factor of two.** In 1750 only charcoal. In 1900: grain, charcoal, tools, bricks and machinery,
with rails just outside at 0.48. That is one of fourteen comparable goods in 1750 and five of fifteen in
1900.

**Far, and why.**

- **The land's raw goods are 17 to 100 times dearer in the game (timber 3).**
  - *The game's side.* Stone, clay, ore and coal cost 25 to 52 hours a unit in the game, against 0.2 to
    2.9 in matter. The game's hours are a Cobb–Douglas sector's labour share of a price chosen for play.
  - *Matter's side.* Its hours are at the face of a typical deposit, with no carting, dressing or
    overhead.
  - *History.* A collier around 1750 cut about a tonne a day, ten hours a tonne. Matter is low by about
    five (1.6 hours a tonne) and the game high by three (33 hours a tonne), so the truth lies between.
    The same holds for stone and clay.
  - Timber is closer, at 0.31.
- **The made goods of 1750 inherit the gap.** The game's iron of 1750 carries 4 units of timber and 2 of
  ore at their land hours: 280 of its 488 hours, and most of the rest is the charcoal burners'. Matter's is coke-and-cupola iron at 39 hours.
  - The material quantities are near history on both sides. In 1900 the game's hot blast takes 1.3 t of
    coal and 2.0 t of ore a tonne. Matter takes 1.7 t and 2.8 t and some limestone. History is about
    1.4 t of coal as coke, 2 t of ore and half a tonne of limestone.
  - So the recipes agree within a factor of two; the hours do not.
- **Wool is 19 to 32 times dearer in matter, and cloth 2.5 to 29.**
  - *Wool.* Matter's wool carries the whole keeping of a sheep. Mutton is a co-product that the
    whole-cost recursion does not credit: joint production again.
  - *Cloth.* Matter's hand-made cloth of 1750 is 27 hours a kilogram of fibre spun and woven, which is
    about history's. The game's is under an hour a kilogram if its unit is 0.3 t.
  - *The units.* The game's unit of cloth is a value, not a weight. It agrees with matter at 10 kg in
    1750 and 118 kg in 1900.
- **Machinery of 1750 is 33 times dearer in the game.** The millwright's 14 hand-months a unit are mostly
  carpentry and fitting. Matter's stand-in is a shaped casting, 0.06 hours a kilogram, with none of the
  fitting. This is stage 2's finding that capital-heavy goods come out 10 to 30 times cheaper in matter.
  The 1900 machine agrees (0.53).
- **Steel in 1900 is 7.6 times dearer in the game.** Matter picks the electric arc (Héroult, 1900), at
  31 hours a tonne. The game's Bessemer is 236 hours, half of it its iron at the game's hours.

**What the table means.** The unit at which the two agree runs from 10 kg (cloth, 1750) to 310 t (stone,
1900). No single physical unit makes the game's content agree with matter. Generating the content from
matter would move relative prices by one to two orders of magnitude at once:
- mined goods 17 to 100 times cheaper, timber 3;
- wool and hand-made cloth 20 to 30 times dearer;
- the made goods of 1900 about right.

That is a re-balancing of the whole economy, not a change of data. It should be done on purpose, with
the game's units made physical first. It should not be done as a by-product of a change of plumbing.

## The ways' card as a first consumer

The core's finder (`finder::Card` on `main`, `docs/rules/courses.md`) prices a step of a way by its
quantities: `BuildStep { lp, surface, b, g, deep, high }`.
- Tunnels deeper than 67 m and viaducts taller than 47 m are counted and not priced
  (`docs/rules/rail-course.md`).
- Their earth is priced to those depths only.
- The 5b measure, settled to 2050, put 24.4 per cent of the railway in tunnel (the deepest 4,260 m) and
  14.8 per cent on viaducts (the tallest 1,912 m).
- Its bill is 23,351 hand-months a km against 289 paid.
- The look of December drew brick viaducts 1,204 m tall.

Matter's card (`templates::card`) already prices every structure from a solved menu: viaducts by height,
tunnels by rock, bore and length, embankments, cuttings in soil and rock, bridges by span and kind,
locks, earth moved and track.

**The design.**

1. **Which template prices which quantity.**
   - `high` (a viaduct's height) → `prod:viaduct:<h>`.
   - `deep` (the depth below the line):
     - up to the crossover → `prod:cutting:<h>:<soil|rock>`;
     - beyond it → `prod:tunnel:<rock>:<bore>:<km>`.
   - `b` (a bridge's span) → the cheapest of `prod:bridge:<span>:<beam|arch|truss|suspension>`.
   - `g` and `lp` (the line) → `prod:track:<loading>`, or `prod:road:<surface>` for roads.
   - `surface` → the earth's `prod:earth_moved` a cubic metre.
2. **A cached table for each step and world.** It has 67 numbers on the template grids (viaduct heights
   10 m to 10 km, earth heights 1 to 500 m, three tunnel lengths, eight spans, six lock lifts), 536 bytes
   a step and 3.2 kB a world for six steps. The finder interpolates in the logarithm.
3. **The build cost, measured** (`core_card`, Earth; half gravity in brackets):
   - the menu: 21,553 rows, built in 0.14 s;
   - the recursion at each step: 2.5 to 6.3 ms;
   - reading the table: 45 to 78 µs a step;
   - the whole table for a world: about 0.17 s, once, on load;
   - a price read from the table: 27 to 41 ns;
   - pricing a whole link on the solved menu without the table: 0.8 to 1.5 µs.

   A finder pricing a million squares spends 30 to 40 ms on the table.

What the table says, in hand-months a metre (Earth):

| step | viaduct 20 m | 50 m | 100 m | 300 m | 1,000 m | bank 30 m | rock cutting 67 m | tunnel 1 km (sandstone, 60 m²) | a viaduct beats a bank from | the viaducts are of |
|---|---|---|---|---|---|---|---|---|---|---|
| 1750 | 0.5 | 1.6 | 5.4 | 33 | 255 | 8.1 | 158 | 9.7 | 2 m | oak |
| 1850 | 0.5 | 1.5 | 4.9 | 31 | 236 | 1.2 | 154 | 8.2 | 9 m | oak |
| 1900 | 0.3 | 0.7 | 2.5 | 15 | 113 | 1.1 | 10 | 4.5 | 7 m | steel, 0.8 % carbon |
| 2000 | 0.2 | 0.7 | 2.4 | 14 | 106 | 0.25 | 8.4 | 2.5 | 21 m | steel, 0.8 % carbon |

**What it would mend.**

- **The tall brick viaduct goes.** A viaduct's price rises steeply with its height: 0.5 hand-months a
  metre at 20 m, 31 at 300 m and 236 at 1,000 m in 1850. A tunnel costs 8 to 10 a metre. A finder that
  reads the table would carry a line over a valley more than about 130 m deep by going round, or by
  tunnelling through the shoulder. It would not build a viaduct of 1,204 m.
- **The bill comes down.** The 5b courses priced on the table cost 2,200 to 4,400 hand-months a km
  (settled to 1850), 1,300 to 2,400 (to 1900) and 700 to 5,200 (to 2050). Their tunnels are 79 to 90
  per cent of that. 5b's own bill is 22,000 to 23,000. The low end prices the viaducts at 47 m and the
  high end at half the tallest.
  - Britain's railways of the 1840s cost about £20,000 a km with land and Parliament: about 5,000
    hand-months at a navvy's pound a week. Matter's card is in history's range.
  - Once tunnels have a price, the finder would also stop choosing them for a quarter of the line, so
    the courses themselves would change, not only their bill.
- **Gravity enters once.** At half gravity the table moves little: a viaduct beats a bank from 1 m in
  1750; the read is 27 ns. Her alternate worlds then get their ways for nothing.

**Faults it shows.**

- **No wall on the viaduct grid.** Matter prices an oak trestle at every height on the grid, 10 km
  included, through 1850. Its piers are sized but never refused, so a 1,000 m trestle has a price.
  - The game's wall moved from brick at 1,204 m to no wall at all. The template needs a buckling or
    wind limit for timber piers before the finder reads it.
  - The price is steep enough that the finder would not choose such a trestle. Still, a picture drawn
    from the card would show oak at 1,000 m if a course ever called for one.
- **The timber trestle is cheaper than a bank from 2 m in 1750.** Timber trestles were used where wood
  was cheap (America), but a bank was the British answer below 15 to 20 m. Matter's wood at 0.31 of the
  game's hours shows here.

**Against generated content as the first move.**

| | the ways' card | generated content |
|---|---|---|
| what moves | the finder's price of a step; no market, no goods | every good, method and sector; the markets |
| size | 3.2 kB a world, 0.17 s on load | 2,243 goods, 21,553 rows, 23 MB |
| the numbers' gap | in history's range (the bill above) | one to two orders of magnitude from the game's (the bridge) |
| what it needs first | a wall for timber piers; a switch | physical units for the game's goods; markets for joint products and full sites; a solver |
| what it mends | tall viaducts, unpriced tunnels, a bill 80 times what is paid | nothing yet broken; it makes the tree's long chains possible |
| fits the order | step 3, ways as data, directly | after step 5 (capital as plants) at the earliest |

## What the core would change, if it took matter whole

- **Content generated, not written.**
  - Today `data/content.toml` names 16 stage-0 goods and about 50 methods, each written by hand with its
    inputs, heat, labour and capital.
  - With matter, the goods are the menu's: 1,596 at stage 1, 2,243 with templates. The game would carry
    the few hundred that are traded (materials and products), with the minerals and elements kept inside
    matter.
  - Methods are rows. A sector is the family of its row's main good (`class`): mining, smelting,
    farming, building and so on, derived from the tree.
  - Know-how is a set of keys (`Req`), and an idea of the tree is a key. `principles::step` gives each
    date's set, and stage 3's inventions give the rest.
- **Deposits from the crust.** The core's mines would be placed from the globe's rock by stage 2s's rule.
  An area's deposits take 0.7 MB and less than a second to hand over.
- **The record.** It holds which row each works uses and which material each structure is built of. It
  stays as it is: a works already names its method.
- **The viewer's assets follow the materials chosen.** The card names the material at each height: oak
  to 1850, steel from 1900. The viewer would draw an oak trestle, a brick arch or a steel girder from
  that, not from a date. This is her rule of 20 November: buildings follow technology, year and land
  value.
- **The markets.** These are the hard part.
  - *Joint production.* A method makes more than one good (ore to metal and sulphur, sheep to wool and
    mutton, coke ovens to coke and gas). The month's market needs:
    - a works' choice made on its whole revenue;
    - each co-product's price set by its own excess demand;
    - free disposal, so that a surplus co-product falls to nought and is thrown away, not stored.

    The bench shows that following costs alone does not get there.
  - *Full sites.* A deposit or a forest that is full needs a rent that rations it. The bench's Ricardian
    rule did not find it, because the next maker is abroad. A rent bid by the works that want the site
    would.
  - *Many goods in each town.* The game prices every good in every town. With hundreds of goods most
    towns trade a few. The market should keep a town's goods sparse: only what is made, used or
    stocked there. Prices elsewhere come from the spatial recursion, a hauled-in price.
  - *Memory and time of a month.* Hundreds of goods × 200 towns is 10⁵ prices, under a megabyte. A month
    of the bench's market costs 0.3 to 8 ms a round. Neither is a limit.

## A migration path, each stage born switched off

1. **M1, the ways' card.** A switch, `ways.card = "matter"` (off). At world load the core builds matter's
   menu, solves the recursion at the six steps, and keeps the 67-number table a step. `finder::Card`
   reads it for `deep` and `high` past their thresholds, and for bridges. Matter becomes a dependency of
   the core, a crate already in the workspace.
   - *Its pass:* the gate's areas settle with no viaduct over 300 m, and a bill within a factor of
     three of what is paid.
   - *Before it:* a wall for timber piers on the template.
2. **M2, physical units.** Each of the game's goods gets a mass a unit (`unit_t` in the content), chosen
   with the ladders page. The bridge becomes a test that prints matter's numbers beside the content's.
   No play changes. *Built 11 December 2026* ([units.md](units.md)): grain 18.1 kg a unit, the carted goods
   their `weight` times that, five goods with no mass; the test is `tests/core_bridge.rs` in the matter crate.
3. **M3, the land goods' hours from matter.** The Cobb–Douglas sectors keep their form. Their labour
   share is read from matter's hours at the face, plus carting. This is where the 17 to 100 times gap is
   closed, by a choice. Off; it moves every island.
4. **M4, the methods of the sixteen goods written by matter.** Same goods, same sectors. Each method's
   inputs and labour come from matter's row at the step. Off.
5. **M5, the market for joint products and full sites** (the three rules above). Off; first on a test
   island with two co-products.
6. **M6, goods from the tree.** Hundreds of goods, sectors derived, towns' goods sparse, deposits from
   the crust, the viewer's materials. Off until the gauge of elegance falls with it.

## Costs and risks

- **The solver.** The home-made simplex fails beyond about 5,000 columns, with the needs basket, and with
  sides spread over many orders of magnitude.
  - The core should not run a programme in the loop. It should run the recursion (always solves,
    milliseconds) and, over towns, the spatial recursion.
  - The programme stays as a ruler, run by hand or once a year on one world, warm.
  - If the core ever needs it in the loop, it needs a proven solver (HiGHS), which is a new dependency.
- **Joint production** has no answer in today's markets (above). Every generated chain with a co-product
  meets it.
- **Balance.** The bridge's gap is the largest risk to play. Generating content moves the relative price
  of mined goods and textiles by 20 to 100 times.
- **Determinism.** The recursion and the bench's pricing are deterministic: the parallel pricing breaks
  ties by index. The menu is rebuilt from the seed and data, so a save needs no menu.
- **Code.** The matter crate is about 15,600 lines. M1 adds perhaps 200 to the core. M6 would replace
  most of `content.toml` and parts of the markets.
- **Edges that explode.** The menu's walls (a self-input near its output), coefficients over eleven orders
  of magnitude, and capacities nobody reaches all break a simplex, and none breaks the recursion.

## How it fits the order toward a stable core

- **Step 3, ways as data.** M1 is this step's own aim: a way as a card of data, here with every structure
  priced from first principles and gravity. It does not wait on anything.
- **Step 4, knowledge and the clock.** Matter's know-how is already keys, not dates: dates become
  causes. The step's machines that learn by generations would move a row's hours. The six steps would
  become the keys the island holds at each moment. M4 waits on it.
- **Step 5, capital as a market, built of plants.** Matter's plant hours are the capital a row ties up.
  Its works' rows are the plants this step wants to build. M5 and M6 belong with it or after it.
- **The gauge.** M1 should lower it: the 47 m and 67 m thresholds and their constants go. M6 would lower
  it most, since every hand-written method goes. M2 to M5 raise it for a time.

## Recommendation

**Make the ways' card the first move (M1), and not generated content.**

- It is small: 3.2 kB a world, 0.17 s on load, 30 ns a read.
- It touches one interface, `finder::Card`, which was built to take a card.
- It mends faults already seen: viaducts of a kilometre, unpriced tunnels for a quarter of the line, a
  bill eighty times what is paid.
- Its numbers fall in history's range.

Generated content is the bigger prize, but the bridge shows its numbers one to two orders of magnitude
from the game's. Its markets would need rules for joint products and full sites that the bench shows
are not a matter of tuning. And it belongs with step 5. The units (M2) can be agreed meanwhile, since
they cost nothing.

## What is not done

- The needs basket in the programme (the cause is likely the coefficients' spread; not mended).
- The programme over sites beyond two.
- A market rule that prices joint products: measured as missing, not designed.
- Matter's machinery and textiles are stand-ins: a shaped casting, and a kilogram of flax cloth.
- The card's 5b courses are priced from the aggregate kinds and their greatest heights, not square by
  square.
