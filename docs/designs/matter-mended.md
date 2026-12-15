# Matter mended: every switch on together, read against history

Written on 15 December 2026, the overview of matter's route (`matter-route.md`) after its mends landed. Each mend
came in asleep, behind a switch of the era of its own (`matter-era.md`), and measured itself alone. This page
turns every switch on at once, runs matter's history from 1750 to 2050 on two regions, reads the result against
history's rulers (`matter-rulers.md`), and turns each switch off in turn from all on to show what each still
moves: turn off, don't cut. It ends with a proposal on the defaults, which is the managing session's to decide.

Everything here is in `crates/isostate-matter`, which the game does not read. No island moves.

## In short

- **Every switch runs on together.** Atoms balance to 3e-14 mol, the recursion's books to 1e-13, no price is
  NaN, no good in demand goes unpriced, and the run is the same to the bit on one thread and on all
  (`run.csv` compared less its time column). A step's prices settle in 15 to 38 rounds to 1900; at 1950 and
  2000 they do not settle in the method's 50.
- **It is truer where labour lives, and dearer to run.** Coal's hours a tonne rise from 1.55 at every date to
  7.9 in 1750, 5.2 in 1900 and 3.75 in 2000, against history's 4.2, 3.0 and 0.16. The ten works of the
  railway's price list come to 0.77 to 0.97 of the list in their own material (0.62 to 0.77 with every switch
  off). The run takes 2.95 times the processor time (45.8 s against 15.5).
- **It is not yet true.** Iron and steel a head stay a twentieth of history's to 1950; energy a head is a tenth;
  the horse leaves the field in 1860; oil's absence in 1870 is right for a wrong reason; matter builds no iron
  hull by 2050 with every switch on. Each has a cause that can be named, listed under "What remains".
- **The proposal.** Turn hand, tasks, plant, carting, back, reach and drilling on by default in matter, keep
  tending off as the game keeps it, and keep the switches for comparison.

## What the round built

- **The era's hooks** (`matter-era.md`): the switches, the year's menu (a copy of the menu with each switched-on
  pass applied: hand, then tasks, then plant), the rows written at build time, the carry from decade to decade,
  and era's entry for a step's prices, `era::step_prices`, which prices a step's year's menu to its fixed point.
- **Hand hours** (`matter-haul.md`, `matter-tasks.md`, `p.era.hand`): each row's hauling by hand from the tonnes
  it moves and breaks, and its tending, clerking and judging read from its process.
- **Machines taking tasks** (`matter-tasks-rule.md`, `matter-machines.md`, `matter-labour.md`, `p.era.tasks`):
  the game's tasks rule copied as pure functions, the machines that take tasks priced as bills of matter's goods,
  and the pass that lets them take a person's time by that rule at the decade before's prices.
- **Plant as goods with a life** (`matter-plant-bills.md`, `matter-plant.md`, `p.era.plant`): bills of plant,
  their interest at the rate `p.era.r` charged as hours, and the carry of what is built.
- **Carting and the journey back** (`matter-carting.md`, `p.era.carting`, `p.era.back`): mined goods carted from
  the pit to the works or to water, oil and gas paying their pipelines, carriage paying for its way back.
- **Depth** (`matter-depth.md`, `p.era.reach`, `p.era.drilling`): how deep each era can sink a shaft, dig a pit
  and drill a well, and wells drilled by the methods of their time.
- **Cover** (`matter-cover.md`, no switch): a tunnel's cost at the rock over it, by shafts or from the portals.
- **The dedup key** (`matter-dedup.md`, no switch): the menu's key for "the same row" widened, so that four rows
  the old key dropped came in, the water wheel among them.
- **Draught** (`matter-draught.md`, no switch): work has a place, draught in the field and on the road, power at
  a shaft.
- **The solver** (`matter-solver.md`): the linear programme says optimal only for an answer it has checked, so
  the two source corrections that were held now apply.
- **The sources** (`matter-sources.md`, `matter-open-data.md`): the read marks on every row of matter's tables,
  and the tables against open data.
- **This piece**: `examples/mended.rs` (the list), `tests/mended.rs` (every switch on at a step), the bridge and
  the card's ten works read through era's entry, and the named sources of `history::energy_by_source`.

## The checks with every switch on

"All on" is `--set p.era.tasks=1 --set p.era.plant=1 --set p.era.carting=1 --set p.era.back=1 --set
p.era.reach=1 --set p.era.drilling=1` (tasks turns hand on), at `p.era.r` 0.06; the tending machines stay off,
as the game's own switch does. Printed by

    cargo run --profile work -p isostate-matter --example mended -- --out DIR
    cargo run --profile work -p isostate-matter --example mended -- --land FILE --quick --out DIR

