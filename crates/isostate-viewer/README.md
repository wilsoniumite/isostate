# isostate-viewer

The game's window, in Bevy 0.20. It shows a region of a small planet as a toy diorama and plays it from 1750 to 2050, live, on a clock that tells the month. Every live game can be changed by hand (the sandbox). The same program plays back a recorded run (`run.bin` from `isostate-core run`), opens the showcase, and draws the generators' contact sheets (the lab).

## Running

```bash
cargo run -p isostate-viewer --release                          # the start page
cargo run -p isostate-viewer --release -- --new --seed 11       # a new game on planet 11
cargo run -p isostate-viewer --release -- --landfall            # a new game begun at landfall
cargo run -p isostate-viewer --release -- runs/7/run.bin        # a recorded run
cargo run -p isostate-viewer --release -- --showcase            # everything the game can draw, on a drawn island
cargo run -p isostate-viewer --release -- --help                # every option
```

## The start page

With no arguments the start page opens (`src/start_page.rs`, `start_page/menu.rs`): Start game, Continue, On the globe, Load game, Settings, Credits. Start game opens the new game's card. **On the globe**, on the menu and on that card, opens the planet's own view in the same window (`start_page/globe.rs`, the `isostate-planet` crate): the only place a planet and its region are seen and chosen, as a globe or a flat map, with the planet's number and settings, and the start. Its **Start here** begins the game on the region picked. A game is begun in the same window (`program.rs`). `--start-page` opens the page from anywhere.

The new game's card begins with a row of **ready-made planets** (round 160, at Lexi 171 and 173): round chips for the five a version carries (`carried::READY`: Average world, Mountainous, Lake, River and Strait, chosen again on 21 December 2026), each opening the globe on its planet, where Start here begins it, and **New Planet** last, another number opened on the globe; the globe is the one planet screen (Stella, 20 December 2026: "planet generator should always be the globe/flat view"). `carried::Trait` says why each was chosen and when to choose again; `--page-shot PATH,ready:N` takes the card with the Nth chosen, and with `globe` the globe opened on it.

### Island settings

The small map is made off the main thread (`island_map.rs`). While + and − are being clicked only sketches are made; the whole region is made once the settings have rested for a second, since making it beside the page lengthens the page's frames.

## Keys

| Key | Does |
|---|---|
| Space | start or stop the clock |
| → or `.` | a month on (in the present); a year on (in the past) |
| ← or `,` | back to the year's turn, then a year back |
| Page Up / Page Down | to January (in the present); ten years on / back |
| ↑ / ↓ | faster / slower |
| W A S D, Shift | move the view, faster |
| Q / E | turn the view |
| R / F | nearer / further |
| drag, right-drag, wheel | pan, turn and tilt, zoom on the pointer (Shift: on the middle) |
| click, right click | what is there; a click on a train, an animal, a boat or a cart follows it, and a right click lets go. At the showcase a real place's plant or animal, or a flower whose drift the click falls in, is named on the card, with where it is in its year (`showcase/what.rs`); in a game, a plant of a planet's woods, a flower or an animal followed, at the head of the game's card (`what_here.rs`) |
| 1 to 5 | panels: Hand, Rules, Markets, News, Towns (a recorded run: Markets, News, Towns) |
| M, Shift+M | the map views (ten) |
| G, Shift+G | the good shown, in Prices, Output and Deposits |
| K | the picked town's making |
| N | a note (below) |
| Ctrl+Z (Cmd+Z) | take back the last edit |
| H, Escape | the help card; Escape also closes what is open |
| T | the miniature focus |
| Tab | hide the interface |
| F11 | full screen |
| F3 | the frame-time strip |

## Command line

`--help` lists every option. The ones used most:

| Option | Does |
|---|---|
| `--new`, `--seed N`, `--landfall` | a new game, on planet N, at landfall |
| `--island NAME=VALUE,...` | a planet made otherwise (radius, land, rain, coal, ore, people, towns, lat and lon, ...) |
| `--load FILE`, `--save FILE`, `--keep` | which save to go on with or keep in |
| `--to YEAR`, `--advance N`, `--year Y` | the last year; play N years first; open on year Y |
| `--town NAME`, `--at X,Z`, `--yaw`, `--pitch`, `--dist` | where the camera starts |
| `--overlay NAME`, `--pick X,Z`, `--season F` | a map view; a spot clicked; the season held, of the region's own year (0 its midwinter, 0.5 its midsummer) |
| `--relief R` | hills drawn R times taller (1 to 3). Every number shown stays true |
| `--look FILE` | a look file laid over the standard one |
| `--fps 30\|60\|screen`, `--size WxH` | frame cap; window or picture size |

## Pictures and checks without a window

