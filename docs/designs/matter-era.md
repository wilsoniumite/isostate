# Matter's era: the hooks for the route's mends, and every row's kind of process

Written on 11 December 2026, for the first step of matter's route (`matter-route.md`, "The task margin"
and its list "Also mended in the crate"). The route mends matter at its causes before matter writes the
game's content: labour by hand and by era, plant as goods, carting and the journey back, depth and
drilling. Those mends all touch the same few places in matter's crate: the year's solve, the end of the
principles' build, a row's requirements and the capability. This page is the contract of one set of
hooks, written once and every one asleep, which the mends then fill side by side, each in a module of its
own. It also gives every row matter writes one kind of process, since the route keys the task margin to
kinds and not to the names of rows.

**Nothing moves.** With every switch off, and with each switch on alone while the modules are stubs, matter
prints what it printed before, to the digit: the menu, the principles' menu, the bridge to the game's
content, the history run on the generic endowment, the railway's card and the bench (each command below).

## The switches

Each is set on an example's command line by `--set p.era.NAME=V`, any V but 0 meaning on, and every one is
off by default. They live in `era::EraSettings`, held as `principles::Settings.era` (what the build reads)
and `history::Opts.era` (what the run reads); the two must agree, and `history::run_with` checks that they do
for what is written at build time.

| switch | what it turns on | its owner |
|---|---|---|
| `hand` | each row's hand hours by the five classes, and the hand pass of the year's menu | the hand pieces (hauling, tending, tasks) |
| `tasks` | machines take tasks by the game's copied tasks rule; it turns `hand` on too | labour |
| `plant` | plant as a product with a life, its interest as hours, and the carry of what is built | plant bills, plant |
| `carting` | mined goods carted from the pit to the works or to water; pipelines | carting |
| `back` | carriage paying for its journey back | carting |
| `reach` | the deepest a shaft, a pit and a well may go in each era | depth |
| `drilling` | wells drilled by the methods of their time | depth |
| `r` | the rate of interest on plant, 0.06 a year | read, never written again |

`r` is the core's `rail_hurdle` (crates/isostate-core/src/params.rs), passed in here and written nowhere
else in matter. Where matter's plant or machines are set beside the core's, the core's other rate, its
`hurdle` of 0.12, is reported beside it, never set as a default.

## The contract

