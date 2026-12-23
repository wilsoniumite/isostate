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
| the other files in `src/` | One for each family of pieces: which old generator answers to which piece, and what it is told |

A generator is a plain function. It is handed a buffer, a level site, a few parameters with a seed
in them and the palette, and appends flat triangles with a colour at each corner. It knows no
economy, no engine and no clock, and the same words give the same triangles.

## What was changed on the way

A script did it, so that the box can be compared with its source line by line.

- **Left behind:** the lab, its sheets and scenes, the register of specimens, the tests, the tally
  of what was built, the measuring half of `scale.rs`, the family's fence, whole works in their
  yards with their planner (the scene lays a works out step by step and wants one building at a
  time), the whole open pit (the scene digs the hole), a university laid out over its plot.
- **Opened:** functions and types that were private to a file can be called from this crate.
- **Let out:** `houses::Street` can be told what a house is built of (`Fabric`). A house used to
  choose that for itself. Here the economy has chosen: the brick is what was cheap there.

One unit of the old map times 136.6 is a metre, which makes the old storey of 0.0205 the 2.8 m of
`kit`. Old fronts look to +z and vehicles to +x; those of `kit` look to -z.