on the generic endowment over 40,000 km2 and on played area 22.

- **Atoms**: 2.8e-14 mol on the menu as built, and 3e-14 on the year's menu at each of the six steps at r = 0.05
  and r = 0.10. The passes change rows' hours and their inputs of goods without atoms only.
- **Books**: the recursion's books to 1.0e-13 in every decade of every run (read on the menu each year was
  solved on, as the solver piece made it).
- **Unmet goods**: none in any decade. **NaN prices**: none.
- **Rounds**: the tatonnement meets its cap of 150 rounds in some decades of every run, all off included (all
  off: 1900; all on: 1890, 1900, 1990 and 2040 of the generic endowment; from 2000 on in every decade of played
  area 22).
- **Threads**: the history run with every switch on gives the same `run.csv` at `RAYON_NUM_THREADS=1` and at
  the default, less its time column. `tests/mended.rs` holds a step's prices and its year's menu to the bit at one
  thread and four.
- **The balance**: with every switch off it falls short by at most 0.0036 (uranium and pegmatite ores no one
  demands, 2030 and 2050). With every switch on one decade falls short wholly of a good no one demands for
  itself: lithium carbonate in 1960 on the generic endowment, crushed pegmatite in 1890 on played area 22. With
  hand and tasks off, crushed pegmatite in 1990. A known fault, below.
- **The recursion at the steps**, all on, through era's entry: 15 rounds at 1750 and 1800, 21 at 1850, 38 at
  1900, and at 1950 and 2000 the method's 50 without settling, the same at r = 0.05 and r = 0.10.
