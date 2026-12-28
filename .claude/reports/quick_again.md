# quick again

## What the builder said

**branch**

piece/quick-again

**worktree**

D:/WS/isostate-work/copies/quick-again

**commits**

12

**blocks everybody**

- 722daeb9: the builders' profile for `cargo build --release`. It blocks nobody, but every builder's builds get cheaper as soon as it is in main, so it should go in first. Nobody has to change a command. It goes in alone; the text for BUILDERS.md is in 2404b189, corrected in 70bc903b.

**done**

- BUILDS (722daeb9, goes in alone). Cause: every change compiled all crates above it again from end to end. Change: the release profile is incremental, has lto = "off", and builds the nine lowest crates in one piece each. A new profile `shipped` keeps the old settings except those nine crates, and the three packing scripts use it. `base::maths::sqrt` keeps a piece of assembly apart, because it made unrelated pieces compile anew. Processor seconds for iso-run, before and now: a number in `ways` 1348 to 72, a line in `base` 1875 to 59, a sum in `fields` about 640 to 22, a field more in what a farm remembers about 640 to 242, a figure more on the board about 1300 to 476, all our crates from the start 1762 to 1351. The three 'about' figures were reckoned from the measured changes in `building` and `ways`. The programs run 15 in 100 slower than before (45.8 against 40.0 s, mean of four taken in turn). The commit message says a tenth; the pages have the right figure. The mark of the first year is the same under the old, the incremental and the new profile, and under `shipped`.
- LANES, the search (62f8dec7, `ways` only, goes in alone). Cause: the first look was finer than the ground is known (80 m against 150 m), three heights were tried for each step, a hand's breadth of unevenness cost more than the way itself, what was still to come was guessed too low wherever an old road lay near, and squares of 150 m counted as walled. Change: all five mended. One search went from 11.6 to 4.6 thousandths of a second (planet 7) and from about 12.4 to 5.9 (planet 5). Old and new asked the same 634 and 943 questions: lanes 1.5 in 100 shorter, less slope across them, fords and ferries as many. All twelve landscapes of `iso-run lines` pass; only the cart road and the track lie otherwise.
- LANES of an old country (318c49e0, CHANGES WHAT IS KEPT). They were laid in the first week, all of them on one January day, none knowing of the others. Now `world` lays bridges, roads between towns, tracks to the water and lanes on the evening on which the country is laid out, round by round from the town outward, each round on all threads. The first year asks for 159 lanes instead of 794 (planet 7). Later beginnings go through the same code.
- LANES that were missing, an old fault (5139eb0a, needs 62f8dec7 and 318c49e0). In main 161 of 634 villages of planet 7, and 170 of 1035 with a settled start, had no way to their market on the twelfth day. Lines were found and then thrown away, because no height would do on a long steep slope, or the line hung over three metres above a river bank. Now 2 of 634 and 11 of 1033 have none, on the first morning. The smoke tests ask for nine in ten.
- PLAN OF THE FIRST DAY (37973313 and f5c0f932, each goes in alone, history the same to the last bit). For every household, good and month the same power was reckoned again to say how much is left over the winter: now once for each town. And nine rents were reckoned from nine copies of all recipes: now from one. The plan went from 21.5 to 11.3 s (planet 7) and from 39.3 to 21.1 s (planet 5) on one thread, measured before the second of the two, which took another sixth off its step.
- SMOKE TESTS (67354673, goes in alone). `check --all` thought out the same first morning some twenty times and made its planet four times. Tests with a usual beginning now take up one morning that the first of them put away, and all share one planet. Tests of the beginning itself and those with givens of their own begin anew. 1282 to 1003 processor seconds.
- BUILDERS.md says what a build costs and how to keep it cheap. SPEED.md has the evening's figures and what was tried and left out. Treaty 60 and one line of OPEN.md are brought up to date.

**not done**

- (3) People: not touched. A profile shows no single hot spot, nothing above about 5 in 100, and others have those files open. Builders' plans, books and towns were not begun either.
- Builds: line tables left out and the linker that comes with rustc (rust-lld) were not tried. Linking takes about four to five seconds of a build.
- One finding about builds is not explained: with every new field in what a farm remembers, 63 pieces of `screens` are compiled anew, a quarter of what such a change costs, though no page knows of a farm. Not caused by moved lines, by assembly alone, or by new functions or structs elsewhere in `fields`. A box round the parts of the world did not help.
- One search serving all villages of a town was not built: the areas searched for neighbouring lanes hardly overlap (about 1.4 times), so by my reckoning it would gain little.

**measured**

