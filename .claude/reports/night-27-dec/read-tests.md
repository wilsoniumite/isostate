# read: tests

## Verdict

The checks on whether the program is sound are good and must be kept: the books that must balance every month, the bit-exact marks, one thread against eight, a world put away and taken up again. The checks on whether a long game goes well do not exist as something that anybody reads.

A change today passes 53 smoke tests (370 to 530 seconds in the last four merges, 1,000 to 1,300 processor seconds) and then `prove2.sh`, which took 30 to 38 minutes in each of its last four runs. For a change to the economy those 35 minutes live five years at most, nearly all on small regions of 200,000 to 400,000 people. They compare five figures, three of which are hunger or deaths.

The slowing was not missed for want of an instrument. The run of fifty years on 25 December printed "161.58 s a year; the slowest, 1789, took 446.83 s: over the bar of six seconds" on line 29,181 of a printout of 31,998 lines. The report made from it (`fifty_years.md`) copies twelve columns and leaves out the seconds. All 12 runs of 26 and 36 years on 26 December ended with the same sentence, which had stopped meaning anything because the first year is over that bar too.

The dead purses were missed for three reasons. The table that counts rows is printed only with `--stopwatch` and was read on runs of one to seven years. The list "What belongs to somebody who is no more" leaves out empty purses on purpose. And every check of a later century opens a fresh country of 1900 or 1990, in which nothing has piled up yet.

The large faults Stella found herself have one pattern: they need decades, and they stand in a figure that is not on the page. The coin in the menders' yards, the horse at 618,791 pounds and the stop in 1816 are of that kind. The rye bubble even ran in the first year of the very country and luck that every merge lives (planet 7, luck 1), and no price is on that page.

So little new measuring is needed. What is needed is one short page of counts that every life writes, a few lives of a hundred years each night, and about ten minutes for each merge instead of 35. I read code, logs and tables; I built and ran nothing apart from the list of figures.

## Strengths
- The books are checked at the end of every month in every run, by command or by a player, and the world stops when they do not balance. This is never switched off and has kept a whole class of faults out.
- The same history to the last bit is a real promise here. There are marks for each year (`run --marks`), a smoke test of one thread against eight, two on putting away and taking up, and `iso-run same`, which names the first day, the part and the figure that differ. The speed work of 24 and 25 December rested on it.
- `weigh.py` holds two programs against each other over several kinds of luck and says whether the difference is more than luck. For a large change it speaks clearly: own_measure gave deaths t -7.1 and -46.6, and works t +5.7 and +9.6.
- Smoke tests say in one plain sentence with figures what they saw, so a passing test can still be read. Several were written from a real fault: coin that lies still, mad prices, the echo of rye.
- The stopwatch can go by what each thread really did (`--work`), so it can be used on a full computer, and there are 113 named steps in the code.
- The record already holds 281 figures over time, among them nearly everything her four goals need: `wild_land`, `on_farms`, `in_use`, `investment_share`, `power_steam`, `idea_use`, `price_level`. Each can be a column of `iso-run run` today.
- `pack.yml` tries the packed program with all smoke tests on Windows, Mac and Linux before anything is hung on a release.
- `iso-run opened`, taken into the merge copy tonight, takes a played game apart and lives it again with all that its player did. So every game of Stella's can become a world to test on.
## PROPOSAL T1: Everything that lives a world writes one short line of counts for each year, and the game on Stella's computer does so too.
(worth 5, half a day, correctness, history stays the same)

**Why.** The figures that would have shown both faults exist and lie where nobody looks. Seconds a year are the second column of every sheet of `run --out`. On planet 5 they went from 46 (mean of the first three years) to 279 (mean of the last five) in fifty years while people grew by 1.57. On planet 7 they went from 26 to 71 while people grew by 1.8. Neither `weigh.py`, `beside.py` nor the report on the fifty years reads that column. Rows of purses and promises are printed only by `stopwatch::lists`, only at the end and only with `--stopwatch`. By that same table the standing purses for each living party (groups, works, firms, projects) were 2.4 after one year of a small region (8,148 for 3,448) and are 31 in her 1854 (1,380,673 for 44,608). Such counts do not depend on how busy the computer is, which seconds by the clock do. The log of the game itself says nothing of pace or size (`crates/app/src/window.rs`), so the only games that last a hundred years leave no trace of their health.

