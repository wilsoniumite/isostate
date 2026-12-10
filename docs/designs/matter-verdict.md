# Matter: the verdict

The last page of the matter proof of concept. Five stages built a production tree grown from the world
in `crates/isostate-matter`, a crate the game does not use. The tree has elements, ores and chemistry at
the bottom, templates over properties in the middle and inventions written by hand on top, all priced by
one cost recursion (Leontief, Sraffa). This page reads what the stages measured and answers her three
questions:

- does it make good emergent behaviour;
- where are the edges that easily explode;
- what does it mean for computation and for the design of the core.

Her words, and the design as agreed, are on [matter.md](matter.md). Each stage's own page holds the
detail:

- [matter.md](matter.md): nature;
- [matter-principles.md](matter-principles.md): templates;
- [matter-crust.md](matter-crust.md): the crust and sites;
- [matter-inventions.md](matter-inventions.md): inventions, the run from 1750 to 2050, other worlds and
  the edges;
- [matter-core.md](matter-core.md): computation, the bridge to the game's content and the core.

Every number here comes from those pages or from the stages' logs, with the command that printed it. All
commands are `cargo run --profile work -p isostate-matter --example …` from the repository's root; only
the example's name and arguments are given below. This page ran no new experiment.

## The answer in short

**Does it make good emergent behaviour? Yes, below the top layer, and more than expected.**

- The broad order of the metal ages comes out of free energies: a rank correlation of 0.77 with
  history's years of first isolation over 72 elements (0.62 to 0.87). That is about what oxide
  stability and scarcity give with two weights fitted to history's dates. It finds the eras, not the
  order within one (see below).
- The materials of each age come out in history's order, with no date on any material.
- Storeys rise with the rent of land.
- A pier's height has a wall where its price goes to infinity, found by the recursion with no rule
  written for it.
- Copper is smelted at its mine. Iron goes to its fuel.
- At half gravity a world loses its canals.
- Plentiful mithril takes over rails, columns, viaducts and bridges from 1860, and steel never gets in.

What it does badly is *when*. With no capital stock, a known way is used at full scale the decade it is
known (oil and gas take 60 per cent of energy by 1870), so the timing comes from know-how, not from
costs.

**Where are the edges that explode? Four of them, all in prices and markets, none in the physics.**

1. A closed region with fixed demand has no equilibrium: rents reach 10¹⁶⁰ hours.
2. Joint products cannot be priced by the recursion or by a market that follows costs.
3. Choosing the cheapest way alone never settles.
4. The home-made linear-programming solver ("the simplex" below) fails on one played area in eight,
   and on every menu past about 5,000 columns.

The self-weight walls, which looked the likeliest to explode, did not. The recursion handles them
exactly.

**What does it mean for computation and the core? The engine is cheap; the markets are the work.**

- A menu of 21,553 ways builds in 0.16 s.
- The recursion prices it in 8.5 ms and has never failed.
- A whole decade costs 0.5 s: prices, shares, quantities and rents together.
- A linear programme should not run in the core's loop.
- What the core would have to change is its markets and its units. Its arithmetic can stay.

**My recommendation.**

1. Take matter's card of structures into the way-finder now (stage 4's M1).
2. Give the game's goods physical units now (M2).
3. Make the four design decisions that matter forces on the core while steps 3 to 5 of the order
   toward a stable core are still being built. Retrofitting them later would be dear. The four are
   listed under the third question.
4. Leave generated content until capital exists as plants (step 5). The next proof of concept should
   be the spatial recursion, the one big piece no stage built.

## What was built

| stage | branch | what | size |
|---|---|---|---|
| 1, nature | `night/g-matter-1` | 92 elements, 317 compounds, 232 minerals with real formulas and trace elements, 64 deposit types (396 ores), 43 classes of chemistry rule, energy and furnaces, capability as a hottest furnace and 30 keys, the recursion, a dense simplex | 1,596 goods, 5,167 ways; 83 elements freed pure |
| 2, principles | `night/g-matter-2` | 98 materials with properties, farming, templates for structures, buildings, machines, carriage and needs; gravity, air and abundance read by physics | 2,243 goods, 21,553 ways (16,386 from templates) |
| 2s, crust | `night/g-matter-crust` | all 64 deposit types laid from the globe's rock and history, played areas handed over, sites, haulage by course, a sparse simplex for where works stand | 0.4 s a planet; 60 sites a programme of 15,000 to 27,000 columns |
| 3, inventions | `night/g-matter-3` | 140 inventions and 76 ways that meet seven services; the run from 1750 to 2050 by decade; ten other worlds; the edges measured | 21,768 ways; 31 decades in 16 s |
| 4, core | `night/g-matter-4` | timings at eight sizes, a warm start, a market like the game's, the bridge to `content.toml`, the card of structures | menus to 221,177 ways |

