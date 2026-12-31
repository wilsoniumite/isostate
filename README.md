# Isolated State

A simulation of three hundred years of economic history on a small planet, shown as a toy
diorama. The player makes a planet, picks a piece of it, and watches farms, towns, mines,
works and railways come out of the ground. Nothing on the map is placed by a script: each
thing is there because somebody in the region chose it, for a reason the player can find.

> **This is a new game.** It was written from its first line on in December 2026, and from version
> 0.11 on it stands in the place of the earlier one. Nothing of that is lost: its source is on the
> branch [`first-version`](../../tree/first-version), and its versions 0.1 to 0.10 are on the
> [releases page](../../releases) as before. Games saved in one do not open in the other.

![Ochremouth in May 1750: a harbour town with red roofs at the mouth of a river, hedged meadows, orchards and striped fields round it](assets/pictures/a-harbour-town-1750.jpg)

Designed by Stella. The plants, the animals and the living land are by Lexi. Claude, an AI model,
wrote nearly all of the program and most of the words, from Stella's designs and under her direction.
No picture comes from an image generator: every house, tree and train is put together by rules.
Nothing is written or drawn by a model while you play, and the game needs no connection. It is
written in Rust, without a game engine.

## To play

Take the newest version from the [releases page](../../releases), unpack it and start the program in
it. The page says for which computers there is one. A graphics card that can do Vulkan, Metal or
Direct3D 12 is needed. The program is not signed, so Windows will warn of an unknown publisher:
**More info**, then **Run anyway**.

![A planet with a region chosen on it, its climates and what lies in its ground](assets/pictures/a-planet-and-a-region.jpg)

![The first day in Taronmeet, with a few questions one might ask](assets/pictures/the-first-day.jpg)

## How it stands

Early, and open about it. A planet forms before your eyes, a region opens within a minute or so, and
towns, land, houses, markets, works, banks, laws and ways are all there to be looked into. What is
not right yet:

- **Growth is new and uneven.** Since 0.18 people leave the fields for works from the first year on, and steam and canals come by themselves where there is coal. In a country without silver prices then fall for decades, and works lose hands by it.
- **There are dearths,** though far fewer since 0.15.
- **No railway is built** in a country left to itself: nobody finds enough people with coin to put into one.
- **No number has been fitted.** First every piece has to be there and has to be seen at work ([`ROADMAP.md`](ROADMAP.md) says what comes next, [`open/`](open/FIRST.md) all that is known to be wrong). Prices halve in one country and rise fivefold in another, by how much silver lies in the ground.
- **The later centuries are for looking at.** A game can begin in any year up to 2020, and its people live, but most works run far below
  what they could. Within a quarter of a year half and more of them stand idle, and a country of 1990 starves in its second year. Nobody has played from 1750 through to them yet.
- **Mac and Linux** pass every test, and nobody has played on either.
- **It is slow, and gets slower.** A year of the usual region, half a million people in some seven towns, takes about twenty seconds at full speed at the beginning on a large computer, and more after a
  hundred years. A large region takes twice as long and more. The page on which a game begins says what it will be on your computer.
- **Every sound is put together by rules,** and nobody has listened to all of them.

## Running it

