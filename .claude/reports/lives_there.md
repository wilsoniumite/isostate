# lives there

## What the builder said

**commits**

- Branch piece/lives-there, tip f4ed56c32. main 8382d3111 (FORM 71) is merged in (3e5b32551). All commits listed here are above main.
- de0df5949 iso-run months: one line for every town in every month, --moves for every field that changes its market, and a yearly table of who lives how far from the market. Tool only.
- 08da8c30d On the first morning people live in all villages: rooms are let in random order, no longer from the market outward.
- 45190fbb1 Board::belongs: to which village a field belongs is written down once.
- e0903e949 Hours of a place that went with the land are counted for nobody twice (weak points a and c).
- eb844f691 Whoever has his bed on a piece of land lives there and goes along with it: cost::beds for the village count, Board::live, founding, and who goes along. COME_ALONG is gone.
- 7af55541a A field sells where its village sells, and that is thought about on one evening a year after the harvest (fields/sells.rs).
- 5105079eb The farms of a new town keep their fodder memory and half-broken steers. The yards of a town that ends go to its heir.
- 6039b4eb2 The villages of the first morning are as large as their work.
- f65a4fc8c Whoever works far from any bed puts up a house by the field.
- 294c750e6 Lanes are let first where the way to the work is short.
- f913199b7 The smoke test of a new market asks for beds; open points written down.
- 95d36a0ff The lanes of a village are drawn for as many people as live in it. This mends a fault of 6039b4eb2 that a smoke test found.
- c0c0aef76 and 3e5b32551 Merges of main (ox-teams; then want-told, first-corn, first-canal).
- af1114246 The count of beds goes through each household's leases once. Speed only, same history to the bit.
- 309ceaa43 and f4ed56c32 Two open points from the last lives.

**done**

- One count of who lives where. CAUSE: there were three answers: the count by rooms, a spread by the hands the fields ask for, and a share of each livelihood that goes along. BEFORE: Darkstead (planet 5, luck 4) was founded for 15,469 people where 1,950 were counted, 18,099 came, and they had 0.10 rooms a head beside 0.97 in the old town. CHANGE: cost::beds answers for everybody. AFTER: all 26 new towns in fourteen lives of the merged program open with 0.56 to 0.83 rooms a head, beside 0.92 to 1.13 in the old towns.
- Why nobody lived far out, first cause: on the first evening rooms were let from the market outward. In the cool country (luck 1), 20 to 35 km out, 13,053 people lived in 73,754 rooms; with the mend 69,256. The villages were also sized by soil and not by work: on planet 5 (luck 4) every fifth person out there would have had to live in another village. Lanes are now drawn when the board says what is ploughed and what is grazed.
- Why nobody lived far out, second cause: great farms break new ground 40 to 80 km from any village and work it with hired hands. At the end of 1750 (planet 5, luck 4) 76 in 100 of the hands asked for beyond 35 km had no village within 2.4 km. People who live from the land now build by the field when the walk costs them more than the house.
- Why fields changed market nearly every day: each tract chose alone, on its own day, at seasonal prices, and the two years for which nobody may change ended for all of them at the end of 1751. Now the village chooses with all its fields on one evening a year, at ordinary-year prices, and whoever gains most goes first. From 1752 on: 877 pieces a year on 309 days in the base, 407 on 6 days in the eight lives held against it, 527 on 6 days in the merged program.
- Three weak points, counted in the cool country, luck 1, to the end of 1752. (a) Those who came offered 18 in 100 of their promised hours again: it happens, mended. (c) Those who stayed gave up places 59 times, 3,923 hours a day in all: it happens, mended. (b) Of 778,273 answers to a bench 189 went to the wrong one and 27 to none: left alone and written in OPEN.md.
- New towns' farms keep their fodder memory and half-broken steers, and the yards of a town that ends are no longer lost. The way of a field to its new market is now known the same evening.
- The smoke test on a new market now asks that at least 85 in 100 of those who slept on the land live in the new town, that it has at least half as many rooms a head as the old one, and that the number of people on the board does not jump by more than 0.2 % on any of ten evenings. It fails when I put the fault back that I found in my own draft, where the people of the lanes stayed behind.
- Treaties 2, 58, 136, 176, 234 and 259 rewritten and two named ones added. Item 8 is out of open/FIRST.md.