The crate is about 19,100 lines of Rust (source, examples and tests) and depends on no crate of ours but
the globe.

Two invariants hold throughout:

- atoms are conserved in every row of all three layers (worst row out by 2.8 × 10⁻¹⁴ mol);
- the recursion's books balance (no way known undercuts a price by more than 10⁻¹³ of it).

Nothing in the core, viewer, generator or globe changed. After merging main, stages 2, 2s and 4 each
ran the core's tests (609 passed, 0 failed) and the gate's sweeps: 0 of 1,259 facts differ.

## 1. Does it make good emergent behaviour?

Yes. Below, "emerged" means no rule, date or number was written to make it so.

### What emerged that is good

**The metal ages from the free-energy chart.**
- Copper, tin, lead, silver and gold come from a charcoal fire at 800 °C.
- Iron comes as a bloom at 800 °C and runs at 1,200 °C, cheaper by half.
- Zinc waits for a condenser, because it boils at the temperature at which carbon takes its oxide.
- Aluminium needs electricity; titanium waits for reduction by magnesium under argon.

The rank correlation with history's year of first isolation is 0.77 over 72 elements (0.78 over the 56
metals). Command: `ages -- --out DIR`; pictures `matter-1/earth/ellingham.png` and
`matter-1/earth/periodic.png`.

What the 0.77 is worth, from a check made on 11 December outside the crate:
- four pairs of elements in five come in history's order (Kendall's tau 0.59); resampling the
  elements gives 0.62 to 0.87, and shuffled years never passed 0.45 in 10,000 draws;
- one column of the crate's own tables, the stability of each element's oxide at 1000 K, gives 0.59
  on the same elements against the model's 0.75. With scarcity added and two weights fitted to
  history's dates, judged on elements held out, it gives 0.735: a tie with a model that sees no date;
- most of it is one split, what a charcoal fire frees against the rest (0.61 on its own). Within the
  nineteenth century, when 38 of the 72 were isolated, the model orders them weakly (0.36);
- the rungs come in history's order, but only one chain of them matters: every order that keeps
  chemistry before electricity before Kroll gives 0.75 to 0.80;
- history's own datings (first isolated, first recognised, first made at all) agree with each other
  at 0.87 to 0.98, so about 0.9 is the most a model could reach;
- the misses are of two kinds. Some are gaps in the data: no chemical route to nitrogen or oxygen,
  no manganese ore, native sulphur only in salt domes, no reduction by potassium. Mending them would
  give about 0.81. The others are elements the model makes long before anyone knew they existed,
  which history found with the spectroscope or from the periodic table's gaps: without those seven,
  0.83. The model measures when a thing became possible; history, when someone knew to look.

**The worth of each invention can be measured.** Each invention can be taken away to see what is lost
(`ages`):
- without the condenser, zinc costs twice as much and phosphorus cannot be had;
- without flotation, beryllium costs fifteen times as much;
- without electricity, fluorine and calcium cannot be had.

**By-products carry the rare metals.** Indium, germanium, gallium, cadmium, tellurium, selenium and
rhenium come out of other metals' ways, as they do in the world (`menu`, picture
`matter-1/earth/chain_copper.png`).

**Self-weight is a wall the solver finds.** A pier that carries itself costs 1/(1 − a) of what it
carries, where a is density × g × height ÷ strength. Past a = 1 the way has no price; nobody wrote a
curve for it.
- The walls on Earth: brick in lime 72 m, brick in cement 170 m, concrete 434 m, steel 2,216 m, cast
  iron 2,588 m.
- Every wall goes as 1/g, from 286 m for brick at a quarter of Earth's gravity to 24 m at three times
  it.
- The game's brick viaduct of 1,204 m stands only on tapered piers, which take about 2 × 10⁷ tonnes of
  brick for each tonne carried.

Command: `principles -- all --out DIR`; pictures `matter-2/matter-2-gravity-prices.png` and
`matter-2-gravity-walls.png`.