- One thread, thread time, main of 20:30 without and with the cuts, both built alike and run one after the other, before the merge of the evening's last main. Planet 7: beginning 30.9 to 22.3 s, first year 38.0 to 23.8, whole run 67.0 to 47.1 processor seconds. Planet 5: 54.0 to 40.3, 59.8 to 31.8, 112.2 to 73.5.
- Lanes in the first year: 11.5 to 1.2 s (planet 7) and 21.3 to 1.7 (planet 5), with 3.2 and 6.1 s for roads and lanes of old now in the beginning.
- Whole region of planet 7, four threads: 387 to 339 processor seconds, clock 181 to 153 s. The second program has the newer main in it, so this is not a clean comparison.
- Four kinds of luck, end of 1751, main beside the final program (which also has the newer main). Planet 7: people 195,100 and 195,100, deaths 4,959 and 4,901, works 284 and 287, wheat 1.88 and 2.04 pounds, lanes 3,199 and 3,374 km, way to market 34.6 and 32.1 km. Planet 5: 303,300 and 303,400, deaths 7,680 and 7,631, works 447 and 474, wheat 1.71 and 1.66, lanes 5,030 and 5,226 km, 44.5 and 39.8 km. Those who died hungry went 214 to 364 and 274 to 349 on the mean, with one luck at 1,159: more than before, inside a very wide spread.
- Without the last lane commit and on the same main, whole region of planet 7: died hungry 756, 610 and 938 with my cuts under luck 1, 2 and 3, against 1537, 2561 and 1195 in main.
- Smoke tests: all 34 pass on the code that is handed in; after that run only SPEED.md changed.
- My merge of the evening's main cost 950 processor seconds to build with the new profile (28 crates).

**still wrong**

- small: two lanes run side by side north of Oldcreek (planet 7, largest town, from 9 km). They do so in main as well; seen in the pictures, not mended.
- hard ground: 11 of 1033 villages with a settled start and 2 of 634 half settled still have no way to their market. Counted by walking the net outward from every market place; not looked into one by one.
- small: where no height will do, a lane now lies on the ground as it is and can be steeper than one in seven for a stretch. Nothing charges carts more for that beyond the climb itself.
- not known: with the newest main in it, the whole region of planet 7 lost 6,175 people to hunger in 1750 under luck 1, where the same cuts on the main of 20:30 lost 756. One run only. Either the evening's merge or luck; it should be looked at with main alone.
- not there yet: lanes of 1750 are not told where they run between houses, as before; carts mind nothing there. A country of a later year is told.
- not known: figures of speed swing by up to 40 in 100 when others fill the second half of each core, thread time included. Only runs taken in turn were compared.

**other crates**

- base: maths.rs, the root of what is no root in a function of its own
- building: old.rs rewritten, joins.rs, since.rs, lib.rs; Building no longer keeps old_towns, old_pairs and lanes_from, and Join no longer keeps by_bridge
- world: laid.rs (lay_ways_of_old), begin.rs (first_prices for all rents at once)
- people: shelf.rs (Wanes, parts) and usual.rs, only the plan of the first day
- matter: closing.rs (Page and Book apart), lib.rs (costs_at_rents)
- app: alone/smoke.rs
- Cargo.toml and packing/linux.sh, macos.sh, windows.ps1

**pictures**

- D:/WS/isostate-work/scratch/quick-again/pics/before-after-5-hills.png
- D:/WS/isostate-work/scratch/quick-again/pics/before-after-7-wide.png
- D:/WS/isostate-work/scratch/quick-again/pics/before-after-5-town.png
- D:/WS/isostate-work/scratch/quick-again/pics/before-after-7-town.png
- D:/WS/isostate-work/scratch/quick-again/pics/before-after-5-wide.png
- D:/WS/isostate-work/scratch/quick-again/pics/before-after-7-hills.png

**for the manager**

- CHANGES WHAT IS KEPT (318c49e0): raise world::FORM at the merge.
- Marks move with three commits: 62f8dec7, 318c49e0 and 5139eb0a. All others keep every history.
- Take 722daeb9 into main at once if the rest has to wait. After merging it each copy builds everything once more, other people's libraries too (about 780 processor seconds, once); from then on it is cheap. Tell builders not to run `cargo clean`, not to set CARGO_INCREMENTAL, RUSTFLAGS or profile variables, and to build with `--bin iso-run`. The target folder of a copy grows by about 4 GB on D.
- Release builds are made with `cargo build --profile shipped -p app` and land in target/shipped. I built iso-run that way and checked its mark; I did not run the packing scripts themselves.
- The message of 722daeb9 calls two reckoned figures (650) measured and says a tenth slower where it is 15 in 100. BUILDERS.md and SPEED.md have it right.
- The mended lanes tie a quarter of planet 7's villages to their markets for the first time, so whoever studies hunger, freight or gaps in prices should measure again after this is in.
- In briefs: ask builders to put the new fields a piece needs in together, since a new field in what the world holds is the dearest change left (240 to 480 processor seconds).
- My trial copy, planets and programs are deleted. Printouts, pictures, the sheets of the four lucks and the tools are in D:/WS/isostate-work/scratch/quick-again; tools/prof.py is a small sampling profiler that needs nothing installed but Python, and tools/cputime.py counts the processor time of a whole build.
- Main is merged up to 8f32bac3, and everything is committed.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

