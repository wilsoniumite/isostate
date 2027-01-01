# For whoever builds a part

You are writing one or two parts of a game called Isolated State. This page is all you
need to know about how; the design pages you are given say what.

**What to read, before you change anything:** your brief; this page; `treaties/general.md` and the file of your part in `treaties/`, with what it names at its end; the
`lib.rs` of each crate you change; the page of `open/` on your matter. Then grep `treaties/` and `.claude/reports/` for the names of what you touch. For more there is a table at the head of `HANDOVER.md`.

## The shape of the whole

Read `crates/board/src/lib.rs` first, then the `lib.rs` of the part you are given. Every
crate's `lib.rs` is its **door**: what it knows, what it does not know, what it promises.
Everything behind a door is yours.

```
base  facts            numbers, names, chance / what can be made of what
matter  planet         worked out before a game begins
land  ways  books      three ledgers: ground, ways, coin and goods and promises
market  judging        how a price comes about / how people judge: tempers, what was lost and what ran short, shared questions
board  cost            what all can see / what a thing costs
people works fields trade building towns banks state knowing     nine parts that decide
first_day          how a country comes about, from the empty ground to the evening before its first day
world  record  game    a day / what has happened / histories, undo, saving
kit  drawn  scene  draw   pieces / how they look / what stands where / the graphics card
ui  views  screens  sound  app
```

**`isolated-state-design/00-the-systems.md` lists what the game is made of.** Whatever you build belongs to a
line of it. If you need a system, a memory or a judgement that has no line there, say so in your report
before you build one of your own.

**`treaties/` settles what falls between two parts.** Read `general.md` and the file of your part after the doors; `TREATIES.md` says which
file is for whom. Where a treaty and some code disagree, the treaty is right.

A crate may use only the crates its `Cargo.toml` names. If you need another, say so in
your report; do not add it.

## Rules of this stage