**Storeys come out of land's rent.** In 2000 a steel building has one storey at a rent of 1 hour a m²,
10 storeys at 30, 88 at 3,000 and 148 at 10,000. Brick in lime stops at 19 to 20 storeys and
reinforced concrete at 102. Before lifts, stairs hold every building lower. At twice Earth's gravity,
brick stops at 10 storeys (`principles -- storeys`, picture `matter-2/matter-2-storeys-g1.png`).

**The materials of each age** (`principles -- steps`, picture `matter-2/matter-2-steps.png`; the run's
version `history -- all`, picture `matter-3/run-made-of.png`):
- wrought-iron beams and cast-iron columns until steel;
- timber trestles until 1850;
- brick tunnel linings, then concrete;
- tool steel on the lathe, then high-speed steel, then carbide;
- a steel magnet in the dynamo, then alnico, then neodymium;
- wool, then cotton, then nylon.

The checks against real objects: 28 of 30 come within a factor of three (`principles -- checks`).

**The services find their ways in history's order.**
- Without a date set anywhere but the inventions' years: the mail coach (1790), the railway (1830),
  the penny post (1840), the central station (1890), the motor bus and cinema (1910), television
  (1940), the jet (1960), the personal computer (1990), the smartphone (2010).
- Most arrive within a decade or two of history's year (`history -- all`, picture
  `matter-3/run-ways.png`).

**Where works stand, from weights and ground.** These come from the spatial programme on the played
areas (`crust_sites -- --lands LANDS --sites 60 --out DIR`, picture
`matter-crust/scale/sites-draw-22.png`):
- *Copper, lead and tin are smelted at their mines.* In five areas of the six that have copper, 0.83 to
  1.0 of the concentrate a works uses comes from its own district. The ore is lean, so the metal
  travels, not the rock.
- *Iron goes to its fuel.* Iron works use their own fuel (0.67 to 0.95) more than their own ore (0.49
  to 0.69), since charcoal weighs more than the ore. Where climbing costs nothing, iron moves to its
  ore instead, so the relief decides which heavy input stays put.
- *Half gravity takes the canals away.* Canals carry a fifth to a hundredth of what they carry on
  Earth, or nothing: area 6 falls from 426,000 to 97,000 tonne-km, area 13 from 473,000 to 5,000 and
  area 21 from 79,000 to none. A lock costs time, which gravity does not change, while the cart and
  the train climb at half the cost.
- *Planets differ as their histories do.* Planet 22 holds five times the generic iron, planet 11 a
  tenth (`crust_planets`).

**Her worlds, answered** (`history -- all`, the worlds section of its log; pictures
`matter-3/worlds-materials.png`, `matter-2/matter-2-mithril.png`):

- *Plentiful mithril* (iron's abundance, in great beds; 0.11 h a kg against steel's 0.024) takes:
  - rails, columns, floors, 30 m viaducts, 100 m arch bridges, boilers and water mains from 1860;
  - beams, girders and ships' hulls from 1870;
  - implements from 1900.

  Steel and duralumin never get into any of those products. This is the world she pictured: mithril
  as the structural material. Its wall is 16,302 m, seven times steel's. A km of 1,204 m viaduct
  falls from 1.2 × 10⁷ hours to 4.4 × 10⁶.
