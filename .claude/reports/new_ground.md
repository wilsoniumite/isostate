# new ground

## What the builder said

**commits**

- d600df6bd (2) A remembered price (WareLine::long) is kept beside the level of all goods' prices and told in today's money
- e853efd65 (1) New ground: whoever breaks it is held back by his own free hours and coin; it stays wild until it has been worked; the town-wide gate and BACKLOG_DAYS are gone (new file crates/fields/src/breaks.rs)
- 285bcabd9 (3) A mare on grass no longer eats the oats of a horse at the plough (facts/living/herds.toml, draught.grass). A fact changed, so it stands by itself and can be left out
- bcf3dcd46 (3) One sum for what a beast is worth its corn (feed::without_corn), for great farms and families alike, and in the choice of beasts
- 3f3b15507 (1) A family reckons the hours in which it breaks ground at what its spare hours are worth
- ad725a631 Plain fault found on the way, and it touches every measurement of hunger in main: what beasts and teams eat is taken out of the barn good by good, and not as one run that does only as much as its scarcest thing. Tried on main alone, where it cherry-picks cleanly
- e1f3e867a A rounding error below nought that stopped a run
- e27fdd9d4 (3) Families buy no corn for pigs
- 729ddc113 (1) Whoever did not keep up with the fields he has breaks no new ones
- 7d381c017 (1) Sowing, reaping, beasts and bread come before the axe
- 537cab7b5 The smoke test of a law nobody upholds asks for its 500 constables from the first morning and no longer in the plan of the country
- cba22faec (3) Nobody whose own bread will not last until the harvest buys corn for a beast; open points and new figures in `follow --thinks`
- a3a216886, b6544fc70 Open points and the door of fields
- c237a319e, 5e0ee9b1f, 1117b6876 Merges of main; the last one is the head of piece/new-ground
- Branch try/new-ground (copy new-ground-old): the trial on the 0.17.0 program for the late country; not to be merged

**done**

- (1) Clearing gate. Cause: all hours of clearing went onto the great farm's list, and a list longer than 40 days forbade everybody in the town to break ground, which then bore at once with the hours owed. Now the farm (at the wage, as far as its coin reaches beyond the harvest wages) and the families of a tract (at what a spare hour is worth to them, as far as they have idle hours and could keep the ground) each plan a year's breaking. Ground turns only when its hours have been worked, after sowing, reaping, beasts and bread. What families break is their own, and no landlord's part grows by it. Seen in Stella's country of June 1854: at Crosshaven, where the farm owes 6.2 million hours, families broke 1,277 ha in 107 days; before, nobody could.
- (2) Old pounds. Cause: the ten-year mean of prices was held in the pounds of then. The memory (world/wares.rs) now keeps each price beside the level of what users paid for all goods, and tells it at today's level. I took goods and not wages as the level, because where wages fall and bread does not, a farmer has to see that corn pays better. Who else decides otherwise by it: orchards, woods and colts, barns and farms that hold corn back, families with corn to sell, merchants (sack and stores), founders (works/sums.rs), the stores of works, builders (building/prices.rs) and the news of what is dear.
- (3) Horses. Three causes. The herd was charged 35 in 100 of its feed as corn, which is what a working horse eats and is already counted with the teams. Families' beasts got corn only out of the tail of a day's threshing: on planet 5 in March 1750 they had 28 in 100 of what they wanted while their owners had 2,600 million kilocalories over. And nobody weighed what a beast loses without corn. After it, horses in stores on planet 7 in 1775 are 8,730 and 8,714, against 5,414 and 3,513 in main (two lucks), and the mares on the land 4,864 against 2,525 (luck 1).
- The skeptic's slow herd: at a high price nearly all young are sold, and in families' yards a mare fed at 0.65 lost about a quarter of the herd a year, so it could not replace itself. With the right diet it does.
- Cattle and goats: a cow was charged corn worth about a third of what she brings, though she lives on grass without it and gives some 7 in 100 less milk. That is mended. What remains is in the facts: a goat gives as much milk for its feed and hours as a cow and needs no corn. On planet 7 in 1775 there are 934,000 goats against 1,053,000 in main, and 45,700 beef and dairy cattle against 36,400 (luck 1).
- Beasts were fed out of nothing. All feed of a day stood in one run in the books, so on a day on which one good was gone, nothing left the barn. On planet 7 in 1752 beasts ate 81 thousand million kilocalories of corn in main and 43 of them were never taken out of any store; now the account closes to 0.0. The same mend on main alone hardly moves the people: 391,000 against 393,800 on planet 3 and 405,600 against 400,800 in the cool country at the end of 1753, one luck each.

