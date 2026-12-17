# isostate-gen

The generators: functions that turn what the simulation knows into buildings, trees and animals. No Bevy here: it depends on `glam` at Bevy's version (a `Vec3` here is the viewer's), and on `serde` and `toml` for the palette. It builds in seconds and its tests need no window.

```bash
cargo test -p isostate-gen
```

## What it draws, and from what

| Things | Files | Drawn from |
|---|---|---|
| Houses: cottage, townhouse, terrace, villa, farmhouse | `houses/` | a plot, its storeys from the density, the year it was built, its roof's age |
| Building forms after 1900: semis, flats, blocks, offices, towers, sheds | `forms/` | a lot's year, its land value, what its town knows |
| Works, one generator a kind | `works/` | a firm's method (`Kind::of_method`), its size (capacity over the method's standard, 0.4 to 100), its year, its state |
| Pits | `works/pit.rs` | a pit's kind (stone, clay, iron, coal) and its slot's number |
| Church, market, station, quay, lighthouse | `town/` | the town |
| Farmsteads | `farm.rs` | the fields round them |
| Bridges; what stands beside a railway | `bridge.rs`, `rail.rs` | the way's course |
| Trees, hedgerow trees, bushes, wild plants and animals | `trees.rs`, `flora.rs`, `fauna.rs` | a form and a size the viewer picks from the ground |

Twenty-one methods have a works generator of their own kind. Any other method, which is most of the 300 goods, is drawn by `works/plain.rs`.

The viewer decides where things stand and which stand this year (`isostate-viewer/src/scatter.rs`, `scatter/towns/`). A generator decides what one thing looks like.

## What a generator is

A plain function. It is handed the buffers it writes into, the site it stands on, a struct of parameters with the slot's seed, and the palette. It appends triangles and does nothing else.

```rust
pub fn cottage(solid: &mut MeshBuf, smoke: &mut MeshBuf, green: &mut Greenery, site: &Site, c: &Cottage, pal: &Palette)
```

## Rules

- **Pure.** The same inputs give the same triangles on every machine. No clock, no random numbers, no globals, no files.
- **By seed.** What a thing chooses for itself (its wall colour, its width, a chimney) comes from its `Seed`, which its slot keeps for good. A town changes only where the simulation changed it. `hash2` is the one hash; `Seed::of(n)` makes one for a sheet or a test.
- **Honest.** Draw only what the parameters say. A parameter is something the simulation knows or a fixed choice of the slot.
- **Colours by token.** Every colour comes from the palette by name (`*pal.brick.red`). No colour literals. A new colour is a token in `crates/isostate-viewer/assets/look.toml` and `palette.rs`, named for what it is in the world. `shade` and `lerp` change and mix tokens.
- **Winter by token.** Nothing of winter is built into a mesh. The viewer lays snow, frost or ice on faces that look to the sky, by a mark each token carries in its alpha (`Palette::mark_for_winter`). Never write an alpha of your own into `solid` or `flat`. A new `[ground]` token must be named in `mark_for_winter` or the crate does not build.
- **Append only.** Never clear or read the buffers.
- **Stay on the plot.** A house keeps inside its plot (`houses::BACK_ROOM`, `SET_BACK`); a works inside `works::footprint(kind, size)`. Tests check both.

## Units

- One unit is one cell of the map, 2 km. Things are to scale with each other, not with the map. Up is +y.
- The site's origin is the middle of the footprint, on the ground. Walls reach a little below it (`sink`) so slopes show no gap.
- +x runs along the front, +z is the front. At a yaw of nought the front faces south, toward the opening camera. `site.at(dx, dz)` gives a point in the thing's own frame, on the ground.
- Begin a quad at a corner where no two of its points meet, or it is drawn unlit.
- Four buffers, each drawn in its own material: `solid` (all that is built), `smoke` (blended, casts no shadow), `green` (a `Greenery`: `evergreen`, `leaves`, `bare`) and `flat` (lanes, yards, water). A broadleaf tree writes `leaves` and `bare` both, so the seasons show and hide and never build again.

## The kit and the scale

Every building is put together from `kit.rs`: walls with openings, roofs fitted to footprints, eaves and verges, stacks, plinths, baked shade, the wobble of old work. A building gets these by using the kit, not by copying numbers. Works have their own parts on top (`works/kit.rs`).

There is one scale of detail, read off the houses, which are the reference: bring a new thing to them, never them to it. The numbers are in `scale.rs`:

| Measure | Value |
|---|---|
| A storey, floor to floor, for every building | 0.0205 (`STOREY`) |
| A bay, the module openings repeat at | 0.014 (`BAY`) |
| The longest bare wall at play and near | 4 modules (`BLANK`) |

A building grows by bays and storeys, never by bigger windows. A hall (a forge, a nave) may be as tall as its work needs; its openings still follow the storey and the bay.

The viewer builds each thing at one of three levels by the camera's distance (`kit::Detail`; the viewer's `scatter::Lod`): **far** beyond 40, walls and roofs; **play** from 4 to 40, openings as flat panels, stacks, the colour of a garden; **near** at 4 and nearer, everything. `scale::LEVELS` holds each level's bands. Only `solid` and `smoke` may follow the level.

## Contact sheets

The viewer's lab draws a sheet in the game's light, through the game's camera, with no game:

```bash
isostate-viewer --lab list
isostate-viewer --lab cottages --out out/lab
isostate-viewer --lab all --out out/lab --season 0
```

It writes `NAME-close.png`, `NAME-play.png` and `NAME-far.png`, each at the level its distance gives, and an `index.html`. The play and far pictures are enlarged a whole number of times, so each pixel is what the game draws. Options: `--season X` (0 midwinter, 0.5 midsummer), `--turn D`, `--loupe N`, `--tilt`, `--size WxH`, `--look FILE`. The sheet `scale` stands every generator at all three levels with its measures under it.

## Adding a generator

1. Write the function and its parameter struct in a module of its own, with a `detail: Detail`. Build with `kit::Kit` and size by `STOREY` and `BAY`.
2. Test that it is sound (`Model::is_sound`), the same each time, on its plot, and does what its parameters promise.
3. List it in `registry::REGISTRY`. If it is a building, note it with `tally::note` so the viewer's census counts it.
4. Add a sheet in `sheets.rs` and a line in `SHEETS`.
5. Call it from the viewer where the thing is placed, with the site, the seed, the level (`lod.at(x, z)`) and the look.
6. Look at its sheet at all three distances, and at `scale` beside its neighbours. Play distance matters most.

## Holding the line

Tests in `registry.rs` fail if a generator leaves the scale at any level, if a public function that writes a `MeshBuf`, `Greenery` or `Model` is not in the registry (or in `NOT_GENERATORS` with a reason), or if a works kind has no entry. With `-- --ignored --nocapture`: `measures` prints every entry's measures, `timings` their build times, `fingerprints` a hash of every sheet.

## Changing a generator the game uses

```bash
isostate-viewer --shots out/before
isostate-viewer --shots out/after --shots-compare out/before
```

A tidy-up leaves every shot the same to the pixel. A change to a thing's look changes only the shots it is in.
