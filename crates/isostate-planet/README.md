# isostate-planet: the planet's own view

A planet as a globe turned in the hand: its layers, the plates' film from the planet's start to today, and a region picked on it for a game. It is the planet tier of the notes of 10 December 2026 (matter, planets and games, each with a view of its own) and the first part of the globe screen (the globe's stage 6, and the planet creator of 11 December), in [docs/BACKLOG.md](../../docs/BACKLOG.md).

```
cargo run -p isostate-planet --release -- 7
cargo run -p isostate-planet --release -- 11 --knobs radius=500,rain=1.5
cargo run -p isostate-planet --release -- 7 --experimental    (Play here begins under the experimental rules)
cargo run -p isostate-planet -- 7 --shots pictures/    (no window: sixteen pictures, then it closes)
```

The planet is the game's: the same number and settings give the same planet to the bit (`isostate_globe::make` and `wear`). The first time a planet is shown it is made, about a minute; the plates' film plays as soon as the plates are done, while the rivers and the ice wear the land. What the view draws is then kept beside the game's planets (`<saves>/planets/planet-7-….globe`, about 13 MB, the last four seen), and the planet opens at once after that. `--fresh` makes it again.

## Working it

| | |
|---|---|
| drag, or W A S D | turn the globe |
| wheel, or + and − | zoom |
| 1 to 9 | the layers: ground, height, climate, rock, coal, iron, plates, the crust's age, ice |
| [ and ] | the heights drawn less or more tall: ×1, 2, 4, 6, 10, 16, 25 (×4 as it comes) |
| R | the rivers shown or hidden |
| Space | the plates' film played or paused |
| ← and → | an era back or on; Home the planet's start, End today |
| a click on today's globe | picks a region, outlined in yellow as the game will play it |
| Escape | lets the region go |

The game's own region is outlined in white. A picked region says what it holds (land, height, climates, coal and iron within 300 m). **Play here** begins a game there: where the planet was made in this sitting, the region is laid flat and kept first, so the game opens at once; the game's program is looked for beside this one (`isostate-viewer`, or `isolated-state` in a marked version), and where it is not there the command line is shown.

## What the heights are

The planet is 350 km to its middle and its highest ground about 4 km, so drawn true it is a smooth ball. Its heights are drawn taller by a factor the view states (her rule of 10 December: the core runs the true planet, the view exaggerates by a stated factor). The sea and the lakes are drawn at their water's level, the sea coloured by its depth.

## How it is made

- `globe.rs`: what the view reads of a planet (`Globe::of`), on a grid of its own, each of the cube's faces cut into 512 by 512 squares at equal angles as the globe crate's grid is, a point about every kilometre; the rivers carrying 2 m³/s or more; today's plates; the plates' film; the land as the region's rule reads it; the climate's own grid. Kept deflated with its format and a checksum.
- `layers.rs`: the layers' colours and legends, the globe crate's pictures' and the start page's own.
- `mesh.rs`: the six faces as meshes, the planet's north turned to Bevy's up.
- `lib.rs`: the plugin, the planet's making on a thread, the camera, the film, the lines, the region.
- `ui.rs`: the cards. `shots.rs`: the pictures with no window.

It is a plugin (`PlanetPlugin`) that spawns only what it marks as its own (`Part`) and does nothing until an `Ask` is put in the world, so that the game's window can take it in as a screen; until then it is a program of its own. Its letters are the game's, read from the viewer's assets until the shared interface crate (`isostate-ui`) is taken out.

## What it does not do yet

- It is not in the game's window: the start page does not open it, and a marked version does not carry it.
- The film shows each era's heights and plates, eased from one era's end to the next; the plates do not slide between them, and only the height and the plates are kept era by era (the climate of each era, the ice ages and the wear's stages are the film's next layers).
- No settings are turned in it: the knobs are given on the command line.
