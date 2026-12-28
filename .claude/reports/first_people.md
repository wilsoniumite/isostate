# first people

## What the builder said

**branch**

piece/first-people (last commit 3c2a86db6 = tag ready/first-people-3). Earlier tags: ready/first-people-1 (new land, already in main) and ready/first-people-2 (efde6e868: the clerks of Averil alone, put straight onto main 680828e30)

**worktree**

D:/WS/isostate-work/copies/first-people

**commits**

20

**blocks everybody**

- efde6e868 (tag ready/first-people-2): on Averil 1,380 of 4,000 settlers copied books by hand on the first morning. One file, crates/works/src/usual.rs. The manager waits for it with the version.

**done**

- CLERKS OF AVERIL (ready/first-people-2). Cause: on new land the works were taken out of the list of ways before the ways were weighed, so copying was the only way to a book and got all of it. Change: the ways are weighed as at home, then the works are left out; a bench here makes only the part that benches make at home, and the rest is brought. Food is still made here whatever it takes. No list and no new number. Before and after on planet 21, full size: clerks 1,380 -> 0, people on the land 54 -> 89 in 100. Of clocks 6 in 100 are made at a bench, of jewellery 63, of toys 65; the rest is brought. The plan of planet 5 did not change, planet 7 has a few carpenters and smiths fewer. An old country of 1750 lived one year with it and without it: all 14 figures the same.
- (1) NEW LAND opens with young farming families on ground they broke, with a cabin each and food until their first corn is in; no works, pit, bank, landlords or orchards on the first morning (in main since ready/first-people-1). New since then: young people who set up a farm take their part of the bread along, whoever has less than half a farm claims ground at once, and parents and children give each other bread out of the barn. Cause: a dearth of 1759 (planet 5, luck 2) killed 1,521 by hunger next to farms with 15 to 24 weeks of food.
- A SECOND MARKET WHERE ALL FARM. Cause: a village needed enough hands near it who do not farm, and where all farm there are none (up to 5 villages would have paid, none had the hands). Change: smiths and bakers of the old market whose customers go over are counted, and they do go along. Planet 5, luck 2: one post after thirty years before; now one town and two posts.
- (3) THE PLAN OF A LATER YEAR FARMS WITH THE MACHINES OF ITS YEAR, chosen by the sum that farms use on any other evening. In the plan of 1990 (planet 7) 624,000 of 870,000 people were on the land; now it is 20 in 100. In 1950 some 508,000 of 700,000 live in towns, where it was about 110,000.
- (4) PEOPLE AT REST are in the plan by the yearly rule (4 in 100 in 1750 and 1900, 9 in 1950, 13 in 1990). As many girls as boys: of an odd number the odd one falls by luck, where it was always a boy. Programmers are in the plan of 2020 (93). Students of the years before are sent off in the second week.
- (2) THE YEAR OF WORK of a later start is settled in the plan (commit e7e170dff, before the note that gave it to own_measure). In 1850, 1900 and 1990 it hardly moves in the first two weeks (2,061 hours on day 0 and on day 14 in 1900).
- WHAT PEOPLE HAVE HAD BEFORE THE FIRST DAY. Cause: in 1950 nobody had been vaccinated, nobody made a vaccine, and no town had ever had a fever. As soon as 1950 had real towns, fever took 4.9 in a thousand in the first year (0.4 before). Change: cures are in the plan's basket, people open with a year's care, and a town works out who is safe from which fever by the usual rule. Deaths of the first year of 1950 on planet 7, luck 1: 13,070 -> 9,683 (9,320 in the main I began from).
- BARNS OF AN OLD COUNTRY hold only what the country eats, sows and feeds of one harvest. Cool country: 489 -> 401 thousand million kcal of corn in January with luck 1, 565 -> 439 with luck 3. With luck 2 the rule cuts nothing, since the fields there bear no more than is used.
- Two smoke tests look at the first day now: on new land who is there, whose the ground is, food, and that no works stands; in 1900 that some are at rest and that the year of work stays within 5 in 100 after some weeks.
- Pages: comparison/reading/settlers.md (what was read, what is from memory, not checked by a second reader), OWNGROUND.md, design page 15, ten treaties marked (new), OPEN.md.

