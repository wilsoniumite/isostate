# engines

## What the builder said

**commits**

- 4226a6b1b: What an hour of a trade costs. A wage counts where at least one whole hand was hired for a month; elsewhere the price is what those would come for who stand there.
- fa0071e74: One rule for what is bid for a hand (cost::hiring): from what hands come for up to what the hour is worth, and down when many offer. Works, mines, builders, menders, carriers, banks, halls, households and patrons use it.
- 683607a19: Whoever has a fire wants coal, so landowners bore for what would be burnt and not only for what goes into something.
- 764992cc8: A windmill comes with the frame that carries it, and the corn mill no longer has a second tower.
- 5c818ed71: Wind blows for part of the hours, a works owns a whole mill, wheel or engine, and the pumping engine lifts water.
- 1e63ae18e: Nobody hires himself out for less than bed and board.
- b9b034bed: New command `iso-run wheels`: what a kWh costs by everything that turns a wheel, who has or wants an engine, who could make one.
- 9db6cd68f: No pit waits for the wind with its water.
- 3dc3313f6: A hall reckons its budget with the wage it bids.
- bca04f269 and 976f9ec6c: A smoke test for the wheels, then cut down to what the first evening can answer.
- e8140da4d: An engine is told of when most of it stands there, and not at its first hundredth.
- cdabb4070: A scarce hand is worth no more than those who would do his work badly, and an engine no more than what it spares.
- 52fff395d: The next best engine is one that somebody has for sale.
- 44f27d8ef: A works that goes by hand goes on until its engine has come.
- 4f457b670: No old council is given up on the evening before a room has been let (a fault beside the task that my wage change brought to light).
- 874b28c35: What somebody holds out for goes by how many of his trade have a place.
- 19ca8e565: Open points, the coal country among the test grounds, and the wind on the design page.
- 94b9e885a, 97887f839, 8dc2731a2, 1cb0d5893: main merged into the branch. The tip is 1cb0d5893 on piece/engines, and main at that moment carried FORM 53.

**done**

- Wages. Cause: the price of a trade that hardly anybody hires was the memory of a handful of hours, and every employer made his own bid. Change: a wage counts only where a whole hand was hired, there is one rule for bids, and what a worker holds out for goes by the share of his trade that has a place, never below bed and board. Before and after, means of 1750 to 1756 over five pairs of runs: a fitter's hour fell from 0.0175 to 0.0107 pounds and a miner's from 0.0116 to 0.0073, while a labourer's stayed at 0.0093.
- Runaway wages of scarce hands. Cause: with one engine works in a country, a fitter was worth whatever the engine brought. I saw a fitter at 1.86 pounds an hour beside a labourer at 0.014 in 1842, and the next engine reckoned at 57,100 pounds. Change: a hand is worth no more than those who would do his work badly, and an engine no more than what it spares. In the same country from 1840 the fitter now stands at 0.026 pounds on the mean of 1840 to 1843.
- Wind. Cause: wind turned every wheel at every hour, and a works needed only a thousandth of a windmill in its store. Change: sails work for their share of the hours and need something beside them or hands that are paid while they wait; a works owns the whole mill; no pit waits for the wind. Hands driven by wind fell from 119 to 18 (five pairs, 1750 to 1756), and windmills made rose from 0.1 to 7.8 a year and water wheels from 0.3 to 17.
- Works that stood still beside an engine they could not get. Cause: after eight weeks they took the next best engine, which nobody had either, or they stopped although they had hands at a crank. In 1821 to 1825 about a dozen stood at 0 in 100. Change: they go on by hand or with what somebody really sells. This still happens to new works that have nothing yet.
- Pumping engine. It can be used now: 30 kW, 0.0038 pounds a kWh in Oakbury on 1 January 1800 beside 0.0096 for horses. In the life from 1750 some were made by hand from 6 February 1767 on. I have seen no pit named in the news as driven by one.
- Coal. Cause: only those who put coal into a product wanted it, so nobody thought of boring for a fire. Change: everybody with a fire wants it. Coal is dug from 1750 on in the coal country.
- First engine, coal country from 1750, luck 1 (program iso-12, before 4f457b670 and 874b28c35). Highfork learns of the winding engine on 29 November 1772. About ten works set up there to make them, most close for want of cast iron, brass or bronze, and one is made on 14 November 1777. A bakery, Winthwaite in Figfell, is the first to drive its machines with one, on 21 April 1788. Highfork learns of the rotary engine on 11 January 1786. Kirkstead sets up on 1 April 1786, and the first steam engine comes from a works in Highfork on 9 April 1787. The first user that the news names is Kirklow, a sugar works that opened in Highfork: on 3 November 1792 it put a steam engine in the place of a water wheel of 5 May 1785. By 1799 29 engines a year are made and steam drives 366 of 8,907 hands.
- Power loom. The idea, the maker and the first order are there. From 1840 the first is made on 10 January 1840, a works puts looms in on 25 April 1840 and another spares 44 weavers on 21 October 1841. The gate where looms lack is `too few buyers for a plant`: the smallest shop for them makes more in a year than a small country orders. From 1800 the idea reaches Highfork on 8 December 1805 and no loom is made by the end of 1815.
- The exact words of the test world: `iso-run run --quick --number 5 --cut 80,100 --before 0 --from 1750 --luck 1`, and the same with `--from 1800` or `--from 1840`. It is 8,000 km2 with some nine towns, black and coking coal, siderite and limestone. It stands in ROADMAP.md.
- Old councils. Cause: on the evening before the first day no room has a rent, so a council was judged by the farms alone. In the smoke test about constables their rent was nought and every council ended. Now none is given up before a room has been let. The test failed with my programs from iso-4 on and passes again.