- **Time**: `history -- run` on the generic endowment took 15.5 s of processor time with every switch off and
  45.8 s with every switch on (PowerShell's `TotalProcessorTime`, the machine shared).

## The list, beside its rulers and beside all off

Every ruler is a line of `data/rulers.toml` marked read, or a work of `data/works.toml`. Rulers are never
targets.

| line | all off | all on | ruler |
|---|---|---|---|
| the ten works, own material, median (long day to short) | 0.62 to 0.77 | 0.77 to 0.97 | 0.5 to 2 |
| the ten works, own material, outside 0.33 to 3 | 3 of 10 | 2 of 10 | none |
| the ten works, at the card's cheapest, median | 0.13 to 0.17 | 0.20 to 0.25 | 0.5 to 2 |
| the bridge, goods nearer history than all off (1750; 1900) | - | 1 of 1; 1 of 1 | 10 of 14 |
| iron and steel a head within three times history's | 0 of 4 points | 1 of 4 | (US 1900 to 2000, Britain 1852) |
| oil and gas's share of energy in 1870, generic; area 22 | 0.83; 0.29 | 0; 0 | under a tenth (not counted: fault 3) |
| iron and steel hulls, a tenth to six tenths | 1750 to 1860 | none by 2050; area 22 2030 to 2040 | ruler unchecked |
| coal's hours a tonne, 1750 / 1900 / 2000 (the chain) | 1.55 / 1.55 / 1.55 | 7.90 / 5.21 / 3.75 | 4.18 / 2.96 / 0.158 |
| energy a head, GJ, 1750 / 1900 | 3.49 / 4.90 | 3.37 / 5.29 | 35.3 / 151.7 |
| energy a head counted as history counts it, GJ, 1750 | 7.97 | 7.91 | 35.3 |

Notes on the lines:

- **The ten works** (`core_card`'s section, each work at its year through era's entry, at both ends of the
  sourced working day). Outside the wider band with every switch on: Saltwood (0.21 to 0.26) and Kilsby (0.23 to
  0.29), the two clay tunnels of quicksand. Blea Moor is read at the list's 150 m of cover; the list's figure is a
  floor, so its 1.02 to 1.21 is a ceiling. At the card's cheapest every viaduct is a trestle at a hundredth of a
  brick one (oak with every switch on, tool steel with every switch off), as timber's first reading found.
- **The bridge** (`core_bridge`, through era's entry): coal is the one good with a read ruler. Its hours a unit
  of 29 kg go from 0.045 to 0.228 in 1750 against history's 0.121, and from 0.045 to 0.141 in 1900 against
  0.086. Fourteen of the fifteen goods have no read ruler, so the route's "10 of 14" cannot be read yet.
- **Iron and steel a head**, generic endowment: with every switch on 8.3 kg in 1850 against Britain's 130 in
  1852, 9.4 in 1900 against 171, 25 in 1950 against 394, 63 in 2000 against 188 (within three times). The worst
  point is 1900, at 0.055 of history's.
- **Oil and gas in 1870**: with every switch off matter burns oil and gas for 0.83 of its energy on the
  generic endowment (0.29 on area 22). The reach takes both to nought, because matter's shallowest oil sits at
  1,000 m and its gas at 1,250 m, while history's first oil came from 20 to 170 m. Turning the reach off gives
  0.97 and 0.19. That is right for a wrong reason and is never counted as met (fault 3). By 1900, with every
  switch on, gas is 0.85 of the generic endowment's energy.
- **Hulls**: the ruler, twenty years or more from a tenth to six tenths, is unchecked, so the years are printed
  and not compared. With every switch on the generic endowment's ships stay wooden to 2050.
- **Coal**: the chain's hours (the price, rents in). The row's own hours print 1.55 in every decade of every run,
  because `rulers::measures` reads them on the menu as built and not on the year's menu (a known fault, below).
  In 2000 the chain is 24 times the ruler: no machine in the game's tasks tends the pit, so the hours stay a
  person's (matter-labour found 4.13 h a tonne).
- **Energy a head**: by source in 1750 with every switch on, coal 0.95, muscle 0.03, water 0.014, wood and peat
  0.006. Counted as history counts it (fault 4): matter's figure less muscle's work, plus food at its own unit,
  the megacalorie, and the horses' grain at matter's wheat's 3.4 Mcal a kilogram. Hay has no heat in the crate
  and is left out (165 kg a head in 1750). That doubles matter's figure, to 7.9 GJ, still a quarter of the
  ruler. What is missing: warmth's level (8 m2 a head on a stove, where an open fire would need 8 GJ or more),
  the open fire itself, and the wood no run burns in 1750.
- **Draught**: the horse gives all draught to 1850 (99 to 116 MJ a head a year, fed from 0.13 to 0.16 ha of
  farmland a head), and from 1860 the traction engine takes it (124 MJ against the horse's 0.17). Olmstead and
  Rhode's farm horses peaked in 1918, and a mature horse needed about 1.2 ha of cropland. Matter has no farm size
  and no lumpy machine, where a steam set wanted 2,000 to 3,000 acres a year (fault 5).

The same on played area 22 (`--land FILE --quick`): coal 7.91, 5.07 and 879 hours a tonne (the closed region's
rents run away after 2000, as they do with every switch off by 2050); iron and steel within three times at 1 of
4 points; energy a head 3.37 GJ in 1750 and 7.91 counted as history counts it.

At r = 0.12, the core's `hurdle`, every line moves by a few per cent at most: the ten works' own median 0.77,
coal 8.15 hours a tonne in 1750 and 5.65 in 1900, steel 5.35 kg a head in 1900.

## Each switch turned off, from all on

Seven runs on the generic endowment, each with one switch off and the rest on. Each cell is the run's value
over all on's (`mended-turn-offs.png` draws the grid).

| line | tasks | hand and tasks | plant | carting | back | reach | drilling |
|---|---|---|---|---|---|---|---|
| ten works, own, median | 1 | 0.77 | 1.03 | 1.00 | 1.00 | 1 | 1.00 |
| ten works, cheapest, median | 1 | 0.67 | 1.02 | 1.00 | 1.00 | 1 | 1.00 |
| bridge 1900, coal nearer | no | no | yes | yes | yes | yes | yes |
| iron and steel within 3x (1 of 4 all on) | 0 | 0 | 0 | 1 | 0 | 0 | 0 |
| oil and gas 1870 (0 all on) | 0 | 2e-13 | 0 | 0 | 0 | 0.97 | 0 |
| coal, chain, 1750 | 1 | 0.34 | 1.03 | 0.83 | 0.91 | 1 | 1.00 |
| coal, chain, 1900 | 1.31 | 70,335 | 1.01 | 1.00 | 1.01 | 1.07 | 1.01 |
| coal, chain, 2000 | 1.71 | 3.53 | 1.11 | 1.00 | 1.01 | 1.00 | 1.01 |
| energy a head 1900 | 1.00 | 0.93 | 0.99 | 1.00 | 0.99 | 1.03 | 1.02 |
| steel a head 1900 | 0.88 | 1.97 | 1.56 | 1.00 | 0.82 | 1.00 | 0.99 |
| the run's wall time (shared machine: two runs differ by up to a fifth) | 0.71 | 0.54 | 0.80 | 0.82 | 0.94 | 0.78 | 0.90 |

- **Hand** moves the most: it carries the ten works from 0.59 to 0.77 of the list, and coal from 2.7 to 7.9
  hours a tonne in 1750. Without it, coal's chain swings in 1780, 1850, 1960 and 1990 and reaches 367,000 hours a
  tonne in 1900, a fault of that run, not of the mends together.
- **Tasks** moves nothing before 1900 and brings coal's hours down after it (6.8 to 5.2 in 1900, 6.4 to 3.75 in
  2000): the machines take a person's time as history's did, if too little.
- **Plant** raises steel a head (8.6 kg without it in 1900, 5.5 with) and moves the ten works by 3 per cent.
- **Carting** adds a fifth to coal at the works in 1750 and nothing after 1800.
- **Back** moves coal in 1750 by a tenth and steel in 1900 by a fifth. It does move the history run: carting's
  build writes the journey back into the menu's carriage rows, not only the spatial programme.
- **Reach** alone decides oil and gas in 1870 (fault 3), and moves coal in 1900 by 7 per cent.
- **Drilling** moves little: the horse's share of draught in 1900 by 8 per cent, energy by 2.

The wider dedup key and work's place have no switch and are in every run, every switch off included. Their own
before and after are on their pages: the key took energy a head in 1750 from 18.0 GJ to 3.5 (an engine burning
coal at one per cent had stood where a wheel should), and draught put earth moved by hand on a horse's draught,
so the banks of 1750 and 1800 rose about 2.3 times.

## The extremes the game's railway builds

The ten works stand 29 to 37 m high and under at most 150 m of rock, where the list's straight lines (0.90
hand-months a metre of length for each metre of a viaduct's height; 20.9 a metre of tunnel and 0.0111 more for
each metre of cover) were drawn. The game's railway builds far past them (`docs/rules/rail-course.md`, "What
the bank measured"). A metre, hand-months of 208 hours, every switch on (`core_card`, its extremes):

| | 1850 | 1900 | 2000 | the list |
|---|---|---|---|---|
| viaduct 132.5 m (the Viaduc des Fades, 1909), cheapest / brick | 1.96 / 544 | 1.30 / 454 | 1.20 / 284 | 119 |
| viaduct 1,067 m, cheapest / brick | 186 / 8.8 million | 45 / 7.3 million | 41 / 4.6 million | 960 |
| viaduct 2,358 m, cheapest (no brick pier stands) | 1,808 | 431 | 397 | 2,122 |
| tunnel in granite under 2,150 m (the Simplon, 1905) | 9.9 | 0.74 | 0.26 | 44.8 |
| tunnel in granite under 2,843 m | 10.0 | 0.78 | 0.27 | 52.5 |
| tunnel in sandstone under 1,709 m or more | none | none | none | 39.9 to 52.5 |

Tunnels are read 60 m2 and 5 km long. The Gotthard base tunnel's 2,450 m prices as the Simplon's within 2 per
cent. History's tallest masonry piers, the Fades' (rail 132.5 m over the valley, 1901 to 1909), cost on the card
2.4 to 4.6 times the list in brick and a hundredth of it at the cheapest.

**For M1.** Switched on, M1 would price the tallest viaduct below the list at the card's cheapest (0.19 to 0.85
of it), and absurdly above it in brick, which stands no higher than 1,204 m. It would price the deepest tunnel
far below the list in granite (a fifth of it in 1850, a seventieth by 1900) and not at all in sandstone. So the
level of the ten works, where the card and the list agree within a quarter, says little about the extremes: the
card's shape rises faster than a straight line for brick and far slower for steel and granite. Two things follow.
The card's cheapest trestle (oak or tool steel at a hundredth of brick) must be mended before the card reads
true at any height. And a line placed where nothing should cross is the railway's search's fault, whatever the
price: a price cannot mend a route laid over a ridge a railway would go round.

