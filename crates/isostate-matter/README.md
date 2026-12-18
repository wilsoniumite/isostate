# isostate-matter

What things are made of and how, from the elements up. It writes the game's goods. The game does not run it: the core reads what it wrote (`data/matter/`).

## What it holds

| Layer | Files |
|---|---|
| The elements, compounds and minerals, with their sources | `data/elements.csv`, `compounds.csv`, `minerals.csv`, `potentials.csv`; `src/elements.rs`, `minerals.rs`, `thermo.rs` |
| Ores in deposits, laid from the game's planet | `data/deposits.toml`, `crust.toml`; `src/deposits.rs`, `crust.rs`, `sites*.rs`, `haul.rs` |
| Chemistry as rules that write every row (a way of making a thing) | `src/chem.rs`, `rules.rs`, `generate.rs`, `menu.rs` |
| Materials, and templates that size rows from physics | `data/materials.toml`; `src/materials.rs`, `templates.rs`, `machines.rs`, `principles.rs` |
| Inventions and the ways that meet needs | `data/inventions.toml`; `src/inventions.rs`, `needs.rs` |
| Hours by class of task; plant; hauling; farms | `src/tasks.rs`, `plant.rs`, `hauling.rs`, `farms.rs`, `era.rs` |
| Two solvers that price a menu | `src/solve.rs` (the cost recursion: Leontief, Sraffa), `lp.rs` (the linear programme) |
| The compile: matter's rows written as the game's goods, sectors and methods | `src/compile.rs`, `src/compile/`; `data/hand.toml`, `diet.toml`, `opening.toml`, `trades/` |

Every row of a data file carries its source's code and a read mark (`~` unread; `confirmed`, `corrected`, `held`, `source-wrong`, `unchecked`). `data/SOURCES.md` lists the sources and their terms. The design is in [docs/designs/matter.md](../../docs/designs/matter.md).

## The game's goods

The game plays `data/matter/content.toml`, laid over `data/content.toml` by the core (`tree::content`). It holds 300 goods. They come from three places:

| Goods | Written by |
|---|---|
| The 30 goods of the old game, and the trades of `data/trades/` | `--example compile`, with flags for the trades, plant bills and fixed inputs. The command line used is not in the repository |
| The other goods | an export from matter's catalogue by scripts that are not in the repository, then edited by hand |
| The workshops' tasks (`data/matter/market_tasks.toml`) | `python tools/market_tasks.py` (and `--check`), through `--example market_tasks` |

No one command writes the whole of `data/matter/` again yet.

## Running it

Run from the repository's root.

```bash
cargo run --profile work -p isostate-matter --example compile -- --out DIR [--only methods|land] [--prices compiled|usual|today] [--trades FILE ...] [--opening game|FILE]
cargo run --profile work -p isostate-matter --example catalogue -- [--out DIR] [--year 1750] [--good nat:coke]
cargo run --profile work -p isostate-matter --example history -- all --out DIR    # matter's own run, 1750 to 2050, by decade
cargo run --profile work -p isostate-matter --example crust_planets -- --seeds 1-8 --out DIR
cargo run --profile work -p isostate-matter --example core_bridge -- --out DIR    # the old game's goods beside matter's chains
cargo run --profile work -p isostate-matter --example open_check -- --out DIR     # the tables against open data
cargo test --profile work -p isostate-matter
```

`catalogue` lists what the standard compile can make, decade by decade: goods, processes and flows as tables. `open_check` sets the tables beside the snapshots in `data/open/` (fetched by `tools/open_fetch.py`); a row that disagrees is a lead, not a verdict.

The examples take world settings: `--set name=value` (`g`, `air_density`, `oxygen`, `wind_m_s`, `ambient_c`, `land_km2`, `deposit_years`, `abundance.X`) and `--world FILE`. `data/worlds/` holds other worlds (mithril, and `others/`).

## Rules

- Pure. The same data gives the same bytes, whatever the number of threads.
- A number has a source, or says it was picked.
- Matter's own run (`history`) is a record. It is not read against history, and nothing is mended to move it. Its tests are set aside with `#[ignore]`; `-- --ignored` runs them.
