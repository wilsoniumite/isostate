# taking up

## What the builder said

**branch**

worktree-wf_f7f2ee84-da3-1

**worktree**

C:/Users/wilso/Documents/GitHub/isostate/.claude/worktrees/wf_f7f2ee84-da3-1

**commits**

30

**blocks everybody**


**done**

- (1) Ideas travel to where they pay. Cause: `knowing/spread.rs` knew only talk. Change: once a year each town and idea is reckoned by the ordinary cost sums (`knowing/gain.rs`, posted as `Known::pays`), and talk is multiplied by 0.1 where it just pays, up to 3 where it pays three times over, and 0 where it does not (`cost::draws`). Where the gain cannot be said (a cure, a mine idea in a town that digs) the factor is 1. Seen: in one run the threshing machine, which paid nowhere, had reached 2 of 7 towns by 1800; in a second run 4 of 7.
- (2) The rule for taking up stands once, in `cost/taking.rs`: pace after Mansfield's shape, levels from the counts in comparison/reading/ideas.md (0.2 a year usual, 0.05 slowest), times what neighbours within a day's travel already do (`Known::seen`), plus 0.03 who come to it by themselves. Mansfield's line is ended at three times over, because the game's gains run to 10 and 50 times.
- (2) Works (`works/taking.rs`): each decides on its yearly day of large decisions. The gain is a run with the machine against one without, in whole machines, so it depends on size. A new plant waits until the old one costs more to run; a machine waits for coin and delivery; whoever wants many tries a fifth first; small shops that are counted together take to it one by one. Old and new machines stand side by side in one works' sums. Founders found with what they have thought of. Before, every works ordered at its next reckoning.
- (2) Farms: each tract takes up clover, seed and breeding on its own day by reckoning its year with and without (`fields/taking.rs`). Farms of three sizes take to machines a few more each year (`fields/tools.rs`), and the rest go on with the old team; work, feed, purchases and corn costs count both. Small farms are the families' own ground from own_ground.
- (2) Homes: things that last and need neither wire nor fuel are bought as neighbours have them, not all within two years. Hands at a bench are counted among those who do not use a machine.
- (2) Because takers now come one by one, whoever thought of making the first threshing machine saw 0.01 buyers a month. Works and farms now post how many machines would pay them (`Board::would_have`), and a founder reckons with those of his first five years (`works/demand.rs`).
- (3) Works of one trade differ for life in how well they are run (`KNACKS`), and one works runs only a little ahead of its trade (`AHEAD`). A town learns from the better of its works; my first version let new shops pull the town's skill down, which is mended. Closing goes by the old rule of poor weeks. In the last 50-year run, 9 of the 11 trades with works both running and standing cold had the higher mean skill among those that ran.
- (4) The power loom comes in 1803 at 35 picks a minute (new recipe and helper), and the iron power loom in 1822 as an idea of its own. The combine comes in 1917 as a pulled machine (a good of its own), and the one that drives itself in 1935. Facts, words, KEYS.md and small pictures are in; `iso-run matter` balanced when I last ran it, after these entries.
- (5) The card of an idea shows two curves out of the record (towns that know, work done by it), use by kind and size of user, why the rest do not in six reasons, and town by town since when and how much. There is a new map `Who uses it`, new record figures idea_could, idea_does and idea_use, and a works' card lists the new ways in its trade with what keeps it from them.
- (d) The first day: each town has had an idea for a time drawn round 25 years, and users stand on the S by then. It is built into the new plan of the first day (`works/usual.rs`) and into fields. Seen after twenty unseen years, on a build before that plan was merged: clover on 62 to 69% of farm work, the seed drill known in 2 of 9 towns and used by almost nobody.
- New commands: `iso-run taking` tries the rule alone beside the sourced counts, and `iso-run run --ideas` prints who knows, who uses, why not, and the skill of works by trade. Treaties 87 and 88, a section in OPEN.md, one on design page 13 (From knowing to using), and the doors are written.

**not done**

- trade, building, towns and state still use everything their town knows from the first day: carriers, hired machines on building sites, house types, schools. These were outside the crates named. The rule is in `cost` for them to ask.
- Homes: anything that hangs on a wire or pipe, or burns something (lamps, cars, wireless), keeps its old pace. Founders of stations reckon with FILLS = 5 years (treaty 63), and slowing homes alone would have bankrupted them. Both could follow the same S.
- A machine does as much in one works as in the next: only hands differ between works, since `Sheet::does` goes by the town.
- COMES and CALENDAR_LATE were left as they are; the page says one setting for all years does not fit.