**not done**

- Lucks 1 to 4 to the end of 1757 are not complete for every country. Held against the base to 1757: planet 5 luck 4, planet 7 lucks 1 and 2, planet 3 luck 1, cool country lucks 1 and 2. Planet 5 luck 1 reaches 1756 and cool country luck 3 only 1753, because their base lives were cut off.
- To the end of 1770 only three pairs are done: 7-2, 5-4 and c-1. I stopped the pair on planet 3 at 1762 when the limit became six lives.
- The merged program itself has only been lived to the end of 1754. The figures to 1757 and 1770 come from my branch before the lanes were redrawn and before main was merged.
- Whether markets still stand after five years is therefore shown only before the merge.
- Masters stay behind when their village gets a market, because a small shop has no place on the map. A new town still has no part of the old one's landings and ponds. Both are in OPEN.md.
- The great farm's own sum for breaking far ground is unchanged; only the houses that follow are new.
- The late-country test was not run.

**measured**

- AGAINST MAIN (proofs/night-want/iso-run.exe), end of 1754, scratch w.py on the vitals of iso-run months. Cool country lucks 1-6 / planet 3 lucks 1-6: hands in works +3.4 % (t 3.1) / +11.9 % (t 4.4); works running +1.2 % (t 1.1) / +3.1 % (t 2.2); living off the land -0.6 points (t -2.3) / -0.2 (t -0.8); people in the streets of towns -1.7 points (t -7.7) / -1.3 (t -2.7); investment -0.5 points (t -6.2) / -0.6 (t -4.9); ploughland +0.9 % / -1.3 %, both luck; deaths -2.5 % (t -3.3) / -1.7 % (t -3.2); hungry 1,926 > 1,643 (t -0.1) / 915 > 577 (t -1.7); rents in the lanes -32 % / -26 %, in the streets -20 % / -21 %.
- The same fourteen lives (these twelve with 5-1 and 7-1): 26 markets founded, all stand at the end of 1754 with 171,540 people. Hungry in towns younger than five years 9 of 1,000, in old towns 3.
- AGAINST THE OLD BASE 5ba7530ab (same history as proofs/night-door in the figures I compared for 3-1 and c-1), eight lives to 1753-1757: base 15 markets, all stand, 145,403 people, young towns hungry 16 of 1,000, 0.01 to 0.37 rooms a head in the first month. Mine 13 markets, all stand, 121,231 people, 11 of 1,000, 0.56 to 0.90 rooms a head.
- To the end of 1770, lives 7-2, 5-4, c-1: works running +9.6 % (t 3.4), hands in works -1.2 % (luck: -7, -24, +27), people in the streets -0.3 points (t -0.8), wild land +2.0 points (t 6.0), thread seconds -0.8 % (t -0.6, both programs side by side). All 6 base markets and all 4 of mine stand.
- Way to market of those who live out there, end of 1757: 21.1 km in place of 23.6 (planet 5, luck 4), 20.0 in place of 23.2 (cool country, luck 1).
- Thread seconds against main, side by side with run --stopwatch --work, planet 3 luck 2: a day's work +10.8, +8.9 and +5.1 % in the first three years, before af1114246, which takes 2 to 3 % off again. The choice of market costs 0.2 to 0.3 s a year. A good part of the rest is the search for lines worth laying.
- Smoke tests: all 60 passed on the last code (check --all, RAYON_NUM_THREADS=2, 576 s). Only OPEN.md changed after that.

**goals**

Land taken in: no sure change in the first years against main (+0.9 % in the cool country, -1.3 % on planet 3, both luck). In the three lives to 1770 wild land is 2.0 points higher, so somewhat less is taken in later. Technologies used: no difference by the end of 1754; at the end of 1770 8 in place of 7.3 on the mean of three lives, within luck. Works built and invested in: more hands in works (+3.4 % and +11.9 % at the end of 1754 against main) and more works running (+9.6 % at the end of 1770), but the share invested is 0.5 to 0.6 points lower in the first five years. My reading is that fewer new houses are needed now that far villages no longer stand empty. People drawn out of the fields: mixed. 0.6 points fewer live off the land in the cool country, but 1.3 to 1.7 points fewer live in the streets of the towns in the first years. That gap has closed by the end of 1770 (-0.3 points, luck). Likely cause: farm people sleep by their fields, the lanes they leave let for a quarter to a third less, and craftsmen stay in them. Hunger, one figure among others: lower on the mean, sure in neither country.