**not done**

- (5) held::sows_the_rest stays. Without it 1900 on planet 7 has 469,500 and 468,200 people after two years for 476,200 and 479,700 with it (lucks 1 and 2). The cool country has 391,200, 392,200 and 392,800 for 395,000, 394,500 and 395,300 (lucks 1 to 3), with 1,200 to 2,200 more dead in the second year. The plan sows for a year in which all goes well and nothing over; that has to come first.
- The line on the page of beginnings for a country from 1890 on stays. It speaks of works that stand still for want of fuel or current, and I did not measure that. Whoever has mended it (late_works) takes it away.
- What people put by is spent on nothing in the plan, so late plans leave hands idle. I built it and left it out: in 1990 idle hours fell from 423 to 145 a head and 2,456 works stood after two years instead of 1,574, with as many alive (one luck). But in the plan of 1750 rents fell to a third and a third more land was ploughed. Patch: D:/WS/isostate-work/scratch/first-people/building-in-the-plan.patch
- New land that opens in a later year was not looked at.
- The final measurement is planet 7 (small region) with three lucks, one pair of 1900 on planet 5, and the cool country with three lucks. The other later years on planet 5 were measured only with an earlier state, luck 1.

**measured**

- HOW: m0 = main 680828e30, u1 = the same main with my parts, whose code is that of the last commit. Planet 7 at 120 by 160 km, two years, lucks 1, 2, 3. Figures are means, main -> mine. New land is in both. Three lucks are few: most differences are within what luck does.
- 1750: alive 193,000 -> 193,300 (+320, +330, +310); deaths in both years 9,523 -> 9,213. Hardly changed, as asked.
- 1800: alive 234,800 -> 235,400 (+690, +740, +200); deaths 11,926 -> 11,474; hungry at the end 1,338 -> 1,407.
- 1850: +3,800, +1,500 and +64,600 alive. The mean hangs on the third pair: main had a famine there (167,500 hungry in December 1850), mine 13,600. Take the other two for the usual effect.
- 1900: alive 473,000 -> 475,300 (+2,500, +5,300, -1,100); deaths 21,200 -> 18,231. Hungry at the end 15,133 -> 9,673, but with luck 3 11,900 more than main. Planet 5, luck 1: 674,100 -> 680,500 alive.
- 1950: alive 694,600 -> 690,300, fewer each time (-3,600, -3,500, -5,800), by births: 21 -> 19 in a thousand a year. Deaths 20,041 -> 19,313; hungry at the end 5,841 -> 351.
- 1990: alive 851,100 -> 849,900 (+2,600, -3,900, -2,400); births 20 -> 14 in a thousand; deaths 28,196 -> 27,452, but more in the first year with lucks 2 and 3; idle 9 -> 15 in 100.
- Cool country (planet 5, 48,-20), 1750, lucks 1 to 3: alive 393,600 -> 395,400 (+1,600, +3,600, +200); deaths in both years 21,358 -> 19,569.
- New land over thirty years, last program, people at the end of 1780 out of 4,000: planet 5 7,200 (luck 1) and 12,700 (luck 3); planet 7 9,200 (luck 1) and 13,600 (luck 3). A main without any of my work had 2,300 to 4,600 left after three years on the same planets (lucks 1 and 2).
- Averil (planet 21, full size) after three years: 4,823 and 5,008 with my whole branch (lucks 1 and 2); 4,858 and 4,393 with ready/first-people-2 alone, where luck 2 has a dearth in the third year (552 dead).
- Smoke tests: all 47 passed for the code of the last commit (after it only OPEN.md changed), and all 47 for ready/first-people-2. ready/first-people-1 I never ran through them by itself.

**still wrong**

