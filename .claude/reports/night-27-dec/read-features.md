# read: features

## Verdict

Nearly everything on the design pages exists as real code, and much of it lives: in Stella's game gasworks, water works, sewers, dams for fields, hospitals, coaches in the streets, savings banks, spinning mills and 67 of the 72 ideas of those years all came by themselves. What is dead is one connected group: engines, deep mines, power looms, railways, canals, the telegraph and the learned professions. They do not die because the country is poor in general, but at a few narrow gates, and I could name most of them with figures.

The two worst are in `cost`. Wind turns any wheel, anywhere, at any hour, for the price of the sails, so an engine never wins. And an hour of a trade that hardly anybody hires costs what was once paid for a handful of hours, so a machine that takes a fitter 19,000 hours is reckoned at 25,000 pounds in the middle town, where about 3,400 would be sane.

Railways and canals were worth their cost by the promoters' own pencil (five railways between 1823 and 1835, ten canals in the 1750s to 1780s and one in 1818). They fell at finding a place for the station, at the price, and at the coin.

School places at nought are no fault: they count only places that everybody pays for, and that law comes in 1880. Joint stock comes in 1855 and trams in the 1880s, after her game ends.

How I know: I read the code, and with small scripts I read the figures of her game that others had already laid out (1750 to June 1854, saved by version 0.17.0), beside older printouts. I ran no game, so causes are suspicions with evidence and not proofs. Her planet also has almost no coal within reach, so it is the wrong country to judge steam by. The way of working has a blind spot here: a system is called full when its code has been read, and nobody asks a finished century what never happened.

## Strengths
- Each decision that can fail says how it failed. `EndOfIt` in building/src/promote.rs, the lines of `iso-run ways` and the remembered `looked` list let me find in an hour why no railway came. Keep this habit and spread it.
- Power is one general rule (cost/src/power.rs): an engine is an entry in the facts and nothing knows steam by name. The river is already handled as a mover that gives a part while another gives the rest, so mending wind needs no new system.
- One door for a wage (treaty 29, `cost::wage`) and one door for what a thing costs. The worst fault I found sits in one function of three lines, and mending it reaches all nine parts at once.
- The physics of depth is real: water to be pumped and rock to be lifted grow with every metre (matter/src/spine/lodes.rs). Once an engine can be had, it has honest work waiting in the mines.
- Many of the systems that zoom-out 4 called thin do act in a long game: 62 openings of gas mains, 60 water works, 45 stretches of water main, 18 dams, 17 sewage works, 73 parks, 8 hospitals and 578 wells in her game.
- Knowing and using are kept apart, with a count of who could and who does. This is what makes it visible that 3,781 could go by the power loom and nobody does.
## PROPOSAL A1: An hour's wage counts only where at least a month of that trade was really hired, as is already the rule for goods.
(worth 5, half a day, correctness, history changes)

**Why.** `paid` in cost/src/town.rs:110-113 takes the last price, else the mean of up to three years, however few hours were sold, and `paid_nearby` (117) carries it to every town that has none. For goods this was mended (`by_the_load` and `in_earnest`, lines 101-107), and for hours not. people/src/working.rs:207 even says that such a figure 'is a memory and no wage'.

In her game in June 1854 fitters offered 38,500 hours a month and 474 were sold; 32 of the 48 towns that remember a wage had sold none. Remembered: 0.60 pounds an hour in the middle town, 91.53 in Hurenmill, 2.12 weighed by the hours offered, where a labourer has 0.046 and bids that went home empty stood at 0.18. Miners: 1.66 pounds, 36 times a labourer, 226 hours sold of 33,000 offered.

So a steam engine is reckoned at 25,200 pounds in the middle town and 2.6 million in the dearest, of which its goods are 480. The mean over the towns rose from 7,300 in 1780 to 211,000 in 1853 while iron got cheaper.

Of the 43 goods that could have been made by 1850 and never were, nine are made by fitters, with 89 to 96 in 100 of their cost in fitters' pay: steam engine, locomotive, winding engine, power loom, water frame, crane, steam hammer, steam shovel, telegraph gear. There is one shaft mine in the whole country, and it is cold.