**not done**

- Farms keep their own list of hands, each further hand by its worth. They do not use the common rule for bids.
- found.rs and prospect.rs were to stay as they are but for what wages need. found.rs changed by 7 lines. prospect.rs changed by about 29 lines and has a new kept field, `turns`, because a founder has to count the engine he must buy. That goes a little beyond wages.
- A country with coal was lived from 1750 to the end of 1799 and from 1800 to the end of 1815 with one kind of luck each. The life from 1750 has the old program beside it only up to 1781. With the last wage rule I lived from 1800 and from 1840 only, not from 1750.
- The engine works still stop at iron and bronze: they open where nobody has any left and close within a year or two. I left that as an open point, since it belongs to founders.
- Why coal and wrought iron are made less in most runs was not followed to a single pit.
- The late country was lived for 76 days once, with a program that lacks the last three commits, and on another base (hot-lands).

**measured**

- Main weighing: `iso-run run --quick --number N --cut 120,160 --before 0 --luck L`, 1750 to 1756, planet 5 lucks 1 and 2, planet 7 lucks 1, 2 and 3, against b5ba88199, the commit the branch began from. Ploughed land +12, +15, +17, +42 and +10 in 100 (mean 107,900 to 127,100 ha). Hands in works +4, +9, +24, -8 and -1 in 100 (1,986 to 2,102). Builders 2,730 to 2,663. Investment share 0.052 to 0.049. Deaths 6,266 to 6,217 a year, died of hunger 402 to 359. Real wage 1.25 to 1.39. Output a head at steady prices 9.9 to 9.4, down in three of five. Price level +16 in 100.
- The weighed programs were iso-13 and, for planet 7 luck 3, iso-14. Their marks and those of iso-15 agree to the bit on planet 7 luck 1 for 1750 and 1751. The last merge (iso-16) has other marks: in those two years people, births, deaths, hunger, works, wages and treasury are the same and only `output` differs.
- Coal country from 1800, one luck, means of 1800 to 1815 against b5ba88199: ploughed land 86,600 to 104,300 ha, hands in works 2,599 to 3,619, hands by steam 0 to 22, steam engines made 0 to 0.43 a year, coal 8,150 to 5,990 t, cotton cloth 13.7 to 11.2 t, died of hunger 436 to 522 a year.
- Coal country from 1840, one luck, means of 1840 to 1843: hands by steam 0 to 208, steam engines made 0 to 1.45 a year, power looms 4.8 to 9.8, hands in works 1,344 to 1,653, ploughed land 244,100 to 239,700 ha, output a head 20.9 to 18.2.
- Coal country from 1750, one luck, program iso-12, means of 1750 to 1781: ploughed land unchanged at 101,000 ha, hands in works 3,155 to 4,204, hands by steam 0 to 10, coal 3,529 to 5,577 t, cotton cloth 12.7 to 6.6 t, real wage 1.09 to 0.98, investment share 0.029 to 0.023.
- Later starts against b5ba88199. From 1990 on planet 7, two years, lucks 1, 2 and 3: died of hunger 396 to 1,660, 613 to 420, 1,502 to 1,640; hands in works +38, +63 and +73 in 100. From 1900, four years, one luck each: planet 7 died of hunger 5,937 to 7,399, planet 5 5,097 to 4,718. `iso-run hungry` shows that 1,092 of the dead of 1991 with luck 1 were one group of students without coin; the old program has such student groups too.
- Late country, June to August 1854, 76 days, one run, against the hot-lands program: hands by wind 8,312 to 825, by steam 0 to 1,400, by hand 21,700 to 26,500; hands in works 33,200 to 30,400, builders 12,300 to 9,000, hungry 42,400 to 45,900; an engine is reckoned at 28,500 instead of 220,600 pounds.
- Smoke tests: all 54 passed with the last merged program (`iso-run check --all`, RAYON_NUM_THREADS=2, 468 s).
- Speed: `--stopwatch --work`, planet 7, 1750 and 1751, one thread: 34.6 s of work a year with b5ba88199 and 31.9 s with the branch, which also holds main's own cuts.

