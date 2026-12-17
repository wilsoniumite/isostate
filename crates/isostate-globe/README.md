# isostate-globe

Makes a small planet: plates moved through the eras, its climate, its rock, its land worn by rain and ice. The game is played on a region of it. The crate depends on no crate of ours, so the core can depend on it.

```rust
let planet = isostate_globe::make(7, &isostate_globe::Settings::default());
let worn = isostate_globe::wear(&planet);
```

## How a planet is made

| Step | File |
|---|---|
| The ball and its grid: a cube blown up onto the sphere | `grid.rs` |
| Plates through the eras (10 eras of 50 million years) | `plates.rs` |
| Climate: today's, the ice age's, each era's | `climate.rs` |
| Rock: a column of layers for every cell, laid era by era, with its riches | `rock.rs` |
| Water and wear at 500 m: rivers, lakes | `wear.rs` |
| Ice ages within the wear | `ice.rs` |
| Rivers wearing every era of the past | `deep.rs` |
| The region that crosses the most climates, 240 by 168 km | `area.rs` |
| The region laid flat on the core's grid, as plain data | `flat.rs` (`played`, `hand_over`) |

The planet is 350 km to its middle (`Settings::radius_km`). `knobs.rs` holds the settings a player may turn on the start page (Planet size, Land, Rain, Coal, Ore, Ice ages and others), each clamped to a range that cannot break a planet. `progress.rs` says what the making is doing, for a screen. `picture.rs` writes PNGs with no picture crate.

## The same planet everywhere

The same number and settings give the same planet to the bit, on every system and at any number of threads.

- All maths goes through `m.rs`, the pure-Rust `libm`. Never `f64::sin`, `exp` or `powf`: each system rounds those its own way.
- A parallel loop works out each cell from the state before it. Every sum is taken in one order.
- `tests/same.rs` and `tests/same_maths.rs` hold this.

The core keeps a made planet on disk under a key of this crate's code ([docs/RELEASING.md](../../docs/RELEASING.md), "How a planet is named"). A change to this crate's code (not its comments) makes every planet again.

## Running it

```bash
cargo run --profile work -p isostate-globe --example globe -- --seed 7 --out DIR   # maps, the globe from six sides, the eras, the climate
cargo run --profile work -p isostate-globe --example wear -- --seeds 1-8 --out DIR
cargo run --profile work -p isostate-globe --example flat -- --seeds 1-8 --out DIR   # the region handed over: checks and pictures
cargo run --profile work -p isostate-globe --example knobs -- --ends --seeds 1-4     # every knob at the ends of its range
cargo test --profile work -p isostate-globe
```

`rock` and `deep` are examples too. Each says at its head what it writes. A planet takes about a minute on every thread.

The planet's own view is `isostate-planet`.