| Command | What |
|---|---|
| `--shot PATH`, `--view PATH,YEAR,X,Z,YAW,PITCH,DIST[,SEASON][,WORDS]` | one picture; give `--view` once for each |
| `--shots DIR [--shots-compare OLD]` | play the game, take the standard shots (`src/shots.rs`) with a contact sheet; beside an older set |
| `--compare-shots A B`, `--compare A B [DIFF]` | two sets, or two pictures, compared in numbers |
| `--land-shots DIR` | the far views of the land |
| `--page-shot PATH[,globe\|globe-pick\|load\|...]` | the start page, and the globe opened from it |
| `--script "STEPS"` | keys, clicks, waits and pictures, played in order; prints what happened (`src/script.rs` lists the steps) |
| `--describe X,Z`, `--probe X,Z` | what a click would show; a text map of what is drawn round a spot |
| `--lab SHEET --out DIR` | contact sheets of the generators ([isostate-gen](../isostate-gen/README.md), "Contact sheets") |
| `--census DIR` | play five planets to 2050 and count every kind of building built |
| `--measure` | time frames at set views on this machine; a table goes to the notes folder |

```bash
isostate-viewer --new --script "settle;tab:markets;shot:a.png;key:Space;wait:3;print"
```

A scripted or pictured game is not kept unless asked (`--save`, or `--keep` with `ISOSTATE_SAVES`). The water, trains and carts stand still while standard shots are taken, so the same code gives the same pictures.

## The simulation, the scenery and the drawing

The view never waits for the simulation. Three things run apart:

