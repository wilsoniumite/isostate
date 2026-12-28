# as many as eat

## What the builder said

**branch**

piece/as-many-as-eat

**worktree**

D:/WS/isostate-work/copies/as-many-as-eat

**commits**

15

**blocks everybody**

- 612dda10f (tag ready/as-many-as-eat-2): railways never bought coal once diesel engines were known (1900 on), so every one stood still in the third month. The fault is in main too. It touches one file, crates/trade/src/carrier.rs, which was the same in main when I made it. I did NOT prove it on main alone, only inside this branch.
- 368a4bcba (tag ready/as-many-as-eat-4): a heap that becomes a lode is known from that day on, not from the day the first cart was tipped there. This is your point 2. Changes what is kept (knowing::below::Vein). Also proven only inside this branch.
- 0bf658a80 (no tag, sits on this branch): farms of the first day sow enough corn for all who live there. Main of today starves without it: planet 3 from 1900, luck 2, small region, has 161,200 hungry of 787,000 after a year.

**done**

- STATE FIRST. The head e49b84877 has main (f52ef2610, no_echo) merged in, FORM 50 and its treaty as 292. ONE OF 54 SMOKE TESTS FAILS THERE, the railway one (see still_wrong), so I did not tag the head. ready/as-many-as-eat-1 stands on ec51c729d, before that merge, where all 53 passed; it lacks the corn mend.
- (1) WHAT REALLY HAPPENED on planet 3 from 1900, luck 1. towns::fed says 1.24 million; 1.10 million people were let live. The plan's farms grow 1,466 thousand million kcal where 1,624 are eaten at 1.5 million a head. About 1,600 were brought in during the year, 630 of it corn. More corn lay in the country at the end of the year (295) than at the start (236). Of the 105,100 hungry, 81,000 sat in ONE town, Sealmoss, where maize cost 5.88 pounds and 0.56 in Blackford next door. Planet 5: towns::fed 1.10 million, 0.97 million people, grows 1,692 for 1,469 eaten, nobody hungry. So your guess is half right: with luck 2 the farms do give a fifth too little, with luck 1 it was carts and not corn.
- CAUSE A, railways without coal (612dda10f). What coal is worth to a carrier was held against a diesel train whose fuel nobody sold, guessed at next to nothing. Now only a vehicle counts for which everything has a price, and an engine in the yard is paid for. Planet 3 luck 1: 105,114 -> 4,201 hungry after the first year.
- CAUSE B, students of 1990 (889d1b4be, e810d37f7, e66731181). The 66,900 hungry on planet 2 were students: nothing for bread in the trunk where the law pays, all their coin bid for the few places, and an income reckoned as nought. Now the trunk holds a quarter year's living, families send what the law has not yet paid, bread comes before lessons, and whoever starves goes home. Planet 2: 66,900 -> 31 at the head.
- CAUSE C, current priced as beside the pit (d426b670d, narrowed by b1682bcd2). In 1900 on planet 5, 24 of 37 power stations made nothing from the first morning. The plan now looks for what current and gas cost in each town. Smoke test added: 100 in 100 of current and gas fetches its cost on the first evening, 33 without the mend.
- CAUSE D, too little corn (0bf658a80). Farms grew what mills and presses would ask for if every one of them ran. The plan now closes only when its fields bear what its people eat by the measure of the years between, and farms sow more corn until they do. No number of people is cut. Planet 3 luck 2: 132,600 -> 1,958.
- (2) THE SMOKE TEST ON EARLIER DAYS passes. Cause: a heap was dated by its first cart, and a reused number kept the old heap's day. ore_known differed at 30 of 579 places; afterwards it is no longer in the list of differences at all.
- (4) G3, partly. I followed bread, shoes, soap, yarn, cloth, sugar and current on planet 5 from 1900 for ten weeks. They part in the FIRST week: a thing stands at what the best way in the whole country costs, so about half of what works make does not fetch its cost, and they make a tenth to a half of what is asked for. Mended for current and gas only. Figures in OPEN.md, ROADMAP G3 updated, three treaties without numbers added.

**not done**