It needs [Rust](https://rustup.rs) and a graphics card. Run it from this folder. The first
build fetches other people's libraries and takes several minutes. Play with `--profile shipped`, which is
the program as it is handed out:

```
cargo run --profile shipped --bin isolated-state      the game
cargo run --profile shipped --bin iso-run -- help     the game without a person
```

`--release` is for whoever changes something: it builds anew in seconds and runs a seventh slower. Without either
word the years pass many times slower.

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
| `loans` | What loans cost and what was lost on them, month by month and town by town, and what was founded: a sheet for a graph of interest beside losses |
| `stores` | How many weeks of each good homes, benches, works and merchants have lying there, beside what the one sum would have and why; who holds the food; what corn costs beside the usual, for a graph |
| `fears` | What the people of each town fear, week by week: how often they reckon to go short of bread and how much corn they keep for it, what they reckon to lose of a pound that is out, what banks ask, and what of it they have only heard. `--talk nobody` lives a history in which nobody hears anybody, to lay beside it; `--whose` says whose fear it is; `--moods` how far it goes together from town to town |
| `towns` | How many towns, posts and villages there are, and how far it is to market |
| `mine` | One mine from year to year |
| `matter` | What the facts come to: every good, and what cannot be made |
| `showroom` | Every piece beside a house, on one sheet |
| `sounds` | Writes every sound as a file, with a table of loudness and pitch |

**Run the smoke tests after every change:** `./smoke.sh`, or `.\smoke.ps1` in PowerShell. They
build the program and print one line for each of some fifty things that have to work: a planet, a region
from each of the three starts and one of 1900, a world and a game put away and taken up again, one thread
against eight, books that add up to the penny, a railway, a flood, a school, two pictures, every piece and every sound.
Four copies of the program share them, the longest first. Once it is built that takes four to nine minutes on 24 threads, and
twenty and more on a computer that is full of other work; `./smoke.sh picture` runs only those with that word in their
name. `cargo test --release` goes through the same list, one after another. None of them asks how
the economy fares.

**What a change did to a country** says `tools/prove.sh`, and whether it changed any history at all `tools/alike.sh`; each script in `tools/`
says at its head what it is for. Every life leaves one line of counts for each year behind, `vitals.csv`: `iso-run run` beside its sheet, a
game that is played in its folder.

`iso-run run --stopwatch` prints where the time of each year went, and what one row of each list stands for. What was found with it, and
what to change next, stands in `SPEED.md`.

## Handing it to somebody

`packing/windows.ps1`, `packing/macos.sh` and `packing/linux.sh` each build the program on their own
system and make a folder and an archive in `target/packed`: the game, how to start it, the credits,
and the licence of every library in it (`packing/licences.py`, which needs Python 3). With `-Planets`
or `--planets` the ten ready planets are made and put beside the program, so that a first game begins
at once; the archive is then some 2.6 GB. `.github/workflows/pack.yml` builds and tries all three when
somebody presses its button. Nothing is signed.

The planets on the first page are listed in `crates/screens/src/ready.rs`, with pictures in
`assets/planets`. When the making of planets changes, they are other planets: look at them again
(`iso-run look --number 21 --bare --picture ...`).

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
iso-run run --quick --number 7 --cut 120,160 --from 1900 --days 90 --towns
iso-run morning --quick --number 7 --cut 120,160 --from 1950 --plan --days 0,90
```

`--from YEAR` opens a region in a later year than 1750, for every command that lives one or takes a
picture of one. `morning --plan` then says first what came about in the years between.

Planets and games made by `iso-run` lie in `saves/trials/`, apart from the player's own. Those are
kept in `Isolated State` under the computer's folder for programs (on Windows
`%LOCALAPPDATA%`), or in a folder `saves` beside the program if there is one. The settings,
the log and a file for every fault are there too.

## What is where

| Folder | What it holds |
|---|---|
| `isolated-state-design/` | What the game is. Twenty-four pages and some pictures of the earlier version. They decide |
| `crates/` | The program, one folder for each part |
| `facts/` | Everything the world is made of and everything given about people: goods, recipes, ideas, laws, ways, crops. One more of anything is one more entry here |
| `words/en/` | Every word the player reads. No sentence stands in the code |
| `treaties/`, `open/` | What the parts have agreed; what is wrong or missing |
| `comparison/` | What real sources say (`reading/`, `numbers/`), and the earlier version beside this one |
| `archive/` | Pages that are done with |
| `saves/trials/` | What `iso-run` has made. Can be thrown away |

The parts, from the ground up. Each may use only those before it:

```
base  facts            numbers, names, chance / what can be made of what
matter  planet         worked out before a game begins
land  ways  books      three ledgers: ground, ways, coin and goods and promises
market  judging        how a price comes about / how people judge: tempers, what was lost and what ran short, shared questions
board  cost            what all can see / what a thing costs
people works fields trade building towns banks state knowing     nine parts that decide
world  record  game    a day / what has happened / histories, undo, saving
kit  drawn             the list of pieces / how they are drawn
scene  draw            what stands where / the graphics card
ui  views  screens  sound  app
```

`facts/` and `words/` are built into the program, so a change to them needs a new build.
`iso-run matter --facts facts` tries changed facts without one.

`python tools/calculator.py --serve` opens a page on which any good or building is followed down to ore, field and hours
of work in any year from 1750 to 2040, with every way there is of making it. It needs a built `iso-run`, and it changes nothing.

## Where to begin reading

1. `isolated-state-design/00-the-systems.md`: the list of what the game is made of. Then `01-the-game.md`
   and `02-principles.md`: what it is for, and the rules every other page obeys.
2. `ARCHITECTURE.md`: how the program is divided, why, and what would be hard to change.
3. `crates/board/src/lib.rs`: how nine parts work together without knowing each other.
4. The `lib.rs` of any part. It is the part's door: what it knows, what it does not know,
   and what it promises.
5. `TREATIES.md` and the folder `treaties/`: what was settled between two parts. Where the code disagrees, it is wrong.
6. `open/FIRST.md`: what stands most in the way of a good country, and `open/` for all the rest that is known to be wrong.

Whoever is going to write something also reads `BUILDERS.md`, and for the facts
`facts/README.md`. `HANDOVER.md` begins with a table of what to read for which work.

| To change | Go to |
|---|---|
| A good, a recipe, a law, an idea | `facts/`, and its name in `words/en/` |
| How prices come about | `crates/market` |
| What one kind of actor does | that one of the nine parts, and no other |
| The order of a day | `crates/world` |
| How a country stands when it opens | `crates/first_day` |
| A map view or a graph | `crates/views` |
| A page on the screen | `crates/screens/src/pages/` |
| How a thing looks | `crates/drawn` for its shape and colour, `crates/draw` for light, snow and the season. A new kind of thing begins in the list of `crates/kit` |
| A command of `iso-run` | `crates/app/src/alone/`, one file for each |

## Whose it is

Everything here may be used under the [MIT licence](LICENSE-MIT) or the
[Apache Licence 2.0](LICENSE-APACHE), whichever one prefers, as the earlier version could. The name
Isolated State is not part of that: a version of your own that you pass on should carry another name.

`crates/drawn` holds the drawn houses, works, trains, plants and animals of the earlier version, by the
Isolated State authors. The plants, the animals and the living land are by Lexi. The font is Fredoka,
under its own licence in `fonts/`.