**How.** (1) A new file `crates/app/src/alone/vitals.rs` with `struct Vitals` and `fn of(&World, &Record, spent) -> Vitals`, about 25 numbers in four groups.
- Land: `wild_land`, `fields`, `country_people`, towns.
- New ways: `ideas_anywhere`, and one new measure in `record/src/list/others.rs`, the sum of `idea_does` over the sum of `idea_could`; hands beside steam, engines and wire.
- Works: `works_count`, `in_use`, `investment_share`, things finished and things at a stand.
- Out of the fields: `on_farms`, people in the streets beside all people, `works_hands`.
- Guards, not goals: `hungry`, deaths, `price_level`, the dearest good beside its cost (`dear.rs`), `coin_stuck`, limits that decided something.
- Health: thread seconds a day, rows and standing rows of purses, stores and promises for each living party, purses of parties that are gone (empty ones too), megabytes of a kept year, most memory held.
(2) `run` writes it as `vitals.csv` always, without a flag, and prints at the end five lines that say what grew most for each head since the tenth year. The bar of six seconds is replaced by that ratio, since a bar that is always broken is not read.
(3) `game/src/life.rs` hands the same row to the cellar at each year's end, into `vitals.csv` in the game's folder, and `app` puts one line into the log.
(4) `run.rs` lines 575, 576 and 596: count empty purses and stores of the dead as well.

**Risk.** Small. Counting rows costs a pass over the books once a year, about a second in her region and next to nothing in a small one. Weighing a kept year needs it to be written, which the game does anyway; `run` should take the weight only every fifth year.

## PROPOSAL T2: Before the refactors begin: a second mark that says the same history although it is kept in another form, and a late country to try it on.
(worth 5, half a day, easier to change, history stays the same)

**Why.** Tonight's refactors will be judged by `alike.sh`, and it cannot judge them. `World::fingerprint` is taken over the bytes of `keep_year` (`world/src/lib.rs:361`), and the first four of those bytes are the number `FORM` (`world/src/kept.rs`, `keep_year`). So a refactor that moves, drops or adds one kept field, or only raises `FORM`, gives another mark for every year although nobody in the country did anything else. `FORM` has reached 50 in five days. And `alike.sh` lives six first years, in which hardly anybody has died, closed or moved, so a mistake that shows only among old, closed and joined things passes it.

**How.** (1) The record already makes such a mark. Every page has a name made from all 281 figures at every place and from the page it builds on (`record/src/fold.rs:66`). Give `Record` a public `fn name(&self)` and let `run --marks` write it as a second column, `told`, beside `fingerprint`. Add a coarser one over region and towns only, for refactors that number works or groups anew.
(2) Leave the four bytes of `FORM` out of `World::fingerprint`. As far as I found only `iso-run` asks for it.
(3) `alike` then answers one of three things: the same to the bit; the same as far as anything is told, kept otherwise; another history from this year on.
(4) Add two late countries: small planet 5 and small planet 7, put away in 1800 by the program before the refactor and lived on for sixty days by both. Where the form changed the new program cannot open the old one's world, so both programs live the fifty years by themselves during the night and the morning compares the column `told`.
(5) As a gift the second mark should be alike on a Mac, because its figures are rounded; then `pack.yml` can compare the three systems by itself (see faults).

**Risk.** The record rounds its figures, so a difference in the last bit shows some weeks later than with the exact mark. Keep the exact mark for cuts that leave the form alone.

## PROPOSAL T3: Seven countries live as long as the night allows, and one page of forty lines is read before anything else in the morning.
(worth 5, half a day, correctness, history stays the same)

**Why.** Nothing that a merge or a version passes lives longer than five years, but for what somebody starts by hand. All the large faults of the last days took decades: coin in the yards (seen in 1815), a horse at 618,791 pounds (1826), a share of 1.009 that stopped the world (1816), prices that rise tenfold in twenty-five years, the slowing. Stella found the first three and the last by playing. ROADMAP.md already says that long lives run at night, are read and hold up nothing, but only after the list of features is closed; that is tonight, more or less. The cost is known: on one thread, on a busy computer, 36 years took 4,644 seconds on small planet 5 and 2,552 on small planet 7.