The first draft compiled on 22 December 2026 and lived its first year the same evening. The
stage now is "it is all there": every piece of the first release becomes a full implementation.
Tuning comes after, and nobody begins it by himself (`ROADMAP.md`, which also says what Stella wants of a country's first hundred years: weigh what you do by that).

### Three lanes

Your brief says which one you are in. A change that turns out to belong into another lane goes there, and is not argued away.

| | **A: the same game to the last bit** | **B: a rule of the economy changes** | **C: a plain fault, under some 50 lines** |
|---|---|---|---|
| For | a refactor, speed, tidying | whatever changes what anybody decides | a unit, a slip, an order of steps |
| Who | one agent, one crate or one door | a builder, then a second reader who tries to refute him | whoever merges, or an agent, straight in the merge copy |
| How long | two hours at the most | cut so that a first useful part is tagged within two hours | |
| Proof | `tools/alike.sh OLD NEW`, and the smoke tests of that crate. No lives | several kinds of luck against the program it goes into (`tools/lives.sh`, `weigh.py`), by the goals first | one test that fails without it, and `tools/prove.sh` at the merge as in lane B |
| Smoke tests, all of them | once, at the merge | once before you hand in, once at the merge | once, at the merge |
| What you say at the end | the three places where you are least sure: whoever merges reads those | the report, with `refuted`, `left` and `missing` | the commit message |
| How it lands | as a tag `ready/PIECE-N`, several of them together | as a branch, the parts that stand alone as tags before it | at once |

**How a refactor is proven.** OLD and NEW are two programs. Build once before you change anything, copy `target/release/iso-run.exe` into your scratch folder as OLD, and hold every later build against that one; after a merge of `main` build a new OLD from `main` itself.
The smoke tests go by what they try and not by crate: read the list at the head of `crates/app/src/alone/smoke.rs`, and `iso-run check --only WORD` runs those with that word in their name.

`alike.sh` lives a few small countries for some years, so a slip that shows only after decades gets through: the long lives of the night find it. Whoever moves or splits files goes first and alone in that crate, because moved files clash with every open branch.

### The rules

1. **You may build and run.** You have a copy of the project of your own (a git worktree):
   stay in it, build in it, commit to its branch in small steps with a message that says why.
   Never push, never touch another copy or the main folder. End messages with
   `Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>`.
2. **Others are at work on this computer.** Four threads for runs and `CARGO_BUILD_JOBS=6` are your share. For
   one quick look give a run all four (`RAYON_NUM_THREADS=4`). Whatever takes several runs, such as four kinds of luck, two
   planets, or old against new, goes side by side with one thread each (`RAYON_NUM_THREADS=1`), four at the most: threads share a run badly.
   Four first years of planet 7 took 90 seconds in a row and 65 side by side, with the same marks (24 December
   2026). Keep single runs short: a coarse planet (`--quick`), few years, a
   small region (`--region LAT,LON,120,160`) wherever it shows the same thing. Run long
   things in the background. Do not open the game's window; `iso-run view` takes pictures. What jumps or flickers while the eye or the calendar moves: film it (`roll NAME` in a `--script`) and let `python tools/jumps.py` point at the places.
3. **Mend causes.** A fault in the economy is mended where it begins, never by a cap, a floor
   or a number picked so that a run comes out well. No tuning: numbers change only when they
   are wrong in themselves (a unit, a slip, a better source).
4. **Smoke tests only.** Whether it starts, runs and saves. No test of prices, hunger, sizes of
   towns or stability, and no recorded runs to compare with. `iso-run check --all` runs them, four
   copies side by side; `--only WORD` those of your own piece while you work.
5. **Keep to your task's crates** where you can. If you must change another crate, keep it
   small and say so in your report. If a door has to change, change it and every caller.
6. An earlier version of the game stands in the folder `econsimgame` beside this one. Read it
   if your task says so; change nothing there and copy no code without being asked.
7. **Every good, trade, want, law, idea, build, way, crop, herd and map has a small picture.** Whoever adds
   one adds its line to `crates/drawn/pictures.toml`, or the smoke test names what is missing. Mostly
   `"good.new_thing" = "= good.like_it"` is enough.
8. Commit at least every twenty minutes, one cause to a commit. Merge `main` into your branch when you begin and
   before your last commit, for you know best what your side means; in between only when `main` has changed a file that you have open.
   A treaty you add has a name and no number and goes at the end of `TREATIES.md`; what is wrong and stays so goes at the end of `OPEN.md`, one line in the form that stands there. You leave
   `world::FORM` alone and say in your report that you changed what is kept: whoever merges raises it. Write scratch files only into a
   folder of your own name in the scratch folder (`D:/WS/isostate-work/scratch/`, never on drive C).
   **What is of use to others now does not wait for the rest.** A plain fault that blocks everybody, a quicker way to
   the same history, a tool, a check: put it into a commit of its own that stands on `main` alone, prove it (the smoke tests; and `tools/alike.sh BEFORE AFTER`,
   where it says that no history changes), and tag it `ready/PIECE-1`, `ready/PIECE-2` (`git tag ready/PIECE-1 HASH`).
   Whoever merges looks for these tags each time and takes such commits in by themselves; name them at the top of your report too. On 24 December
   2026 a commit that made everybody's builds three times cheaper lay finished for two and a half hours because nobody knew of it.
   **Never `git stash`.** There is one list of stashes for all copies of the project, and a `pop` takes whatever lies on top, which may be somebody
   else's afternoon. Commit on your branch what you want to put aside, or keep it as a patch in your scratch folder.
   **One run is no proof.** Hunger swings twofold with the luck. Weigh with several kinds of it, against the program your change goes into and not against
   an older one (`tools/weigh.py`, which lives what is missing; `tools/lives.sh` for a first look): on 25 December 2026 a mend was called harmful beyond doubt because it had been held against the wrong program.
   Every life writes a line of counts for each year, `vitals.csv` beside its sheet, and ends with what the years came to: the goals first, then what grew most for each head.
   Whoever adds a list that grows, a purse or a promise looks there whether it goes when its owner does.
   While you work the manager may leave a file `FROM_THE_MANAGER.txt` in your scratch folder: what has been seen of your work since, for you to check.
   It changes neither your task nor these rules.
9. **A program that vanishes or ends without a word** may have been stopped by Windows Defender and not by a
   fault: on 24 December 2026 it took a fresh build of ours for a trojan by a machine's guess and put it away
   in the middle of a run. Its log says so (PowerShell: `Get-WinEvent` on `Microsoft-Windows-Windows
   Defender/Operational`, ids 1116 and 1117). Build again and say it in your report. Do not restore what it
   put away, and never change its settings: that is for Stella.
10. No stubs, no "for now". Leave the tree compiling at every commit.

## What a build costs, and how to keep it cheap

Some six builders at a time and those who read after them share one computer, and most of what its processors did was compiling. Since 24 December 2026
`cargo build --release` is the builders' profile (head of the profiles in `Cargo.toml`): only what really is
another piece of the program is compiled anew. Seconds of the processors, all threads together, for `iso-run`:

| What was changed | before | now |
|---|---|---|
| A sum in a rule of `fields` | some 640 | 22 |
| A number in `ways` | 1,350 | 72 |
| A line in `base` | 1,875 | 59 |
| A field more in what a farm remembers | some 640 | 240 |
| A figure more on the board | some 1,300 | 480 |
| Everything of ours, in a new copy (other people's libraries: 780 more, once) | 1,760 | 1,350 |

("Some" is reckoned from a change in `building` and one in `ways`, which build the same crates; the others were measured.)

* **Build what you need: `cargo build --release -p app --bin iso-run`.** Without the last two words the window is linked as well.
* **`cargo check -p CRATE` first,** as long as there are errors to find. It costs next to nothing.
* **Do not set** `CARGO_INCREMENTAL`, `RUSTFLAGS` or a `CARGO_PROFILE_...` of your own, and never build with
  `--profile shipped` but for a figure of speed (below): each of them is another set of everything, compiled from the start.
* **Leave `target` where it is** while your piece is not in. What saves the work lies in `target/release/incremental` (some 4 GB).
  After `cargo clean` all of it is built again.
* **Do not merge main every time somebody is done** (rule 8). What others changed has to be compiled in your copy too, and
  after an evening's work of others that is nearly everything: 950 and 1,270 seconds for two merges of 24 December.
* **`iso-run check --all` costs as much as four builds** (1,000 seconds of the processors). While you work run `--only WORD`; when all of them are due says the table of the lanes.
* **What is dear is a new field** in anything that `World` holds, since all that hold a world are compiled anew
  with it (`world`, `game`, `screens`, `app`). So put the fields that a piece needs in together, and fill them afterwards.
* **Runs take a seventh longer** than with the program that is shipped (`cargo build --profile shipped -p app`, for
  `packing/` and whoever plays from the source). The history is the same to the last bit, so marks may be held against each other. Only a figure of speed
  for `SPEED.md` is taken with the shipped one, old and new alike.

## What the facts are like now

Read `facts/README.md`, `facts/KEYS.md` and the heads of the files you use. Worth knowing:

- The head of `facts/goods/chemical.toml` says what a tonne of each heavy chemical is.
  Mines can buy explosives or take longer with wedges. Keep both ways open. Code must
  take any good, recipe or idea as possibly missing, and never stop for it.
- A digging recipe is written out by depth and richness. Whoever picks one for a lode asks
  `facts::load::suits(recipe, origin, depth, grade)`; never take the cheapest recipe for an ore.
- What one unit of a want is, and how the wants' numbers are meant, stands at the head of
  `facts/people/wants.toml`. Use that formula.
- Recipes whose plant is of kind `farm` belong to whoever holds the tract (`fields`), and are
  never founded as works. Crop hours are hand hours; teams and machines are helpers. A crop
  may put nitrogen back (an amount below nought).
- The crew of a plant grows with its size to the two thirds, its other parts as `Grows` says.
- Viaducts are written at several heights (`viaduct_metre`, `viaduct_40_metre`, ...): read
  between them. Carriers with `carries_t` 0 carry no goods and those with `seats` 0 nobody.
- `Effects::times` multiplies entries without an `of` together with those for the `of` asked;
  `Effects::to` takes the last in the order of ideas, a town's before the region's.
- Land splits nothing by itself: `towns` asks `Land::split_wanted` for tracts on days of their
  own and puts `GroundAct::Split` on the tray; `Call::Split` then tells everybody.

## Rules of the world

- **Fractions may decide; only whole numbers may change hands.** `Coin`, `Amount`, `Price`.
- **The same on every machine.** Only `base::maths` for `exp`, `ln`, `pow`, `sin` and the
  like. No `HashMap`, no clock, no thread's luck. When work is split with rayon, collect
  results in the order of the ids and sum in that order. (Crates from `kit` upwards may use
  `f32` functions and clocks freely.)
- **Chance is asked for by name:** `look.luck(key, "what for")`. Never keep a generator.
- **Look at last night's board, act on the tray.** A part never reaches into another part.
- **Few decide on any day.** Large decisions once a year or so, each actor on a day of its
  own: `look.turn(key, 365, "found")`. Whoever looks up only once a week or a month asks there for `look.turn_among`: a day drawn
  out of a month falls on his weekday one time in seven, and merchants paid their owners once in seven months. Buying: a group comes to market for food every week
  and for other wants in some weeks only. Nobody acts because it is the first of January.
- **No caps, no dates, no favourites.** If something runs away, find the missing cause.
  Where a limit cannot be avoided, `base::limit::hold`, which counts it. No rule names a
  good, a town or a year. Look facts up by what they are for (a want it serves, a task it
  takes over, a `BuildKind`), not by key, unless the design page itself names the thing.
- **What is given is declared,** beside the rule that uses it, with `base::givens!`, a unit,
  an honest mark and a source. A bare number in a rule must be arithmetic or geometry.
- **Meant, promised and had are three things.** Only what is had can be eaten, spent or lent. Of 104 faults
  sorted on 24 December 2026 (`.claude/reports/systems_tried.md`) fourteen counted one of the others as had:
  a wage that was promised, coin kept for somebody else, a sale before the yarn was paid. Give a figure
  the word it deserves.
- **The first day has no rules of its own.** Eighteen of those faults sat in the plan of the first day, where it guessed
  what a part could have been asked. Whoever lays out a clerk, a field or a loan calls the function by
  which that is decided on every other day.
- **Whoever touches the first day or a purse lives 1990 as well.** `iso-run run --quick --number 7 --cut 120,160 --before 0 --from 1990 --to 1991`
  takes a minute or two, and the smoke tests do not do it. Twice on 24 December every one of them passed while the countries of 1900 or 1990
  starved in a year: the rich of 1990 have more than they
  care to spend, and a rule that made them spend it laid the country out for nurses and tutors.
- **When a town begins or ends, everything told by town goes along:** larders, purses, stores, places at work,
  leases, fields, the births of the year. Twelve faults, and thousands of dead, were something that stayed behind. `iso-run dead --days N` lists whose names stand where though they are gone (*Who is that now*, `TREATIES.md`). What happens to a works goes through its door in `works/doors.rs`, and `iso-run stands --days N` says whether all that is written of each agrees (*How a works stands*).
- **Do not let a run wait for a trifle.** A run in the books does as much as its scarcest thing allows. Things that do
  not need one another are runs of their own, and what only wears out is not waited for (`cost::needed`).
- **Not as in life? Say which of four it is:** broken, small, hard ground, or not there yet (end of `TOY.md`), and how you
  tried it. Try what you build on sensible ground (`--quick --number 5 --cut 120,160`: coal, coke, iron, limestone, 17,000 km² of land) and
  beside it on hard ground (`--number 7`: half sea, no coal). "The region is too small" can hide a fault, so it has to be shown: the thing comes when the ways are longer or
  the people more. Mend what is broken; make nothing cheaper so that it turns up.
  Worlds on which one thing alone differs, such as free land beyond a sea or none, have names: `--world two_shores` beside `--world old_shore_alone` (`iso-run worlds`).
- **Say it in keys.** No sentence for the player in the code: `Said::new("works.closed.no_buyers")`
  with its arguments. Write the English for every key you use into `words/en/<crate>.toml`,
  flat, one line each: `"works.closed.no_buyers" = "Closed: nobody bought its {0}"`. A term
  that stands on the screen also gets `"tip.<term>"`, one to three plain sentences.
- **Tell what happens, with its reason,** when it happens: `tray.tell(Happening { .. })`.
- **Fast, and also after a hundred years.** On eight cores a year of a small region (120 by 160 km, five towns or so, 200,000 to 400,000 people) should pass in 5 to 7 seconds, some 15
  milliseconds a day for everything, one of the usual region (170 by 238 km, half a million people) in about 10 at first, and one of a grown country (75 towns, 3 million people in some 6,000 groups, 15,000 works, 90,000 tracts) in a few minutes (`SPEED.md`).
  Touch only who has their turn. Keep dense tables; allocate little. Never go through a list for one row if the list grows with the years: what follows from last night's board is worked out once a night.

## What the wares are counted in

| Ware | Amount 1 is | Price is | What a trade becomes |
|---|---|---|---|
| `Good` | one measure | pounds each | goods change hands at once, and coin with them or a promise of it in some months (`Terms::Trust`) |
| `Hours` | one hour a day, every working day | pounds an hour | a `Job`, paid weekly |
| `Room` | one room | pounds a month | a `Lease`, paid monthly |
| `Ground` | one square metre | pounds a year | a `Lease`, paid by the quarter |
| `Loan` | one pound | pounds a year for it, 0.05 being five in a hundred | a `Loan` |

`world` carries out trades and writes the deals; parts read them from the books and hear
of them in `Done`. Purses and stores belong to a town, and a market serves only purses and
stores of its own town. A merchant who buys elsewhere keeps a purse and a store there too,
and moves coin and loads between his own.

Farms are `Party::Farms(town)`: one purse and barn for the farm that hires, in each town, while
families work a part of every tract for themselves and have what it bears (design page 14, *Ground of one's own*);
`fields` decides tract by tract. Works belong to firms; firms, farms and banks belong to
groups through `Terms::Owned`. Something being built has a purse and a yard of its own,
`Party::Project`. New parties ask for a purse with `BookAct::Open` and can act from the day
after they hear `Call::Opened`.

## How it should read

**What the player reads uses the ordinary words of economics** (Stella, 26 December; design page 18): labour, transport, profit, supply, demand, shortage, expensive, average, zero, and *you*. Our own words stay in the code.

Plain words, in the code: `works`, `purse`, `shelf`, `reach`. Comments say
why, not what. The designer, Stella, reads some of this herself, and so will builders who
know nothing but what they have just read.

Take the freedom you are given. Where a design page says **Open** or carries a †, decide,
do the thing you think best, and say in a comment what you chose and why.
