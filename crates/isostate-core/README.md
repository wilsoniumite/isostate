# isostate-core

The simulation of Isolated State, in Rust: a library that the game links to,
and the `isostate-core` command. It plays one island from 1750 to 2050, from
one of two starts (the settled island or landfall), under the game's rules,
each behind a switch of its own. Until 3 December 2026 the port's rules, the
model as it first stood, were kept beside them; with every switch off
(`params::every_rule_off`) the island is that model but for the order of its
sums. There is no Bevy here and nothing that draws.

## Running it

Always name the crate, since the workspace also holds the viewer and the
generators:

```bash
cargo build -p isostate-core --release
cargo run -p isostate-core --release -- --help
cargo run -p isostate-core --release -- run --seed 7 --out runs/seed7                             # to 1900, no families
cargo run -p isostate-core --release -- run --seed 7 --rules game --families 6 --end-year 2050 --out runs/game7  # what a game is played under, the whole run
cargo run -p isostate-core --release -- sweep --seeds 1-8 --rules game --families 6 --out runs/sweep-game
python crates/isostate-core/run_tests.py   # the tests, every test program at once, in about four minutes
cargo test -p isostate-core --test all money::   # one file of tests, a module of tests/all.rs
```

`run` and `sweep` stop at 1900 unless told `--end-year 2050`. A run of island 7
to 1900 takes 20 to 25 seconds on a quiet machine and writes `run.bin`,
`series_monthly.csv`, `events.json` and `params.json`. A sweep runs many
islands at once and boils each down to its stylised facts. Both are described,
with what they print, in the README at the top of the repository ("Other things
to run") and in [docs/rules/README.md](../../docs/rules/README.md).

The examples are small programs that use the library: `bots` plays the
player's family by four scripted strategies, `live` runs a game through the
live API and says how much the families own, `accounts` prints the books of
account over eight islands, `timing` times a run by its parts, and the rest are
censuses and probes kept from the work they were written for. Each says at its
top what it does and how to run it, as in
`cargo run -p isostate-core --release --example bots -- 1 2 3 7`.

Two tools in Python, with no packages, sit in `tools/`: `tree_fit.py` fits the
production tree's thresholds from a sweep (`docs/rules/tree.md`), and
`check_facts.py` works a sweep's facts out a second way for one island
(`docs/rules/README.md`).

## Where things are explained

- [FAMILIES.md](FAMILIES.md): the families, the API the game calls between
  years, and what the scripted players found.
- [docs/rules/README.md](../../docs/rules/README.md): the two sets of rules,
  the convention every new mechanism follows, the golden test that holds the
  port byte for byte (`tests/golden.rs`), the sweep and its facts; and beside
  it a page for each mechanism of the game's rules.
- `src/lib.rs` re-exports what a caller needs; each module says at its top
  what it does and which page explains it.