**How.** `tools/night.sh` in the repository builds main once and starts these:
1. Small planet 5 from 1750 to 1850: coal, coke, iron, free land.
2. Small planet 7 to 1850: no coal, half sea.
3. Small planet 5 with `--start settled`: full land.
4. The cool country (planet 5 at 48,-20): poor soil.
5. New land with settlers on planet 7.
6. Small planet 5 from 1850 to 1900.
7. Stella's own hot lands, whole and with her settings, on twelve threads for as many years as fit; every second night with her 73 edits (`iso-run opened --live`).
One thread each for the first six, eighteen in all. All write the sheet of T1 and put the country away at 1775, 1800 and 1825 (the last two nights are kept). Then `iso-run vitals night/` makes `night.md`: a block for each world with a column for each decade and rows by her four goals, then guards, then health. Above it stand the three figures that moved most since the last night, and the red lines. A red line is never a level and never a test of the economy. It says that something has grown for each head, or for each living party, by more than half within ten years: rows of purses, of promises, thread seconds a day, megabytes of a year, the price level. Write into HANDOVER.md that this page is read first, and hand it to `zoom-out.js` in place of the runs made by hand. It holds up no merge.

**Risk.** The night is wanted for builders as well, and eighteen threads are three quarters of the computer. If it is too much, worlds 1, 3 and 7 are the ones to keep. A page that is red every morning will not be read, so a known red line carries the name of the piece that is to mend it.

## PROPOSAL T4: The smoke tests are shared out by a queue and not by every fourth, and the slow ones run only before a merge.
(worth 4, an hour, quicker work, history stays the same)

**Why.** `check --all` gives each of four copies every fourth test (`smoke.rs:491` and `514`). In the check of `coal` the four had 304, 210, 500 and 280 seconds of work, so everybody waited for the third: 520 seconds, where 324 would do. In the check of 0.17.1 it was 237, 154, 358 and 234: 372 seconds, where 246 would do. Eight of the 53 tests take more than half of all the time (726 of 1,294 seconds; the railway alone 205, 1900 134). Two alarms, mad prices and the echo, each live the same half settled country for two years by themselves. The help and README.md still say "about a minute".

**How.** (1) In `side_by_side` the copies take the next test from a list ordered by what each took last time. A copy claims one by creating a file with `create_new` in the shared folder that is there already; some fifteen lines. The order is kept in a small file beside the program, and a test without a time goes first.
(2) `struct Smoke` gets a field `when: Always` or `when: Merge`. `check` alone runs the 45 quick ones (568 seconds of work, about two and a half minutes with four copies), `check --all` all of them.
(3) `no_mad_prices` and `no_echo` become one life with two watchers.
(4) `crates/app/tests/smoke.rs` becomes one test that goes through `smoke::ALL`, so that no name has to be written twice.
(5) Put the true times into the help and README.md.

**Risk.** None for the game. Tests write files under the number of their process, which stays so.

## PROPOSAL T5: A merge is judged in about ten minutes on six countries by her four goals, and six kinds of luck are weighed only when a rule of the economy has changed.
(worth 4, half a day, quicker work, history stays the same)

**Why.** `prove2.sh` took 30, 36, 38 and 35 minutes for its last four merges and lives some 8,000 to 9,000 thread seconds beside the smoke tests. For three of the four no line had a t above 1.3 either way: 35 minutes to say that nobody can tell. The one large change, own_measure, showed at once. Its five figures are alive, hungry twice, deaths and works (`weigh.py`, `K`), so towns, new ways, prices, investment and speed could go anywhere unseen. In the runs of `coal` the fifth year took 102 seconds for 53 in the first on planet 5 and 65 for 35 on planet 7; it stands in the sheets, and nothing prints it. The script also ends well whether or not a test failed.

**How.** `tools/prove.sh NAME BEFORE`, side by side:
- Build (77 seconds the last time but one).
- `check --all` with the queue of T4.
- Six lives on one thread: planet 5 and planet 7 from 1750 for five years; planet 5 settled for five; the cool country for five; planet 3 from 1900 for two; and the first year of Stella's whole region on eight threads.
- One table from the sheets of T1, before and after: land, new ways, works, out of the fields, then guards, then health.
It ends with an error when a test failed or when the health of a country is more than a tenth worse in counts. Only when the merge says that it changes a rule of the economy does `--weigh` add six lucks on planets 3 and 5, and `weigh.py` then goes by the figures of T1. A speed piece or a refactor runs `alike` (T2) in place of the lives. New land, 1960 and 1990, the walk through the first minutes and the pictures come before a version, with `--version`.