**not done**

- (4) The first day's corn, which is larger than what was left of the night. Where it shows: the whole region of planet 1 reaps about 1,550 thousand million kilocalories in 1750 and uses about 750, with main and nearly the same with this branch. Small regions of planets 1, 5 and 7 reap about what they use. In the cool country main reaps 519 and then 283, and lives two years on the first harvest.
- What (4) takes: a reserve line in the wants of the plan (Country::year in fields/open.rs and whoever hands in `wanted` in world and matter), by the same sum that families use for what they keep beyond a harvest, so that it gets a price; ploughland laid out for what is then sown, and sows_the_rest taken out; then making what farmers choose in the first autumn agree with the plan, which is the real gap (the second harvest is a quarter to nearly a half smaller); and trying 1900 and 1990, which starved without sows_the_rest before. I think it is a night by itself.
- No separate ready/ tag for the barn mend (ad725a631). I ran it on main for four places to the end of 1753, but not the smoke tests for it alone.
- The branch was not lived longer than 7 years with its last rules. The 26-year lives are of the program before the rule that bread comes before a cow's corn.

**measured**

- Last program against main, `run --quick --cut 120,160 --before 0`, planet 7, lucks 1 to 3, end of 1756: standing crops 78,600 to 105,000 ha (+34 in 100, t 7), wild land 38.3 to 34.5 in 100, output +27 in 100 (t 4), people 211,480 to 211,120, works 1,109 to 1,083, hands in works 2,333 to 2,069 (t -1.5), wheat 2.5 to 4.9 pounds a tonne, wage +29 in 100. Died of hunger in seven years 1,685 to 2,099 (t 3.1), births -0.3 in 100, deaths +0.7 in 100.
- The same on planet 5, lucks 1 to 3, end of 1756: crops 125,600 to 173,200 ha (+38 in 100, t 10), wild land 50.2 to 45.9 in 100, output +10 in 100 (t 0.7), people 329,910 to 329,820, works 1,894 to 1,737 (-8 in 100, t -5.5), hands in works 2,872 to 2,049 (t -1.7), died of hunger 4,146 to 3,709 (t -1.1).
- Worse: the cool country (planet 5, 48,-20), lucks 1 and 2, to 1754: 9,613 died of hunger in 1752 against 1,554, and 2,063 in 1753 against 3,496; people 400,200 against 408,600 (-2 in 100). Planet 3, lucks 1 and 2: 3,275 in 1752 against 930; people 390,400 against 396,200 (-1.5 in 100).
- 26 years on planet 7 to the end of 1775, lucks 1 and 2, program before the last rule: crops 118,000 and 104,100 ha against 94,000 and 96,800; wild 33 and 29 in 100 against 42 and 34; output +14 and +12 in 100; people -0.7 and -1.9 in 100; works 1,865 and 2,261 against 2,167 and 2,015; ideas the same or one fewer in single years.
- Price mend alone, planet 5, luck 1 only: crops 170,700 ha against 122,800 in 1755 and 161,200 against 131,500 in 1762; died of hunger in 1755 426 against 885.
- Late country, last.world, 107 days, trial program without the price mend, the diet and the barn mend, against 0.17.0: pasture +24,000 ha, plough +5,100, orchard +2,700; 0.17.0 broke nothing on balance. Deaths by hunger in the year 21,350 against 20,940.
- New land (`--start new --settlers`), planets 5 and 7, four lucks, to the end of 1755, the program before the last merges of main: people +2 and +5 in 100, crops +8 and +34 in 100, died of hunger on the mean 55 against 78 and 127 against 104.
- Settled start, one luck, to 1755, an earlier state of the branch: planet 5 crops +30 in 100, people -0.5. Planet 7 opens with 157,000 ha of crops where main opens with 266,000 and falls to 188,000; its wild land stays at 1.4 in 100 against 0.8, so a full country does not clear its last woods.
- 1900 and 1990 on planet 7, two years, luck 1: people 472,000 against 471,100 and 838,200 against 835,300; hungry at the end 2,502 against 1,268 and 3 against 0.
- `iso-run check --all` on the merged head: all 53 passed. The baselines are of main at b5ba88199; main at fae1f2084 gives the same figures for 1750 on planet 7, luck 1. The last merge (true_figures, FORM 53) came after the lives and only the smoke tests have run on it.