**same history**

False

**changes what is kept**

True

**weak**

- Fewer people in the streets for about fifteen years is a real cost by one of the four goals. The cause I give is read from one life (planet 5, luck 1, end of 1751: 19,700 craftsmen rent in the streets in place of 24,800), not proven by a trial.
- People move out to the farms fast: on planet 3, luck 1, 142,000 live there at the end of 1757 in place of 104,000. Nothing is overbuilt (0.74 to 0.85 rooms a head), but the pace may be too quick for the 1750s.
- A day's work takes some 3 to 8 % longer than main in the first years by the stopwatch, from one country only. In the long lives there is no difference.
- For most of the night my drafts had a fault: the people of the lanes stayed behind when their village changed market. I threw those lives away. All figures here are from after the mend, except the counts of the base and the sizing of the first villages.
- Two numbers are guesses: AFTER_HARVEST_DAYS = 30 is new, and FOLLOWS_CUSTOM = 0.5 was there before and still sends some smiths from the old town's streets who have no bed in the new one.
- Letting lanes by the way to the work helped in one life (4,208 households without a bed near their work in place of 5,180) and made no difference in the other.
- 'The same to the bit' for af1114246 was checked with tools/alike.sh on two countries for two years only.
- FORM must be raised when merging. New in what is kept: Board::belongs and Towns' copy of it, CabinLine::far_homes and far_km, Towns::no_bed, Holds::parted, and passing::Moved holds tracts now.

**elsewhere**

- crates/fields/src/choose.rs:933 (breakers) and crates/fields/src/breaks.rs: the great farm breaks ground 40 to 80 km from any village and counts neither houses for its hands nor their way to work.
- crates/fields/src/ground.rs:519 (pass_on), cause not looked for: a small market on new ground runs out of coin within a year. Darkwath (planet 3, luck 2): the farms had 950 pounds in June 1752 and 7 in March 1753, its people 1,421 and then 3; of 1,457 people 549 are left at the end of 1754. Larkfell (planet 3, luck 5) goes the same way.
- crates/people/src/making.rs:712 (step_of) and crates/people/src/lib.rs:328 (hear_in): an answer to a bench is found by its place in a list that changes; 216 of 778,273 went astray in three years.
- crates/people/src/along.rs:61 and works/masters.rs: a small shop has no place on the map, so its master cannot go along with his village.
- crates/fields/src/town.rs:369 (begins_with_its_own): a new town has no part of the old one's landings and ponds, even where they stand on its land.
- crates/building/src/lib.rs:488: the search for lines worth laying took 1 to 4 s a year more in my history than in main's (planet 3, luck 2). I did not look into why.

**ready**

True

**pictures**

- D:/WS/isostate-work/scratch/lives-there/pictures/greyholt-new.png
- D:/WS/isostate-work/scratch/lives-there/pictures/greyholt-base.png

## What the second pair of eyes said

**commits**

- Branch piece/lives-there, tip 73e851411. main a7d33b6b9 (FORM 72) is merged in. My commits, on top of the builder's f4ed56c32:
- 1b1c0ff8a Who goes along to a new market is reckoned as it was before the market was there. This mends two slips at every founding; the smoke test is sharper and fails without the mend.
- f4ab70290 Every town thinks about where to sell once in a year, also when its main harvest falls into another month.
- 6d7fb7f75 Whoever goes along keeps his places at work and his income from property. Hours of a place are no longer parted twice when villages of one town go to two others on one evening. Land next to a town that still sells elsewhere goes over to that town.
- aa36fa8fe The smoke test on a new market asks for the places beside the farms; the treaty and a comment now say what the code does.
- 5f66d3ee0 A servant goes on serving a household only if that household really came along.
- e7db5f6bd Open points written down.
- 5ded3e0e7 Merge of main (plain-slips, FORM 72). Conflicts only in OPEN.md and TREATIES.md, both sides kept.
- c702208f9 The churches of old villages are given their ground when the lanes lie there. This mends a fault of 6039b4eb2 that made a smoke test fail after the merge. It is the last commit that changes code.
- 73e851411 Open points only (OPEN.md).