- not there yet: the barns of the cool country are too full in January: 411, 432 and 428 thousand million kcal of corn (lucks 1 to 3), of which people eat 223 to 253 in the year. One cause seen with iso-run food: farms hold all that is left of the harvest, and homes (85), works (23) and merchants (7 of 411) have their stores on top. What is laid in there should come out of the barns.
- not there yet: the plan sows nothing over for a bad year. Tried by leaving out the first morning's rule: the first corn harvest of the cool country is then 235 instead of 458 (luck 1, an earlier state of the day).
- hard ground: new land still has dearths. In two to seven of thirty years more than one in twenty died, and once one in five (planet 5, luck 1, 1767: 1,442 of 7,077). Lived with the last program on four landings. In the one dearth I read group by group it was those with a trade and no field who starved, and the smallest farmers.
- not known: why couples of 1950 and 1990 have fewer children than before. Seen in all six pairs. The new figures are nearer to England's as I remember them (16 and 14), but nobody has looked at the cause.
- not known: 1900 with luck 3 has 11,900 more hungry at the end of the second year than main, with as many dead. One pair, not looked into.
- small: some 27 people who live from a business on new land open with 230 to 390 pounds a head a year, since whatever is over in the plan falls to them. Main has it too (229 and 270 on planets 5 and 7).
- small: few works stand on new land after thirty years, 1 to 27 in the four landings.
- small: fevers before the first day are reckoned town by town, without what one town sends to another, and with today's town and water.

**other crates**

- CHANGES WHAT IS KEPT: board TownYear (brought, custom) and LiesYear, fields Small, people Town and Studies (waits). world::FORM is not touched; whoever merges raises it.
- board: opening.rs (trait Households: year_by_now, at_rest)
- works: usual.rs
- towns: founders.rs (hands_for), farmsteads.rs, first.rs, card.rs, tally.rs
- cost: food.rs, and given.rs with FOLLOWS_CUSTOM 0.5, a guess and marked so
- banks: found.rs; building: usual.rs; world: begin.rs
- screens: pages/beginning.rs and words/en/screens.toml; app: alone/smoke.rs
- For the drawing (not touched): on new land's first morning there are full hedges round every field and tiled brick houses at the quay, and fruit trees planted that winter stand full grown and in bloom in May 1750. In 1780 a long straight grass bank runs across the harbour of Stillhaven (new1780/village.png).

**pictures**

- D:/WS/isostate-work/scratch/first-people/pics/new1780/village.png
- D:/WS/isostate-work/scratch/first-people/pics/new1750/landing.png
- D:/WS/isostate-work/scratch/first-people/pics/new1780/far.png
- D:/WS/isostate-work/scratch/first-people/pics/new1750/far.png
- D:/WS/isostate-work/scratch/first-people/pics/new1750/farm.png
- D:/WS/isostate-work/scratch/first-people/pics/new1780/landing.png
- D:/WS/isostate-work/scratch/first-people/pics/new1780/wide.png
- D:/WS/isostate-work/scratch/first-people/pics/new1750/wide.png

**for the manager**

- Take ready/first-people-2 for the version: one file on today's main, all 47 smoke tests passed, and an old country lives the same.
- ready/first-people-3 is the whole branch and has main up to 680828e30 in it. I would merge it: fewer dead in both years together in every year tried, and 1750 hardly moves. What speaks against it is 1950, with 3,500 to 5,800 fewer people each time, by births.
- It will meet own_measure: my commit e7e170dff has the year of work of a later start in people/hours.rs (settle, by_then, for_years) together with the machines and the people at rest, and I did not take them apart. If own_measure has its own answer, theirs should stand; the plan only needs Households::year_by_now to say a custom.
- Ten treaties are marked (new) and want numbers.
- A second reader should look first at bread_for_kin (people/purse.rs), hands_for with FOLLOWS_CUSTOM (towns/founders.rs) and lived_through (people/sickness.rs). They work in every country and not only on new land, and I measured them only all together.
- The pictures were taken with states from earlier in the day, not with the last commit.
- Planets, programs and smoke folders that I made are deleted; printouts (runs/, plans/), scripts and pictures are kept in D:/WS/isostate-work/scratch/first-people. The final pairs are runs/m0-* and runs/u1-*, and write_open.py makes the table of OPEN.md out of them.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