**goals**

Land taken in: clearly more. A third more land under crops after seven years on planets 5 and 7, wild land four points lower, and in Stella's late country some 32,000 ha in one summer where nothing was broken before. Technologies used: no change; the same number of ideas. Works built and invested in: slightly fewer after seven years, 2 in 100 on planet 7 (not more than luck) and 8 in 100 on planet 5 (more than luck), with fewer hands in them; after 26 years on planet 7 one life has 14 in 100 fewer works and the other 12 more. People drawn out of the fields: this goes the wrong way in the first years, with 31 in 100 more hands in the fields by 1756 on both planets, because beasts no longer eat corn that comes from nowhere and more land is worked; the share of people who live from farms is a little lower on planet 7 (22.7 against 25.2 in 100) and the same on planet 5. Output rises by 27 in 100 on planet 7 and by 10 on planet 5, where that may be luck.

**same history**

False

**changes what is kept**

True

**weak**

- The dearth of the second year in the cool country and on planet 3 is several times deadlier than in main. My reading is that main puts it off with a first harvest far above what is used and with feed from nowhere. The corn accounts fit that, but I did not prove it by mending the first day.
- Corn costs a third to twice as much as in main on planets 5 and 7. I think that is the true price once beasts are really fed, and it is likely why there are fewer works, but I did not follow that to a works.
- The share of grass in a mare's feed (0.88) is taken from the cows that are kept to breed oxen, the nearest kin in the facts, and not from a source. The 127 hours of care a year for each head still are those of a stabled horse.
- The level of prices counts goods and neither wages nor rooms. The price of three years (`slow`), which everybody uses for the next market, is still in the pounds of its time.
- Families break ground only on tracts where they already hold some. A wild tract next door waits for somebody who goes out to live there, so few of their idle hours are used: some 2,750 ha in a year in the region of the smoke test, with 178,000 hours a day idle.
- The great farms' lists of other work (hedges, spreading, stumps) still grow where they are poor, and marl and lime still work before the hours are done. Nothing waits for that list any more.
- On planet 5 the horses in stores fall as in main (4,880 against 4,860 in 1756), so the mend shows on planet 7 only.
- Several commit messages quote figures from states of the branch that later commits changed.

**elsewhere**

- fields/open.rs, plant and as_wanted: the second harvest is a quarter to nearly a half smaller than the first (planet 3: 483 and 299 thousand million kilocalories; cool country: 519 and 283, both in main). What farmers choose does not agree with the plan. In OPEN.md.
- The laying out of the first day jumps with small changes: planet 7 settled opens with 359,000 ha ploughed in main and 142,000 with this branch, where little but the diet of horses and cows had changed (`run --start settled --days 2 --towns`).
- market/habit.rs with world/wares.rs: `slow` is in old pounds. In OPEN.md.
- facts/living/herds.toml: milk of goats and hours of mares are from memory. In OPEN.md.
- people/using.rs, wet_larders: what a flood spoils in a larder stands in one run for all goods, so if one of them was eaten that morning less of everything spoils. Small, read in the code only.

**ready**

True

## What the second pair of eyes said

**commits**

- c1d067272 The hours a day gives to new ground are shared over everything that waits that morning. Before, pieces staked out since the evening, and tracts that had come over from another town, got up to a fortieth of their work for nothing. Also one question for staked ground in place of two, and a town asks its own list of families instead of all groups in the country.
- 2b5c55deb Hours spent breaking ground no longer count as hours a family gave to its own fields.
- 329074b6e Three slips in the sum by which a family decides on new ground: the work of an empty pasture, the days of teams, and ground still to be broken that was laid out for another use.
- 770613122 Merge of main at 61b5b4c1b (what_is_over, FORM 55). Only OPEN.md, TREATIES.md and open/FIRST.md clashed.
- 1d6f247e3 One open point: a family that does not hoe because it does not pay is treated as one that lacks hands. This is the head of piece/new-ground.
- On try/new-ground (not to be merged): e68af63bd, c5bf004f7 and 23bcc1294, the first and third mend on the 0.17.0 program for the late country.