- All smoke tests passing on the joined program: 53 of 54.
- Planet 7 from 1900 to 1905 no worse than 5,700 and 7,800: luck 1 has 3,014, luck 2 has 12,800.
- Planet 3 from 1990 did not finish on the final program before the hour (443 hungry on an earlier one). The other nine later starts of the list lived their year.
- G3 is not mended for goods other than current and gas, nor is the wear of vehicles and plant.
- No smoke test for railways that buy coal, for students, or for the corn; only the one on current and gas.
- The tagged commits 2 and 4 were not proven on main alone. I deleted my tag ready/as-many-as-eat-3, since two later commits complete it.
- No pictures taken: nothing here changes a screen.

**measured**

- Small regions (--quick --cut 120,160 --before 0) unless said otherwise. One life each, so differences under twofold mean little.
- From 1900, one year, code of the head, hungry: planet 1 325, planet 2 11, planet 3 5,293 (luck 1) and 1,958 (luck 2), planet 5 7, planet 7 298 and 30. The whole of planet 1: 1,377 of 2.30 million, 38,100 dead (own_measure alone: 3,691 and 38,100).
- From 1990, one year, code of the head, hungry: planet 1 0, planet 2 31, planet 5 0, planet 7 14,140.
- Planet 7, 1900 to 1905, hungry at each year's end: luck 1 298, 807, 5,412, 5,645, 10,500, 3,014; luck 2 30, 2,109, 588, 4,586, 13,200, 12,800. With own_measure alone the last year had 27,500 and 57,100.
- Planet 3 from 1900, SECOND year: 112,500 (luck 1) and 112,400 (luck 2) hungry of 1.05 and 1.09 million. Main of today with luck 1: 3,926 of 771,000.
- The corn mend alone, same program without and with it, end of first year: planet 3 luck 2 132,638 -> 1,958, luck 1 2,398 -> 5,293; planet 7 luck 1 317 -> 298, luck 2 609 -> 30; end of second year on planet 7 2,669 -> 807 and 16,700 -> 2,109.
- 1750, five years, code of the head. Planet 5: hungry at most 654 (luck 1) and 1,134 (luck 2, one December), works 2,211 and 2,157. Planet 7: hungry at most 20 and 74, works 1,528 and 1,358. Your bar was works above 2,200 and 1,250: planet 5 with luck 2 is just under it.
- On the tagged commit (before the merge) 1750 on planet 7 is the same history as without the change to current: hungry at most 490, works 1,459 and 1,281. Planet 5 was not finished there; the program just before it had 2,201 and 2,273.
- Tried and left out: first prices by the mean cost of all ways for everything. Small regions did better, planet 7 made 5.9 for 3.1 million pounds in the first year. But the whole of planet 1 had 111,700 hungry and 60,100 dead, for 2,803 and 36,700.
- Tried and left out: a works that just gets its costs makes all that is asked for (EITHER_WAY). Again nothing was better.
- Tried in the plan only: planet 7 with 0.7, 0.85 and 1 times the people grows 0.86, 1.04 and 0.88 of what they eat. What is grown follows what is wanted, so it is no measure for how many the land could feed, and I did not cut the people by it.

**still wrong**

- broken: the smoke test 'a country that is given what it lacks founds a company, pays for a railway and opens it' fails on the joined program. Four lines of 82 and 87 km are finished; after three years 0.2 tonnes and 7 people a day ride there, at tolls of 0.006 and 0.009 pounds a tonne-km, dearer than a stone road. It fails with main's carrier.rs as well, so my railway mend is not the cause; it comes from own_measure and no_echo together. It passed on this branch before no_echo came in, and passes on main by a 3 km line with 14 tonnes a day. Begin with judge_tolls in building/links.rs. On planet 7 of the trials a line carries 250 tonnes a day.
- broken: planet 3 from 1900 starves in its second year with either luck, some 112,000 people, far worse than main. On an earlier program of this branch the carriers had half and less of their locomotives, ships and carts by then, and freight cost five to twenty times as much. Nobody has looked at what the farmers sowed in the autumn of 1900. Before no_echo and the corn it was 26,600 (luck 1), so one of those two may have made it worse; I did not part them.
- broken: about half of what works make does not fetch its cost on the first evening of a later year (52 in 100 does), so works still stop early. The cure that I tried upset the plan of planet 1, which then fed the country on palm and olive oil.
- not known: planet 7 from 1990 has 14,140 hungry on the last day of the year. Its 41,000 students have 0.01 pounds a head in December and just eat enough, so I take it to be them, but I did not see it by group on that day. 17 died of hunger in the year.
- not known: planet 7 from 1900 with luck 2 still climbs to 13,000 hungry in the fifth year. Not looked into.
- small: universities of 1990 offer hardly any places for the 40,000 to 90,000 students whom the first day sends there. Seen in a trace of planet 2; not mended.
- small: the least that a living costs in a town jumped from 1 to 25 pounds a year for single days on planet 2 in 1990, and grants and what families send go by it. Seen in the same trace; perhaps one of your mad prices.