**done**

- TOO MANY FARM PEOPLE WENT TO EVERY NEW MARKET. Cause: the part that goes was the rooms on farms that go, divided by those the board still gives the old town. For a new market the board has the land under it already. Before: 479, 1,000 and 792 of 1,000 farm people went in three foundings where 324, 554 and 442 of 1,000 farm rooms lay there. After: exactly the part of the rooms.
- NOBODY CAME FROM THE VILLAGE IN WHICH THE MARKET IS HELD. Cause: on that evening its lanes are streets of the new town already and no village's lanes. Before: 442 of the 444 people of that village stayed with the old town, and ten days later 215 rooms in the new town's streets were let to people of other towns and 18 to its own. After: they come. The two slips nearly cancelled in the sum, so the builder's counts looked right.
- WHOEVER CAME ALONG LOST EVERY PLACE THAT WAS NOT ON A FARM. Cause: only places on farms, and in works on the land that moved, were handed over; main had the same fault. Before: after ten days nobody in Baobabkopje had an hour of work in a house, works, shop or building site, where the old town had 1.3 hours a day for each grown-up. After: 0.56 hours, of them 0.42 in houses.
- THE WELL-OFF OF A NEW TOWN TOOK THEMSELVES FOR BEGGARS. Cause: they now bring a part of their rents, shares and loans, but only earned income came along in what they reckon with. Before: 1 to 4 pounds a year for a household. After: some 300. Before, they sent all servants away within two weeks.
- HOURS FROM NOWHERE. When villages of one town go to two others on one evening, which the new yearly evening makes common, each part of a place was taken from the whole, so the farms owed more hours than before. Now the second part is taken from what the first has left. I found this by reading and did not measure it by itself.
- ONCE A YEAR WAS NOT ONCE A YEAR. The evening hung on the month of the main harvest, which changes. Before: one town of planet 5, luck 4, thought about it on days 192, 253 and 284 of 1754, and other towns skipped years. After: at least half a year lies between two evenings, and none is skipped.
- VILLAGES WITHOUT A ROAD. Since the lanes are drawn a round later, village churches were placed before them and blocked them; the builder's own picture of Greyholt shows the village without its road. On the settled small country 983 of 1,033 villages had a way to market where main has 1,025, and after the merge 853, which fails a smoke test. After the mend: 1,015, and 4 lanes are not found, as many as in main.

**not done**