**done**

- Hours from nowhere. Cause: the share of work done was reckoned on last night's count but applied to every piece on the list. Now everything that waits is counted again before the hours are given out. Found by reading; I did not measure its size by itself.
- A family that left its fields unhoed to break new ones was still counted as a good farmer. Cause: the hours for new ground were included in the hours that decide how well it keeps its fields, so the rule meant to hold it back could not see it. In one town of planet 7 (luck 2) the part of their fields that families keep well now reads 0.72 after a quarter of a year, against 0.77 as handed over.
- What a family saves on new ground. Causes: (a) a pasture with beasts for a tenth of its grass counted a tenth of its income and cost but all of its work, so an empty pasture looked as if it saved wages; (b) the days of teams were counted as saved, though a family pays half as much again for them; (c) ground still to be broken could be laid out for another use at once, which could make the grass that is there less than zero. Now it is the sum by which families hold a field. On planet 7 (lucks 4 to 6, end of 1756) all my mends together bring land under crops from 100,467 ha as handed over to 95,891 ha.
- I tried to refute the rest and could not. Read line by line: the price memory, the feeding, the taking of feed out of the barn good by good, the claims, what happens when a town ends or a tract is split. The remembered price is read for goods, and for hours of work only by the menders; nobody reads it for loans or rooms. The smoke tests for a world put away, a game saved and opened, one thread and eight, and a town that ends all passed on the merged program.
- The changed smoke test on constables is fair: it still tests a law that nobody upholds, and only no longer asks for a country planned around 500 constables.

**not done**

- Main has moved on while I worked: own_country is in (1e6d2783e, FORM 56). I have not merged it. A trial merge clashes only in OPEN.md, but both pieces change farms and the first day, so the two together have to be run before they go in.
- Part (4), the first day's corn, is still open as the builder says. The second harvest is a third smaller than what is used, and that is what makes the dearth below.
- The long lives stopped early: planet 5 luck 4 reached 21 years and planet 7 luck 5 reached 15 of the 22 planned. I ended them because the computer was full and they had shown the direction.
- I did not live planet 3 again, nor a settled start with more than one luck.
- I did not test the price memory by itself. The builder has one luck for it on planet 5.

**measured**

- Planet 7, lucks 4 to 6, end of 1756, `tools/weigh.py 7+7 4,5,6`, mended branch before the merge of FORM 55 against main at FORM 54 (scratch/night/iso-late.exe): crops 82,652 to 95,891 ha (+16 in 100, t 2.2), wild land 38.4 to 34.4 in 100 (t -1.4), works at work 1,247 to 1,179 (t -1.1), hands in works 2,343 to 2,020 (t -1.9), people 211,801 to 211,018, deaths in seven years 35,221 to 35,564 (+1 in 100, t 7.2).
- Planet 5, same programs, lucks 4 to 6, end of 1756: crops 126,681 to 154,636 ha (+22 in 100, t 9.1), wild land 49.5 to 46.3 in 100 (t -4.0), works at work 2,097 to 2,025 (t -2.9), hands in works 2,526 to 2,417 (t -0.7), deaths 56,032 to 56,206 (t 0.4).
- Cool country (planet 5 at 48,-20), four years to the end of 1753. Lucks 3 and 4, same programs: crops +10 in 100, hands in works 3,426 to 4,071, deaths +3,699 and -1,024. Lucks 1 and 2, merged program against main at 61b5b4c1b (proofs/night-over): crops +6 in 100, hands in works +1,524 and -348, deaths +13,405 and +8,080 on 37,983, people 402,674 to 390,278.
- Long lives, merged program against main at 61b5b4c1b. Planet 5 luck 4, end of 1770: crops 134,000 to 177,000 ha, wild 53 to 44 in 100, works standing 2,806 to 2,644, hands in works 11,576 to 8,078, people living off the land 45 to 51 in 100. Planet 7 luck 4, end of 1771: crops 88,732 to 97,019 ha, wild 33.1 to 34.5 in 100, works at work 1,495 to 1,615, hands in works 5,533 to 6,293. Planet 7 luck 5, end of 1764: crops 78,000 to 100,000 ha, wild 36 to 35, hands in works 5,259 to 5,725.
- Later starts on planet 7, main at FORM 54. 1900, lucks 2 and 3, two years: hands in works 4,847 to 5,629, deaths 16,372 to 16,443, crops 295,070 to 288,697 ha. 1990, luck 2, one year: hands in works 9,088 to 10,643, hungry 3,032 to 178, deaths 10,486 to 9,555, crops 639,947 to 554,113 ha.
- New land with settlers, five years, main at 61b5b4c1b. Planet 7, lucks 5 and 6: crops 2,077 to 2,891 ha, hungry 59 to 36, people 5,280 to 5,356. Planet 5, luck 5: crops 2,520 to 3,855 ha, people 5,237 to 5,773.
- Settled start, planet 7, luck 2, end of 1753, main at FORM 54: crops 143,605 to 145,518 ha, wild 2.2 to 1.2 in 100, deaths in four years 34,529 to 35,378.
- Stella's late country, last.world, 107 days, with the first and third mend: pasture +23,300 ha, plough +5,400 ha, orchard +2,700 ha against 0.17.0, which is what the builder found before the mends. Deaths by hunger in the year 21,346 against 20,939.
- Speed: thread seconds a day are the same within luck (planet 7: 0.212 and 0.208; planet 5: 0.333 and 0.350).
- `iso-run check --all`, two threads each, on the merged program: all 54 passed in 350 seconds. Only OPEN.md changed after it.