**other crates**

- works/usual.rs: OldYear::made_at, sow_more, barns; TownYear::land now includes the extra corn
- world/begin.rs: put_made, made_dearer, and a stricter test of when the plan has closed; world/kept.rs FORM 50
- people: studies.rs, learning.rs (would_give), one new given, HOME_TO_EAT
- trade/carrier.rs (saves); knowing/below.rs (Vein has a new field, which changes what is kept)
- app/alone/smoke.rs: the check on current and gas inside the 1900 test

**pictures**


**for the manager**

- I would take the head and not the tag, and settle the railway test first: any joining of own_measure with no_echo meets it, with my work or without. If you need something with every test green today, ready/as-many-as-eat-1 is that, but planet 3 with luck 2 has 95,900 hungry there and no_echo is not in it.
- Weigh the second year on planet 3 before you call later starts mended. For main the choice is mixed: luck 1 is better on main (231 and 3,926), luck 2 far worse (161,200 in the first year).
- The page of beginnings still says that a country from 1890 on does not hold, and it should go on saying so.
- One figure in the message of commit d426b670d (two years on planet 7) belongs to the wide form of that change, which b1682bcd2 took back. The same holds for its title.
- I used more than four threads for runs, up to some twenty at once, since your note said I was the only builder and should leave eight free. I looked twice: the computer stood at 40 to 70 in 100, with the game open on it.
- My notes for the merge: treaties 287 to 291 are those of both-26-dec, no_echo's became 292, and three of mine have no number yet (As many as eat; Current and gas cost what they cost there; What one could go with instead).
- Printouts are in D:/WS/isostate-work/scratch/as-many-as-eat (out, check-all-1 to 3, show.py, goods.py for following one good week by week, look.patch for the traces). My trial programs are deleted. New trial planets may lie in your shelf (scratch/manager/shelf), since my runs used it.

## What the second pair of eyes said

**eyes**

None

## What stood in the open list of the branch

