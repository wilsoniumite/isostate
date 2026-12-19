# isostate-core

The simulation, as a library and the `isostate-core` command. It plays one region of a planet from 1750 to 2050, Settled or at Landfall. Nothing here draws.

## A month

`sim::run_month` (`src/sim.rs`) calls `econ::step_month` (`src/econ.rs`), then the month's works.

| Step | Where |
|---|---|
| Books open; the month's issue of money is reckoned | `accounts.rs`, `money.rs` |
| Households budget and say what they want; house rent clears the room | `econ.rs`, `wants.rs`, `ground.rs` |
| The land's enterprises hire at the town wage and make what they make | `econ.rs`, `machines.rs`, `tasks.rs`, `mines.rs`, `joint.rs` |
| Firms reckon their costs where they stand | `econ.rs`, `firms.rs` |
| One wage per town clears its labour market | `econ.rs`, `hands.rs` |
| Every buyer's asks, line by line; what each market can give | `econ.rs`, `ledger.rs` |
| Firms make what their scarcest input allows | `econ.rs` |
| Money moves; stocks go out and come in | `econ.rs` |
| Trade between towns | `econ.rs`, `trade.rs`, `carting.rs` |
| Prices answer stocks and the month's sales | `econ.rs`, `prices.rs` |
| Dividends, the common fund, new money | `econ.rs`, `money.rs` |
| Railways, canals, roads, bridges, berths and highways being built go on, and open | `rail.rs`, `canals.rs`, `roads.rs`, `crossings.rs`, `ports.rs`, `highways.rs` |
| The firms whose month it is are reviewed | `by_month.rs` |
| The money check, then the observer's record | `sim::check_money`, `observer.rs` |

## A year

After December, `sim::end_year` runs `sim::yearly` and then closes the year.

| Step | Where |
|---|---|
| Births, deaths, moves; ideas found and spread | `people.rs`, `peopling.rs`, `tech.rs`, `abroad.rs` |
| Roads, traffic, bridges, berths, highways, canals' traffic | `roads.rs`, `traffic.rs`, `crossings.rs`, `ports.rs`, `highways.rs`, `canals.rs` |
| New towns founded | `peopling.rs`, `towns.rs` |
| The cost of moving goods worked out again; market areas | `haulage.rs`, `land.rs`, `transport.rs` |
| Productivity; how the land is used | `firms.rs`, `city.rs`, `land.rs` |
| The ground turns (firms were reviewed in their own months) | `works.rs`, `by_month.rs` |
| The harvest closes; next year's weather | `harvest.rs` |
| Railways and canals planned; notable closures | `rail.rs`, `canals.rs` |
| The year closes: books, tasks, machines, gauges, owners, pay, ages, the state's purse, who works, care | `accounts.rs`, `tasks.rs`, `machines.rs`, `gauges.rs`, `owners.rs`, `pay.rs`, `ages.rs`, `purse.rs`, `who_works.rs`, `care.rs` |
| Where the ways and squares lie | `courses.rs`, `rail_course.rs`, `squares.rs` |
| The observer's year, the chronicle, the yearly record | `observer.rs`, `chronicle.rs`, `record.rs` |

`sim::start` builds the world, plays ten unrecorded warm-up years and sets the 1750 baselines. `sim::run` plays the whole history.

## Where things live

| What | Where |
|---|---|
| State | `state::State`, one struct of arrays: per town, per cell, per firm. Free functions read and write it |
| Rules | `params::Params`. Each rule keeps its numbers in a struct in its own module, with a switch. `default_params` is the game. `test_params` is the small content the tests play. A page for each rule is in [docs/rules/](../../docs/rules/) |
| Content | `data/content.toml` (stage 0 and the tree's stages) with `data/matter/content.toml` laid over it: the 300 goods (`tree::content`). `data/tasks.toml`, `data/matter/tasks.toml` and `market_tasks.toml`: classes of task. `content.rs` turns names into indices |
| The land | `globeland.rs`: a planet made by `isostate-globe`, a region 240 km north to south and 168 east to west, on cells of 2 km. Planets are kept on disk (`globeland/planet.rs`) |
| Saves, edits, play | `save.rs`: a save is the seed, the rules and the edits, played again on loading. `edits.rs`; `live.rs`, what the viewer reads |

## Chance

Every draw comes from a stream of its own (`rng.rs`), made from the seed and the stream's number by SplitMix64 into a PCG64. A new stream disturbs no other.

| Stream | Draws for |
|---|---|
| 0 `world` | the old island maker (tests only) |
| 1 `names` | town names |
| 2 `firms` | where firms stand; review and entry |
| 3 `tech` | discovery |
| 4 `people` | founding towns when `people` is off |
| 5 `rail` | nothing: no longer made |
| 6 `misc` | nothing since 19 December 2026: no longer made |
| 7 `harvest` | the weather |
| 8 `people_stream` | `peopling` |
| 9 `canal_stream` | canals |
| 11 `land_stream` | the land |
| `idea_stream(seed, idea, year)` | one idea's search in one year |

No clock, thread or unordered map may reach a result, and maths goes through `isostate_globe::m`: the same game on every machine.

## Commands

```bash
cargo run -p isostate-core --release -- --help
cargo run -p isostate-core --release -- run --seed 7 --out runs/7 [--start landfall] [--end-year 1900] [--params FILE] [--edits FILE.json]
cargo run -p isostate-core --release -- report --seeds 1-8 --start both --end-year 1900
cargo run -p isostate-core --release -- planet-key --seed 7
```

- `run` writes `run.bin` (the viewer plays it back), `series_monthly.csv`, `events.json` and `params.json`.
- `report` plays many histories at once and prints a short table of each, with history's ranges beside (`data/history_ranges.toml`).
- `planet-key` prints the key of the code that makes planets and the file a planet is kept under, without making it ([docs/RELEASING.md](../../docs/RELEASING.md), "The carried planet").

## Tests

```bash
python crates/isostate-core/run_tests.py --profile work           # every test program at once
python crates/isostate-core/run_tests.py --profile work --quick   # the slowest left out
cargo test -p isostate-core --profile work --test all money::     # one file of tests/
cargo test -p isostate-core --profile work --test golden_game     # the checksum to 1775
```

`tests/all.rs` gathers nearly every file of `tests/` into one program. `golden_game` says whether two machines play the same game. `ISOSTATE_GOLDEN_WRITE="why"` takes its hashes again after a change to the rules. Tests that make planets keep them where `ISOSTATE_GLOBE_CACHE` says.