**goals**

Land taken in: more, and the lucks the builder did not use confirm it: 16 to 22 in 100 more under crops after seven years on planets 7 and 5, less than the builder's 34 to 38. On planet 5 it lasts and grows (a third more after 21 years, wild land 44 against 53 in 100). On planet 7 with luck 4 the lead was gone between 1760 and 1769, was 9 in 100 in 1771, and wild land was no lower. Technologies: no difference in the number of ideas over up to 22 years. Works: 3 to 5 in 100 fewer after seven years; after 15 to 22 years some 8 in 100 more at work on planet 7 with luck 4, and about 6 in 100 fewer standing on the other two. People out of the fields: mixed. Hands in works are 14 and 9 in 100 more in the two long lives of planet 7 and 30 in 100 fewer in the one of planet 5, where 51 instead of 45 in 100 live off the land in 1770 and each feeds 1.98 instead of 2.23 people. Where wild land is open to families, more of them stay on the land.

**same history**

False

**changes what is kept**

True

**weak**

- The dearth of the cool country is the price of this piece. Over four lucks deaths in four years rise by some 6,000 on about 40,000, nearly all in lucks 1 to 3; main has a smaller dearth of its own in 1753 with lucks 3 and 4. The builder's corn accounts (luck 1) show why: main's first harvest is 519 thousand million kilocalories against 360 here, and the second is nearly the same (283 and 274).
- The builder's other explanation, that main hides the dearth because beasts are fed from nowhere, is not borne out by his own run: with only the barn mend on main, 1,011 died of hunger in the cool country in 1752. The larger first harvest is what hides it.
- In that dearth the great farms' beasts eat 8.9 thousand million kilocalories of corn in January 1752 while people eat 15.8. By the prices it still pays the farmer, so I left the rule, but prices rise late: corn only doubles in the last months before the harvest.
- Families break less ground than their idle hours would allow, because unhoed fields count as badly kept even where hoeing brings less than rest is worth. My second mend makes that brake a little stronger. It is in OPEN.md.
- Planet 5 over 21 years is one life. Whether open land really keeps people out of works there needs more lucks.
- The mare's diet (0.88 grass) rests on a comparison with cows and not on a source. It also changes the plan of the first day a great deal.
- My second mend was not carried into the trial of the late country, because that program lacks the rule it corrects.

**elsewhere**

- crates/fields/src/held.rs, WELL_KEPT and badly_kept, with breaks.rs, week: a family that leaves a field unhoed because it does not pay is treated as one without hands; it breaks no new ground and lets some go. In OPEN.md.
- crates/fields/src/open.rs, as_wanted, and held.rs, sows_the_rest: the second harvest is a third smaller than what is used. Already in OPEN.md, and the most useful thing to mend after this piece.
- crates/fields/src/town.rs, barn, function serve: pigs and hens of the great farm get their full ration out of the barn whatever share of it is worth its price; only their number falls, over weeks. Read in the code only.
- On planet 5 (luck 4) prices rise from 122 to 805 in main and to 747 here between 1750 and 1770. Not caused by this piece.

**ready**

True
