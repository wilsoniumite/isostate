# isostate-planet

The planet's own view: a globe turned in the hand, its layers, the plates' film from the planet's start to today (seen as the planet forms, where it is made here, and then the land as the rivers wear it), and a region picked on it for a game. The start page opens it in its own window (**On the globe**, on the menu and on the new game's card; the viewer's `src/start_page/globe.rs`), where it is the only place a planet and its region are chosen. It also runs alone.

```bash
cargo run -p isostate-planet --release -- 7
cargo run -p isostate-planet --release -- 11 --knobs radius=500,rain=1.5
cargo run -p isostate-planet -- 7 --shots DIR      # no window: pictures, then it closes
```

`--fresh` makes the planet again. `--size WxH` sets the window. `--help` says the rest.

## Keys

| Key | Does |
|---|---|
| drag, W A S D | turn the globe |
| wheel, + and − | zoom |
| 1 to 9 | layers: ground, height, climate, rock, coal, iron (as the game's mines find them), plates, the crust's age, ice |
| [ and ] | heights drawn ×1, 2, 4, 6, 10, 16 or 25 |
| R | rivers on or off |
| Space | play or pause the plates' film; while a planet is being made, its making with it |
| ← and → | an era back or on; Home the start; End or T today |
| click on today's globe | pick a region, outlined in yellow |
| Tab | every card out of sight, the globe or the flat map alone left, and back |
| Escape | let the pick go; with the cards out of sight, bring them back |

The game's own region is outlined in white. A picked region says what it holds: land, height, climates, coal and iron within a mine's reach, and the key grounds it lacks, in red, the moment it is picked (iron, coal, copper, salt, fireclay and limestone: `globeland::KEY_GROUNDS`). They are read from the globe, which keeps each point's key grounds as the game's mines will find them, so no planet is needed for it. **Play here** begins a game there with the game's program found beside this one (`isostate-viewer`, or `isolated-state` in a release). In the start page the button is **Start here**, beside the starts the page offers, and the game is begun in the page's window.

**Globe** and **Flat map** at the top: the flat map is the whole planet laid out by latitude and longitude in the layer shown, today's land, with the same click, or the film and the land being worn when the globe shows those (`flat.rs`). It is painted on a thread of its own, so no frame waits for it. Another planet laid in the view keeps the camera where it looked. Until the first flat map of a planet is painted the globe still shows, and a note beside the button says the map is being drawn. The planet's number is stepped beside its name, or typed once it is clicked (Enter puts it in, Escape lets it go), or **New planet** draws one; **Settings** opens nine of the planet's knobs in the layers' place, and **Make planet** makes it again with them.

## While a planet is made

A card at the top says which planet is being created, how far it is and what is being worked out, its bar moving with every step. **Pause** stands the making still after the step it is at (`isostate_globe::wear::shown::Hold`) and the film with it, and asks nothing of the processor until **Resume**; meanwhile the number and the settings are only chosen, in orange, and **Make planet** begins the planet chosen. Not paused, another number is asked for at once. Either way the planet being made is given up at its next step, and not made to its end behind the one asked for; a view only left lets it go on, and it is kept. A planet made before says **Opening planet** if that takes more than a moment.

The planet is made on threads of its own, a step behind the window's (`makers` in `lib.rs`), so that the film and the flat map, which the view lays on the program's others, do not wait for it.

The film plays one era behind the making (`film.rs`), at the pace the eras come at. An era's rivers are worn once, in its last step, for the whole of its 50 million years; the film shares that wear out evenly over the era's steps, so every era's end is the planet's own and what is between two ends is how it got there, evenly.

The planet is 350 km to its middle and its highest ground about 4 km, so drawn true it is a smooth ball. The view draws heights taller by a factor it states. The core keeps true heights.

## Files

| File | What |
|---|---|
| `globe.rs` | what the view reads of a planet: its own grid (each cube face 512 by 512), each point's key grounds as matter's crust lays them, rivers of 2 m³/s or more, plates, the film, the climate. Kept deflated, with a checksum |
| `layers.rs` | the layers' colours and legends |
| `mesh.rs` | the six faces as meshes; the height factors (`FACTORS`) |
| `film.rs` | the film between its pictures, and an era's wear shared out over it |
| `lib.rs` | the plugin, the making on its threads and its pause, the camera, the film's pace, the region, another planet asked for, the command line |
| `flat.rs` | the flat map, painted on its own thread, the land lit by its slope on the planet |
| `ui.rs` | the cards, the settings' knobs and their steps |
| `shots.rs` | pictures with no window |

## As a guest

`PlanetPlugin` spawns only what it marks as its own (`Part`) and does nothing until an `Ask` is put in the world. An `Ask` with `guest` set puts its cards on its own camera (`UiTargetCamera`), with its own clear colour and light, so the host's are untouched. Leaving, it writes a `PlanetDone` (the region's middle, or none) and despawns every `Part`. While the film plays or a planet is made it says `Busy`, so the host can draw fewer frames.

## Where a planet comes from

In turn: its kept globe, beside the game's planets or carried by a release (`set_carried_dir`; planet 7's is carried); the planet in hand (`globeland::whole_in_hand`, from the start page); or it is made, about a minute, under the core's one-planet-at-a-time lock, and given to the hand. The view's globe is kept beside the game's planets as `planet-N-KEY-VIEWKEY.globe` (some 12.5 MB, the last four), the view key a hash of `src/globe.rs` (`build.rs`).

A globe read from its file has no planet behind it, and none is made for it: its key grounds are its own, and **Start here** has the game make the planet on its loading screen, as for any planet not kept. Where the planet is in hand, the region picked is laid flat and kept first, so that the game opens at once.

`examples/grounds_agree.rs` measures how often the globe's key grounds are the game's own, region by region; `examples/flat_time.rs` how long the flat map takes to paint.

Run alone, it looks for planets in `saves/planets` under the system's folder for the game (or `ISOSTATE_SAVES`), where the game now keeps them in `matter-saves/planets`: the two do not share kept planets.

## Not done

- The film moves the crust between its pictures as the plates moved it (`film::Ways::land`), a picture after every step where the planet was made in the view and seen forming, and the eras' ends alone where it was kept or in hand, moved by each era's turn. Only height and plates are kept in its pictures.
- Nine knobs of 25 are on its Settings card; the rest come on the command line.
- The flat map has no zoom: it is the whole planet at about a kilometre a pixel.
- It reads the game's font from the viewer's assets.