**How.** 1. In cost/src/town.rs give `paid` and `Page::payers` the test that goods have: the hours sold in the last month have to come to about one hand's month (some 200), and the slow mean counts only while that was so.
2. Where it was not so, go in this order: the nearest town where it was; what those who know the trade really bring home at their own bench (the board has a page `crafts`, and people/src/working.rs already uses `c.brings`); a labourer's hour times the learning, as now.
3. Let `least` in people/src/working.rs go by the same figure, so that masters who sit at their benches do not hold out for a wage nobody pays.
4. Print in `iso-run worth` which of the four answers each trade got.
5. Weigh it with `weigh.py` over six lucks on planets 5 and 7, and look at works founded, machines made and pits opened.
Do this before A2.

**Risk.** Many plans become cheaper at once and more is founded, some of it wrongly. A part of the miners' high wage is real, since they can dig silver for themselves, so the bench figure must be used and not a flat multiple. The rare thing sold in one hour (a chemist, a doctor) needs its own look.

## PROPOSAL A2: Wind blows for a part of the hours, so it drives a works alone only where the hands can wait for it.
(worth 5, a day, correctness, history changes)

**Why.** In `wheels` (cost/src/power.rs:191-203) only water asks whether there is any. A windmill of 10 kW that turns 2,000 hours a year is simply bought twice for a works that needs more, and hands never wait. Its own entry in facts/goods/machine.toml says 'the tower is walls', and nobody pays for that tower.

My sum for June 1854: about 0.005 pounds a kilowatt hour by wind. By an engine at a sane price it is about 0.009 before fuel and 0.018 with firewood, and by hand 0.75. So the engine loses fourfold even after A1.

Evidence that this holds everywhere: in the investigators' old printouts of sums on planets 5 and 7, among them a country that had been taught all ideas at once, the cheapest power is wind 2,304 times, hands 533 times, a beast once and steam never. (Those sums ask without a river.) In her game 13,739 works stand: 10,521 go by hand, 1,791 by wind, 1,427 by water, none by steam. Of the 246 mills whose plant is called `spinning_mill_steam` 187 are driven by wind and 59 by water. The one shaft mine is pumped by wind.

**How.** Treat wind as the river is treated already, for `Wheels` has a `first` and a `second`.
1. Give a wind mover the share of hours in which it blows (its year_hours over 8,760, so about 0.23).
2. For each run take the cheaper of two: wind for that share and the next best mover for the rest; or everything waits for the wind, and the pay of the hands who stand there is charged for the hours without it. Flour, sawing and field pumps have few hands for each kilowatt hour and stay with the wind by themselves; spinning, forging and mines do not. No recipe has to be marked.
3. The hands' pay a kilowatt hour has to reach `wheels` from run.rs:284.
4. Put the tower on the bill of the windmill.
5. Give the good `pumping_engine` a `turns` entry for lifting only, since nothing in the game can use it today.
6. New smoke test: in a made-up or chosen country with coal at the surface and no river, somebody goes by steam.

**Risk.** A works in eight loses cheap power, and if engines still cannot be had (without A1) these works fall back to hands and fail. Windmills already standing need a rule for how they go on. Expect fewer works for some years before engines come.

## PROPOSAL A3: A command and an alarm that list what never happened in a finished game, and at which gate each thing stopped.
(worth 4, half a day, quicker work, history stays the same)

**Why.** The fourth zoom-out read 245 pieces and called 164 full. It also wrote that 'rotary engines turn 57 of 161 small works' on planet 5, and no engine has ever been made in any run on record; the fifty-year investigators had said so the same week. Reading code cannot show this and the smoke tests do not look for it.

From the figures of one long game it took me short scripts to find: 43 goods never made of those that could be, 9 of 20 companies in the last 45 years that all came to nothing, a university that taught nobody for ninety years, and one good that nothing uses. Every zoom-out and every investigation looks for such things again by hand.

**How.** 1. A new `iso-run never GAME` in crates/app/src/alone, beside `stuck.rs` and `unmade.rs`. It reads the facts, the record and the last board, and changes nothing.
2. For each good, recipe, build, kind of way, idea, law and trade: the first year in which it could be, the first and last year in which it was, and how much. Whatever could be for twenty years and was not goes on the list.
3. Beside it the gate: for goods the parts of the cost and which single price makes most of it; for ways the counts of `EndOfIt`; for ideas could and does; for companies how many folded and after how many days.
4. A static part that needs no game: goods that no recipe, build, helper, want, carrier or line of code uses.
5. The zoom-out workflow runs it on one kept long game with coal and one without, and a system is called full only if it has been seen at work.