**goals**

Land taken in: 10 to 42 in 100 more under the plough in all five pairs of 1750 to 1756 (mean 107,900 to 127,100 ha), 20 in 100 more in the coal country from 1800, about the same there from 1750 and from 1840; the share of land that is wild hardly moves. Technologies used: steam engines are made and used for the first time. From 1750 the first is made in 1787 and 29 a year in 1799, when steam drives 366 of 8,907 hands; from 1840 steam drives 208 hands where it drove none. The number of ideas known is unchanged. Power looms are used from 1840 and still not from 1800. Works built and invested in: hands in works rise by 6 in 100 on the mean of 1750 to 1756, with two of five pairs falling, and by 23 to 39 in 100 in the coal country. Investment as a share is not better (0.052 to 0.049) and builders are about as many. People drawn out of the fields: no gain that I can show. People in towns are the same within 1 in 100 (25,090 to 24,870), and the share of townspeople on farms goes from 0.211 to 0.219.

**same history**

False

**changes what is kept**

True

**weak**

- Where many of a trade have no place, wages now sink over months towards bed and board or what a bench brings. That follows from the rule, and it is harsher than a real country with customary wages. From 1990 the labourer's hour is about half of what it was in the old program. I would look at this first.
- In the late country hands in works fell by 8 in 100 and builders by 27 in 100 within 76 days. It is one run, and I do not know how much of it is the shock of taking free wind away.
- Output a head at steady prices falls in three of the five main pairs and in the coal country from 1750 and 1840. An earlier look with `iso-run worth` suggested that this is valuation and not less goods; I checked that for one year of one run only.
- Coal, wrought iron and cotton cloth are made less in most runs. The cause is not known.
- Several of the numbers are guesses: eight weeks before a new works takes the next best engine (ENGINE_IN_VAIN), and half an engine as the point from which it counts as there. The windmill's frame and the pumping engine's figures are from memory.
- The figures `power_steam`, `power_hands` and the like count hands by what the sum of a works would use, also where the engine is only half paid for.
- The coal country was weighed with one kind of luck for each start, so its differences may be luck. The first steam engine of 1787 was seen with a program two rule changes behind the last one.

**elsewhere**

- crates/people/src/studies.rs and crates/people/src/learning.rs (`would_give`): a year of students of 1990 runs out of coin at once and starves beside cheap wheat, 14,289 of them in one town in December 1990. The old program does it too. It is in OPEN.md.
- crates/works/src/prospect.rs (`Not::Few`, line 285 on): engine works open where nobody has cast iron or bronze left and close within a year or two; ten of them made one winding engine from 1773 to 1780. It is in OPEN.md.
- facts/goods/fuel.toml, line 1379: `black_coal.shaft` asks 6 kWh a tonne at 60 m, where the pumping comes to about 1.1. It looks like a figure of 1900. It is in OPEN.md.
- crates/fields/src/tools.rs, line 201 (`turning`): farms buy what a threshing machine burns and never the engine that turns it. It is in OPEN.md.
- crates/record/src/list/money.rs, `turned`: hands by steam are counted by the sum and not by what stands there. It is in OPEN.md.
- crates/building/src/given.rs, line 78, and crates/works/src/given.rs, line 63: HAGGLES is 0.1 in one and 0.05 in the other, though the second says `as in building`.
- crates/knowing/src/search.rs: boring rushes are untouched, and wanting coal as fire may add to them. One year of 1990 told of 309 dry holes for silver ore. I did not count holes for coal.
- The sheet of `iso-run run` gives December for hunger, so one bad month at the end of a year looks like a bad year. This misled me for a while; `vitals.csv` has the whole year.

**ready**

True

## What the second pair of eyes said

**commits**