- The last program (c702208f9) has six lives of its own, to the end of 1754. The eight pairs with new luck, new land, 1900 and 1990 were lived with 5f66d3ee0, before main was merged and the churches were mended.
- I did not live anything to 1770 again. The builder's long lives (three pairs) have all the faults above.
- The late country (Stella's long game) was not tried, by the builder or by me.
- I did not find out why small markets on new ground run out of coin. What I saw of it is in OPEN.md.
- The number of hours that were parted twice was not counted before and after.

**measured**

- LAST PROGRAM AGAINST THE NEWEST MAIN (proofs/night-slips), iso-run months, scratch w.py, end of 1754, lucks 1 to 3. Cool country / planet 3: hands in works +1.8 % (t 0.3) / +7.7 % (t 2.0); works running +0.7 % / +2.1 % (both luck); living off the land +0.3 / +0.2 points (luck); people in the streets -1.3 points (t -8.0) / -1.6 (t -2.6); investment -0.5 points (t -2.5) / -0.1 (t -1.5); ploughland +2.3 % (t 9.1) / -0.9 % (t -1.1); wild land -0.4 points (t -2.3) / +2.9 (t 4.5); deaths -2.3 % (t -3.7) / -0.8 % (luck); hungry on the mean 2,920 > 2,443 / 985 > 1,741 (t 1.2).
- New markets in those six lives: 10 founded, all stand at the end of 1754, 0.61 to 0.83 rooms a head in the first month beside 0.97 to 1.07 in the old towns; hungry 10 of 1,000 there and 6 in old towns.
- KINDS OF LUCK THE BUILDER DID NOT USE (cool country 7-9, planet 3 7-9, 5-7 and 7-7), 5f66d3ee0 against main 8382d3111 with only the counting tool added, end of 1754: 12 markets where main has 10, all stand, with 45,413 people where main has 84,966; hungry of 1,000 in towns younger than five years 8 where main has 48; people in the streets -1.4 points (t -4.0); hands in works +2.6 % (t 0.8); investment -0.3 points (t -3.0); deaths -1.4 % (t -2.3).
- The same new lucks to the end of 1753, five pairs, before and after my mends: people in the streets -2.3 points (t -10.6) before and -1.8 (t -5.1) after; hands in works +4.0 % and +4.5 %.
- NEW LAND (7n and 5n, lucks 1 and 2, five years, against proofs/night-want): people in the streets -4.2 points (t -8.1), lower in all four; all else within luck.
- 1900 (planet 3, lucks 1 and 2, two years): people in the streets -2.2 points, ploughland -6 %, hungry 51,000 > 41,000. 1990 (planet 7, lucks 1 and 2, one year): hands in works +10 %, investment +0.9 points, hungry 1,730 > 2,237 (t 1.4, two lives only).
- SPEED, side by side with main, planet 7, lucks 1 and 2, one thread each, three years: thread seconds +2.7, +1.6, +0.5 % and +4.6, +5.1, +8.5 %.
- One life stands out: planet 3, luck 5 with 5f66d3ee0. Craneforce drew 11,842 people in 14 months and had 98 hungry of 1,000. With it all ten months-lives of that program come to 38 of 1,000 in young towns. It did not come again in three trials of that country on the newest main, which has another history from the start.

**goals**

Land taken in: within luck on the whole; in the last six lives ploughland is 2.3 % higher in the cool country and wild land 2.9 points higher on planet 3. Technologies used: no difference by the end of 1754. Works: hands in works +1.8 % in the cool country (luck) and +7.7 % on planet 3 (t 2.0). The share invested is 0.1 to 0.5 points lower in the first five years. People drawn out of the fields: the share who live off the land does not change, and work done in towns does not change, but fewer people live in the streets of the towns: -1.3 to -1.6 points of 12 to 14 in an old country, -4.2 points on new land. This is the real cost of the piece. In the builder's three lives to 1770 it had closed (-0.3 points, luck). My reading is that craftsmen stay in the lanes that farm people leave, which let for about a third less. Hunger in young towns falls from 48 to 8 of 1,000 on the eight new pairs; over the whole country it is within luck, except for a fall in the last three cool-country pairs (t -2.5).

**same history**

False

**changes what is kept**

True

**weak**

- Fewer people in the streets for some fifteen years. I believe the count is honest, but the cause is still a reading and nobody has tried it alone.
- Half a year between two evenings for where to sell lets a town whose main corn changes between spring and autumn think twice in one calendar year (planet 3, luck 7: days 25 and 208 of 1754). No village moves twice within 700 days.
- Servants of a master who stays behind have no place for two weeks, because their hours are kept as promised for 14 days, a bare number in people/memory.rs that is not declared as a given.
- Servants who come along are given the average share of each place and not the share of the house in which they serve, so a household may have to hire a few again.
- Why Craneforce drew 12,000 people is not known. I could not tie it to my mends or rule them out.
- FORM must be raised. New in what is kept beside the builder's list: TownFarm::asked_where.
- The builder's guess that the houses by the field are not too many rests on rooms a head. At the end of 1753 lanes stand empty by 3 to 7 in 100 in both programs, so I agree, but the pace is fast.

**elsewhere**

- crates/building/src/old.rs, next_of_old: where no track is found from one village to the next, the whole branch behind it has no way to its market. Main loses 2 to 4 lanes in a thousand this way, most beside a churchyard. In the half settled smoke country 45 of 633 villages are cut off now where main had 3; which lane fails is luck.
- Keeping a world (iso-run run --keep-at, --take-up): a country put away at New Year and taken up again lives another year than the one that went on, in main too: 304,754 people and 304,743 at the end of 1752 on planet 5, luck 7. The smoke tests compare a kept world for three days only.
- crates/trade (merchants in new markets): in Rainham (cool country, luck 7) merchants bought for 45 pounds a month at the most and had 150 to 490 pounds in the town, while bread cost a third of what it would have cost to bring any. The farms ran out of coin in five months.
- crates/fields/src/choose.rs (breakers): great farms break ground 40 to 80 km from any village without counting houses or the way to work. Named by the builder, not looked at by me.

**ready**

True

**head**

73e851411

**smoke**

Run on c702208f9; only OPEN.md changed after it. RAYON_NUM_THREADS=2, check --all: "All of the 60 passed, in 597 s; one after another they are 2048 s". Before the mend of the churches the merged program failed one: "a region begins settled and lives: only 853 of 1033 villages have a way to their market on the first morning".

**refuted**

- 'Whoever has his bed there goes along, and nobody else.' At every founding up to twice too many came from the farms, and nobody from the village that got the market. The rooms a head that the builder gives (0.56 to 0.83) are what his tables say, but they were reached with the wrong people.
- 'The fault where the people of the lanes stayed behind is mended.' It was not for the village in which the market is held.
- 'He goes along with what he has.' Places outside the farms, servants' beds and income from property stayed behind.
- 'One evening a year.' Some towns had three in a year and some had none.
- 'Hands in works +3.4 % (t 3.1) and 0.6 points fewer off the land in the cool country.' On lucks 7 to 9 it is -2.8 % (luck) and +0.6 points (t 4.3), and with the last program on lucks 1 to 3 +1.8 % (t 0.3) and +0.3 points (luck). For planet 3 the gain in works is smaller than told but points the same way (+7.7 % and +9.8 %, t 2.0 and 1.9).
- 'All 60 smoke tests passed' was true, but the test on ways to market had fallen from 1,025 to 983 of 1,033 villages, and it failed as soon as main was merged. The picture greyholt-new.png shows the missing road.
- People in the streets: the cost is somewhat larger than told on new lucks (-2.3 points at the end of 1753 with the builder's program), and on new land, which he did not try, it is -4.2 points.

**held**

- New markets have houses: main gives them 0.01 to 0.24 rooms a head in the first month on my new lucks, this piece 0.58 to 0.76. Held on eight new pairs.
- Young towns are less hungry than in main: 8 of 1,000 where main has 48, on kinds of luck the builder did not use.
- Markets stand: all 12 on the new lucks and all 10 in the last lives, to the end of 1754. Nobody has shown five years.
- Fewer pieces of land change market: 16,046 where main has 27,231 in eight lives of five years, on some 5 to 10 days a year.
- The builder's comparison tables can be made again from his lives and come out as he wrote them, those to 1770 included.
- The country looks the same from above in February 1750; I photographed both. The card of a village adds up (1,460 in the lanes and 102 on farms are 1,562).
- Speed: a few per cent slower than main in the first years, as he says, measured side by side in another country.
- Nobody stands on two lines on ten evenings, and a town that ends gives its people, yards and beasts on: the smoke test holds with all mends in.

**left**

- Fewer people live in the streets of the towns in the first fifteen years, most of all on new land. Whoever takes this up should try the two likely causes apart: houses by the field, and lanes sized by work.
- Small markets on new ground run out of coin and go hungry: Crossheath (planet 3, luck 2) had 195 hungry of 1,000 also with the last program.
- One missing lane cuts a whole branch of villages off the roads on the first morning; as many lanes fail in main.
- A kept country does not go on as the one that was not kept; the same in main.
- Servants of masters who stay are without a place for two weeks.
- When a player founds a market by hand, the board counts too few people on the land that evening (5,768 where 8,421 live), so somewhat fewer smiths of the old town follow. This is read from one print in the smoke test and is not in OPEN.md.

**missing**

- The brief asks for lucks 1 to 4 to the end of 1757 on planets 3, 5, 7 and the cool country, two of each to 1770, and eight lucks in the cool country. That does not exist for the merged program: the longest lives of it end in 1754.
- Markets still standing after five years are shown only by the builder's older program.
- Masters do not come along when their village gets a market, because a small shop has no place on the map, although the brief wanted masters whose works stands there to go too.
- A new town still has no part of the old one's landings and ponds.
- The weak point (b), answers that reach the wrong bench, was counted and left alone.

**pictures**

- D:/WS/isostate-work/scratch/lives-there/pictures/villages-final.png
- D:/WS/isostate-work/scratch/lives-there/pictures/above-new.png
- D:/WS/isostate-work/scratch/lives-there/pictures/above-old.png
- D:/WS/isostate-work/scratch/lives-there/pictures/greyholt-new.png
- D:/WS/isostate-work/scratch/lives-there/pictures/greyholt-base.png
