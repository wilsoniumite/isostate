# The drawn assets

What the earlier version of Isolated State drew, brought over. MIT or Apache 2.0, whichever one
prefers: `LICENSE-MIT` and `LICENSE-APACHE` lie beside this page and go with the code wherever it
goes. The wild plants and animals (`src/old/flora.rs`, `src/old/fauna.rs`) and their colours are by
**Lexi**. The rest is by Stella's side, with Claude and Codex.

| | |
|---|---|
| `src/old/` | The old generators as they were. A closed box: nobody edits what is in it |
| `colours.toml` | Every colour they are put together in, by name |
| `src/lib.rs` | The door, and `Drawn`, which implements `kit::Kit` by calling the box |
| `src/hand.rs` | The hand with which everything new is built, in metres, with the houses' own walls, windows and eaves |
| `src/civic.rs`, `spans.rs`, `stops.rs`, `boats.rs`, `wheels.rs`, `afield.rs`, `heavy.rs`, `rest.rs`, `folk.rs` | What the old game never drew: public buildings, bridges, stations and what stands by a way, ships, road vehicles, what goes over the fields, heavy works, scaffolds and fences, people |
| `pictures.toml`, `src/pictures.rs`, `src/wares.rs`, `src/globes.rs` | The small pictures of the pages |
| the other files in `src/` | One for each family of pieces: which old generator answers to which piece, and what it is told |

A generator is a plain function. It is handed a buffer, a level site, a few parameters with a seed
in them and the palette, and appends flat triangles with a colour at each corner. It knows no
economy, no engine and no clock, and the same words give the same triangles.

## What was changed on the way

A script did most of it, so that the box can be compared with its source line by line.

- **Left behind:** the lab, its sheets and scenes, the register of specimens, the tests, the tally
  of what was built, the measuring half of `scale.rs`, the family's fence, whole works in their
  yards with their planner (the scene lays a works out step by step and wants one building at a
  time), the whole open pit (the scene digs the hole), a university laid out over its plot.
- **Opened:** functions and types that were private to a file can be called from this crate.
- **Let out:** `houses::Street` can be told what a house is built of (`Fabric`). A house used to
  choose that for itself. Here the economy has chosen: the brick is what was cheap there. A house
  that has been told stops before its yard and its garden, which are the scene's (`cottage.rs`,
  `townhouse.rs`, `terrace.rs`, `villa.rs`), and a row may be one house long (`housing/rows.rs`).
- **Moved in:** the burgundy carriage, which stood in the old viewer (`trains/carriage.rs`).
- **Nobody calls** a few of the small generators yet: a smithy, a charcoal burning, a foreman's hut,
  a screening plant, a ford, a bridge over a cutting. They stay, for the day a piece asks for them.

## What the old game never drew

It is built here by hand, with the old kit, so that it has the same doors and eaves as the rest.
Each maker takes the decade and the size it is told and has the one part by which its use is known
from the usual height: a school its bell, a mill its wheel, a hospital its wings and later its H.

Animals that Lexi had not drawn stand in `beasts.rs`, wild flowers and tufts of grass in `living.rs`.

A new piece that nobody has drawn comes out as the bare shape of `kit::Plain`, in the colours of its
drawn neighbours. So do a hive of bees, a stump and a stack of logs, which want no more than that.

A model that was drawn for one distance only loses its smallest parts as one goes away from it
(`thinned` in `living.rs`).

## The small pictures

Every good, trade, want, law, build, way, crop, herd, idea, plant, animal and map of the list has a
line in `pictures.toml`. The line names a ware (`src/wares.rs`: a sack, a chip, a crown, with its
colours), a piece of the map with its measures, or another line. `src/pictures.rs` makes the mesh and
paints it, without the graphics card, for exactly as many dots as it is wanted in. So one shape
serves flour, salt and cement, and a new good needs one line and mostly no new shape.

`iso-run showroom --pictures` puts all of them on sheets, three sizes on light and on dark, and says
what the facts name and nobody has drawn. The smoke test "every way of making" fails if one is
missing or its line has a slip in it.

## To add a drawing

Name the piece in `crates/kit`, with a bare block for it. Put a generator that knows its size beside
the others here and call it from the file of its family. Look at it beside a house with
`iso-run showroom --only NAME --out sheet.png`, then in snow (`--snow 1`) and by night (`--night`).
The smoke test "every piece" makes it in odd sizes.

One unit of the old map times 136.6 is a metre, which makes the old storey of 0.0205 the 2.8 m of
`kit`. Old fronts look to +z and vehicles to +x; those of `kit` look to -z.
