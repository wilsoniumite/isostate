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