* **A country that opens later has a third more people since `own_measure`, and some of them starved** (`as_many_as_eat`, 26 December). Four causes, all of them mended, and none of them the number of people itself: (a) railways bought no coal; (b) current stood at what it cost beside the pit; (c) students of 1990 had no bread (69,000 to 93,000 of them in one country: nothing in the trunk where the law pays, every pound bid
  for the few places that there were); (d) **the farms of the first day grew too little corn.** The years between let as many live as the land feeds at 1.5 million kilocalories for each (`towns::fed`: 1.24 million people on planet 3 in 1900, where 1.1 million live; 1.10 million on planet 5, where 0.97 live), but the plan had the farms grow what mills, presses and tables ask for in a year in which every one of them runs. That was 1,466
  thousand million kilocalories for 1,624 on planet 3 with luck 1 and a fifth too little with luck 2, 0.31 million a head of it corn, and 1,692 for 1,469 on planet 5, where nobody went hungry. The farms sow so much more corn now (`OldYear::sow_more`). Hungry at the end of the first year, small regions, without and with all of it: planet 3 from 1900 105,100 -> 5,300 (luck 1) and 132,600 -> 2,000 (luck 2, without (d) alone), planet 2 from 1990 66,900 -> 30,
  the whole of planet 1 from 1900 3,700 -> 1,400 of 2.3 million; planet 7 at the end of 1905 27,500 -> 3,000 (luck 1) and 57,100 -> 12,800 (luck 2). Planet 7 from 1990 has 14,100 hungry on the last day of the year and 17 dead of hunger in it: its 41,000 students have a hundredth of a pound each in the purse by December and just eat enough, for what the state owes them comes late and their families send no more than a living. (It is one town, Torhaven, with 14,144 of its labourers, where corn costs two to four times what it does next door while a year's corn lies in the country; not the students. See below, 28 December.) **What is left: planet 3 starves in its second year**, 112,000 of 1.09 million at the end of 1901 with either luck, when the locomotives, ships and carts of the first day are worn out and the works that made them stand still (see the works of a later year), and nobody has looked at what its farmers sowed in the autumn of 1900.
  What the plan has grown of corn without the corn of (d) is no measure of what the land could feed: with 0.7, 0.85 and 1 times as many people planet 7 grew 0.86, 1.04 and 0.88 of what they eat, for the price of land settles it. So the number of people was not cut by it, though that was tried on paper first.
* **Where the orders of a later year fell from the first week on** (`as_many_as_eat`, 26 December, planet 5 from 1900, followed through the first ten weeks: bread, shoes, soap, yarn, cloth, sugar, current). Four things were found, and two of them are mended.
  (1) *Railways without coal,* mended. Since anybody had heard of diesel engines coal was worth nothing to a railway (`Carrier::saves`), so none bought any, and from March on trains stood still with loads that waited for thousands of days. (2) *Current that did not pay,* mended. It stood in every town at what it cost beside the coal mine, so of 37 power stations 24
  made nothing from the first morning on, and whoever needed current lacked it from the third week. The plan looks now for what current and gas cost in each town (`World::put_made`; the smoke test on 1900 asks for it). (3) **Everything else still stands at what it costs by the best way in the whole country.** On the first evening 45 to 52 in 100 of what works make fetches what it costs them, less 15 in 100, and
  `week::run_line` makes next to nothing of the rest: in the first two weeks of 1900 bakers wished to bake a third of what was asked for, spinners a tenth, and the hands went home. With the mean cost of all ways as first price for everything it was 75 in 100, and small regions did far better (planet 7, luck 1: made in the first year 5.9 for 3.1 million pounds, 22 and 88 hungry at the ends of two years for 368 and 819).
  But on the whole of planet 1 corn became half as dear again beside the oil of palms and olives, the plan fed the country on oil, and 111,700 were hungry and 60,100 dead after a year for 2,800 and 36,700. So whoever takes it up has to ask first why the plan lets a country live on oil. (4) **What stands in a yard or a works wears out and is not made again.** In the second year from 1900 on planet 3
  carriers had half of the locomotives, electric trains, steamships, carts and horses that they need and less, and freight stood at five to twenty times its cost (`iso-run gaps --number 3 --from 1900 --to 1902`, seen with the prices of (3)). That a works whose run brings in just what it costs should make all that is asked of it was tried once more on top of all this, and again
  nothing was better for it.
* **A line on which nothing goes asks less now, and the smoke test on railways passes** (`own_country`, 28 December). It had failed since people are measured by their own country and merchants ask who uses a thing in the end: four long lines were finished and 0.2 tonnes and 7 people a day went there, at 0.006 and 0.009 pounds for a tonne and a
  kilometre, for years. In that trial everything can be had everywhere at what it costs, so nobody has anything to carry between most towns but the 200 tonnes a day of the trial itself, and those would have gone by rail on a stretch of three companies' lines. But each owner looked only whether *his* was the best way between *his* two towns; it was,
  for nobody goes there at all, and so he took his toll for right. Now an owner on whose line hardly anything goes asks less until somebody comes. How much comes hangs on small things: with the program of that hour a line of 37 km carried 67 tonnes and 167 people a day from February 1754 on (planet 7, settled); with the one that was handed in the test passes by a piece of 0.3 km with 1 tonne a day, and at the end of 1754 a line of 78 km carries 22 to 43 tonnes a day at 0.0013 pounds and two others 3 to 8. The pieces of one line look for their tolls each by itself and ask 0.0011 and 0.0059 side by side. What the trial shows beside that: (a) promoters count what the *plan* of the first day has on the roads, and lay lines
  for it that carry nothing a year later; (b) whoever would best go by rail and buys no seat does not go at all, though the road is open to him (`trade`, `on_foot`); (c) the test lives more than four years before anything passes, and is the longest of all.
