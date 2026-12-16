# isostate-matter

Matter grown from the elements up: the elements, minerals with their compositions, ores in deposits,
and chemistry written as rules that generate every row (a way of making things) from ore to pure
element, priced by a cost recursion and by a linear programme. A proof of concept beside the game;
the game does not use it. The design, and what it found, is in `docs/designs/matter.md`.

Since 15 December 2026 matter writes and the game computes (`docs/designs/matter-route.md`, "When"):
matter's content (its dated ways, hours by class, yields, deposits and plant bills) is compiled into a world
the game's engine plays, and matter's own history run is no longer read against history. Its examples that
measure that run are kept and still run; the tests that pin it are set aside (below, "Matter's own dynamics").

## Running it

Every example takes world settings by name, `--set name=value` (as many as you like), and a world file
with `--world FILE`. Settings: `g` (gravity, m/s², 9.81), `air_density` (kg/m³, 1.225), `oxygen`
(the air's share of O2, 0.2095), `wind_m_s`, `ambient_c`, `land_km2`, `deposit_years`, and
`abundance.X` (a factor on element X's crustal abundance, so on its deposits' endowment).

```
cargo run --profile work -p isostate-matter --example menu      # the menu both ways: size, classes, time, memory
cargo run --profile work -p isostate-matter --example ages -- --out DIR   # the metal ages, tables and four pictures (DIR: else the temporary folder)
cargo run --profile work -p isostate-matter --example solve     # the two solvers side by side (--single, --no-caps, --all)
cargo run --profile work -p isostate-matter --example edges     # growth, rows never chosen, gravity's sweep
cargo test --profile work -p isostate-matter                    # atoms, books, agreement, determinism, counts
cargo test --profile work -p isostate-matter -- --ignored       # only the tests set aside on 15 December 2026
```

Examples of worlds: `--set g=4.9` (half gravity), `--world crates/isostate-matter/data/worlds/mithril.toml`
(an invented element), `--set abundance.Cu=0.1`.

`menu` also lists rows: `--rows CLASS` prints every row of a class, `--good NAME` every row that makes a
good (`--good copper`).

## The data

`data/elements.csv` (92 elements), `data/compounds.csv` (formation enthalpies and entropies),
`data/minerals.csv`, `data/deposits.toml`, `data/potentials.csv` (electrode potentials),
`data/history.csv` and `data/prices.csv` (history's dates and prices, rulers only), and
`data/inventions.toml` (inventions and the ways they open). Each file's head names its sources; every
row carries its source code. Every row of these and of `data/materials.toml` also carries a read mark:
`~` if no source has been opened for it yet, else what reading it against an open source found
(`confirmed`, `corrected`, `held`, `source-wrong` or `unchecked`, with the witnesses' codes). Each
head counts its marks, and a test holds the counts to the rows. `data/SOURCES.md` lists the witnesses
and their terms; `docs/designs/matter-sources.md` gives what the reading found.

## Stage 2: principles

Materials with properties and the rows that make them (`data/materials.toml`, `src/materials.rs`),
what grows on land (`src/living.rs`), and templates that write a row for every material and
configuration that qualifies, their quantities from physics (`src/templates.rs`, `src/machines.rs`,
`src/carriage.rs`, `src/needs.rs`), laid on stage 1's menu by `principles::build`. The design page is
`docs/designs/matter-principles.md`.

```
cargo run --profile work -p isostate-matter --example principles -- all --out DIR   # menu, steps, viaduct, gravity, storeys, substitution, mithril, checks
cargo test --profile work -p isostate-matter --test principles                      # atoms, templates, determinism, walls, storeys, books
```

Its own settings take `--set p.NAME=VALUE` (`town_rent_h_m2`, `farm_rent_h_ha`, `deck_t_m`,
`design_wind_m_s`, `storey_m`, `floor_live_kpa`, `traffic_mt`, `traffic_years`). Mithril's two worlds
with the material: `--world crates/isostate-matter/data/worlds/mithril-scarce.toml` and
`mithril-plentiful.toml`.

## Stage 2s: the crust from the planet

The deposits laid from the game's planet (its rock, history and climate), the played area's sites,
haulage priced from each course's length and climb, and one programme of where every works stands
(`docs/designs/matter-crust.md`; `src/crust.rs`, `src/sites*.rs`, `src/haul.rs`, `data/crust.toml`).

```
cargo run --profile work -p isostate-matter --example crust_planets -- --seeds 1-8 --out DIR --lands LANDS
        # make planets, lay their crust, draw it, keep each played area (LANDS); --gate for the gate's eight
cargo run --profile work -p isostate-matter --example crust_planets -- --seeds 1-8 --calibrate-from DIR/crust-planets.csv --calibrate crates/isostate-matter/data/crust.toml
        # calibrate each type's constant on planets 1 to 8
cargo run --profile work -p isostate-matter --example crust_sites -- --lands LANDS --sites 60 --out DIR
        # sites, haulage and the spatial programme on the gate's eight areas; --set g=4.905, --no-climb,
        # --modes pack,cart, --cap "+ Kroll", --basket Fe=150,Cu=3, --maps-only
cargo run --profile work -p isostate-matter --example crust_lp  # the sparse simplex against the dense one
```

## Stage 3: inventions, the run from 1750 to 2050, other worlds and the edges

The top layer written by hand: 140 inventions (`data/inventions.toml`, each a row of components,
materials and know-how, dated by history and by `data/abroad.toml` where the game has the idea) and 76
ways that meet the services (travel, journeys, messages, reckoning, news, pictures, laundry) and make
electricity. The run solves each decade by the recursion of costs (Leontief, Sraffa), a logit over the
rows that make each good, and rents found by tatonnement (`src/inventions.rs`, `src/history.rs`,
`src/worlds.rs`, `data/worlds/others/`). The design page is `docs/designs/matter-inventions.md`.

```
cargo run --profile work -p isostate-matter --example history -- all --out DIR
        # inventions, the run, the programme as check, every world, the game's content;
        # --land LAND for one played area of stage 2s, --abroad 100 for a backstop on rents, --theta X
cargo run --profile work -p isostate-matter --example edges3 -- all --out DIR --draws 16
        # (a) menu, (b) walls, (c) knife, (d) mc, (e) joint, (f) cascade
cargo test --profile work -p isostate-matter --test history
```

## Stage 4: computation, the bridge and the core

Menus of eight sizes timed (generation, the recursion, the programme cold and warm from last year's
basis, an iterative market like the game's); the game's sixteen goods set beside matter's chains at
1750 and 1900; the ways' card measured as a table a step (`docs/designs/matter-core.md`;
`src/bench.rs`, `src/bench_market.rs`, `sites_lp::solve_warm`).

```
cargo run --profile work -p isostate-matter --example bench -- size s2 --rounds 300 --csv FILE
        # one size: s1-4types, s1-16types, s1-all, s1-all-x4, s2, s2-x2, s2-x5, s2-x10; --single,
        # --theta 0.3, --no-credit, --keep-walls; MATTER_BENCH_NO_NEEDS=1, MATTER_BENCH_JITTER=0.5
cargo run --profile work -p isostate-matter --example bench -- curves --csv FILE --out DIR
cargo run --profile work -p isostate-matter --example core_bridge -- --out DIR
cargo run --profile work -p isostate-matter --example core_card -- --out DIR   # --set g=4.905
```

## The route's examples: the era's switches, the mends and the list

Matter's route (`docs/designs/matter-route.md`) mends matter where labour lives, each mend behind a switch of
the era born off: `--set p.era.NAME=1` turns one on for every example below that reads the year's menu, and
`--set p.era.r=X` sets the rate on plant (0.06). The switches are `hand`, `tasks` (which turns hand on),
`plant`, `carting`, `back`, `reach`, `drilling`, `tending`, `farms` and `coalprep` (`docs/designs/matter-era.md`,
`docs/designs/matter-farm-size.md`, `docs/designs/matter-coal-prep.md`). `FILE` for
`--land` is a `land-N.bin` that `crust_planets --lands DIR` keeps; without it the region is the generic
endowment over 40,000 km2.

```
cargo run --profile work -p isostate-matter --example mended -- [--land FILE] [--out DIR] [--quick]
        # every switch on beside every switch off and history's rulers; each switch turned off in turn
cargo run --profile work -p isostate-matter --example rulers -- [--set p.era.NAME=1 ...] [--land FILE] [--out DIR]
cargo run --profile work -p isostate-matter --example labour -- [--set p.era.r=0.12] [--set p.era.tending=1]
cargo run --profile work -p isostate-matter --example machines -- [--dump] [--out DIR]
cargo run --profile work -p isostate-matter --example tasks -- [--out DIR]
cargo run --profile work -p isostate-matter --example tasks_rule -- [--out DIR]
cargo run --profile work -p isostate-matter --example hauling -- [--set p.NAME=V ...] [--out DIR]
cargo run --profile work -p isostate-matter --example kinds -- [--out DIR] [--no-run]
cargo run --profile work -p isostate-matter --example plant -- [--out DIR] [--bills test] [--quick]
cargo run --profile work -p isostate-matter --example plant_bills -- [--set p.NAME=V ...] [--out DIR]
cargo run --profile work -p isostate-matter --example carting -- [--out DIR] [--land FILE] [--runs off,carting,back,both]
cargo run --profile work -p isostate-matter --example depth -- [--set p.era.reach=1] [--set p.era.drilling=1]
cargo run --profile work -p isostate-matter --example cover -- [--out DIR] [--dump FILE]
cargo run --profile work -p isostate-matter --example dedup -- [--out DIR]
cargo run --profile work -p isostate-matter --example draught -- [--out DIR]
cargo run --profile work -p isostate-matter --example warmth -- [--world NAME] [--land FILE] [--set p.era.NAME=V ...] [--out DIR] [--woods]
cargo run --profile work -p isostate-matter --example warmth_air -- [--world NAME] [--land FILE] [--set p.era.NAME=V ...] [--out DIR]
        # warmth off, walls alone, walls and the air (p.era.warmth_air): energy a head 1750-1950 against Warde's
cargo run --profile work -p isostate-matter --example farms -- [--land FILE] [--set p.era.NAME=1 ...] [--out DIR]
cargo run --profile work -p isostate-matter --example compile -- --out data/worlds/matter [--only methods|land] [--prices compiled|today] [--gap]
        # today's goods, sectors and methods as matter writes them, a world of the core's (docs/worlds/matter.md),
        # from data/hand.toml (and data/diet.toml, the staple food grain is costed as); run from the repository's root
        # p.era.farms off and on: tillage by the size of holding, the horse against the steam set
cargo run --profile work -p isostate-matter --example open_check -- [--out DIR] [--shots DIR]
cargo run --profile work -p isostate-matter --example core_bridge -- [--set p.era.NAME=1 ...] [--out DIR]
cargo run --profile work -p isostate-matter --example coal_price -- [--on tasks,plant,...|all|none] [--land FILE] [--rows] [--out DIR]
        # coal's hours at the pit and at the furnace by decade, and their parts; python crates/isostate-matter/tools/coal_ablation.py DIR
        # makes the ablation's tables from the runs' coal-*.csv (docs/designs/matter-coal-price.md); --on all,coalprep for the
        # eight with coal's own preparation, and python crates/isostate-matter/tools/coal_prep.py BEFORE AFTER [--svg FILE]
        # for its tables and picture (docs/designs/matter-coal-prep.md)
cargo run --profile work -p isostate-matter --example core_card -- [--set p.era.NAME=1 ...] [--out DIR]
```

`history -- run`, `core_bridge` and `core_card`'s ten works and extremes take the era's switches too;
`tests/mended.rs` held every switch on at a step to its atoms, its books and its threads; it is set aside since
15 December 2026 (below, "Matter's own dynamics").

## Matter's own dynamics: kept, no longer read against history

Until 15 December 2026 these examples measured matter's own history run (the linear programme each decade from
1750 to 2050, its rents found by tatonnement) against history's rulers: energy a head and its mix, coal's price,
iron and steel a head, discovery, hours a head by class. The game's engine now answers each of those its own
way, from matter's compiled content, so their numbers are no longer read against history and nothing is mended
to move them. They are kept, and they still build and run, as the record of what matter's own run did and as
tools for a content mend that wants to see what it moved:

- `mended`: every switch of the era on against every switch off and the rulers, and each switch turned off in turn;
- `rulers`: matter beside every read ruler of history, region by region;
- `energy_count`: energy as history counts it, decade by decade;
- `burner`: oil's and gas's shares of energy from 1850, and the price of a gigajoule of each fuel;
- `coal_price`: coal's hours at the pit and at the furnace by decade, and their parts;
- `warmth` and `warmth_air`: energy a head with warmth off and on, and with the air;
- `farms`: tillage by size of holding, the horse against the steam set, in the run;
- `labour`: the run three ways, every switch off, the hand pass, and machines taking tasks;
- `tasks_rule`: the first share of each of the game's uses of machines by matter's copy of the tasks rule;
- `carting`: what carting and the journey back do to the raw goods' hours and to the run;
- `depth`: the reach and the deepest band in use by decade;
- `history`: the run from 1750 to 2050 itself.

The tests that pin that run are set aside with one reason (`#[ignore]`), so that the gate's time is not spent on
them and a content mend that moves the run does not have to take them again; `-- --ignored` runs them:

- `tests/history.rs`: `a_decade_solves_with_its_books_balanced` (the run's 1850 and 1950 settled and met);
- `tests/rulers.rs`: `the_measures_equal_the_history_examples_on_one_decade`;
- `tests/energy_count.rs`: all three, since energy counted as history counts it measured only the run;
- `tests/mended.rs`: all four, since every switch on together was matter-mended's run, now a record; each switch
  is still checked alone in its own file;
- `tests/depth.rs`: `every_ore_mined_in_every_decade_comes_from_within_the_reach_and_a_decade_solves` (the whole
  run with the reach and drilling on);
- `tests/lp.rs`: `every_decade_s_programme_is_optimal` and `with_plant_on_the_books_balance_on_the_year_s_menu`
  (the run's programmes, decade by decade), and `the_three_1900_programmes_both_simplexes_failed_on_solve`
  (steel, a viaduct and electricity on history's whole menu of 1900: the compile solves no programme of
  matter's, and this one test took 18 minutes of a busy machine's time). The solver's checks on
  small programmes stay on.

The tests of content stay on: atoms, books on a step's menu, threads, the sources' marks, the bills, the dated
ways (`tests/fuels_1860.rs`), the hand pass the compile reads (`tests/tasks.rs`, `tests/hauling.rs`), and each
switch's own checks.