- 0bf48d412: `iso-run wheels` says which plants are held up for want of an engine and what they make; two comments put right.
- 332fcbdad and 0fb1c76f1: a cap on the lower steps of a builder's bid list, and its revert. It was my own mistake: it cost a fifth to a third of the builders at work.
- bb79bf290: whoever thinks of buying a closed works reckons with the engine he would use, not with the one the last owner lacked.
- 652b17460: horses at the gin of a pit and those on its roadways are counted once.
- 31a655c5b: a new wheel is worth what it spares beside a horse that is for sale, also where the old wheel still turns.
- 2a13d0a89: sails and the horses for a calm day each do their own hours. The price of an engine is spent only for the part that stands there. `cost::Engine` loses two lists that nobody read.
- 170612e90: a worn wheel goes on turning as long as it can. This takes back one part of 2a13d0a89.
- e752a3ffd: where a mason wants more than others would cost for his work, builders set others to it, and nobody is hired twice for that.
- 0725b0f45 and cdec55887: treaties and open points stand at the end of their pages and match the code.
- 5f861bbfa, 062dc19fd, 21d31f875: main merged into the branch, last at FORM 56. The tip is 21d31f875 on piece/engines, and nothing is uncommitted.

**done**

- I read the whole change with the task beside it. The causes named in the task are mended where they begin: the wage of a handful of hours, bids that never came down, free wind, engines bought by the crumb, and coal nobody could want. I found no coin, goods or hours made from nowhere. Works of the first day are given whole engines, as they were already given looms.
- Mills with sails and something else beside them. Cause: such a mill needed both whole and did only as much as the scarcer one allowed. In the coal country with luck 3, at the end of 1769, ten plants had 10 of the 108 horses they wanted and had asked for up to 164 weeks. Change: each engine gives its own part of the hours. After it, at the end of 1769, six plants had 15.5 of 16 horses and no plant was listed as held up.
- What is spent on an engine. Cause: whoever had one horse of ten chose as if all ten were paid for, so he never thought of a windmill. Change: only the part that stands there and is not worn out counts as spent.
- Horses in pits. Cause: a pit with ponies had two uses for horses, and both were held against the same few. On the first morning eight plants showed 21 of 58 horses there. After the change they show 79 of 58, ponies included.
- Builders. Cause: the new rule lets no builder pay a mason more than two labourers cost, but others were set to his work only where no mason stood in the market at all, so walls waited. The makeshift was also hired anew each week. Before and after, means of 1750 to 1753 on planet 5 with lucks 4, 5 and 6: builders 4,746 to 5,847 (main 5,085), investment 6.2 to 7.1 in 100 (main 6.8), hands in works 2,338 to 2,774 (main 2,326).
- The council that must not end before a room has been let: main had received the same mend from another builder. I kept main's wording in the merge.

**not done**

- I did not live the story of the first engine from 1750 again with the final program. The dates of 1787 and 1792 are the builder's, seen with a program that lacked his last two rule changes and all my mends.
- I did not run the late country of 1854 with my mends. The builder's one run of 76 days there showed 8 in 100 fewer hands in works and 27 in 100 fewer builders. The mend for builders may help there, but nobody has seen it.
- Power looms: none was made in my run from 1800 to 1807. From 1840 to 1847 main made more of them than the branch (0.67 against 0.37 a month).
- Farms still do not use the common rule for bids. The builder says so too.
- The six-year weighing was done with the program before the last merge (against FORM 55). At FORM 56 only the smoke tests were run.

**measured**