## The proposal on defaults

On, by default in matter: `hand`, `tasks`, `plant`, `carting`, `back`, `reach`, `drilling`, at `r` 0.06.
`tending` stays off, as the game's own switch stands off (`docs/rules/tending.md`).

- The game reads none of matter yet, so a default here moves no island.
- With every switch on, the lines where history can be read move toward it: coal's hours (from 0.37 of history's
  in 1750 to 1.9 times; from 0.52 in 1900 to 1.76), the ten works in their own material (median 0.62 to 0.77),
  iron and steel within three times at one point more (2000). Three lines got farther from their rulers: iron and
  steel a head in 1900 (11.5 to 9.4 kg against 171; plant and back lower it), and energy a head in 1750 by 3 per
  cent (3.49 to 3.37 GJ against 35.3), and the iron hull, which the generic endowment no longer builds by 2050
  (its ruler is unchecked).
- Every check holds together: atoms, books, threads, no unmet good. The one new fault is one decade's balance
  (lithium carbonate in 1960), which turns up with hand and tasks off too.
- The run's processor time triples, to 46 s. A history run is a measurement, not a game's month, so it can
  carry that.
- The 1900-pace hours stay behind the switches: `--set p.era.hand=0` and the rest give the old run back to the
  digit, for comparison.

Reach is the one to argue over. It makes oil in 1870 right for a wrong reason, and turning it on hides the
shallow-oil gap in the deposits. This page still proposes it on: the depth each era could reach is true, and the fault is
the deposits', which their own piece mends. No default changes in `principles::Settings` until the managing
session says so.