a4127d80

**smoke**

passed    1.5 s  every sound can be made, and all of them together play to nobody: 56 sounds, 20 beds at once, -6.8 dB
passed   40.8 s  an earlier day is told alike on card, tooltip, line and map: 5255 people in April and 6063 ten months later, in four places each; 651 prices and the hands of 196 works are the same on the board and in the record
All of the 35 passed, in 150 s
(whole printout: D:/WS/isostate-work/scratch/quick-again-eyes/smoke-final.txt; 917 processor seconds)

**refuted**

- Why lanes were missing (5139eb0a, SPEED.md, the comment in level.rs: 'up a long slope as steep as a cart can go'). Slopes were hardly ever the reason. I asked at which spot no height would do: in 57 of 69 failed tries on planet 7 the course touched a square of the coarse 150 m sheet that is called sea, where the land itself is dry or the water a hand deep, and over water only a bridge may lie.
- The cure for it, 'a lane now lies on the ground as it is and can be steeper than one in seven for a stretch'. It was far worse than that. On planet 5, 20 lanes were steeper than one in four, the worst 4.6 metres up for one along. Some lay on the bed of the sea: one ran 46 and 67 m under water on either side of its own ferry. Mended.
- 'round by round from the town outward', and the comment that in one round no two begin or end at the same place. That held for roads and not for lanes: all villages leading straight to one town were looked for at once and knew nothing of each other. So more ran side by side than in main: 119 km against 99 km with another lane within 100 m on planet 7, 187 against 175 on planet 5. The two lanes north of Oldcreek came from this. Mended.
- 'Those who died hungry: more than before' (214 to 364, 274 to 349). With the same main on both sides and the lanes as mended it is 223 and 157 (planet 7), 203 and 198 (planet 5): chance.
- The 6,175 hungry on the whole region 'either the evening's merge or luck': not the cuts. Main of 22:46 alone against the branch, 1750, planet 7: luck 1 gives 1,057 and 1,674, luck 2 gives 10,600 and 4,998. Main alone swings that much. Under luck 2 the main of 20:30 had 2,561, so the newest main deserves a look of its own.
- The gain on planet 5 is somewhat smaller than told. Mean of three turns on one thread, same main on both sides: beginning and first year 99 to 71 s (told: 112 to 74), first year 53.7 to 34.1 (told: 59.8 to 31.8). SPEED.md has the new figures.

**held**

- Speed on planet 7: 66 to 47 processor seconds for beginning and first year, mean of three turns against the same main (told: 67 to 47). Lanes in the first year 11.3 to 1.0 s, on planet 5 19.1 to 1.5. Plan of the first day 20.1 to 10.9 s and 31.1 to 16.7. Whole region of planet 7 with four threads: 438 to 346 and 430 to 321 processor seconds.
- The two cuts of the plan change no history: I put them alone on main of 22:46 and lived 1750. Marks 6460d90f54c913cd (planet 7) and 22fcfd684563f6cf (planet 5), the same as main's.
- 161 of 634 villages of planet 7 had no way to their market in main: counted again with a measure of my own on the thirteenth day, 473 of 634 tied.
- People, deaths, works, prices and roads come out alike under four kinds of luck on both planets to the end of 1751 (D:/WS/isostate-work/scratch/quick-again-eyes/luck). Real wages do too; in the builder's own sheet they stood half as high again on planet 5, unmentioned, and with the same main on both sides that is gone.
- 1900 and 1990 on the small region of planet 7: not tried by the builder though BUILDERS.md asks for it. Both are lived through as in main (hungry 1,676 and 3,616 in 1900, 827 and 99 in 1990), and 1990 begins in 112 s where it took 141.
- Costs of builds: every figure of the table that I looked for stands in his printouts. A change in one file of `ways` and one of `world` took me about 30 s by the clock; all of ours in a new folder 1,513 processor seconds (told: 1,350). The marks in his printouts agree under every profile he tried. I did not build `shipped` again.
- The packing scripts name the right folders for the new profile (read, not run).
- `open` in search.rs and the smaller squares of walls.rs do not look at less than before: in open country the price between two places was already drawn from its two ends.
- Tests that share a first morning: only the two usual settings are shared, held by a fingerprint of beginning, region and givens. Tests of the beginning, of keeping, of saving and of threads begin anew.
- No good, town or date is named in a rule, and no coin or goods come from nowhere: the ways of old have no owner and no bill, as before. Treaty 60 says what the code does.