- *Scarce mithril* (copper's abundance, in porphyries; 0.28 h a kg) still wins, but later and fewer:
  - water mains in 1860 and rails in 1870;
  - boilers and arch bridges in 1890;
  - columns, floors and viaducts in 1900;
  - beams and girders in 1910.

  Its strength for its weight outruns its price eightfold. (Stage 3's page says scarce mithril changes
  nothing. That is true of the needs' hours; the log shows it taking these structures.)
- *Neither moves living standards.* The needs' hours a head move by 0.0 to 0.3 per cent; only
  implements fall, by 31 per cent with plentiful mithril. Structures are a small share of what a
  household's year costs. Mithril changes what the world *looks like*, not what it eats, which fits
  her rule that the viewer shows what the core decides.
- *Half gravity* moves energy, not ages:
  - falling water does half the work, so water's share of energy in 1950 falls from 0.76 to 0.30;
  - the first nuclear station comes in 1960, twenty years sooner;
  - carriage costs 11 per cent less;
  - every wall is twice as high.

  A fifth of gravity: carriage costs 18 per cent less and brick in lime stands 358 m.
- *No coal* hurts the age of coal and nothing after it:
  - needs cost 7.5 per cent more in 1850;
  - light costs ten times as much (+987 per cent), and warmth 39 per cent more;
  - hardwood takes floor beams from 1750, columns from 1810 and arch bridges from 1830;
  - from 1900, once oil and gas are known, nothing differs.
- *No oil* is the world that breaks; see the first edge below.

**Gravity has an optimum for metals won by settling.** Copper and gold are cheapest near 100 to 300
m/s² (`edges`): gravity concentration runs faster as g rises, and lifting costs more. Half gravity
makes copper 30 per cent dearer. On the played areas, half gravity costs 1 to 6 per cent more hours in
three areas of five, though hoisting and haulage cost less. Nobody wrote that in.

### Where the emergence is weak, and why

- **Costs decide too little of *when*.** Hours of every class were drawn within 30 per cent in 16
  draws (`edges3 -- all --out DIR --draws 16`, picture `matter-3/edges-mc.png`):
  - the railway (1830), electricity (1870), coal under half of energy (1860), steel columns (1860) and
    the motor car (1930) land in the same decade in 16 of 16;
  - the order of the ages survives in 14 of 16.

  This is robust, and the reason is the trouble: a turning point is the decade a key is known.
  - Oil and gas reach 60 per cent of energy by 1870, against history's few per cent.
  - Iron and steel hulls go from 0.7 to 72 per cent in one decade (1860), where history took forty
    years.
  - Coke takes iron from 1750, so charcoal's share is nought against history's 0.9.

  With no capital stock to wear out, no learning and no quality, a known way is used at once.
- **Hours are low where capital is.** Goods made in heavy plant come out 10 to 30 times cheaper in
  hours than history. Examples: cast iron at 38 h a tonne in 1750, light in 1800 at an eighth of
  history's price, and duralumin taking columns, rails and hulls from 1910 to 2010 because
  aluminium's electricity costs few hours. Iron and steel a head in the run are 5 to 20 times below
  history's (3.8 to 50 kg a head against 5 to 330).
- **The top layer is decree.** Inventions are one recipe each and read nothing of the world.
  - Thick air (twice the density) changes nothing in the run: flight, sail and wind do not read it.
  - Scant forest changes nothing, because at 3.4 people a km² the forest never binds.
  - No copper changes nothing, because aluminium and traces stand in.
- **Substitution is all or nothing.** Within a template a way is fixed proportions, so the measured
  elasticity of substitution is nought for most products and jumps to 3 to 20 at a switch (picture
  `matter-2/matter-2-substitution.png`).
- **Works are many and small.** A linear programme has no economies of scale: iron is made at 15 to
  35 of 60 sites, the largest making a fifth to a third. Towns of works would need a fixed cost or a
  cost falling with size.

## 2. The edges that explode, ranked

Ranked by danger to a core built this way: how easily a played world reaches the edge, and how badly it
breaks.

**1. A closed region with fixed demand has no equilibrium.**
- *Area 22.* On the played area of seed 22 (25,028 km²), copper binds from 2000 while the basket and
  the inventions need copper in fixed amounts. The rents climb without end: 10¹⁶⁰ hours by 2050, with
  ore 100 per cent past capacity (`history -- run --land land-22.bin`).
- *Abroad as a backstop.* A deposit's rent capped at 100 times its working cost, the rest bought
  abroad (`--abroad 100`), holds the run to 2040. But ore bought abroad climbs from 19 to 52 per cent,
  and energy a head from 46 GJ (1990) to 2,546 GJ (2040), nearly all nuclear: a loop whose gain nears
  one, not traced. In 2050 the land's rents, which have no backstop, explode.
- *No oil.* Without oil, the basket's air carriage has no way to be made from 1950. Its hours go to
  infinity, and by 2050 every need's price has overflowed (picture `matter-3/worlds-materials.png`,
  the no-oil row).

Easily reached: one mineral short on one area is enough. The cure is in the design, not the solver:
- an abroad price for every non-produced input, land included;
- demand for needs and services with several ways, never for one product.

**2. Joint products have no price the recursion or a cost-following market can give.**
- *The recursion.* Credited with its by-products, the recursion runs 25 elements' prices to nought
  (`solve`).
- *The surplus.* By-products made beyond use rise from 60 goods in 1850 to 247 in 2000, 234 to 1,312
  kg a head. They are priced at 1.2 to 7.5 per cent of all hours where their true price is nought
  (`edges3 -- e`, picture `matter-3/edges-joint.png`). The refinery's fixed split makes more diesel and
  heavy oil than anything takes.
- *A market like the game's* (`bench -- size s1-all --rounds 300`) never brings a co-product's price
  within 1 per cent in 300 rounds. Prices without credit decay to nought; with credit they chase each
  other. The weighted price error at the end is 0.78 to 0.93.
- *Wool.* Priced as the whole sheep, wool is 84 h a kg, 19 to 32 times the game's.
- *The programme* prices joint products properly where it solves. For 10 of stage 1's 12 elements it
  finds cheaper hours than the recursion: copper 0.071 h a kg against 0.123.

Every real ore makes joint products, so this is met the moment content comes from matter. No rule was
designed; stage 4 measured that none exists.

**3. The cheapest way alone never settles.**
- *Theta 0.* With no logit (theta, the logit's width, at nought), no decade of 7 settles in 150
  rounds. Ore runs 22 to 63 per cent past capacity, the worst site 21,093 times its capacity.
- *Wider logits.* Theta 0.05 settles 5 of 7. The game's own 0.25 settles 7 of 7, at a cost of 6.0 per
  cent more hours than the cheapest ways (`edges3 -- b`, picture `matter-3/edges-theta.png`).
- *Knife edges.* With every way's hours drawn within 1 per cent, 3.3 per cent of the goods at work
  change their cheapest way; within 10 per cent, 6.1 per cent. The menu is full of near ties.

The logit is not decoration; it is what makes the market solvable. This edge is already mended by
something the game has.

**4. The home-made simplex fails at scale.**
- *Played areas.* At 60 sites, area 23 loses feasibility to rounding at 30, 45, 60, 75 and 100 sites,
  and area 11 at half gravity loses it every time.
- *Stage 3's decades.* The check on stage 3's run fails at every decade: iteration limits after 32 to
  8,777 pivots, in up to 161 s.
- *Menu size.* The bench fails past about 5,000 columns: four sites with hauls, five, ten.
- *Demand.* The needs basket fails, with coefficients over eleven orders of magnitude. So does a small
  demand of every element.

The recursion never failed on any of them. This edge is computational, not economic: it says only that
a programme must not be in the loop, and that a proven solver (HiGHS) would be needed to keep it as a
check (`crust_sites`, `history -- lp`, `bench -- size …`; picture `matter-4/matter-4-timings.png`,
failed solves hollow).

**5. Cascades from one element.** Of 36 elements worked from deposits, every one takes some goods down
when its deposits are gone (2000's know-how, picture `matter-3/edges-cascade.png`):
- silicon takes 261 goods of 2,353, carbon 197, iron 145;
- without fluorine (aluminium's electrolyte), the basket's hours rise 78,000 per cent;
- without iron or aluminium they rise 16 per cent.

A deep tree has single points of failure that a shallow one does not. They are real, and a world
editor will find them.

**6. Holes in the data stop whole chains.**
- There is no volcanic native sulphur, so no black powder until sulphur is recovered from gas.
- Placer gold is treated as hard rock: gold is 60 times too dear before chemistry.
- Helium in gas holds up to 2.2 times the crust's helium.
- Lithium brines bind from 1750 (not traced).
- The alkali leach of bauxite never beats its rivals, as it did in history.
- An element can be freed long before anyone could know it exists: cobalt and ruthenium at 800 °C.

Each is a datum or a missing way, not a fault of the design. But a tree this deep magnifies a missing
leaf.

**7. Walls, which did not explode.** 1,564 ways (7.2 per cent of the menu) give back less than they
take, and 10,091 take back part of what they make. The closed form p = c / (q − a) prices them all in
one step, where a naive iteration would need 32,436 passes for 96 storeys of brick (`edges3 -- b`,
picture `matter-3/edges-walls.png`). The quantity side needed the same closed form. Self-use (a mine
burning its own coal) never closed a loop on Earth, even at 10,000 m/s². The physics' asymptote she
asked for is the recursion's own and is safe.

**8. The menu grows linearly and quietly.**
- Nature and chemistry give 56 ways an element; templates give 167 ways a material.
- One new element with its material (mithril) adds 26 goods and 644 ways.
- 68 per cent of stage 1's ways are never chosen on Earth. They are the breadth that lets a changed
  world reorder itself (`edges`, `edges3 -- a`).

This is not an edge.

## 3. What it means for computation and the core

### Computation

| what | size | time | command |
|---|---|---|---|
| build the menu | 21,553 ways, 23 MB | 0.16 s | `bench -- size s2` |
| build the menu | 221,177 ways (ten copies), 147 MB at the peak | 0.35 s | `bench -- size s2-x10` |
| the recursion, to its fixed point | 21,553 ways | 8.5 ms, 10 sweeps | `bench -- size s2` |
| the recursion | 221,177 ways | 163 ms | `bench -- size s2-x10` |
| a decade of the run (prices, logit shares, quantities, rents) | 21,768 ways | 0.5 s | `history -- run` |
| the programme, cold | 3,295 to 5,100 columns | 0.11 to 0.28 s | `bench -- size s1-all`, `s2-x2` |
| the programme, warm from last year's basis | the same | 0.3 to 11 ms (20 to 70 times faster) | the same |
| the spatial programme, 60 sites | 15,000 to 27,000 columns | 7 to 361 s; one area in eight fails | `crust_sites` |
| a round of a game-like market | 3,291 to 43,115 ways | 0.03 to 8.5 ms (never converges) | `bench` |
| the card of structures | 67 numbers a step, 3.2 kB a world | 0.17 s on load, 27 to 41 ns a read | `core_card -- --out DIR` |
| lay a planet's deposits | 64 types | 0.4 s | `crust_planets` |

The arithmetic is not the obstacle:
- the recursion yearly over 300 years costs 2 s a run;
- over ten regions it costs 49 s a run, about 13 ms a month;
- the menu rebuilds from seed and data on every load, so a save needs no menu;
- everything is deterministic to the bit, whatever the number of threads.

Two things are not affordable:
- a menu copied for each of 200 towns: by the copies' slope, about 3 s and 1.5 GB a solve;
- a linear programme in the loop.

### What the core would have to decide

The stages agree, and so do I, that matter's arithmetic fits the core: the cost recursion is the paper's
own, it always solves, and it takes milliseconds. What would change is not the arithmetic. It is five
things the core decides today by writing content by hand:

1. **Goods with physical units.** The bridge (`core_bridge -- --out DIR`, picture
   `matter-4/matter-4-bridge.png`) finds the weight at which the game's unit agrees with matter's
   runs from 10 kg (cloth, 1750) to 310 t (stone, 1900). Five of fifteen goods agree within a factor of
   two in 1900, and one of fourteen in 1750. Mined goods are 17 to 100 times dearer in the game; wool
   and hand-made cloth 20 to 30 times cheaper. No single unit reconciles them; content from matter
   would re-balance the whole economy.
2. **Methods with more than one output, and a market that prices them.** That means:
   - a works chooses on its whole revenue;
   - each co-product's price follows its own excess demand;
   - a surplus co-product falls to nought and is thrown away.
3. **A rent and an abroad price for every non-produced input**: deposits, forest and land. A full site
   is rationed by a rent bid by the works that want it. The region is never closed.
4. **Demand for needs and services, each with several ways**, never for one product. The game's needs
   are already close to this.
5. **Capital as plants.** Matter's largest error (capital-heavy goods 10 to 30 times cheap) and its
   largest weakness (timing by know-how alone) are both the missing stock of plant. It is the same gap
   step 5 of the order toward a stable core is to fill.

Two smaller ones:
- the logit stays, and its 6 per cent is said out loud;
- know-how is a set of keys, which step 4 is already moving toward.

### My recommendation

**Now: the card of structures and the units.**
- M1 puts matter's card into the core's way-finder behind a switch born off. It is ready and small:
  3.2 kB a world, 30 ns a read.
- It mends faults already seen: viaducts of 1,204 m, tunnels unpriced for a quarter of the railway,
  and a bill of 23,351 hand-months a km against matter's 700 to 5,200 (by date settled). Britain's railways of the
  1840s come to about 5,000.
- It brings her worlds' gravity into the ways for nothing.
- Before it, the template needs a wall for timber piers. Today an oak trestle has a price at 1,000 m.
- M2 gives each good a mass a unit and changes no play.

**Soon, inside steps 3 to 5, not after them: decisions 2 to 4 above as interfaces.**

Here I go further than stage 4. Stage 4 puts generated content after step 5 and stops there. I agree
about the content, but the urgency she named ("it should be done soon since it may change significant
parts of the core") is real for the *shape* of the core, not for its data:
- a method type that can carry several outputs, even while every method has one;
- a market that can price a co-product and ration a full site;
- abroad for every non-produced input;
- demand by need and service.

Built into step 5's market of plants, these cost little. Built after a core that assumes one output a
method and no full sites, they are a rewrite. Matter has shown exactly which cases those interfaces
must survive: chalcopyrite giving copper and sulphur, the sheep giving wool and mutton, and the
refinery's fixed split.

**Next proof of concept: the spatial recursion.**
- A good's price at a site is the least of making it there and of hauling it in from a neighbour.
- It runs as a shortest-path sweep over goods and sites, which in principle takes milliseconds.
- It is the one piece every stage leaned on and none built. It is what lets towns differ without
  copies of the menu, and what would replace the simplex that fails on area 23.

I would run it against the spatial programme on the seven areas that solve, with HiGHS tried once as
the check, before any of M3 to M6.

**Later, after step 5: generated content** (M3 to M6). It is the bigger prize, but taken today it would
carry matter's capital error and the joint-product gap straight into play, and move relative prices by
one to two orders of magnitude at once.

## 4. What is not known

- **The spatial recursion** is proposed, not built or measured.
- **No proven solver was tried.** Whether HiGHS solves area 23, the needs basket and stage 3's decades
  is not known.
- **No market rule for joint products** was designed, only measured as missing.
- **Untraced causes:**
  - area 22's energy loop after 1990 (2,546 GJ a head);
  - why lithium brines bind from 1750;
  - where coal comes from in the no-coal world, whose energy in 1850 still reads as coal;
  - why half gravity costs more hours on most areas (gravity concentration is the likeliest cause,
    not proven row by row).
- **How far the run is from its optimum.** Where the failed programme stopped, its hours were 2 to 15
  per cent under the run's. The true gap is not known.
- **Small samples.** The Monte Carlo had 16 draws, not 40. The run used the generic 40,000 km² region;
  only area 22 ran as a played area.
- **Quantities and stand-ins.** Quantities of material are low by about half: templates design to
  strength and lack least sizes, joints and stiffness (a 300 m iron lattice tower of 1889 comes out at 0.06 of its iron). Machinery
  and textiles are stand-ins, and built products hold no atoms, so nothing can be scrapped.
- **Capability gaps.** Knowing that an element exists is not yet a capability. Placer gold, and
  whatever made the alkali leach of bauxite the cheap route, are missing. Bridge spans and building heights have no year: a 5,000 m bridge and
  150 storeys are priced in 1900.

## Pictures

In the build's shots folder (`shots/go/` of the night runs, not tracked), each opened before it was
named:

- `matter-1/earth/ellingham.png`: the free-energy chart from the crate's own tables, carbon's lines
  crossing each metal's at the temperature the ladder frees it;
- `matter-1/earth/periodic.png`: the periodic table coloured by the step that first frees each
  element;
- `matter-2/matter-2-gravity-prices.png`: a column's price rising without bound at its wall, at three
  gravities;
- `matter-2/matter-2-storeys-g1.png`: storeys against land's rent, by material;
- `matter-crust/scale/sites-draw-22.png`: area 22's works and the flows between them along their
  courses (`sites-draw-half-22.png` beside it for half gravity);
- `matter-3/run-made-of.png`: what each product is made of, decade by decade (the duralumin swing
  shows);
- `matter-3/run-ways.png`: each service's way, decade by decade;
- `matter-3/edges-theta.png`: ore past capacity against the logit's width;
- `matter-3/worlds-materials.png`: the materials of ten worlds beside Earth's, the no-oil world's
  collapse in 2050;
- `matter-4/matter-4-bridge.png`: matter's hours over the game's, 1750 and 1900, on a logarithm;
- `matter-4/matter-4-card-g9.81.png`: the card of structures, hand-months a metre against height.

## The branch

`night/g-matter` is stage 3 with stage 4 merged in. The only conflicts were the module list in
`src/lib.rs` and the crate's README, and both sides were kept. Built only: nothing lands on main until
she has read this page.