bafb2ed45d693d031b49257b57fe80c8da47d69b (branch piece/first-people; main 680828e30 is in it). TAKE BEFORE ANY RELEASE of 0.14.1: tag ready/first-people-4 = 5671dbfa9, one file (crates/towns/src/plan.rs) straight onto main 680828e30. In 0.14.1 as it was built, two of twelve kinds of luck on planet 7 (120 by 160 km) put all 4,000 settlers ashore on an islet of one or two hectares without a field: luck 12 has 1,133, 23 and 5 people left after one, two and three years, luck 5 has 2,656 after two. With the tag these two have 5,034 and 3,926 after three years; with the whole branch 4,916 and 4,787. All 47 smoke tests passed for the tag; two landings that were on firm ground before and an old country of 1750 over 200 days came out the same (same mark for the old country). ready/first-people-3 is without my five mends, so take the head and not that tag. What is kept changes, as the builder said; I left world::FORM alone and added nothing to it.

**smoke**

All of the 47 passed, in 283 s (real 4m43.5s, RAYON_NUM_THREADS=1). Run at ad2105f99; the last commit bafb2ed45 changes one sentence of OPEN.md and no code. Printout: D:/WS/isostate-work/scratch/first-people-eyes/check-final.txt. For ready/first-people-4 on main alone: All of the 47 passed, in 374 s (check-land.txt).

**refuted**

- 'NEW LAND opens with young farming families on ground they broke': not with every luck. On planet 7 with lucks 5 and 12 the plan had 0 hectares and some 3,300 people who 'live from the land'. With the builder's own last code luck 5 went from 4,000 to 3,671 after two years and to 738 after thirty, with 2,374 dead in 1776. The harbour was judged by all land within 12 km as the crow flies, across the water too. The builder's landings (lucks 1 to 4) did not meet it. Mended.
- 'A town works out who is safe from which fever by the usual rule': the rule acted nowhere. It ran on the evening on which the country is laid out, when no town has a built-up square metre on the board, so nobody was crowded and no fever ever began: every figure was 0.00 in all eight towns of 1750, 1800 and 1850. The fewer dead of 1950 therefore came from vaccines and a year's care and not from this. Mended; in 1900 now up to 45 in 100 of a town are safe from throat fever, in 1950 up to 47 from influenza, in small towns of 1750 still next to nobody.
- 'Students of the years before are sent off in the second week': true for 1950 (4,288) and 1990 (21,120). In 1900 with luck 3 they went on day 78, when a first university offered a place, and with luck 5 never in two years. In 1750, 1800 and 1850 the country went on waiting, so the first university ever founded would have got pupils with years of study behind them. Mended.
- 'Smiths and bakers whose customers go over are counted, and they do go along': masters were counted too, and people never sends them (along.rs, COME_ALONG). It was 6 in 100 of the keepers in the one case I caught. Mended.
- The comment that kin give 'never more than a small part of what the others have in hand' was false: the part was counted anew for each group in need, and since parents now give to children too, up to 62 in 100 of a purse went in one week on new land (KIN_GIVE is 2). The fault was there before; the piece made it larger. Mended; over eight landings of thirty years it changes nothing that can be told from luck (62 people fewer on the mean, t -0.2).
- 'Programmers are in the plan of 2020 (93)' is no work of this piece: the plan of 2020 in main has 79 of them. The plan of 1990 has none, before or after.
- 'Now one town and two posts' (planet 5, luck 2) did not come again: with my last code that landing has one town after thirty years, and with the purse of kin unmended also one. Of eight landings two have a second market (396 and 22 people); without the last two mends four of eight had one.

**held**

