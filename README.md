# Isolated State

A simulation of three hundred years of economic history on a small planet, shown as a toy
diorama. The player makes a planet, picks a piece of it, and watches farms, towns, mines,
works and railways come out of the ground. Nothing on the map is placed by a script: each
thing is there because somebody in the region chose it, for a reason the player can find.

Designed by Stella. The plants, the animals and the living land are by Lexi. The program is
written in Rust, without a game engine.

## How it stands

**It compiles, lives and draws, and it is not a game to play yet.** The whole program was written
in one go from the design pages in December 2026, first compiled on the 22nd, and lived its first
year the same evening. Towns, land, houses, markets, works, banks and screens are there and can be
looked at. Some pieces are missing still (`ROADMAP.md` keeps the list), and until they are in, no
number is fitted: a country of today opens well and starves within a few years.

Not here yet:

- **Recorded sounds.** Every sound is put together by rules, and nobody has listened to them yet.
  A recorded file with the same name takes the place of the made one.
- **The physics screen,** which is meant to come last of all.

## Running it

It needs [Rust](https://rustup.rs) and a graphics card. Run it from this folder. The first
build fetches other people's libraries and takes several minutes. Play with `--release`:
without it the years pass many times slower.

```
cargo run --release --bin isolated-state      the game
cargo run --release --bin iso-run -- help     the game without a person
```

`iso-run` begins a game from given settings, lives it to a year, prints its figures, takes
pictures of it and tries single parts alone. Each command explains itself with `--help`.

| Command | What it does |
|---|---|
| `check` | Does it work at all? A small planet, a region, five years. With `--all` the smoke tests below |
| `planet`, `look`, `ready` | Makes a planet; says what it, a place or a region is like; makes the ten that come with the game |
| `follow` | A few people, farms, works or banks through their days: what they had, bid, asked, got and paid |
| `run` | Lives to a year. Figures, the books, limits that decided, seconds and a fingerprint for each year |
| `compare` | Lays two runs side by side: when they part, by how much, and whether that is more than chance |
| `view` | Takes a picture of a place on a day, with any map over it |
| `edits` | How to write down changes for a run, by name and date |
| `figures` | Lists everything a run can print |
| `market` | The market alone: three made-up towns and one good |
| `lines` | The line finder alone: a road, a railway or a canal over ten small made-up landscapes |
| `same` | Lives a region twice at once (put away and taken up again, or on one thread and on eight) and says on which day, in which part and in which figure the two first differ |
| `towns` | How many towns, posts and villages there are, and how far it is to market |
| `mine` | One mine from year to year |
| `matter` | What the facts come to: every good, and what cannot be made |
| `showroom` | Every piece beside a house, on one sheet |
| `sounds` | Writes every sound as a file, with a table of loudness and pitch |

**Run the smoke tests after every change:** `./smoke.sh`, or `.\smoke.ps1` in PowerShell. They
build the program and print one line for each thing that has to work: ten landscapes, a planet, a
region from each of the three starts, a world and a game put away and taken up again, one thread
against eight, two pictures, every way of making, every piece and every sound. About a minute once it is built; `./smoke.sh picture` runs only those
with that word in their name. `cargo test --release` runs the same ones. None of them asks how
the economy fares.

`iso-run run --stopwatch` prints where the time of each year went. What was found with it, and
what to change next, stands in `SPEED.md`.

## Handing it to somebody

`packing/windows.ps1`, `packing/macos.sh` and `packing/linux.sh` each build the program on their own
system and make a folder and an archive in `target/packed`: the game, how to start it, the credits,
and the licence of every library in it (`packing/licences.py`, which needs Python 3). With `-Planets`
or `--planets` the ten ready planets are made and put beside the program, so that a first game begins
at once; the archive is then some 2.6 GB. `.github/workflows/pack.yml` would build all three when
somebody presses its button. Nothing is signed.

The planets on the first page are listed in `crates/screens/src/ready.rs`, with pictures in
`assets/planets`. When the making of planets changes, they are other planets: look at them again
(`iso-run look --number 21 --bare --picture ...`), and run `tools/strips.py` for the small pictures
beside the settings.

A first round, from the quickest to the slowest:

```
iso-run matter
iso-run matter --real
iso-run matter --who
iso-run market --shock harvest
iso-run mine --quick --number 7 --cut 60,80 --before 0 --to 1800 --fair --price chalcopyrite=1750:4
iso-run showroom --out showroom.svg
iso-run check
iso-run towns --quick --number 7 --years 1 --all
iso-run run --to 1800 --books --limits --out a.csv
```

Planets and games made by `iso-run` lie in `saves/trials/`, apart from the player's own. Those are
kept in `Isolated State` under the computer's folder for programs (on Windows
`%LOCALAPPDATA%`), or in a folder `saves` beside the program if there is one. The settings,
the log and a file for every fault are there too.

## What is where

| Folder | What it holds |
|---|---|
| `isolated-state-design/` | What the game is. Twenty-one pages and some pictures of the earlier version. They decide |
| `crates/` | The program, one folder for each part |
| `facts/` | Everything the world is made of and everything given about people: goods, recipes, ideas, laws, ways, crops. One more of anything is one more entry here |
| `words/en/` | Every word the player reads. No sentence stands in the code |
| `saves/trials/` | What `iso-run` has made. Can be thrown away |

The parts, from the ground up. Each may use only those before it:

```
base  facts            numbers, names, chance / what can be made of what
matter  planet         worked out before a game begins
land  ways  books      three ledgers: ground, ways, coin and goods and promises
market  board  cost    how a price comes about / what all can see / what a thing costs
people works fields trade building towns banks state knowing     nine parts that decide
world  record  game    a day / what has happened / histories, undo, saving
kit  drawn             the list of pieces / how they are drawn
scene  draw            what stands where / the graphics card
ui  views  screens  sound  app
```

`facts/` and `words/` are built into the program, so a change to them needs a new build.
`iso-run matter --facts facts` tries changed facts without one.

## Where to begin reading

1. `isolated-state-design/01-the-game.md` and `02-principles.md`: what it is for, and the
   rules every other page obeys.
2. `ARCHITECTURE.md`: how the program is divided, why, and what would be hard to change.
3. `crates/board/src/lib.rs`: how nine parts work together without knowing each other.
4. The `lib.rs` of any part. It is the part's door: what it knows, what it does not know,
   and what it promises.
5. `TREATIES.md`: what was settled between two parts. Where the code disagrees, it is wrong.

Whoever is going to write something also reads `BUILDERS.md`, and for the facts
`facts/README.md`.

| To change | Go to |
|---|---|
| A good, a recipe, a law, an idea | `facts/`, and its name in `words/en/` |
| How prices come about | `crates/market` |
| What one kind of actor does | that one of the nine parts, and no other |
| The order of a day | `crates/world` |
| A map view or a graph | `crates/views` |
| A page on the screen | `crates/screens/src/pages/` |
| How a thing looks | `crates/drawn` for its shape and colour, `crates/draw` for light, snow and the season. A new kind of thing begins in the list of `crates/kit` |
| A command of `iso-run` | `crates/app/src/alone/`, one file for each |

## Whose it is

`crates/drawn` holds the drawn houses, works, trains, plants and animals of the earlier version,
by the Isolated State authors. They may be used under the [MIT licence](crates/drawn/LICENSE-MIT)
or the [Apache Licence 2.0](crates/drawn/LICENSE-APACHE), whichever one prefers. The plants, the
animals and the living land are by Lexi. The font is Fredoka, under its own licence in `fonts/`.