**Risk.** Little. The list will be long at first, and each line needs the judgement 'waits for its year', 'not on this ground' or 'dead'.

## PROPOSAL A4: Promoters judge ground by its slope, look more than once for a station, and forget a bad line after some years.
(worth 4, half a day, correctness, history changes)

**Why.** What a line costs beside its bare surface is one number for each kind of way for the whole country (`over`, building/src/lib.rs:297-300, promote.rs:276). In 1823 and 1824 four railways looked 1.2 to 2.2 times worth their cost and were walked: two found no place for a station, one lacked something, one was too dear. A fifth, in 1835, was too dear too. Those two dear lines came to 9.9 and 18.0 times the bare surface, so railways have been pencilled at 14.5 times ever since, where 3 is supposed at first, and nobody has walked another in the nineteen years to the end. A line across a plain is condemned by one through the hills, and since nobody walks, nobody learns otherwise.

Of the canals 8 of 14 failed for want of a place for the basin. `stop` draws one handful of plots for a station or basin and eight for an airfield (promote.rs:766-767), and a failure is remembered for six years.

**How.** 1. Keep `Beside` by kind and by steepness of the ground between the two ends (three or four classes from the heights along the straight line).
2. Let what was learnt slide back to what everybody supposes over `TALKED_OF` years (8), as other memories of builders do.
3. Use the eight draws for stations and basins too, and remember 'no place' for one year.
4. Show the number and where it was learnt in `iso-run ways`.
5. Smoke test on a small made country: after one dear line in the hills a line over the plain is still walked.

**Risk.** More lines are walked, which costs time: a walk is one of the dear single sums, so count them with the stopwatch. By itself it opens no railway in her game, where in 1854 the best line had only an eighth of what it would need and about three fifths even at the first guess of 3.

## PROPOSAL A5: One sum for what people will put into a venture, used by those who ask and by those who give, and a list that stays open long enough.
(worth 4, a day, correctness, history changes)

**Why.** Of the 20 road companies founded in 104 years 16 came to nothing without laying a metre, 14 of them exactly 63 days after they began, and so did every one of the nine founded since 1811. Each was founded only because the promoter's own sum (`would_come`, building/src/company.rs:247, asked at 458 and 474) said that enough coin would come.

The two sums differ. The promoter counts everybody whose full share would be five pounds a home and then takes a part of it for modest earnings (company.rs:196). The giver takes the part first and keeps out if less than five pounds a home is left (people/src/stakes.rs:146-151). The promoter counts every town with a road there, while only those are asked who have heard within the sixty days.

And there is little to give: on the first day 13 of 2,889 groups would put 639 pounds together into one thing, of 707,000 they hold; in 1854 it is 297,000, where a railway of 51 km is reckoned at 4.8 million.

**How.** 1. Move the giver's sum into `cost` or `judging` as one function of a group's line and what a share earns, with the least amount tested last. `people::stakes::week`, `company::savings` and `works::found::joins` all call it.
2. Count only the towns that will have heard by the last day.
3. Let a list lie open until it is full or a year has gone by, and give back only then.
4. As a second step, and only if the first is not enough: people sign now and pay in calls as the line grows, as in life. That is a new kind of promise in `books` and raises FORM.
5. Look at how many companies fold over fifty years, before and after.

**Risk.** Coin that waits a year on a list is coin that does nothing, so pay-in should come late. If the honest sum is small, fewer companies are founded at all, which is truer but looks like a step back.

## PROPOSAL A6: The learned trades renew themselves: a child is let in by what he has learnt himself, and patients who ask in vain count as work.
(worth 3, half a day, correctness, history changes)

**Why.** There were 854 doctors in 1780, 60 in 1810 and one since the 1840s, while people asked for 72,000 to 640,000 hours of a doctor's visit a year and got next to none after 1820. There was never an engineer. A university at Windheath still offers some 440 months of study a year and had students only until 1762; five graduates are told of in 104 years.

Two gates look too strict. A trade that is studied opens only to children whose whole year of their group has had at least six years of school on the mean (people/src/learning.rs:228), while nearly all grown people live in groups with four years or less. `in_high` in the same file (line 45) already reads such a mean as 'some had all of it and the others none', and here it is read the other way. And a doctor takes a pupil only where doctors are hired by the hour (line 176), but patients buy visits and hire nobody.