- Clerks of Averil: lived both programs on planet 21 at full size. Main has 1,402 clerks and 54 in 100 on the land, the branch 0 and 88. The plan did not change with my mends (luck 1). That an old country is untouched by it I checked in the code only: there the part made here is exactly 1 and nothing is left out.
- An old country of 1750 hardly changes: planet 7, luck 4, which the builder had not tried, 193.3 to 193.6 thousand after two years, 9,292 to 8,993 dead. With my mends lucks 1 to 3 and the cool country with lucks 1 to 3 stay within 400 people of the builder's last program.
- 1900 is better: planet 7 luck 4 460.5 to 468.8 thousand alive, 17,024 to 9,467 dead in the second year; planet 5 luck 4 666.3 to 669.8. Luck 3 stays bad (26,500 to 28,200 hungry at the end of the second year in main's place of 16,400), as the report says.
- The plan of a later year farms with machines: planet 7, luck 4, farm people in the plan of 1990 from 587,000 to 157,000 of 868,000, in 1950 from 379,000 to 132,000 of 687,000.
- People at rest in the plan: 13 in 100 in 1990 and 9 in 1950 in my prints, 4 in 1750 and 1900 in the builder's.
- The year of work of a later start: 2,076 hours at the end of 1900 and 2,095 at the end of 1901 (planet 7, luck 5), and the smoke test holds it within 5 in 100 over some weeks.
- Barns: I suspected that 1.5 million kilocalories a head would starve 1900 and 1990, where the rule keeps 60 to 80 in 100 of a harvest. In 1900 (luck 3) corn never falls under 243 thousand million kilocalories, and people eat 207 in the year. In 1750 on planet 7 the rule cuts nothing.
- Bread among kin really moves and comes from nowhere: up to some 640 million kilocalories a year on a landing, out of barns of farmers who have more than they need; next to nothing in old countries (5 in 120 days).
- Without the first morning's rule 1900 and the cool country do worse: I read it in the builder's printouts (w1, n0, n1) and did not live it again.
- No day has become slower: a year of 1750 on planet 7 by the work of one thread is 24.3 in main and 23.7 here (iso-run run --stopwatch --work).
- New land over thirty years with the last program: eight landings (planet 5 lucks 1, 2, 4; planet 7 lucks 1, 3, 4, 5, 12) all live, with 6,080 to 13,067 people. All twelve lucks on planet 7 have 4,682 to 5,038 after three years, and the first six on planet 5 4,964 to 5,061 (lucks 7 to 12 there were lived but not read one by one).
- Nothing of other builders was undone: main is an ancestor of the branch, and I read the whole difference.

**mended**

- a2bb71f75 (also alone on main as ready/first-people-4): settlers choose a harbour by the land to which they can walk, and not by what lies across the water (towns/plan.rs, isles)
- 947556c37: a new market counts only on those who really come along; a master stays with his shop (towns/founders.rs)
- 124adf13d: the fevers before the first day are reckoned when it is known how close a town's people live (people/sickness.rs)
- 71dd840fe: where no university offers a place in the second week nobody was at one, and nobody goes on waiting (people/studies.rs)
- 862e67ce8: what a family gives in a week is one small part of its purse for all of its kin together (people/purse.rs)
- ad2105f99, bafb2ed45: four treaties brought in line with the code, and OPEN.md says what I found and what is still so

**left**

- The hands that no longer plough stand idle in the towns: in the plans of 1950 and 1990 (planet 7, luck 4) 231,000 of 687,000 and 314,000 of 868,000 people live as day labourers, and 3 to 4 in 100 of the hours they have for hire are wanted. The task named 87 in 100 of hands idle; they have moved from the farm to the street. The report says only that idle hands rose from 9 to 15 in 100.
- 1950 ends with fewer people than main under every luck tried: 3,500 to 5,800 fewer with lucks 1 to 3 and 9,900 fewer with mine (luck 4). Births fall in 1950 and 1990; nobody knows why.
- 1990 loses more in its first year with lucks 2 and 3 than main does (15,300 and 19,100 dead for 14,100 and 14,900; 12,700 to 13,000 hungry at the end of 1990 with luck 3). It came out again with my program. Cause not looked for.
- New land still has bad dearths: one in five died in 1767 on planet 5 with luck 1, one in six in 1761 with luck 2, one in nine on two others.
- Settlers plant for a market that is not there: in the first month those of Averil lay out 650 and 830 hectares of orchard, much of it for coffee, and 480 and 290 of madder (lucks 1 and 3) beside 1,300 to 1,400 hectares of corn. They sow by the prices of home. So 'no orchards' holds for one morning, and the pictures of May 1750 show it. Main does the same.
- Some 27 people on new land who live from a business, with no works standing, open with 390 pounds a head a year on Averil (57 in main) and have 165 to 230 servants, one settler in twenty. The report calls the pounds small and does not name the servants.
- A second market is rare: six of eight landings have one town after thirty years, for 6,000 to 13,000 people.
- The smoke test of new land lives one landing only, so it would not have found the islet. A look at the plan alone for a dozen kinds of luck would.
- FOLLOWS_CUSTOM 0.5 is a guess and marked so. What those at rest get is capped at half of what the others earn by a bare min(0.5) that nobody counts (works/usual.rs); I saw no plan near it.

**missing**

- (5) held::sows_the_rest stays: the plan sows nothing over for a bad year. The builder says so and shows it.
- Programmers and others whom late recipes ask for: nothing was done; the plan of 1990 has none.
- New land that opens in a later year was not looked at, by the builder or by me.
- Of (2) the manager gave the year of work to own_measure; commit e7e170dff has its own answer in people/hours.rs and will meet it at the merge.
- Not lived by me: 1800 and 1850 as pairs of two years, later years on planet 5 other than 1900 (main's 1990 there was begun and not read), and any year on a whole region but Averil.
- What was read about settlers (comparison/reading/settlers.md) has not been checked against its sources by a second reader; I did not do it either.

**pictures**

- D:/WS/isostate-work/scratch/first-people/pics/new1750/landing.png: seen. Hedges round every field and orchards in blossom in the first spring, as the report says
- D:/WS/isostate-work/scratch/first-people/pics/new1750/farm.png: seen. Tiled brick houses round the market and a stone quay, ten months after the landing
- D:/WS/isostate-work/scratch/first-people/pics/new1750/far.png: seen. Cleared ground round the bay with cabins on it, forest beyond
- D:/WS/isostate-work/scratch/first-people/pics/new1750/wide.png: seen. One landing in an empty region
- D:/WS/isostate-work/scratch/first-people/pics/new1780/landing.png: seen. Many orchards, a pit, a village at the edge of the town, and long straight green banks that run across fields and roads
- D:/WS/isostate-work/scratch/first-people/pics/new1780/village.png: seen. A straight grass bank across the harbour of Stillhaven, as the report says
- D:/WS/isostate-work/scratch/first-people/pics/new1780/far.png: seen. The country has filled round the bay, with three villages
- D:/WS/isostate-work/scratch/first-people/pics/new1780/wide.png: seen. After thirty years the settled land is hardly wider than at the start
- All eight were taken with earlier states of the piece, as the builder says; I took none of my own

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

*Tried again on 25 December (`first_people`), when the plan had horses and machines, people at rest and
  barns that hold what a country eats of one harvest:* **it still cannot go.** Without it 1900 on planet 7 has 469,500 and 468,200 people after two years, and 476,200 and 479,700 with it (lucks 1 and 2; 13,800 and 14,800 dead in the second year for 9,000 and 9,400). The cool country has 391,200, 392,200 and 392,800, and 395,000, 394,500 and 395,300 with it
  (lucks 1, 2 and 3; 2,200, 2,000 and 1,200 more dead in the second year). What it does: the plan ploughs more than it sows, and the rule sows the rest with bread. In the cool country (luck 1, with an earlier state of that day) the first harvest is 235 thousand million kilocalories of corn without it and 458 with it. People eat 161 and 218 of them in that year, and the second harvest is 323 and 261. So the plan sows
  enough for a year in which all goes well, and nothing over. What a farmer sows for a bad year is no line of the plan yet; that is what has to come before the rule can go.

  **The barns of the cool country are still too full on the first day.** Since that evening they hold only what a country eats, sows and feeds of one harvest (`fields/open.rs`, `eaten_of_a_harvest`; where the fields bear no more than that it cuts nothing, as with luck 2). Even so 411, 432 and 428 thousand million kilocalories of corn lie
  there in January (lucks 1, 2 and 3), and people eat 223 to 253 of it in the year. One cause is seen and not mended: the farms hold all that is left of the harvest, and homes, works and merchants have their own stores on top of it, 85, 23 and 7 of the 411. What is laid in there on the first day (`people/opening.rs`, `laid_in`; the works, trade) should come out of the barns.

* **What the first day has now** (25 December, `first_people`; treaties *Who lands on new land* to *What people have had before the first day*). The same main without the parts on later years (new land is in both) and with them, planet 7, 120 by 160 km, two years each; in 1750 only who is at rest, the students, the nurses, the fevers lived through and what lies in the barns could change anything:

  | year, planet 7 | lucks | thousand alive after two years (by luck) | hungry then | deaths in both years | births in both | idle, in 100 | works then |
  |---|---|---|---|---|---|---|---|
  | 1750 | 3 | 193.0 -> 193.3 (+0 +0 +0) | 1,851 -> 214 | 9,523 -> 9,213 | 14,827 -> 14,839 | 11 -> 12 | 1,084 -> 1,081 |
  | 1800 | 3 | 234.8 -> 235.4 (+1 +1 +0) | 1,338 -> 1,407 | 11,926 -> 11,474 | 17,292 -> 17,395 | 6 -> 7 | 942 -> 959 |
  | 1850 | 3 | 295.5 -> 318.8 (+4 +1 +65) | 29,937 -> 2,711 | 37,291 -> 15,260 | 20,613 -> 22,501 | 10 -> 9 | 1,140 -> 1,219 |
  | 1900 | 3 | 473.0 -> 475.3 (+2 +5 -1) | 15,133 -> 9,673 | 21,200 -> 18,231 | 26,369 -> 27,010 | 16 -> 18 | 1,441 -> 1,516 |
  | 1950 | 3 | 694.6 -> 690.3 (-4 -4 -6) | 5,841 -> 351 | 20,041 -> 19,313 | 29,673 -> 26,113 | 12 -> 13 | 1,599 -> 1,682 |
  | 1990 | 3 | 851.1 -> 849.9 (+3 -4 -2) | 1,587 -> 32 | 28,196 -> 27,452 | 33,735 -> 23,096 | 9 -> 15 | 1,343 -> 1,542 |
  | 1750, the cool country | 3 | 393.6 -> 395.4 (+2 +4 +0) | 1,278 -> 632 | 21,358 -> 19,569 | 29,760 -> 29,819 | 14 -> 13 | 2,718 -> 2,635 |

  The mean of 1850 hangs on one pair: main had a famine there with luck 3 (167,500 hungry in December 1850), and mine had not (13,600). With the other two lucks 1,500 and 3,800 more live. 1950 ends with 3,500 to 5,800 fewer people each time, by its births: 19 in a thousand and year where it was 21, and 1990 has 14 where it was 20
  (from memory England had 16 and 14). Why couples have fewer children there nobody has looked at; more people without work and the old at rest are two guesses.
  *Another kind of luck, by a second pair of eyes* (luck 4, two years, main -> this): 1750 193.3 -> 193.6 thousand, 1900 460.5 -> 468.8 (17,000 dead in the second year of main and 9,500 here) and planet 5 666.3 -> 669.8, 1950 678.3 -> 668.4, 1990 833.3 -> 832.3. In the plans of 1950 and 1990 (planet 7, luck 4) those who no longer plough are day labourers in the towns:
  34 and 36 in 100 of all people live by that, and 3 to 4 in 100 of the hours that they have for hire are wanted.
  **The page of beginnings keeps its line for a country from 1890 on**: these runs say that people live, and not whether works stand still for want of fuel or current, which is what the line says. Whoever has mended that (`late_works`) takes it away.

* **New land after thirty years** (end of 1780, the last program of that evening): 7,200 and 12,700 of 4,000 on planet 5 (lucks 1 and 3), 9,200 and 13,600 on planet 7 (lucks 1 and 3). In two to seven of the thirty years more than one in twenty died, most of them between 1757 and 1767, and once one in five (planet 5, luck 1, 1767). It is those with a trade and no field who starve then, and
  the poorest of the small farmers. A run some hours earlier (planet 5, luck 2) was looked at more closely: a town and two more markets stand there at the end. What is not right yet: (a) those who live from a business there, some 27 people, open with 230 to 390 pounds a head and year, since whatever is over in the plan falls to them; (b) few works stand after thirty years, 1 to 27; (c) the picture has hedges round every field, fruit trees of full height in their first spring and brick houses at the quay on the first morning.
  *A second pair of eyes, that night:* with two of twelve kinds of luck on planet 7 (5 and 12) all 4,000 went ashore on an islet of one or two hectares and had no field at all; in 0.14.1 5 of them were left after three years with luck 12. Mended (`towns/plan.rs`, `isles`): twelve landings on planet 7 and twelve on planet 5 have 4,680 to 5,060 people after three years.
  Still so: (d) in the first month the settlers of Averil lay out 650 and 830 hectares of orchard, much of it for coffee, and 480 and 290 of madder (lucks 1 and 3), beside 1,300 to 1,400 of corn: they sow by the prices of home, and nobody seems to ask how much of it 4,000 people could use (`iso-run morning --number 21 --start new --settlers --land --days 0,30`);
  (e) those 27 who live from a business have 165 to 230 servants, one settler in twenty; (f) a second market is still rare: of eight landings lived for thirty years with the last program six have the one town of the first day and nothing else, for 6,100 to 13,100 people, and two have a post with 396 and 22 people (before the purse of kin was mended four of the eight had one, so it is luck as much as rule); (g) of those eight all live, 6,100 to 13,100 strong, but one in five died in a single year on planet 5 with luck 1 (1767), and one in six with luck 2 (1761).

* Owners live for 48 of 100 pounds of their income in rooms of their own houses in 1750, and for 17 to 31 in later years
  (`people/usual.rs`, the rent of owners). That calls for no work, and what they put by is spent on nothing in the plan, so the plan of a rich country leaves
  many hands idle: of 1990 (planet 7, luck 1) 423 hours a head were left over and two in five who work were labourers. *Tried on 25 December (`first_people`) and left out:* the plan builds each year with what people put by, of what houses and halls are mended with. Then 145 hours are
  left over and 18 in 100 are labourers, and after two years 2,456 works stand where it was 1,574 (one kind of luck; as many alive). But in 1750 rents fall to a third and a third more land is ploughed, and nothing has been looked at that would say which is right. The first evening does not begin those houses either.

* Fevers of the first years (mended on 25 December): nobody had been vaccinated on the first day of 1950, nobody made a vaccine, and nobody had ever had a fever, in a country that has stood for centuries. As soon as the plan had machines and the people of 1950 lived in towns (508,000 of 700,000, where it was 110,000; planet 7, luck 1), fevers took 5 in a thousand of them in the first year. The fevers lived through counted for nothing until that night: they were reckoned on an evening on which no town had a street on the board. Now up to 45 in 100 of a town of 1900 are safe from throat fever and hardly anybody in a small town of 1750 from anything, since next to none begins there by itself. What is left out of the sum (`people/sickness.rs`, `lived_through`): what one town sent to another, and that the towns were smaller and their water worse in the years before.