| Part | Where | How |
|---|---|---|
| The simulation | `live.rs` | a thread of its own. The viewer asks for the next month as the clock nears its end and gets back the little a month changes. After December comes the year: the map, the firms, the news. Edits go in between. The thread also keeps the save |
| A year arriving | `game.rs` (`pump`, `arrive`) | the year is written into a copy of the run off the main thread, with its new firms laid out; then the copy becomes the run |
| The scenery | `year.rs` (`rebuild_year`, `MESHES`) | a year's meshes are built off the main thread. Each kind of mesh is one row of `year::MESHES` |
| To the card | `handover.rs` | a year's meshes, some 400 MB, go to the graphics card a piece at a time under a budget in MB a second that drops when a frame runs long. A year is shown whole or not at all |
| The pace | `pace.rs` | a frame cap (30, 60 or the screen's), 30 a second when nothing moves, 10 behind other windows |

`frames.rs` records frame times and answers one question: does the view wait?

A game's land lives as the showcase's real places do (Lexi's, from `contrib/lexperimental`; docs/backlog/from-lexi.md, Pink 4): each cell with dry ground is of a place of the catalogue of living things, from its months, the height they are reckoned at, its rock and what its waters do in a season, cells alike to within a step sharing one (`conditions::of_land`; docs/rules/land.md, "What the living things read"); its trees are the catalogue's, in stands that follow the land (`woods.rs`), and its wild animals are set down and walk about as at the showcase (`wildlife.rs`), a year's set out a few pieces a frame; every row is of a lineage spread over the planet's own history (`lineages.rs`), and grows only within its own limits of cold, heat and dryness. `--wilds --seed N` prints what a new game's land grows and keeps, and with `ISOSTATE_WILDS_CLIMATES` set the climates where each row is set out beside its limits (`land_report.rs`).

## How it is laid out

| File | What |
|---|---|
| `main.rs` | the command line, the app, the camera and its keys |
| `start_page.rs`, `start_page/` | the start page; the globe in its window |
| `live.rs`, `game.rs`, `clock.rs` | a game in play, the clock, the opening card |
| `replay.rs` | reads `run.bin`: what every view draws from, live or recorded |
| `year.rs`, `handover.rs`, `pace.rs`, `frames.rs` | a year's scenery, its way to the card, the frame rate |
| `terrain.rs`, `terrain.wesl`, `sea.wesl` | the ground and the water, painted by shaders |
| `newland.rs`, `newland/`, `world.rs`, `conditions.rs`, `sites.rs`, `fields.rs` | the land from the core's grid: heights, rivers, lakes, shore, field systems |
| `rivers.rs`, `network.rs`, `road_course.rs`, `course.rs`, `rails.rs` | rivers, roads and railways as drawn |
| `scatter.rs`, `scatter/` | what stands where: trees, houses, towns, firms, pits |
| `canopy.rs`, `tree_fade.rs`, `built.rs`, `living.rs` | far woods, winter on what is built, living things (`assets/living.toml`) |
| `trains.rs`, `stock.rs`, `carts.rs`, `boats.rs`, `sea_lanes.rs`, `traffic.rs` | moving things and what the ways carry |
| `ui.rs`, `tips.rs`, `words.rs`, `icons.rs`, `chart.rs` | the interface, tooltips, the glossary (`data/words.toml`), icons, charts |
| `goods_list.rs`, `goods_card.rs`, `firm_card.rs`, `work_charts.rs`, `ages_chart.rs`, `purse_chart.rs` | the Markets panel and cards |
| `overlay.rs`, `ranges.rs`, `trend.rs` | the map views |
| `sandbox.rs`, `hand_tab.rs`, `rulebook.rs`, `inspector.rs`, `ground.rs`, `back.rs`, `take_back.rs` | editing by hand |
| `town_flow.rs`, `town_ideas.rs`, `ideas_plate.rs` | a town's making and ideas; the region's ideas |
| `pick.rs`, `cursor.rs`, `follow.rs`, `naming.rs` | clicking, hovering, following, renaming |
| `saves.rs`, `carried.rs`, `note.rs` | saves, carried planets, notes |
| `shots.rs`, `script.rs`, `probe.rs`, `plan.rs`, `lab.rs`, `census.rs`, `showcase.rs` | pictures, checks and tools |
| `whats_new.rs`, `backlog_seen.rs` | What's new and the backlog, read from `docs/` |
| `look.rs`, `meshkit.rs` | the look; the mesh kit the viewer's own scenery uses |

## The look

Every colour, the light and the lens are read from `assets/look.toml`, built into the program (`look.rs`). `--look FILE` lays another file over it, naming only what it changes; `looks/` holds one. The scenery takes the look as an argument and keeps no colours of its own, so trying a direction is a change of data. The palette half belongs to the generators (`isostate_gen::palette`). The interface's colours are in `ui.rs` and `icons.rs`.

## Saves and notes

Everything a player makes is kept in one folder:

| System | Folder |
|---|---|
| Windows | `%APPDATA%\Isolated State\matter-saves` |
| Mac | `~/Library/Application Support/Isolated State/matter-saves` |
| Linux | `$XDG_DATA_HOME/isolated-state/matter-saves`, else `~/.local/share/isolated-state/matter-saves` |

`ISOSTATE_SAVES` names another. Inside it:

- `sandbox/island-N.json`: the game on planet N, one to a planet. A save is the core's: the seed, the rules and the edits, played again on loading. Beside it: `.1.json` and on (earlier saves), `.previous.json` (the game before a new one), `.unread.json` (a file that could not be read, set aside), `.lock` while a game holds it.
- `notes/`: N opens a line to type in; Enter keeps it as `DAY-NN.txt` with where the player stood, and a picture if **Include a screenshot** is ticked.
- `planets/`: the last four planets played. A release carries planet 7 beside the program (`carried.rs`).
- `frames.txt`, `window.txt`: the frame cap and the window's place.

## Environment

| Variable | Does |
|---|---|
| `ISOSTATE_SAVES` | the saves folder |
| `ISOSTATE_GLOBE_CACHE` | where planets are kept, in place of `planets/` |
| `ISOSTATE_TEST_DIR`, `ISOSTATE_TEST_PATIENCE` | where tests make their folders; how long they wait (times) |
| `ISOSTATE_TIMING` | print what the heavy steps cost |
| `ISOSTATE_FRAMES`, `ISOSTATE_FRAMES_PLAN`, `ISOSTATE_FRAMES_FAIL` | record frames; drive a run; fail on long frames (`frames.rs` lists the rest) |
| `ISOSTATE_HANDOVER` | `whole`, `strict` or `step:S`, to measure the hand-over |
| `ISOSTATE_BENCH` | time the rebuild of a few years and stop |
| `ISOSTATE_HELP`, `ISOSTATE_WELCOME` | open the help card; press the opening card's button |

Any `ISOSTATE_` variable but `ISOSTATE_SAVES` skips the start page.

## The log of a sitting

The game keeps a log of each sitting by itself (Lexi, 16 December 2026): one file in `logs`, beside the saved games, from the first window to the last. The newest twenty are kept. It holds what each window is, the build, everything written to standard error with its time, a line a minute in a game, and how the window closed:

```text
10:41:07 frames, the last minute: 1714 frames, 28.6 a second | own time ms: median 9.3, 95% 14.2, 99% 31.0, longest 212, over 100: 2 (1500 held to 30, 214 held to 60) | March 1784, Brisk | camera 420 | 1920 by 1080 full screen, in front | memory 2.1 GB
```

A frame's own time leaves out the pause taken on purpose to hold the frames to a rate. Over 100 ms is a stall a player sees. A path under the player's own folders is written as the variable that names the folder, so a log can be passed on. A note (N) names its sitting's log. Runs that take pictures or play a script keep none, nor does a run with `ISOSTATE_SAVES` set, unless `ISOSTATE_LOG=on` (`diagnostics.rs`).

## Tests

```bash
cargo test -p isostate-viewer --profile work --bin isostate-viewer -- --skip live::   # the quick set
cargo test -p isostate-viewer --profile work --bin isostate-viewer -- live::          # games played through the thread
cargo test -p isostate-viewer --profile work --test options --test saves_guard        # the program run whole
```

Give the last `ISOSTATE_GLOBE_CACHE`, or its first game makes its planet in the saves folder.