**Risk.** One luck for each country hides a middling harm until the night's page or the next weighing shows it. So the night's page has to be there first (T3).

## PROPOSAL T6: One life with several watchers in place of 34 commands that each live a country of their own.
(worth 4, a day, quicker work, history stays the same)

**Why.** 34 commands, some 10,400 lines, have their own loop over `world.day` and can say only what they themselves count. Whoever has two questions about 1795 lives forty-five years twice. `fifty.sh` did just that: `ventures` and `run` lived the same fifty years of planet 5 with the same luck side by side, 8,079 seconds for the one whose time is known, to get two printouts. Only `coin` and `worth` can put a country away for others to take up (`--keep-at`); `run`, the command that everybody uses, cannot. On 25 December four investigators each built the same tool in the same half hour (`zoomout4.json`), because none of the commands can be put beside another.

**How.** (1) `alone/life.rs`: `struct Life` (setup, edits, how long, `--take-up`, `--keep-at`, record) and `trait Watcher { fn begins(&mut self, &World); fn day(&mut self, &World, &Done); fn month(..); fn year(..); fn ends(&mut self) -> String }`. The one loop stands in `Life::live`.
(2) `run` becomes `Life` with the watchers `sheet`, `vitals`, `stopwatch` and `news`, and gets `--keep-at`.
(3) `coin`, `worth`, `gaps`, `dearth`, `ventures`, `unmade` and `loans` become watchers: `iso-run coin` stays as it is, and `run --watch coin,gaps,ventures` lives once for all three.
(4) The other commands follow when somebody has them open anyway.
(5) The alarms of the smoke tests are the same watchers, so an alarm that lives two years by day lives a hundred at night. That is what OPEN.md asks for where it says that the alarm of mad prices lets the old program pass.

**Risk.** Middling. Several commands switch on a listener before the country begins (`echo::listen`, `streams::begin`, `World::listen`), so a watcher needs a step before the beginning. Convert the first seven, hold their printouts against the old ones, and stop there if the shape does not fit.

## PROPOSAL T7: The ten scripts that carry the work come into the repository, and the scratch folder is cleared.
(worth 3, half a day, clarity, history stays the same)

**Why.** How a merge is proven lies outside git, in a folder with 93 scripts, of which some ten are general and 28 are named after one release, one night or one page of notes. If that folder goes, or the next session is on another computer, the way of working goes with it. HANDOVER.md still lists `prove.sh` beside `prove2.sh`. `weigh.py` does again what `iso-run compare --coin` was written for, and no script I found uses `compare`. The scratch folder holds 213 GB and the copies 36 GB; 86 old programs take 6.3 GB. `later.sh` writes its printouts under names without the program's name, so two proofs at once write over each other.

**How.** A folder `tools/` with `prove.sh`, `night.sh`, `alike.sh`, `ready.sh`, `under_way.sh`, `keep.py`, `number_treaties.py` and `release.sh` (from the eight `release0*.py`), all paths taken from one line at the head. The sums of `weigh.py` go into `iso-run compare`, so it takes several pairs of sheets and says t. Every program is kept under the first letters of its commit, with a file that says which. `tools/clear.sh` lists what is older than three days and is neither a version nor the last three programs, and deletes only when told to. Two pages change with it: HANDOVER.md (the table of scripts) and BUILDERS.md (rule 8 names two of them).

**Risk.** Deleting cannot be undone. Copies of Stella's own games (`stella1816`, `stella1822`, `hot-lands`) and folders that a report names must stay; let the manager read the list once.

## PROPOSAL T8: Commands that three people wrote for one question become one.
(worth 2, a day, less code, history stays the same)

**Why.** Three investigators of one evening each brought a command for what is wanted and not made. `wanted`, `stuck` and `unmade` came in with one merge on 25 December at 01:31, 1,018 lines together, and the first two were never touched again. Food has four (`chains`, `food`, `dearth`, `hungry`, 1,357 lines), houses three. `chains`, `founding`, `mine`, `taking` and `purse` have not been changed since 23 and 24 December, and I found next to no script that calls them. The cost is moderate: they are compiled and mended along with every change of the board, and whoever is new reads a list of nearly fifty names without knowing which to ask.

**How.** After T6, and only as watchers. `wants` out of `wanted`, `stuck` and `unmade`: per good what is asked for in vain, who waits for what, where the chain ends. `food` out of the four, with hunger as one of its tables. Before one is dropped look into the last week's printouts for who used it, and drop it if nobody did. In the list of `iso-run help` stand five groups: live and measure, look at a question, try a part alone, planets and pictures, checks.