**How.** 1. In `draws` turn `schooled` from yes or no into the part of that year of children who have been to school long enough, by the reading of `in_high`, and let that part choose.
2. In `town_trades` (people/src/working.rs) count what is asked for in vain of a craft that people sell themselves (`town.crafts`, `in_vain`) into `short`, so a master has work to show a pupil.
3. Look at doctors over a hundred years on planets 5 and 7, and at the first engineer.

**Risk.** Students have starved and cost the country bread before (ROADMAP, G16), so watch their hunger. More doctors mean fewer deaths and more people.

## PROPOSAL A7: The page of an idea says that somebody uses an engine only where an engine turns.
(worth 3, half a day, player, history stays the same)

**Why.** In her game the figure for the wheel engine says that work of 174 goes by it in 1853. No engine was ever made. What is counted are 42 works with recipes that merely ask for the idea to be known (iron from faggots 19, crushed gravel 13, yarn by the mule 10), driven by wind or water. The zoom-out took the same figure for engines at work, so it misleads us as well as the player. A mill called 'steam' in its plant and on the map turns by the wind.

**How.** 1. Where an idea gives something that turns wheels (a good with `turns`), count as users those whose sum goes by that good, and not whoever has it among what a recipe must know. The counts come to the board as `uses` and are read in record/src/list/others.rs:39-42.
2. Tell apart in the facts what has to be known and what has to be there: a recipe that cannot do without an engine should ask for power of that kind.
3. Name the plant for what it is, a spinning mill, and let the picture show what turns it.

**Risk.** Step 1 changes only what is told, as long as nobody decides by it; whether the pace of taking up reads the same count has to be looked at first. Step 2 would change history and can wait.

## PROPOSAL A8: Take the made-up country out of the works crate, and settle what a dock and a container port are for.
(worth 2, an hour, less code, history changes)

**Why.** crates/works/src/together.rs is 392 lines of an invented land of coal, ore and iron, used only by `iso-run together` and one smoke test, inside the part that decides for real works. A dock and a container port save 75 and 95 in 100 only in the council's sum (building/src/parish.rs:160-161). Carriers know a bare bank and a quay and nothing else, so a dock beside a quay is coin spent for nothing. Beyond that I looked for systems to throw out and found none that costs enough to be worth it: ring roads are 383 lines and trams 296, and neither takes time worth speaking of.

**How.** 1. Move together.rs to crates/app/src/alone, with the two functions it needs from `works` made public. This changes no history; prove it with `alike.sh`.
2. Docks: either give the carriers a fare for each kind of landing, or let the council build only quays until somebody does. This changes history where a council would have built a dock.
3. Ring roads, trams and airfields stay as they are until engines and railways have been seen. Then ask again with the list of A3.

**Risk.** Hardly any for the first step. The second changes a few councils' spending.