**measured**

- Smoke tests at the last commit: all 16 passed, in 112 s, one thread against eight among them.
- The rule alone (`iso-run taking`, made-up country of 84 counties): a tenth of the work after 5 years, half after 12, nine tenths after 25; large works 5, 9, 18; small 9, 23, 50. The mule took 9, 17, 32. With a dear machine and level wages small works stop at 77%.
- In a living region (planet 7 quick, 120x160 km, ideas freed from 1750, to 1800): chosen seed 2% in 1762, 11% in 1774, 51% in 1786, 92% in 1798; breeding 1% in 1753, 19% in 1765, 61% in 1771, 97% in 1780. The seed drill went up and down between 31 and 65% after 1762, with `would not pay` among the reasons. Table in curves.txt. This run used a build before the last merges and before the skill fix.
- With twenty ideas taught to all towns in 1750, after 40 years: jennies in all spinning shops (81 hands), rotary engines for 60% and high-pressure engines for 57% of the small shops' work that could use them, mules 18%, and no power loom at work. Few hands stand behind these shares: 18, 25 and 71.
- Beside a build of main of 01:34 (copied from D:/WS/isostate-work/merge and only run), people at the end of the last year printed: luck 1, 1765: main 138.5k, mine 115.2k; luck 2, 1761: 162.5k and 156.2k; luck 3, 1761: 158.8k and 165.5k. No clear direction from three runs.
- Speed, mean of 16 years on a busy computer: main 15.8 s a year, mine 13.8 s. Shares of act: fields 3.7 and 3.5 s, works 1.8 and 1.9 s, knowing 0.2 s both. Too noisy to call it faster; I see no cost.

**still wrong**

- No power loom and no threshing machine was ever at work in any run. By the sums it mostly does not pay at those wages and prices, and the first maker of threshing machines is never founded (`Few` or `Dear` with --first). I saw the new demand reach the founder's sum but never saw a works begin because of it.
- Large before small shows clearly in the trial alone. In the region it hardly shows: crops, seed and breeding are taken up by whole tracts, so all sizes there have nearly the same share, and the seed drill was at 69% on small farms and 58% on large ones, because four small farms may share one (SHARE_ONE, a guess).
- Where few hands could use a thing (jennies, engines) the curve on the card jumps, because one works opening or closing is a large part of it.
- Use by hand-weighted months gives late curves a small saw-tooth with the seasons.
- Wool yarn works stayed at a mean skill of 0.43 to 0.49 after 40 to 50 years. The fix to the town's skill came after those runs, and I did not run that long again.
- The start with twenty unseen years was not run again after the one plan for the first day came in; only starts without them and the smoke tests were.
- Two commits in the history do not compile by themselves (the merge that set years to form 7, and the one after it, 'The two curves take their inks'); the next commit mends it.
- Guesses that weigh much and are marked as such: CHANGING_OVER 0.1, NEW_ROTATION 1 year, KNACKS 0.27 (from memory), AHEAD 0.25, BY_THEMSELVES 0.03, SHARE_ONE 4, the usual hectares by size.

**other crates**

- board: Known::seen and pays, UseLine and `uses`, WouldHave and `would_have`, Output::skill
- record: three figures; views: the map `used`; screens: pages/uptake.rs, one line in ideas.rs, figures.rs
- app: commands `taking` and `run --ideas`; world: `world::taking` hands on four functions of cost so that app needs no new dependency; FORM raised to 11, so older saves do not open
- state and fields/yards: the new field `but` in cost::RunAsk; drawn/pictures.toml: small pictures

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up/pics3/chosen_seed.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up/pics3/selective_breeding.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up/pics4/map_used.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up/pics3/machine_shop.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up/pics4/w120.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up/pics3/spinning_jenny.png

**for the manager**

- The branch has main at 7c44442 merged in, everything is committed, and the 16 smoke tests ran on a build of its last commit. It touches the works, fields and people crates widely, so merge it before other branches in those crates if you can.
- Whoever works on trade next could give carriers the same rule: they are now the largest users that change over in a day.
- Worth a run by somebody: 1750 to 1850 on the final build with twenty unseen years, `--ideas --every 5`, to see wool yarn's skill, and whether a maker of machines is ever founded.
- If you add an idea, its newest part decides who has taken to it: a helper or recipe goes by the latest of the ideas it names (`cost::newest`). A recipe that is only a bettered version should name an idea of its own, as iron_power_loom does.
- Scratch files stayed in the folder the brief named on drive C (18 MB of printouts and pictures); trial planets, games and copied programs are deleted. The printouts to read first are curves.txt, taking_alone.txt, early2.txt and taught.txt.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