## What rests on what

- **Rows nobody read.** Of matter's 1,136 sourced rows, 226 were read against a source (122 confirmed, 54
  corrected, 15 with the witness wrong, 35 not found) and 910 carry the unread mark (`matter-sources.md`). Of the
  five tables the open-data check covers, 79 per cent of the cells compared agree within 1 per cent and 91 within
  5 (`matter-open-data.md`). Every line above rests mostly on unread rows: the deposits (44 of 64 unread), the
  inventions (176 of 216) and the materials (46 of 71) carry the ten works, the bridge, iron and steel, and coal.
- **Numbers in code, not data.** No piece of this round read these against sources: the keyed rows' hours in
  `rules.rs` and the templates, building hours by family (`materials.rs`), carriage's and the engines' hours
  (`carriage.rs`, `energy.rs`), and the food rows' hours and yields (`living.rs`, the 3.4 Mcal a kilogram of
  wheat that the like-for-like energy line uses among them). The ten works rest on building hours by family and
  on the keyed earthworks; coal on the mine rows' hours (the hand pass reads them from data, the rest is code);
  the like-for-like energy on the food rows.
- **Sources shared by a ruler and a rate.** One: Galloway's *Annals of Coal Mining* (1898) gives the ruler
  `coal_hewing_walker_1765` (p. 283) and the hand pass's hewing rate in `data/handwork.toml` (pp. 468 and 178).
  The ruler is a floor for the row and set beside it only as such; it is listed, not mended.

## What remains, as pieces of their own

The six faults found on 14 December, each beside its number above:

1. **Plant's books on joint outputs** — done by the solver piece: the books are read on the year's menu and
   balance to 1e-13 with plant on.
2. **The two held source corrections** — done by the solver piece: lignite's hydrogen and the ironstone's
   siderite apply.
3. **Shallow oil.** Matter's shallowest oil sits at 1,000 m; history's first came from 20 to 170 m. A piece on
   the deposits' shallow oil, sources first.
   Done in `matter-deposits.md`: oil from 21 m and gas from 8 m, read from sources; the reach hides no fault now.
4. **Warmth.** Energy a head is a quarter of the ruler counted as history counts it. Warmth's level, the open fire
   against the stove, and firewood are a piece of their own.
5. **Farm size and lumpy machines.** The traction engine takes all draught from 1860. A piece on farm size and
   on machines that come in whole sets.
6. **`energy_by_source`'s names** — done here: a row of work or draught is counted as the source its maker lists
   it under, by its whole name, and `tests/mended.rs` holds every such row to a named source. Fuels and the top
   layer's stations are still named by a part of their name.

And found here:

- **The pit's tending machine.** Coal's hours in 2000 stay 24 times history's because no machine in the game's
  tasks tends the pit (matter-labour's finding). A content gap, for its own piece.
- **A decade's balance falls short wholly** of a good no one demands for itself (lithium carbonate in 1960 all on,
  crushed pegmatite in 1890 on area 22 and in 1990 with hand and tasks off): a row takes it and nothing makes it.
- **`rulers::measures` reads a row's own hours on the menu as built**, so with a pass on the row's line misses the
  year's passes; `examples/mended.rs` reads the chain instead.
- **The card's cheapest viaduct** is a trestle of oak or tool steel at a hundredth of brick.
- **The closed region's rents run away** after 2000 (coal at 879 hours a tonne on area 22 in 2000, 1e37 with
  every switch off by 2050), and the tatonnement meets its 150 rounds there.
- **A step's prices at 1950 and 2000** do not settle in 50 rounds with every switch on.
- **No iron hull** is built by 2050 on the generic endowment with every switch on.

## Two lines of record

The boundary between work bought as energy (lifting, pumping, grinding, by muscle or engines, by price) and
tasks taken by machines (the tasks rule) is the matter session's decision of 11 December 2026, which the
designer may overrule.

The idea that new processes bring tasks that machines reach only as each is learnt is not agreed, and nothing
was built for it.

The cost recursion with the choice of technique is Leontief's and Sraffa's.