**What every pass is given, `EraCtx`.** The year (or, at a step, the step's year and `at_step`), the
capability, the world's data (`Data`), the menu's principles (`Principles`, whose `info` says each row's
template, product and material), the switches, the decade before (`Before`: its prices by good, its rents
by site and its activities by row) and the carry's state. At a step there is no decade before: a first
pricing of the same step with every switch off stands for it, at the settings' rents, and a step has no
activities (`Before.x` is None). At a run's first decade the same year solved with every switch off stands
for the decade before, rents and activities included.

**The year's menu, `era::menu_at`.** A copy of the menu with each switched-on pass applied, always in this
order:

1. the hand pass, `tasks::hand_pass`, under `hand` (or `tasks`);
2. the tasks pass, `labour::tasks_pass`, under `tasks`;
3. the plant pass, `plant::year_pass`, under `plant`.

A pass changes rows' hours and inputs, and nothing else: it never adds a good or a row, so a row's index
holds from year to year and every side table keyed by row stays true. With no pass on, `menu_at` hands back
the menu itself, borrowed, and the run solves the menu it was given without copying it.

**Charges that are a price only enter as hours.** Interest above all: a charge that is no good made and
taken goes into a row's hours (its `labour` or its `plant`) in the year's menu, so that the cost recursion
(Leontief 1936; Sraffa 1960), the linear programme and the books all see one number.

**The build, `era::build`.** Called once, at the end of `principles::extend`, after the needs are written.
It writes the rows that exist only when a switch is on, each part only under its own switch, in this
order:

1. carting's (`carting::build`, under `carting` or `back`): leads, pipelines and the journey back;
2. drilling's (`drilling::build`, under `drilling`);
3. plant's (`plant::build`, under `plant`), last, so that it sees every row it may charge for.

Carting comes before drilling so that a well's variants, written as copies of the well's row, carry any
lead carting gave it. The inventions' goods are written after the build, by `inventions::extend`, so no row
of the build can name an invention. `worlds::setup_with(wf, land, &settings)`, beside `setup`, passes the
settings in, so that the switches reach the run; `setup` calls it with the defaults.

**The carry, `era::Carry`.** Threaded through the run by `history::run_with`, which stands beside `run`:
`run(m, top, o)` keeps its signature and stops with a message if a pass is on, since it has no world's data
to give the passes. Before each decade's solve the carry's `extra_demand` adds to the decade's own demand
(the new plant and the new machines that growth needs, by good), and after the solve `after_year` is told
what the decade did. It sums two parts, plant's (installed plant) and labour's (machines bought as
mechanisation grows), each called only under its own switch.

*What the carry can see, and when.* `extra_demand` sees the decade before only, through `Before` and what
`after_year` kept. A decade's own activities reach the carry in `after_year`, after that decade is solved,
so they can move the next decade's demand and never their own. New plant that a decade's growth needs is
therefore built in the decade after it: one decade late. This was chosen so that the carry never runs
inside the year's search for its rents, where it would fight them.

**A step's prices, `era::step_prices`.** Beside `principles::prices`, which stays as it is with every switch
off, since the bridge to the game's content calls it. The step's first pricing with every switch off stands
for the decade before; the step's year's menu is priced at it, then priced again at its own prices until no
price moves by more than a millionth of itself, at most 50 times. That is the fixed point a charge that
hangs on prices needs (interest at r on a bill's value). The millionth and the 50 are settings of the
method, not facts. With no pass on it is `principles::prices` itself.

**The reach.** `Req` gains `depth_m`, the depth a row works at (nought at the surface), and `dug`, how it
gets there: `Surface`, `Shaft` (underground mines), `Pit` (open pits, quarries, placers and bogs) or `Well`
(oil, gas and brine). A well must be told from a shaft, because the era sinks shafts and drills wells to
different depths, and the depth alone cannot tell them apart: `dug` is the least more that can. A pit is
named apart so that its own reach, if it gets one, needs one arm in `Capability::deepest`; until then it is
held to a shaft's. `mine_rows` writes the ore's depth and its method's `dug`. `Capability` gains
`deepest_m` and `deepest_well_m`, infinite in every literal, and `allows` reads them. Under `reach`,
`history::capability_with` (which the year's solve now calls) and `era::step_capability` (through
`principles::steps_with` and `step_with`) ask `reach::limit` for the era's reach. `history::capability`,
`principles::steps()` and `step()` are as they were. The linear programme's check of a year,
`history::check_lp`, stays on `capability`, since it checks a year with every switch off. The key that
drops a second row of the same goods ignores the depth, which is harmless: each band of depth is its own ore.

**The history example** reads `--set p.*` into the settings at the head of its `main`, builds Earth with
`setup_with`, and runs it with `run_with`. The other worlds are built with every switch off.

### The stubs, their signatures and their owners

Each module does nothing until its owner fills it. A piece that needs more extends its own module; a shared
edit stays one line and says why.

| module | owner | signature | what its owner fills in |
|---|---|---|---|
| `hauling` | haul | `haul_hours(m, d, pr) -> Vec<f64>` | each row's hand haul hours, a unit of its main good (zero here) |
| `tending` | tend | `read(cx, m) -> Vec<Tend>`, `Tend { tend, clerk, judge }` | each row's tend, clerk and judge hours, a unit of its main good |
| `tasks` | tend | `CLASSES`, `Split = [f64; 5]`, `split(cx, m) -> Vec<Split>`, `hand_pass(cx, &mut m)` | each row's hours by class, a unit of the row's activity; the hand pass |
| `plant_bills` | plant bills | `Bill { key, goods, build_hours, life_years, least, estimated }`, `bills()`, `bill_for(m, d, pr, r) -> Option<Bill>` | a bill by kind; everything in it for each unit of the row's own good made a year |
| `plant` | plant | `build(c)`, `year_pass(cx, &mut m)`, `Carry { extra_demand, after_year }` | plant's product and rows (template `plant`), its pass, its part of the carry |
| `carting` | carting | `build(c)` | carting and pipelines (class `carriage`) and the journey back |
| `reach` | depth | `limit(&mut cap, year, &era)` | the deepest reach by year and method (infinite here) |
| `drilling` | depth | `build(c)` | a metre of well by each method (template `drilling`) |
| `labour` | labour | `tasks_pass(cx, &mut m)`, `Carry { extra_demand, after_year }` | the tasks pass, after the hand pass and before plant's; its part of the carry |

Units, which are easy to get wrong: a row is scaled when it is added to the menu, so that the larger of its
inputs' and outputs' mass is one kilogram (or, for an energy row, one megajoule out). `haul_hours` and
`tending::read` give hours for one unit of the row's main good; `tasks::split` gives them for one unit of the
row's activity, `Row.labour`'s unit: hours a unit of the good times the row's output of it,
`Row::out_of(row.main)`. A bill gives goods for each unit of the row's own good made a year, so that the
plant pass converts nothing.

## Kinds of process

`src/kinds.rs` reads `data/kinds.toml` (the crate's own) and gives every row of the three stages exactly one
kind: 51 kinds over the 21,768 rows of Earth's menu, and the same on a world with mithril (21,835 rows);
53 since matter-machines added two templates, `machinery` and `machine`, which have a kind each at the
file's end (neighbour engine and machine works, flagged schedule). The
rows' classes are the names nature's rules and the templates write, about eighty distinct ones; a kind
gathers those that are one unit operation, and refines a class that holds different work:

- mine rows by their deposit's method (`data/deposits.toml`), since an open pit, a placer, a deep mine, a
  well and the sea are worked so differently;
- dressing rows by their method (the head of the row's name): picking by hand, gravity and washing,
  magnets and froth, and a well's fluids parted;
- material rows by what they make: a material's key where one kind names it (iron, carbon steel, wire,
  any key ending in `*` being a prefix), otherwise its family (ceramics, binders, polymers and so on), so
  that a metal no kind names falls to "special steels and alloys";
- the class `furnace`, which nature's rules use for burning fuel and the templates for laying a furnace's
  lining, by the layer that wrote the row.

Each kind names its nearest kind or land sector of the game's own table of tasks (`data/tasks.toml`), and
is flagged:

- **schedule**: machines will take its hours through the copied tasks rule;
- **keyed**: its rows already come in hand and machine variants (the sickle and the reaper, the hand loom
  and the power loom, the pit-saw and the mill-saw, earth by hand and by steam, the carriage of each mode,
  the steel routes of each age, the engines, work itself, and drilling by each method), and price chooses
  between them; the rule leaves them alone.

The flag speaks only for the hours that a person's time sets (handling, hewing, tending, clerking,
judging). Work that physics sets by energy (lifting, pumping, crushing to a size, grinding, rolling) stays
a work input, bought from muscle or engines by price, whatever the kind's flag, so nothing is counted both
ways. This boundary was decided on 11 December for this round, not by the designer, who may overrule it.

A kind is fixed for its process, whatever the year. A kind carries no number: its name, its classes, its
refinements, its neighbour and its flag. Names once written are kept: later pieces add kinds, never rename
them. Two fields are declared for the tending piece to fill, `presence` (a share from 0 to 1) and `fallback`
(a split from class name to share), and the reader passes over any field it does not know, at the file's
head and in each kind. The bench's own rows (its trade abroad and its haul) are not the menu's and have no
kind. Three classes that exist only when a switch of the build is on have their kinds already: `plant` (the
building of a works, schedule), `carriage` (carting's leads and pipelines take carriage's own kind, keyed)
and `drilling` (a metre of well, keyed, its methods being its variants). A well's variants stay mine rows
and take their kind by their method.

**What the kinds show.** `cargo run --profile work -p isostate-matter --example kinds` (the generic
endowment, every switch off; the hours are today's, labour and plant):

- of the 21,768 rows, 21,091 (96.9 per cent) are schedule and 677 (3.1 per cent) keyed;
- of the history run's hours, 58.7 per cent are schedule and 41.3 per cent keyed at 1750, and 88.7 and 11.3
  per cent at 1900. Keyed hours are large in 1750 because crops (27.8 per cent of the hours) and cloth (9.6)
  are keyed, and they fall as the services (34.3 per cent in 1750, 57.1 in 1900: travel, messages, news,
  laundry) and food grow.

The rows are many where the templates sweep a configuration (8,059 buildings, 5,938 structural members) and
few where the hours are (seven rows of food carry 13 to 16 per cent of the run's hours).

| kind | classes | refined by | neighbour in the game | flag | rows | hours 1750, % | hours 1900, % |
|---|---|---|---|---|---|---|---|
| work | work, water, wind |  | power stations | keyed | 26 | 0.00 | 0.56 |
| engines | engine |  | power stations | keyed | 223 | 0.28 | 0.32 |
| firing | furnace | written by the rules | furnaces, forges and rolling mills | schedule | 703 | 3.45 | 0.99 |
| charcoal and coke | charcoal, coke, fuel |  | hand trades | schedule | 4 | 0.00 | 0.01 |
| forestry | forest |  | forestry | keyed | 7 | 0.03 | 0.20 |
| crops | crop |  | farm | keyed | 78 | 27.75 | 8.99 |
| land and the wild | farm, free |  | farm | schedule | 13 | 0.85 | 1.41 |
| husbandry | "animal" and "animal, split" |  | pasture | schedule | 11 | 3.84 | 6.58 |
| open pits and quarries | mine | method: open_pit, quarry | quarry | schedule | 147 | 0.11 | 0.02 |
| placers and bogs | mine | method: placer, bog | claypit | schedule | 12 | 0.00 | 0.00 |
| underground mines | mine | method: underground | coalmine | schedule | 204 | 0.19 | 0.06 |
| wells and brines | mine | method: well, brine | oil from coal | schedule | 30 | 0.02 | 0.16 |
| sea water | mine | method: sea | quarry | schedule | 3 | 0.00 | 0.02 |
| crushing | crush |  | ironmine | schedule | 363 | 0.42 | 0.10 |
| picking | concentrate | method: hand-sorting, hand-pick coal | coalmine | schedule | 250 | 0.21 | 0.33 |
| gravity and washing | concentrate | method: gravity separation, wash coal | ironmine | schedule | 312 | 0.25 | 0.04 |
| magnets and flotation | concentrate | method: magnetic separation, high-intensity magnetic separation, froth flotation | ironmine | schedule | 447 | 0.00 | 0.01 |
| oil and gas works | concentrate, refinery | method: gas plant, gas plant with helium, separate oil from water | oil from coal | schedule | 29 | 0.00 | 0.05 |
| roasting and smelting | roast, calcine, smelt, reduce, matte |  | furnaces, forges and rolling mills | schedule | 607 | 0.02 | 0.03 |
| refining by fire and distilling | fire refine, cupel, parkes, distil |  | furnaces, forges and rolling mills | schedule | 466 | 0.00 | 0.00 |
| leaching and amalgamation | leach, alkali, bayer, cyanide, amalgamate, cement, parting |  | mills and factories | schedule | 527 | 0.00 | 0.00 |
| electrolysis | electrolysis, electrorefine, electrowin |  | electrical works | schedule | 252 | 0.00 | 0.00 |
| reactive metals | metallothermic, chlorinate, halide, hydrogen |  | nitrogen works | schedule | 684 | 0.00 | 0.01 |
| heavy chemicals | sulfuric acid, soda, chlor-alkali, ammonia, halogens, air separation, chemistry, fertiliser, explosive |  | nitrogen works | schedule | 35 | 0.01 | 0.05 |
| salt works | salts, evaporate, purify |  | mills and factories | schedule | 92 | 0.00 | 0.07 |
| ironworks | material | makes: cast_iron, wrought_iron | furnaces, forges and rolling mills | schedule | 34 | 0.01 | 0.02 |
| steelmaking | material | makes: steel_010, steel_025, steel_045, steel_080, steel_120 | furnaces, forges and rolling mills | keyed | 30 | 0.00 | 0.02 |
| special steels and alloys | material | makes: any other metal | furnaces, forges and rolling mills | schedule | 10 | 0.00 | 0.00 |
| wire drawing | material | makes: wire_* | furnaces, forges and rolling mills | schedule | 23 | 0.00 | 0.00 |
| ceramics and glass | material | makes: ceramic, glass, refractory | mills and factories | schedule | 12 | 0.00 | 0.00 |
| lime and cement | material | makes: binder | mills and factories | schedule | 4 | 0.00 | 0.01 |
| masonry and concrete | material | makes: masonry, concrete | builders | schedule | 6 | 0.00 | 0.02 |
| polymers | material | makes: rubber, plastic | nitrogen works | schedule | 6 | 0.00 | 0.00 |
| electrical materials | material | makes: semiconductor, magnet | electrical works | schedule | 7 | 0.00 | 0.00 |
| tanning and paper | material | makes: leather, paper | mills and factories | schedule | 5 | 0.15 | 0.64 |
| furnace linings | furnace | written by the templates | builders | schedule | 21 | 0.00 | 0.00 |
| structures | column, pier, beam, arch, tie, cable, tower, anchorage, bridge, viaduct |  | builders | schedule | 5938 | 0.01 | 0.01 |
| buildings | building |  | builders | schedule | 8059 | 0.31 | 0.85 |
| earthworks and tunnels | earthworks, embankment, cutting, tunnel |  | builders | keyed | 172 | 0.00 | 0.00 |
| ways and waterways | track, road, canal, lock |  | builders | schedule | 258 | 0.03 | 0.76 |
| carriage | carriage |  | carting | keyed | 100 | 3.65 | 0.76 |
| vessels and hulls | boiler, vessel, pipe, ship, aircraft |  | engine and machine works | schedule | 374 | 0.00 | 0.05 |
| lines | line |  | electrical works | schedule | 624 | 0.00 | 0.00 |
| tools and dies | tool, die |  | hand trades | schedule | 77 | 0.10 | 0.23 |
| food | food |  | mills and factories | schedule | 7 | 13.28 | 15.67 |
| cloth | cloth |  | mills and factories | keyed | 41 | 9.56 | 0.48 |
| household | needs, warmth, light |  | shops and trades | schedule | 220 | 1.18 | 2.51 |
| inventions | invention |  | engine and machine works | schedule | 140 | 0.01 | 0.90 |
| services | way |  | shops and trades | schedule | 75 | 34.27 | 57.05 |
| plant | plant |  | builders | schedule | 0 | 0.00 | 0.00 |
| drilling | drilling |  | coalmine | keyed | 0 | 0.00 | 0.00 |

Some neighbours are a judgement where no game kind is near: the sea's salts and the open pits by the
quarry, wells by the works that make oil from coal (minding a pump more than breaking rock), and the
household and the services by shops and trades, the one kind of the game with presence in it.

## Three small faults found and mended, and one left

**A cost that is not a number was a free good.** Rust's `f64::max(NaN, 0.0)` is 0.0, so a row whose cost came
out NaN priced its good at nought, in the cost recursion, in the logit's shares among a good's makers, and
in the recursion's books. Each now passes over such a row; a negative cost is held at nought as before. The
test `a_nan_cost_is_no_price_never_a_free_good` in `tests/era.rs` feeds rows with NaN hours: without the
guard their good is priced at nought, with it the good has no price, and a good with a sound row is priced
by that row alone. Earth's menu has no row whose hours are NaN, so the guard found no free good there and
moved nothing. Wave 1 divides by lives, least sizes and leads, which is where a NaN could first appear.

**Two comments** said that nothing reads a key's year. The run has read it since stage 3: `history::capability`
knows each key from its year on. They say so now.

**The key that drops a row the menu already has** reads the row's class, inputs, outputs, keys and heat, and
nothing else. Counted with a print that was not kept, while building the three stages' menu on Earth and on
the world with mithril, it drops four rows on each, and all four have hours that differ from the row it keeps:

| class | row kept | its labour and plant, hours | row dropped | its labour and plant, hours |
|---|---|---|---|---|
| work | a man's work | 3.70 and 0, a MJ | a horse's work | 0.111 and 0.02, a MJ, and farmland |
| work | a man's work | 3.70 and 0, a MJ | a water wheel | 0.0005 and 0.002, a MJ, and falling water |
| work | a man's work | 3.70 and 0, a MJ | a windmill | 0.0005 and 0.003, a MJ, and wind |
| way | on foot | 0.2 and 0, a passenger-km | on horseback | 0.1 and 0, a passenger-km, and farmland |

So nature's horse, its water wheel and its windmill, and the way on horseback, have never been in the menu:
they differ from the first row only in their hours and their sites. (The templates' wheels and windmills,
which are of other classes, are there.) The key was not changed. Widened to read the sites, the hours, the
engine and the depth, it lets the four in and drops nothing else, but it moves almost everything matter
prints: the history run's energy a head in 1750 falls from 18.0 to 3.5 gigajoules, with water a twenty-fifth
of it, food from 92.4 to 87.2 hours a head, and the bridge's 1750 grain from 269.3 to 258.1 hours a tonne.
That is a fault of matter's own, left for a piece that may move matter's numbers.

## Commands

All in the work profile, matter's crate alone:

- the tests: `cargo test --profile work -p isostate-matter` (25 tests; `tests/era.rs` holds six: the year's
  menu with every switch off is the menu itself and a step's prices are `principles::prices` to the bit; each
  switch alone with the stubs moves nothing; the switches parse and `tasks` turns `hand` on; every row of the
  three stages, on Earth and with mithril, has exactly one kind; every kind is well formed and its neighbour
  is a kind or sector of `data/tasks.toml`, read when the test runs; a NaN cost is no price);
- the kinds and their picture: `cargo run --profile work -p isostate-matter --example kinds -- --out DIR`;
- the outputs held to the digit: `--example menu`, `--example principles -- menu`, `--example core_bridge`,
  `--example history -- run` (the generic endowment), `--example core_card`, and
  `MATTER_BENCH_NO_NEEDS=1 ... --example bench -- size s2 --rounds 300`, each compared with the times and the
  memory they print left out;
- a switch on: `cargo run --profile work -p isostate-matter --example history -- run --set p.era.hand=1`.
