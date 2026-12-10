# isostate-matter

Matter grown from the elements up: the elements, minerals with their compositions, ores in deposits,
and chemistry written as rules that generate every row (a way of making things) from ore to pure
element, priced by a cost recursion and by a linear programme. A proof of concept beside the game;
the game does not use it. The design, and what it found, is in `docs/designs/matter.md`.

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
```

Examples of worlds: `--set g=4.9` (half gravity), `--world crates/isostate-matter/data/worlds/mithril.toml`
(an invented element), `--set abundance.Cu=0.1`.

`menu` also lists rows: `--rows CLASS` prints every row of a class, `--good NAME` every row that makes a
good (`--good copper`).

## The data

`data/elements.csv` (92 elements), `data/compounds.csv` (formation enthalpies and entropies),
`data/minerals.csv`, `data/deposits.toml`, `data/potentials.csv` (electrode potentials),
`data/history.csv` and `data/prices.csv` (history's dates and prices, rulers only). Each file's head
names its sources; every row carries its source code.