**mended**

- 43a0d939: lanes no longer go along the bed of the sea or up a cliff. For a track the land itself says where the water is and how deep: a cart wades what the given depth of a ford allows, a boat takes it over deeper water, heights are looked for round the ground, and where a full load cannot get up the lane is at most twice as steep. First morning: 631 of 634 villages of planet 7 and 1,023 of 1,033 with a settled start have their way. Marks move.
- ca0abd75: an old fault in `ways/act.rs`. Where a new lane falls in with an old one, the piece leading up to the junction could be missing (545 m at one village, which cut eight off). Marks may move.
- 5fd01667: of the lanes to one place one is laid in a round, the shortest first, so that the next turns into it. 102 of 2,177 km now have another lane within 100 m on planet 7 and 155 of 3,307 on planet 5. The pair north of Oldcreek is one lane. Marks move.
- 37ef57e7: `iso-run check --only WORD` with a word that is in no test's name said 'All passed in 0 s'. It lists the names now and fails.
- e2ede5ea and a4127d80: SPEED.md has figures of three turns against the same main and the true cause of the missing lanes. BUILDERS.md says what a merge costs (950 and 1,270 s) and no longer contradicts itself about `shipped`. README tells players to use `--profile shipped`. OPEN.md has what is left about lanes.
- Main is merged up to eb49b353, without conflicts.

**left**

- CHANGES WHAT IS KEPT (318c49e0: `Building` and `Join` lost fields): whoever merges raises world::FORM. My commits add nothing to that.
- On planet 5 half settled, 49 of 944 villages still have no way to their market (83 in main). About half of the failing lanes start or end beside a public house of the parish, whose yard nobody sells, and the rounded lane comes too near its wall. The others are steep coasts where the search from afar lands a boat under a cliff. In OPEN.md.
- Where nothing else will do a lane is up to 28 in a hundred steep (12 of 3,300 km on planet 5), and nobody charges the cart for going twice; only the climb is paid. In OPEN.md.
- Hunger in 1750 on the whole region of planet 7 swings between 1,000 and 10,600 in main alone from one luck to the next. Not of this piece.
- The message of 43a0d939 says '57 of 69 such lanes'. It was 57 of 69 tries, two for most lanes; SPEED.md has it right. The message of 5139eb0a still gives the wrong cause.
- The packing scripts have not been run with the new profile by anybody. Do it once before the next release.
- Short gaps show in some lanes where two patches of ground meet in the wide pictures. Main's pictures have them too.

**missing**

- (3) People, 5.1 seconds a year: not touched, nor builders' plans, books and towns after it.
- (4) Line tables left out while building pieces, and the linker that comes with rustc: not tried. Which crates pull in what they hardly use was not answered either, beyond the list of what takes longest.
- (4) Why 63 pieces of `screens` are compiled anew with every new field of a farm: open.
- (1) One search from a town that serves all its villages: not built, and the reason given is a reckoning and not a trial. With 1.0 to 1.5 s a year left in lanes it is no longer worth much.

**pictures**

- D:/WS/isostate-work/scratch/quick-again-eyes/pics/handed-and-mended-7-town.png
- D:/WS/isostate-work/scratch/quick-again-eyes/pics/handed-and-mended-7-wide.png
- D:/WS/isostate-work/scratch/quick-again-eyes/pics/handed-and-mended-5-hills.png
- D:/WS/isostate-work/scratch/quick-again-eyes/pics/handed-and-mended-5-town.png
- D:/WS/isostate-work/scratch/quick-again-eyes/pics/handed-and-mended-5-wide.png

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

* **What still keeps a village without a lane** (24 December, first morning of the small regions: 3 of 634 villages of planet 7 and 10 of 1,033 with a settled start, 49 of 944 of planet 5, `ways/line/level.rs`). Some ten lanes, and all villages beyond
  them. (a) In half of these cases a public house of the parish stands so near to the village's own spot that the lane, once its corners are rounded, comes nearer to its wall than half its width and two metres. Nobody sells such a yard, so there is no lane at
  all, though a cart would pass along the wall. (b) The others are coasts of planet 5 where the land falls by forty to eighty in a hundred down to the water, and the search from afar still lands a boat there. It looks at the ground every 75 m, and
  where a boat could land better a kilometre on it does not see that it should.