bd2bcffafb0cdb4b6b21731f00f0931baa928670

**smoke**

passed   79.0 s  one thread and eight live the same history: 6748a22bfb97e46d on 1750-03-01
passed   26.3 s  a dam is put across a valley, and a lake fills behind it: lakes of 35.7 and 65.9 ha
All of the 20 passed, in 268 s

**refuted**

- "Farms of three sizes take to machines a few more each year." They thought of one about once in seven years. `tools::take_up` ran in the town's weekly round but asked for a day drawn out of 365, so six draws in seven fell between two rounds. With a printout one town thought of the seed drill 2 times in 8 years. Mended.
- "The seed drill went up and down between 31 and 65%", with the comment "machines that are meant and have not come yet do nothing". One drill in the yards made every farm that meant to have one a user. In one town 0.39 drills stood of 54 wanted, and 61% of the sowing was posted as done by drill, on the card, in the record and in `Known::seen`, by which others take it up. Counted truly it is 10 to 25% in most years over fifty years, up and down, and no S. The table in curves.txt is wrong for this idea.
- "Whoever wants many tries a fifth first; small shops take to it one by one." The decision did so, the sums did not. Where 4 of 40 shops had taken to a machine, all 40 were taken to want one. So ten times too many were sent for, each was bid for at a tenth of its worth, and what had not come was left out twice. A works that tried a fifth was entered as using it for all its work. Found in the code and mended.
- "The power loom comes in 1803 at 35 picks a minute, the first poor kind." The recipe was poor (about 1.7 times a hand weaver, two looms to a weaver), but the machine beside weavers did 1.6 hours of a weaver's work in one, so 3.2 times. Its own words say it is slower than a good hand weaver. Also the iron loom waited until the first loom was in use somewhere, and no first loom ever was in any run, so good looms would never have come at all. The combine that drives itself had the same trap. And `self_acting_mule`, tied to Roberts's loom, had moved from 1822 to 1803. All mended.
- "By the sums it mostly does not pay" (power loom). The town's own sum (`Known::pays`) said 2 to 110 times over for the power loom and 0.4 to 88 for the iron one in the builder's printouts and mine. The works said it would not pay. The two disagree because the first reckons with a machine that is busy all year and the second with shops of a few hands. Hands at home are never asked: `people/taking.rs` writes "would not pay" for all of them.
- "The first day: users stand on the S by then." True for plants, pits, crops and seed. Machines beside hands in works were all taken up at once (`stand_up`). In 1750 there is none, but a region that opens in a later year would have had every machine everywhere. Mended.
- "No clear direction from three runs" (people). I made seven pairs on seven builds and lucks. In five of the seven fewer people live on this branch, 6% fewer on the mean after 16 to 20 years (0.83, 0.96, 1.09, 0.93, 0.84, 0.88, 1.04). My guess at the cause: clover is on two thirds of the farm work now and no longer on all of it.
- "9 of the 11 trades had the higher mean skill among those that ran": I count 8 of 11 in early2.txt. Over nine printouts it is 46 trades against 30, so the worst do close, but weakly.
- "Breeding 97% in 1780" no longer holds. Main now breeds milk, wool and meat apart, and in the same trial breeding stood at 44% in 1799.

**held**