- FAULT crates/cost/src/power.rs:191 and crates/cost/src/town.rs:110: STEAM. All of these have to hold at once: the idea is known (it is, in 76 towns); an engine's reckoned price is sane (it is not: 25,200 pounds in the middle town, up to 2.6 million); it beats wind (it cannot, fourfold too dear even at a sane price); fuel can be had; somebody makes one before anybody has bought one, with hands who are new to it. The second and third look impossible as they stand. The rest only waits. (Sure of the code and the figures; that nothing else stops steam afterwards is not tested)
- FAULT crates/building/src/promote.rs:276, 304, 767 and crates/building/src/company.rs:474: RAILWAYS. The chain: the idea (54 towns by 1854), loads enough by the pencil, a purse, a place for both stations, a line at a bearable price, everything to be had, enough coin on the list within sixty days, the ground or a court, then locomotives (reckoned at 551,000 pounds each on the mean in 1853) and rails. Loads were enough for five lines between 1823 and 1835. Far too strict: the single search for a station, the one figure for dear ground, and the coin. In 1854 loads fall short as well: the best line I saw would have brought about an eighth of what it needed. (Sure of what was walked and why it ended; the weight of each gate is a suspicion)
- FAULT crates/building/src/promote.rs:767 (one draw of plots) and crates/land/src/plots.rs:17-19: CANALS. Known from the first day. Fourteen were walked: 11 between 1757 and 1759, one each in 1767, 1781 and 1818. Eight found no place for a basin, five no line at all, one was too dear. The best thought of 1854 brings three tenths of what it costs. Some of this is honest, since 64 in 100 of her land is steeper than one in ten. (Counted in her game; whether more draws would have found a basin is not tested)
- FAULT facts/goods/machine.toml:131-187: The good `pumping_engine` has three recipes, an idea and a picture, and nothing in the game can use one: no recipe, build, helper, carrier, want or wheel. I checked it against the whole loaded catalogue. Mines pump with whatever turns cheapest, which is wind. (Sure)
- FAULT crates/building/src/company.rs:196 against crates/people/src/stakes.rs:146-151: Promoters count coin that the givers will not give: the least amount for a partner is tested before the discount for modest earnings in one place and after it in the other. (Sure that the sums differ; that this is why 16 of 20 companies folded is likely and not proven, since the slowness of news is a second candidate)
- FAULT crates/cost/src/town.rs:110; figures: hours of miner, 226 sold of 33,000 offered in a month: DEEP MINES. One shaft mine stands in the country of 1854, cold, beside 464 rows of diggings of which 34 run. Pits are reckoned with miners at 36 times a labourer's hour. Much of that may be the silver that a miner can dig for himself, and some of it is a memory of a few hours. (The figures are sure, the cause is a suspicion)
- FAULT crates/cost/src/town.rs:110: POWER LOOM, WATER FRAME, STEAM HAMMER, STEAM SHOVEL, TELEGRAPH. All are known and wanted (3,781 could go by the power loom in 1853), and none was ever made. All are fitters' work, so the same gate as steam comes first. The telegraph also needs a second town that knows it; only one does. (Likely)
- FAULT crates/people/src/learning.rs:176 and 228: STUDENTS AND DOCTORS. A university stands and offers places, but the schooling asked for is that of the mean of a whole year of children, and a master takes a pupil only where doctors are hired by the hour, which nobody does. (Sure of the code; likely as the cause)
- FAULT crates/record/src/list/others.rs:39-42 (reads `board.uses`): The figure for how many go by an idea counts recipes that only require it to be known, so the wheel engine has users in a country without engines. The last zoom-out was misled by the same figure. (Sure of the effect; I did not trace the line that fills the count)
- FAULT facts/goods/service.toml:250 and crates/banks/src/till.rs:41: INSURANCE. The good is called `banking_insurance` and is bought by banks alone. Nobody insures a house, ship or harvest, as OPEN.md says. It is missing and not dead, and the name says too much. (Sure)
- FAULT isolated-state-design/12-government.md:63 against crates/state/src/laws.rs:189: The design page on government says 'No law has a date' and that groups carry a law. In the program every later answer has its year and comes with the reason 'its year'. Laws carried by people were left for after the first release, so the page should say so. (Sure)
## Leave alone
- School places at nought. The figure counts only places that everybody pays for, and under 'bought' there are none until the law of 1880. Lessons were sold all through her game, 1.35 million months of them in 1853. Only the label could say so.
- Joint stock (1855), trams (1880s), paid places at a university (1920) and insurance for the sick (1912). They wait for their year, and her game ends in 1854. Unions have been allowed since 1824. None of these is dead on this evidence.
- The promoters' threshold of six tenths and the loads they ask for. Lowering them would open railways that stand empty, which was seen in the trials already. The gates to mend are the station, the memory of dear ground and the coin.
- Her game as a test for steam. Within reach of a pit black coal lies under 0.07 in 100 of her land and coking coal under 0.03, where the planet hopes for 1.6 and 0.7. Coke iron, puddling and rolling at nought are honest there. Test A1 and A2 on a country with coal.
- Cheaper engines or dearer windmills by changing numbers in the facts. An engine at about 480 pounds of goods and 19,000 hours is sane. The rule around it is wrong, and a number that hides that would have to be taken back.
- Trams, ring roads, airfields, lakes for towns and power dams. They have never acted in a live year, but they are small, cost no time worth speaking of and depend on wealth that no country has reached. Judge them after engines and railways have been seen at work.
- Gas, water in the pipe, drains, dams for fields, hospitals and coaches in the streets. Older reports call them thin or broken. In this long game they came by themselves and grew, so they need no builder now.
- Buying dear small things in general. The rules against mad prices for goods are recent and work in one place. A1 should bring hours under the same rule and not invent another.