- The builder's figure for land does not hold for other luck. He reported 10 to 42 in 100 more under the plough in all five pairs. His own last program, merged with main at FORM 54, on planet 5 with lucks 4, 5 and 6, six years: +2 to +10 in 100 (130,315 to 138,595 ha), hands in works 2,254 to 2,512, investment 6.2 to 5.6 in 100, down in all three pairs.
- Final program against main at FORM 55, `weigh.py 5+6 4,5,6`, 1750 to 1755: ploughed land 127,126 to 130,366 ha (by luck -9,033, +8,274, +10,477), hands in works 2,076 to 2,878 (more in all three), works at work 1,907 to 2,194, investment 6.2 to 6.2 in 100, hands by wind and water 884 to 721, deaths in six years 47,062 to 47,816 (more in all three), people 325,333 to 324,375.
- The same on planet 7, `weigh.py 7+6 4,5,6`: ploughed land 89,440 to 83,524 ha (-16,777, +5,732, -6,704), hands in works 1,939 to 2,630 (more in all three), works at work 1,179 to 1,284, investment 5.8 to 6.1 in 100, deaths 29,856 to 30,050.
- From 1900, planet 7, lucks 4 and 5, three years, against FORM 55: ploughed land 269,946 to 316,430 ha, hands in works 3,192 to 5,185 (+242 and +3,742), deaths 29,180 to 28,694 (+2,619 and -3,591).
- From 1990, planet 7, luck 4, four years, the branch after 2a13d0a89 against main at FORM 54: deaths about 67,400 to 47,500, hands in works in 1993 2,238 to 7,613, people at the end of 1993 750,300 to 778,300. In 1991 alone the hungry were more (597 to 3,262).
- New land, planet 7, lucks 4 and 5, three years, same two programs: ploughed land 2,270 to 3,017 ha, people 4,774 to 4,881, deaths 401 to 386.
- Coal country (`--quick --number 5 --cut 80,100 --before 0 --luck 2`), final program against FORM 55, means of eight years. From 1800: steam engines made 0 to 0.19 a month, hands by steam 0 to 12, an engine reckoned at 3,681 to 353 pounds, a fitter's hour 0.058 to 0.007 pounds, hands in works 2,099 to 3,335, share of people in towns 19.9 to 16.7 in 100. From 1840: hands by steam 0 to 31, hands in works 1,588 to 1,577, ploughed land 184,900 to 203,400 ha, real wage 1.91 to 1.42.
- Wrought iron on planet 5, 1750 to 1753, lucks 4 to 6: 7 in 100 less than main. Coal and cotton cloth are no longer less in those runs, though coal swings widely.
- Speed: thread seconds a day 0.378 to 0.367 on planet 5 and 0.204 to 0.209 on planet 7 against FORM 55. No difference beyond luck, on a busy computer.
- Smoke tests on the tip: all 57 passed (`iso-run check --all`, RAYON_NUM_THREADS=2, 1,228 s). Among them are a world put away in the middle of a year, a game saved and opened again, and one thread against eight.

**goals**

Land taken in: no sure gain in the settled country (3 in 100 more on planet 5, 7 in 100 less on planet 7, both within luck); more on new land and from 1900. Technologies used: steam engines are made and used in the coal country from 1800 and from 1840, where main makes none; the number of ideas known is unchanged; power looms are no better. Works built and invested in: this is the clear gain, with hands in works up 39 in 100 on planet 5 and 36 in 100 on planet 7, more in all six pairs, and more works running; investment as a share is as before, where the builder's version had lowered it. People drawn out of the fields: no gain in six years, as people in towns are 9.5 instead of 9.4 in 100 on planet 5 and 10.2 instead of 10.6 on planet 7, and in the coal country from 1800 fewer live in towns.

**same history**

False

**changes what is kept**

True

**weak**

- Deaths are somewhat more in 1750 to 1755: 1.6 in 100 on planet 5, in all three pairs, and 0.6 in 100 on planet 7. I did not look for the cause.
- What somebody holds out for counts all who stand in the market as people without a place, also those who have ground or a bench of their own and would come only for more. So the hope of the usual wage is reckoned too low and wages sink faster than they should. The builder says too that he would look at wages first.
- `Nobody hires himself out for less than bed and board` is a floor by its form. I let it stand because it has a reason of its own and is worked out from prices, but the managing session should know that it is there.
- Everything that waits for the wind counts wind only in the usual working hours, about 680 a year. A miller who grinds at night would have some 2,000. Corn mills have a recipe of their own and are not touched, but sawing and oil pressing by wind come out too dear.
- Two or three oil mills in the coal country still do a small part of what they wish, because windmills take years to come. My commit message and the comment in `machine::allows` put it down to horses alone, which is only half of it.
- The mend for builders came late. It was tried on planet 5 with three kinds of luck and then weighed only as part of the whole.
- The runs from 1990 and in the coal country are one kind of luck each. The first was made before the last two mends.

**elsewhere**

- crates/works/src/prospect.rs, line 644 (`own_step`): a founder who also builds a pit or a mill for himself does not count the engine of that step in his bill, only that of the main plant. It was the same with machines before.
- crates/trade/src/carrier.rs, line 606: carriers hand their highest price to `market::steps`, whose first step stands well above it, so they bid more than an hour is worth to them.
- Main itself breaks down from 1990 on planet 7 with luck 4: 69,400 hungry in December 1992 and 78,000 in December 1993. The branch has fewer dead there, but 58,400 hungry in December 1992.
- crates/people/src/studies.rs: I confirmed the builder's finding in his own lists. With luck 1, 1,092 of the hungry dead were one group of students, and with luck 2 the old program had 511 dead in such a group.
- Horses run out in the coal country: in 1769 three were made in a month and 28 were asked for in vain. That holds up mills and pits, and belongs to whoever has the farms in hand.

**ready**

True