- Ideas travel by gain: read `knowing/gain.rs`, `cost::draws` (0 below 1, then 0.1 to 3) and `spread.rs`. The numbers are the page's.
- The rule alone: ran `iso-run taking` again. The default printout was the same line for line. The run with a dear machine and level wages comes out the same with `--price 40000 --wages 0 --news 0 --years 200`, small works stopping at 77%. Another luck gave 5, 13, 26.
- Marks of the numbers: compared the givens in `cost/given.rs` with comparison/reading/ideas.md. Pace, ends, Mansfield's line and the draws agree with the page and carry the mark it has earned.
- Same history again: my runs of the given build gave the report's people to the last figure shown (luck 1 in 1765: 115.2k; luck 2 in 1761: 156.2k), and main's 138.5k and 162.5k too. One thread against eight passed at the last commit.
- Speed: 20 years side by side with main took 681 s on main, 685 s and 588 s on this branch. Fields 5.2 against 5.3 s a year, works 2.0 against 1.9, knowing 0.15 both. No day has become slow.
- Chosen seed draws a long S among farms, 1 to 93% from 1756 to 1799 in my run, and clover climbs from 54% to 95%.
- A town learns from the better of its works, and a works runs only a little ahead of its town: read in `skill.rs` and `week.rs`.
- The card, the map and the works' card are there and their words are in. I looked at all six pictures of the report and made seven new ones.
- `iso-run matter` finds no recipe in which more comes out than goes in, after the changes to the facts.
- No good, town or date is named in a rule: read all new rules of the diff for it.

**mended**

- 50d3b30 Farms think of a new machine once a year, and not once in seven
- 69c5e86 Farms that wait for a machine are not counted among those who use it
- ffd8ae0 Of small shops only those that go by a machine send for one, and a works that tries a few uses a few
- 2b0cb7d The first power loom does what its recipe says (0.85, from Baines and Allen, both already in the facts), and the iron loom and the self-driving combine no longer wait for buyers of the first kind; KEYS.md names driving_combine
- 531056f The hectares of a usual farm, the fifth that comes back by itself and a farmer's ricks are givens now and no bare numbers; the cap on skill is counted by `limit::hold`; a firm's and a works' luck in having thought of an idea is for life, as the door says
- 91e9695 The self-acting mule waits for the iron loom again
- b832156 Works of the old country have come to machines as others have
- 1d99654 Makers of a seed drill at home no longer stand as homes that go by it, 100%
- 113bb4e and 9050641, merges with land and herds, later life, water and wires, 0.11.0: better beasts are weighed herd by herd with the new `herd.meat`; winter feed of teams goes by both tools of a job; a cure holds for those who have had it, so the share who go by an idea no longer lessens it a second time, and homes enter on the card whom a cure has reached. Tried by teaching a vaccine and nursing in 1750. Treaties are 100 and 101 now, form 14
- 3779804 OPEN.md and treaty 100 say what is open and what counts as using

**left**

- No power loom and no threshing machine was at work in any run, the builder's or mine, and no works to make them was seen to begin. So the whole path from a machine to its spread is shown only by jennies, seed drills and a few engines.
- Large users before small does not show in the region. Farms of all sizes stand within some hundredths of each other, and nearly all works are small shops. It shows in `iso-run taking` alone.
- What an idea would bring a town is reckoned for a machine that is busy all year, so sellers go at full speed to towns where no shop is large enough to use it (iron loom: 3 to 88 times over in eleven towns, used by nobody).
- Hands at a bench are never asked whether a machine would pay them; the card always says it would not.
- Machines are kept by their good. A works with looms of the first kind has iron looms, for nothing, on the day it takes to them; the same holds for a reaper that binds and a tractor on air tyres.
- Farms of the old country begin without the drills that some of them are taken to have.
- Main's shrinking country hides everything slow. With twenty unseen years a build of this branch fell from 110,000 people in 1750 to 5,500 in 1805, so nobody can show an S over a century. I stopped the run to 1850 there; what it would have said about wool yarn and makers of machines is still unknown. In a run of twenty years wool yarn works stood at a mean skill of 0.31.
- The iron power loom does 3.5 hand looms' work by memory, while the page has 76 picks against 65 of a hand weaver. One of the two is wrong; I left the older number.
- Guesses that weigh much: CHANGING_OVER, NEW_ROTATION, KNACKS, AHEAD, SHARE_ONE and the usual hectares.
- The two curves on the card are two blues that are hard to tell apart but for their labels.

**missing**

- Credit for machines: a works borrows only for its running stock and wages, so a machine waits for coin alone. The task asked for coin and credit.
- Carriers, hired machines on building sites, house types and schools still use everything their town knows from the first day (outside the crates named).
- Homes: lamps, cars and wireless keep a straight pace and no S.
- A machine does as much in one works as in the next; only hands differ.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up-eyes/pics/seed_drill.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up-eyes/pics/chosen_seed.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up-eyes/pics/clover_turnips.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up-eyes/pics/spinning_jenny.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up-eyes/pics/machine_shop.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up-eyes/pics/map_used.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/taking-up-eyes/pics/works.png