**Risk.** A question that was answered once has to be asked again some day, and git still has the old command. Do not do it before T6, or the work is done twice.

- FAULT crates/app/tests/smoke.rs:21: `cargo test --release` must fail since 24 December, 12:08 (commit 6bd8fe306): the test asks for "ten small landscapes, a sensible line on each", and the check has been called "twelve small landscapes" since then. Nobody has noticed, so nobody runs it. README.md says that it runs the same tests as `check`; it names 12 of the 53. (certain from reading both files; I did not run it)
- FAULT crates/app/src/alone/run.rs:575: The list "What belongs to somebody who is no more" leaves out purses without coin and stores without goods, which are what fills the books. So the one printout made to find what the dead leave behind says next to nothing about it. (certain (also lines 576 and 596))
- FAULT crates/people/src/passing.rs:577: When a family that is gone still has a coin, a good or a claim on the day its purse is to be closed, `books::close` answers no without a word, and `people` has already struck it from its list and never asks again. `banks` looks each time and asks again. This is probably one source of the purses that stand for ever; the copy `hot-lands-health` is measuring it tonight. (certain that it is not asked again; how many purses come of it I have not counted)
- FAULT crates/app/src/alone/smoke.rs:514: The tests are dealt out as every fourth to each of four copies, so one copy had 500 of 1,294 seconds and the whole check waited for it. (certain; added up from check-coal.txt, check-echo.txt and check-0171.txt)
- FAULT crates/app/src/alone/smoke.rs:730: The alarm for mad prices lives two years, and the program that it was written against passes it, as OPEN.md:41 says itself: that price took a dozen years to run away. The alarm for coin that lies still also lives two years. (certain for the prices, by our own note; for the coin likely, since the yards had 17 in a hundred only in the fifth year by the comment there)
- FAULT .github/workflows/pack.yml:38: The three systems are to give the same figures, and nothing compares them: each prints its sheet into its own log, and somebody would have to lay the three side by side. A version goes out if all three merely ran. (certain (also lines 54 and 73))
- FAULT crates/world/src/kept.rs:208: The mark of a world begins with the number `FORM`, so raising that number alone makes every year of every country another history in `alike.sh`. (certain from the code)
- FAULT SPEED.md:179: The page on speed says in its short summary that later years no longer get slower and slower. Higher up the same page says that on planet 5 they still do, and the fifty years of 25 December took six times as long at their end as at their beginning. (certain)
- FAULT crates/app/src/alone/run.rs:78: The help says that all smoke tests take about a minute, and so does README.md:92. They took 203 to 532 seconds in the last complete checks. (certain)
- FAULT D:/WS/isostate-work/scratch/manager/later.sh:4: `later.sh` writes to `y-PLANET-YEAR.txt` whatever program it is given, so two proofs at the same time write over each other; `later2.sh` was made to get round it. (certain)
## Leave alone
- The month's check of the books costs little (0.055 seconds in her region of 1854) and must never become a thing that one can switch off, also not for speed.
- The exact mark, bit by bit, stays beside the second one that I propose. It is what makes a cut for speed safe, and it finds what a rounded figure hides.
- No test of prices, hunger or sizes of towns, and no recorded histories to compare with. Every large feature still moves all of them, and Stella has said why she does not want them. My red lines ask only whether something grows without end for each head, and they stop no merge.
- Six kinds of luck and the t of `weigh.py` look wasteful and are right for a change of the economy. One run is no proof here, as 25 December showed. Only the habit of doing it for every small mend should go.
- The 1,800 lines of `smoke.rs` in one file look long. Each test is by itself, most are 20 to 40 lines, and nobody loses time by it. Splitting it would bring nothing.
- The long sentences that passing tests print, with their figures, look like chatter. They are the only place where one sees that a test still tries what it was written for.
- The smoke tests that need no world at all (losses, hunger, barns, notes, promises) are close to unit tests and take 0 to 1.5 seconds. Leave them where they are; moving them into their crates would only spread them.
- The lives of a hundred years do not belong on GitHub's computers. They would be slower there, cost minutes and be read by nobody.
- The switch that has every law hold needs no command of its own in `iso-run`: by the code it is a given number, so `--given LAWS_FORCED=1` should do it in every command, and it already has its smoke test.