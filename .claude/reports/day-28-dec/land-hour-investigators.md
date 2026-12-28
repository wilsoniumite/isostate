# Why everybody who is added lives off the land: the investigators of land-hour (wf_24d501ba-872, 28 December 2026)

Before the judge. The third (the-new-generation) is added when he has handed in.

## look: the-hectare

### causes

**cause.** THE HOUR AND THE HECTARE MAKE NO LESS THAN BEFORE. What grows is the number of people who are CALLED land, and each of them gives the land fewer hours. `off_the_land` and `each_feeds` (crates/game/src/vitals.rs:153 and 167) count every head whose living is Land, whatever he does all day. Those heads grow by crates/people/src/learning.rs:516 `onto_the_land`. That rule was found by who-farms, not by me. I confirmed it with one run of my own.

**evidence.** `iso-run worth --take-up WORLD --sheet`, then `python tools/hectare.py`. One year each at 1755 / 1760 / 1775 / 1790, no trial on.
- 1000 hours on the land give, in pounds at the first day's prices: luck 1 19.4 / 23.1 / 22.9 / 23.8; luck 2 10.6 / 11.5 / 12.3 / 9.2; luck 3 12.2 / 12.1 / 11.7 / 11.7. Only luck 2 after 1776 falls.
- A farmed hectare gives: luck 1 3.66 / 3.79 / 3.71 / 4.12; luck 2 1.64 / 1.62 / 1.55 / 1.78; luck 3 1.96 / 1.93 / 1.95 / 2.20.
- Hours on the land in a year for each grown person called land: 2248 / 1943 / 1398 / 1124; 2221 / 1945 / 1326 / 1448; 2562 / 2379 / 1722 / 1419.
- The rest of their time goes to benches at home (`worth --now`): 55 hours a head in 1760 and 163 in 1775 in luck 2, 50 and 146 in luck 3.

**test.** (a) Count hours instead of names. (b) TRY=STAY, who-farms' trial in my program: nobody goes onto the land out of another living. Luck 2, from 1760 to the end of 1770. Nothing comes from nowhere.

**effect.** (a) Farm work as a part of all hours worked, 1755 / 1760 / 1775 / 1790: luck 1 67 / 60 / 55 / 49 in 100; luck 2 56 / 52 / 46 / 53; luck 3 56 / 53 / 53 / 52. In the same years those called land go from 52 to 69, 43 to 65 and 39 to 63 in 100. In luck 2 the hours that are no farm work grew by about 60 in 100 from 1761 to 1790, and the people by 56.
(b) End of 1770: on the land 42.4 in 100 with it, 49.9 without; the others 122,137 with, 106,649 without. People and deaths are alike. Farm hours a head are nearly the same (385 and 404) and so is other work (462 and 451).

**how a person would act.** In England the farm family worked about as many days in 1750, 1800 and 1850 (564, 535 and 545 a year; Allen 2005, table 3), so whoever was not needed on the land was not counted there. Two rules follow. A figure for people on the land should count work, or be shown beside the hours. And whoever thinks of going onto the land reckons with what the next hectare he can get would bring him, and not with what those have who hold the good ground already. The second is for who-farms to word.

**patch.** D:/WS/isostate-work/scratch/land-hour-the-hectare/patches/all-trials.patch (TRY=STAY); who-farms has the same as a single patch

---

**cause.** WHY THE LAND IS DUG BY HAND WHILE OXEN STAND UNSOLD. This is a proven fault, but NO cause of the others standing still. Farms choose a team by one sum and buy its beasts by another.
(1) `choose` (crates/fields/src/tools.rs:239, line 258) takes the way that is cheapest over the part of the work it can do, and counts no interest on the beasts (line 279). `helper_saves` (line 299) counts that interest, and holds the beast against the next best team, even one that nobody has. So farms mean to plough with a team whose beasts `keep_teams` (week.rs:710) never sends for.
(2) `reaches` (tools.rs:412) takes any price at all as beasts to be had. So farms wait for years for buffaloes that hardly anybody sells.

**evidence.** `iso-run worth --now` (new part: how the farms of each town plough). In 11 of the 42 towns looked at, the farms mean to use a team that nobody buys a beast for.
- Darkford, luck 3, evening before 1775: they mean ox teams for 95 in 100 of the ploughing, and 1 in 100 of that is done. 2,016 beasts are lacking. An ox costs 3.14 pounds and is said to save 0.00. An hour's work costs 0.0084 pounds by hand and 0.0027 by team.
- Stillforce, luck 1, evening before 1760: they mean buffaloes, none are there, 1,576 are lacking.
- Luck 1, 1762 (in the TEAMBUY run): 195 buffaloes sold in the year and 8,692 oxen, at about 5 pounds.
- Ploughing done with teams, 1760 / 1775 / 1790: luck 1 33 / 19 / 78 in 100; luck 2 74 / 77 / 55; luck 3 21 / 29 / 61.

**test.** TRY=TEAMBUY: whoever has chosen a team sends for its beasts as long as one saves more than it costs beside the spade. TRY=TEAMHAVE on top: beasts are to be had as many as there are and as are offered in half a year. Nothing comes from nowhere, the farms pay the market. TRY=TEAMS as an upper bound: beasts at rearing cost and always there. That one is a side door, for beasts come from nowhere.

**effect.** Ploughing by teams, and hours a head that hands plough:
- Both, luck 1 from 1760: 77 in 100 in 1761 where TEAMBUY alone has 31; in 1770 82 against 39, and 43 hours against 76.
- Both, luck 3 from 1760: 84 in 100 in 1769; 41 hours in 1770, where the game has 81 in 1775.
- TEAMBUY alone, luck 3 from 1775: 29 becomes 55 in the first year and about 80 after; 81 hours become 36.
The others, with and without: both together, end of 1770, luck 1 97,587 and 99,563, luck 3 115,281 and 115,452. TEAMBUY alone, luck 1 1770 97,709 and 99,563, luck 3 1785 103,282 and 107,377. TEAMS, luck 3 1770 113,746 and 115,452. So they never grow by it.

**how a person would act.** A farmer who has to plough goes to the fair, sees which beasts stand there, and buys the yoke that pays him. If there are no horses he takes oxen. So choosing and buying are one sum: over the same part of the work, with the same interest, beside what he really has or would really buy. And beasts are to be had by how many are for sale, not because somebody once named a price.

**patch.** D:/WS/isostate-work/scratch/land-hour-the-hectare/patches/teambuy.patch (goes on main by itself); TEAMHAVE and TEAMS in patches/all-trials.patch

---


### not a cause

- AN HOUR THAT SAVES A THIRD. TRY=HOURS=0.7 takes three tenths of all hours off every crop and beast (from nowhere, so an upper bound for ploughs, drills, larger farms and threshers together). From 1760, end of 1770, the others with and without: luck 1 102,407 and 99,563; luck 2 109,342 and 106,649; luck 3 118,716 and 115,452. That is 2.5 to 2.9 in 100 more; the share on the land is 1.0 to 1.3 points lower. Some four tenths of the saved hours are worked elsewhere (the-new-generation's count), by the same people, and the rest is rested.
- A HECTARE THAT BEARS A THIRD MORE. TRY=YIELD=1.3 (from nowhere). The others: luck 1 104,151 and 99,563; luck 2 112,354 and 106,649; luck 3, which I stopped at the end of 1766, 117,617 and 113,262. That is 4 to 5 in 100 more, the most of all my tests, and those on the land still grow faster than the country. With who-farms' door shut as well (STAY,YIELD=1.3), luck 2: 125,714, against 122,137 with the door shut alone.
- EVERY FARM THAT HAS THE IDEA USES IT. TRY=IDEAS, 1775 to the end of 1785, the others with and without: luck 1 91,571 and 91,392; luck 2 104,261 and 100,987; luck 3 106,602 and 107,377. Nothing, because nearly all do it already (see numbers).
- THE SOIL AS IT WAS IN 1760. Not run, because the soil got better. 1760 to 1790, kg a hectare: nitrogen within reach 60 to 61, 69 to 72, 67 to 72; phosphorus 51 to 63, 61 to 74, 60 to 78; store of old dung 54 to 188, 204 to 287, 202 to 296. Weeds cost next to nothing. Sour ground costs about 2 in 100 of the harvest, so lime would bring little.
- GREAT FARMS THAT TAKE IN THE FAMILIES' GROUND, a sixth of it each year (TRY=GREAT). From 1760, end of 1770, the others are FEWER: luck 1 97,708 and 99,563; luck 2 102,700 and 106,649; luck 3 114,297 and 115,452. In lucks 2 and 3 families then hold 10 in 100 of the fields. Whoever loses his ground is a farm hand and is still called land.
- OPEN LAND, which is the part that is right, and it is small. TRY=NOLAND, nobody breaks new ground. From 1760, end of 1770: luck 2 108,052 and 106,649, luck 3 117,844 and 115,452; the share on the land is 0.9 and 1.3 points lower. Work off the land is 7 to 10 in 100 more a head (496 and 451 hours, 454 and 423).
- Interest on the beasts counted when a team is chosen, by itself (TRY=TEAMSUM): the others 105,836 and 106,649 in luck 2, 118,304 and 115,452 in luck 3, end of 1770. Teams stayed at 14 to 35 in 100 of the ploughing in luck 3, so by itself it does not mend the teams either.
- The harvest rush does not hold people on the land. In luck 2, 1775 and 1790, and luck 3, 1775, no reaping was left undone. Work given in 1790 is nearly level over the year (36 to 48 hours a head and month). What is asked in vain is mostly in September and October: ploughing, hoeing and fruit.

### numbers

- Coal country, planet 5, 80 by 100 km. Lucks 1 | 2 | 3, each at 1755 / 1760 / 1775 / 1790, one year each, no trial on. The whole table is D:/WS/isostate-work/scratch/land-hour-the-hectare/final.txt. Luck 1 opened with quite other first prices, so compare values only within a luck.
- HOURS worked on the land a head of ALL people: 663 / 528 / 440 / 398 | 530 / 470 / 377 / 493 | 549 / 511 / 465 / 476. England and Wales: about 520 in 1750, 430 in 1800, 264 in 1850 (days worked in Allen 2005, table 3, at ten hours; divided by me through populations from memory).
- WHERE THE HOURS GO, a head of all, luck 3, 1760 / 1775 / 1790: ploughing 86 / 81 / 60, sowing 23 / 23 / 22, hoeing 92 / 91 / 95, reaping 12 / 10 / 14, lifting roots 15 / 21 / 26, picking 71 / 59 / 64, threshing 52 / 42 / 49, beasts 113 / 98 / 104, felling 12 / 12 / 7, carting 5 / 5 / 3, dung, hedges and all else 25 / 18 / 18.
- GREAT FARMS AND FAMILIES. Families hold, of fields and grass: 41 / 36 / 33 / 50 | 32 / 33 / 46 / 49 | 31 / 29 / 29 / 48 in 100. 1000 hours give, great farms: 22.5 / 25.5 / 22.4 / 24.4 | 10.2 / 10.9 / 12.4 / 9.7 | 11.2 / 11.5 / 11.0 / 12.6 pounds; families: 16.2 / 19.9 / 23.7 / 23.3 | 11.0 / 12.6 / 12.2 / 8.9 | 13.9 / 12.9 / 13.0 / 10.9.
- CORN after seed, tonnes a hectare sown: 0.94 / 0.95 / 1.20 / 1.24 | 1.07 / 1.09 / 0.97 / 1.35 | 1.13 / 1.24 / 1.11 / 1.36. Barley as reaped 1.1 to 1.9, wheat 0.9 to 2.0. England 1750: barley 30 bushels an acre, about 1.6 t/ha, and wheat 20, about 1.35, still 20 in 1800 and 28 in 1850 (Allen 2005, table 5; tonnes by me). So the hectare bears about what England's did, and England's did not rise before 1800 either.
- KG OF CORN AFTER SEED FOR AN HOUR, fallow not counted, luck 3, 1760 / 1775 / 1790: barley 2.7 / 2.4 / 3.7, maize 2.6 / 2.7 / 3.1, millet 2.1 / 2.0 / 2.0, wheat 1.8 / 1.9 / 3.1, groundnuts 1.0 / 0.9 / 1.0. A hectare of barley takes 360 to 570 hours over all lucks. England: about 330 hours for a hectare of arable of all kinds in 1750, 370 in 1800 (Allen 2005, table 4).
- SPADE, HOE, FALLOW. Hoeing done, of what is asked: 44 to 59 in 100 in 1755, 74 to 78 in 1790. Resting: 11 to 24 in 100 of the ploughland. Wheat, rye and rice are often sown on only a third to two thirds of the ground meant for them; I take that for want of seed, as known in open/land.md, and did not check it again.
- LUCK 2 AFTER 1776 is the only place where the hour falls, from 11.9 to 9.2. Grass and common fall from 2.45 to 1.79 ha a head, goats from 379 to 260 for 100 people, teams from 77 to 55 in 100 of the ploughing. An hour with beasts gives about 30 pounds in 1000 and an hour on crops 5 to 7, so less grass a head pulls the mean down. This is read from the figures, not tested.
- ENGLAND ITSELF WAS NOT AS THE BRIEF REMEMBERS IT. Output for a day's work on the land FELL by a tenth from 1750 to 1800 and rose by a third to 1850 (1.50, 1.35, 1.81; Allen 2005, table 15). Men in farming were 47 in 100 in 1701, 43 in 1761, level until about 1811, 42 in 1813-20 and 28 in 1851 (Cambridge Population Group, campop blog of 12 December 2024, read through a tool). Allen's farm population gives 42, 36 and 22 in 100 for 1750, 1800 and 1850 (my division). So before 1800 England's share stood level or fell a little, and here the share of HOURS does much the same.
- BETTER WAYS, who knew them and who used them, by land tilled. Clover and turnips: known everywhere from the start, used on 61 to 63 in 100 in 1755 and 88 to 91 in 1790. Clover stands on 3 to 10 in 100 of the ploughland and turnips on none; the crop's limits in the facts ask for cooler summers than a country of olives and oranges has. Drill: pays 4 to 15 times over in luck 2 in 1775, meant for nearly all sowing by 1790. Better breeds (from 1760): known on 100, 25 and 100 in 100 of the land in 1790. The threshing machine waits for 1786, field drains for 1843, the reaper for 1828 (`iso-run never`, luck 3, 1775). Ploughs have two beasts from the first day, which Young calls best practice. So nothing stopped them: this country has nearly all that England had before 1800.
- WHAT A FARMER OF 1780 WITH COIN WOULD HAVE DONE THAT NOBODY HERE DOES: buy the oxen that stand for sale at three to five pounds; hoe the quarter that is left unhoed (it costs 5 to 10 in 100 of the crop); pick the quarter of the fruit that is left hanging; and rear horses, which in luck 3 in January 1775 fetched some 160 to 190 pounds and cost 8 to 11 to rear (`follow --thinks breed.horses`; known in open/land.md). None of it would move people to other work, by the tests above.
- WHAT ROTS, pounds a head at first prices, 1760 / 1775 / 1790, luck 3: 1.68 / 1.49 / 1.40, most of it vegetables, milk and fruit. WHAT HOMES USE, luck 3: 6.1 / 6.7 / 6.9 pounds a head; food 2,550 to 2,750 kilocalories a head and day.
- WHAT THE OTHER BUILDERS WOULD CHANGE FOR THIS QUESTION (judged, not run). cloth: the most, for land people's bench hours tripled from 1760 to 1775, and whoever moves that work moves the hours that are no farm work. first-corn: the years to about 1755, not what happens after 1760. purse-builds and shop rents: nothing for the hour or the hectare.

### tools

- Branch look/land-hour-the-hectare, last commit fbe472eae on 213d45692, with all trials taken out again. It holds: `iso-run worth --sheet` rows `land` (hours asked, done by teams, given by hands and left undone, by job, by great farms and families, and by month; hectares sown and tonnes cut; soil; what each part of a yield is; who goes by which idea) and `iso-run worth --now`, part `how the farms of each town plough`. The kept world is not changed, and the runs without a trial gave the same yearly figures as who-farms' runs with the unchanged program.
- tools/hectare.py in the same commit lays such sheets side by side: python tools/hectare.py a.tsv:1775,1776 b.tsv:1790
- The trials, for whoever wants them: commit 0f8098134, or patches/all-trials.patch on commit 62901b831, used as TRY=HOURS=0.7, YIELD=1.3, IDEAS, NOLAND, GREAT, TEAMS, TEAMSUM, TEAMBUY, TEAMHAVE, STAY. Single patches that go on main (checked only that they apply, not compiled one by one): hours7, yield13, ideas, noland, great, teambuy.
- Sheets of all runs in D:/WS/isostate-work/scratch/land-hour-the-hectare/t and m, with cmp.py (a trial beside the same without), teams.py and split.py. Programs, worlds and the build folder of my copy are deleted. The planet and the kept worlds are who-farms'.

### unsure

- The hectare is measured to 1790, not 1799: no world of 1799 was put away.
- Each column of the table is one year, and weather moves corn by a tenth or more. Trust the four years together and not one figure.
- Not every test has three lucks: HOURS, YIELD, IDEAS and GREAT have three (YIELD in luck 3 only to 1766), NOLAND lucks 2 and 3, TEAMBUY luck 1 from 1760 and luck 3 from 1775, TEAMBUY with TEAMHAVE lucks 1 and 3, TEAMS luck 3, STAY luck 2, STAY with YIELD lucks 2 and 3. I made no test on planet 7 or on a larger region.
- Heads beside a trial are from the plain runs. HOURS a head beside a trial in 1770 are from the TEAMSUM run in lucks 2 and 3, because there was no plain sheet of 1770; that trial changed little, but it is not the plain game.
- HOURS and YIELD change what the farms do and not the cost sheets by which others reckon a price, so prices may follow more slowly than they would.
- Hours for one crop are not counted by crop. They are worked out from the hours in the facts, the part of each job that is done and the part done by teams.
- Hours with beasts hang on 16 hours a year for a goat with 0.13 t of milk, which the facts have from memory. If a goat takes twice that, the land asks some 40 to 60 hours a head more in lucks 2 and 3. I did not look for a source.
- Whether the two sums for a team should be made one in `choose` or in `helper_saves` is for the builder. My TEAMBUY goes by the spade alone, which an earlier mend took out on purpose because every horse was then held at a mad price. It shows the fault and is not the mend.
- I began the kept worlds at the same time as who-farms and for a few minutes overwrote his note in land-hour-WORLDS.txt. I stopped only my own runs and put the note back; he had stopped too, and it cost him some minutes.

## look: who-farms

### causes

**cause.** THE DOOR. Every week, whoever of a trade has idle hours or goes hungry gives up the trade, becomes a farmer, and at once has an equal share of what the farmers there hold (crates/people/src/learning.rs, onto_the_land, line 516 on, called from town.rs:718). The part of a group that goes in a week is idle / 6, and idle is the part of everybody's HOURS that is slack. So a group with a third of its hours idle sends one in eighteen a week. Mostly it takes the young who have just left home and have no place yet. This alone carries the whole natural growth of the other livings onto the land.

**evidence.** `iso-run livings --quick --number 5 --cut 80,100 --before 0 --take-up luck3/rows-1760.world --to 1770` (new tool; t/none-3-1760.txt, base/l2.txt, base/l3.txt).
- Changing trade onto the land: 1,300 to 3,300 heads a year in the 1760s, 4,350 in 1782 (luck 2). The others are about 105,000 and grow by 900 to 1,700 a year by births less deaths.
- Children leaving home go the other way: 600 to 1,100 off the land and 280 to 460 onto it.
- Luck 3, 1760 to 1768: 1,413 grown people a year went. Their mean age was 19, and 34 in 100 of their hours were idle. 85 in 100 of them went by the idle part of the rule, next to none by hunger.
- By 1775 (luck 2) 70 in 100 of farmers' pairs were in groups under 30. Of shop workers aged 20 to 30 there were 3,334 pairs, against 6,524 of farmers.
- Those on the land without a trade grew from 8,800 homes (1760) to 18,400 (1775) and 33,300 (1790). Farm hands went 12,300, 13,400, 14,400.

WHAT IT DOES NOT DO: in the 1760s it changes a name and not the work. Luck 3, end of 1764: farm work is 50.5 in 100 of all hours without the test and 50.9 with it, and the land bears the same in the same hours (17 to 19 pounds in 1000 hours at first-day prices). Each additional family takes a strip and goes on at its bench. Only after 1775 does it add real farm work: 55.9 against 52.4 in 100 (luck 2) and 50.8 against 46.9 (luck 3) at the end of the runs.

**test.** stay: the call is left out, so grown people change trade only by the yearly look (change_trade), as for every other trade. Nothing comes from nowhere.

**effect.** Taken up from 1760, end of 1769, without > with. On the land in 100; the others in heads:
- luck 1: 52.6 > 43.5; 100,000 > 118,300
- luck 2: 49.5 > 42.0; 105,700 > 121,000
- luck 3: 43.7 > 36.4; 115,800 > 129,900

Each feeds 1.90 > 2.30, 2.02 > 2.38, 2.29 > 2.75.
In those ten years the others grow by some 20 in 100 and those on the land by about 12 (luck 3), while the country grows by 17.

Guards: people within 1 in 100, deaths +1.3, -0.3, -0.1 in 100. A few more hungry, 90 > 343, 31 > 51, 18 > 36 on the mean. Hands in works 12 to 23 in 100 FEWER (6,188 > 5,006, 6,964 > 6,119, 8,172 > 6,326). I have not looked why; my guess is that smallholders with spare hours are cheap hands.

**how a person would act.** A journeyman of nineteen without a place looked for one in his trade or went into service. He did not become a farmer within weeks. Those on full farms in Saxony stayed between 202,000 and 239,000 for three centuries, and sons without a farm became smallholders, cottars and weavers (comparison/reading/holdings.md, from Weiss). The rule: idle hours already show in what he earns, so they must not count a second time as people without work. Going onto the land is one of the changes of trade that he weighs once a year.

**patch.** D:/WS/isostate-work/scratch/land-hour-who-farms/patches/stay.patch

---

**cause.** NOBODY PAYS TO BECOME A FARMER. Ground, beasts, ricks and standing corn of all families in a town are one pot, and each has a part by the hectares he holds. Ground goes to whoever has idle hours (crates/fields/src/held.rs, share_out: wish = spare hours / hours a hectare). A new row begins with care, seed and sown at 1. Beasts are h.ha / holds, and the harvest is shared by ha * care * sown (home). So a newcomer has his part of the others' herd and harvest from the first week. Whoever leaves gets nothing for what he leaves.

**evidence.** `livings --now` on the kept worlds (now-luckN-rows-YEAR.txt).
- The families' beasts are worth 13 to 15 pounds for each pair on the land in 1760 and 9 to 21 in 1775. A pair of shop workers under 30 has 2.5 to 4.4 pounds in hand in 1760 and 1 to 2 in 1775 (lucks 2 and 3).
- Farmers of 10 to 20 years (mean of the group) hold 3.5 ha a pair in December 1759 and 4.9 in 1764, when there are three times as many of them (1,396 and 4,220 pairs). They have as much from the ground as those of forty.
- Rent takes 1.25 to 1.8 pounds of about 22.5 that a home's ground brings.
- The pot hardly grows with those who share it: families held 107,000 to 125,000 ha (luck 3) and 132,000 to 145,000 (luck 2) from 1760 to 1769 or 1766, so a home had 5.4 and then 4.6 ha in luck 3.

**test.** stock_in: who goes must be able to pay for the beasts on 5 ha at the value families have there on a hectare (13 pounds in 1760). As with a passage or a university, half of those can whose mean could just pay (x^2/(1+x^2)). He pays it to those who farm there already, by what each holds. Nothing comes from nowhere. No credit, ground and ricks are still free, so it is crude. About 40 grown a year go in place of 1,400.

**effect.** On the land in 100, and the others in heads, without > with.

From 1760, end of 1769:
- luck 1: 52.6 > 43.9; 100,000 > 117,500
- luck 2: 49.5 > 42.5; 105,700 > 120,100
- luck 3: 43.7 > 36.5; 115,800 > 130,100

From 1775, end of 1786:
- luck 1: 66.9 > 54.8; 92,100 > 124,200
- luck 2: 62.7 > 51.1; 100,200 > 130,700
- luck 3: 59.8 > 49.6; 105,400 > 131,700

From 1760, end of 1789:
- luck 2: 64.7 > 45.3; 99,300 > 150,200
- luck 3: 62.5 > 42.0; 102,500 > 156,200
- luck 1 stopped in November 1777 (see unsure); end of 1776: 59.5 > 43.8; 95,600 > 131,100

At 120 by 160 km from 1750, end of 1767:
- planet 7 luck 1: 42.8 > 29.5; 136,000 > 167,700
- planet 5 luck 4: 44.3 > 35.9; 212,700 > 246,400

NOT ALL OF IT: over thirty years the share still creeps up, from 36.5 (1769) to 42.0 (luck 3) and from 42.5 to 45.3 (luck 2). That is by children of farm hands who stay and by change_trade to farm hand.

Guards from 1775: hands in works 7,749 > 7,629, 9,734 > 10,760, 10,500 > 10,520; people in towns 7.0 > 8.2, 7.3 > 8.4, 8.0 > 9.4 in 100. Hungry on the mean 100 > 919, 9 > 58, 22 > 95, which is a real cost; deaths +1.6, -0.7, -0.6 in 100. On planets 5 and 7 fewer are hungry (421 > 92, 191 > 96). After thirty years hands in works are 13 to 15 in 100 fewer and people 1.5 to 2.4 fewer. The trades grow crowded: in 1784 (luck 2) a pair in shop work has 18.5 pounds a year and a pair of farmers 26.5; without the test 22 and 24.

DO NOT TAKE IT AS IT IS: on new land it starved one landing of two (planet 5, settlers, eight years: 4,501 > 4,717 and 4,352 > 3,604 people).

**how a person would act.** Arthur Young reckoned about 6 pounds of capital an acre, said few had it, and listed 326 pounds to begin on 70 arable acres about 1770 (Curtler, A Short History of English Agriculture, ch. XVI, Gutenberg 16594, read today through a page reader). That is some 58 to 74 pounds for 5 ha, about three years of a labourer's pay. A prairie farm took at least 1,000 dollars without the land, and the first returns came after 6 to 18 months (Danhof, in comparison/reading/holdings.md). The rule that follows: ground with beasts, seed and corn on it passes to whoever pays the one who leaves it, out of his purse or by a loan somebody will give him. Whoever cannot pay stays in his trade, hires out, or goes to ground that is really free, with food until it bears, and has only what he breaks there. On empty land there is no herd to pay for, so the door stays open there without a special rule.

**patch.** D:/WS/isostate-work/scratch/land-hour-who-farms/patches/stock_in.patch

---

**cause.** HE RECKONS WITH THE WRONG SUM. A single of nineteen holds what he earns NOW as a beginner, a third of it idle, against the full year of a grown couple in farm work (learning.rs: has = g.yearly()/homes beside farm = couple(field)). The question is asked where ground is still wild, but the answer is taken from those who hold the good ground already. change_trade asks the same question rightly, over a working life and with the years of learning.

**evidence.** Counted as people went (lines 'onto the land from ...' in t/none-3-1760.txt), mean of 1760 to 1768: a home has 21 pounds and a farm is said to bring 33. In other trades of those towns a couple makes 13 to 53 pounds, a carpenter 28 to 31, but the young do not weigh what their own trade will pay them later.

NOTE: the truth would not keep him off. Pairs of farmers near his age really have 52 pounds after rent, because land homes work longer days (11.0 to 11.8 hours a pair against 9.6) and got their beasts for nothing.

**test.** Three parts, each alone.
- like: his trade's full pay against a beginner's in the field (NEW_HAND).
- idle_once: only the gain decides, and idle hours do not urge as well.
- wild: the farm is worth what an hour brings on ground that is still free, clearing counted in (town.land.hour, which the game works out already).
Nothing comes from nowhere in any of them.

**effect.** From 1760, end of 1769, on the land in 100 (the others in heads):
- like: 52.6 > 45.4 (115,000), 49.5 > 44.1 (116,900), 43.7 > 38.0 (127,000), lucks 1 to 3
- idle_once: 49.5 > 48.0 (108,800), 43.7 > 39.1 (124,900), lucks 2 and 3
- wild: 52.6 > 49.3 (106,700), 49.5 > 46.9 (111,200), 43.7 > 39.1 (124,800), lucks 1 to 3
- wild on new land, planet 5, two lucks, eight years: people 4,501 > 4,473 and 4,352 > 4,559, so it starves nobody

The other way round: told truly what homes of each trade have, rent taken off (real, luck 3), MORE go: 43.7 > 49.4, the others 105,300. Together with a price for the stock (real,stock_in,buys): 43.7 > 40.9. So whoever mends 'farming is said to bring only half' has to give farms a price of entry first.

**how a person would act.** He asks what HE would have there and in his own trade in the years to come: as a beginner, on ground he can really get. Where the good ground is held, that is what is left over. Where a continent lies open it is good land, and he goes. town.land.hour says both, so one rule serves the old country and the new. It does about half of what stock_in does, so it belongs beside a price of entry and does not replace it.

**patch.** D:/WS/isostate-work/scratch/land-hour-who-farms/patches/like.patch (also idle_once.patch and wild.patch there; real is a switch in all-trials.patch)

---


### not a cause

- LUCK: the-new-generation found with one coin moved that the share called land moves by up to 1.4 points in six years. What is smaller than about 2 points below is no more than luck.
- Holdings too small to be busy, let or sold: there are none. Families of a town share by idle hours, so homes hold 2 to 16 ha (luck 3, 1760: 31 in 100 of homes 2 to 4 ha, 55 with 4 to 8, 14 with 8 to 16). No family's holding grows because another gave up his, and none becomes a large farm. TRY=sells_out (who leaves is paid for his beasts and his own ground by the sum of change_trade; the pay is reckoned with but not booked): 52.6 > 52.1, 49.5 > 48.8, 43.7 > 42.0. A holding is worth only 10 to 14 pounds a home.
- Idle hours on the land: no. Those who live from the land are not underemployed in any month. Idle hours a working day for a pair of hands: 0.02 to 0.5 of about 5 in the 1760s, 0.07 to 0.8 of about 4.8 in 1775 (luck 2), least in October or November and most in July. Bought at what spinning brings they would add about 1 pound a year to a pair that has 27. This is arithmetic, I did not run it. What they do with spare hours they do already: they sit at benches, 5 in 100 of their work in 1760, 14 to 18 in 1775, 12 to 22 in 1790.
- How the families' ground is shared between farmers and farm hands. TRY=hands_garden (farmers 8 to 10 ha a home, hands 1.5, as on the first day): 52.6 > 53.4, 49.5 > 48.4 (one year short of the end), 43.7 > 43.4. On top of stock_in from 1775: 51.1 > 49.4 (luck 2, 1786), 49.5 > 49.0 (luck 3, 1783). The rule is wrong all the same: after the first day a farm hand gets as much ground as a farmer.
- Paying for the beasts on more ground when you live on the land already (TRY=buys): 43.7 > 43.8 (luck 3). On top of stock_in: 42.5 > 42.1, 36.5 > 36.8, and from 1775 49.7 > 49.7.
- Farmers' present living being measured by all they have and other trades' by two people's pay (learning.rs, change_trade, `now`): TRY=both_ways 43.7 > 42.5 (luck 3).
- Hours on one's own ground counted as places of the trade, so that farm work never looks full (working.rs, town_trades): TRY=seats 43.7 > 42.5 (luck 3).
- Great farm against families: the-hectare let the great farms take the families' ground in: 49.9 > 51.8, 44.7 > 45.2, 50.5 > 50.3 (its runs, ends of 1770, 1770 and 1765). By my count an hour bears about the same on both in 1760 to 1764 (luck 3: 17.6 and 17.3 pounds in 1000 hours). From 1775 it is a tenth to a fifth less on families' ground (luck 2: 18 and 16).
- Free ground by itself: the-hectare forbade all new ground: 49.9 > 49.0 (luck 2, 1770).
- Rent far below what the ground leaves: no fault found. Families pay 0.54 to 0.59 pounds a hectare in 1760 where farmers hope for 0.74 to 0.97 and have had -0.04 to 0.51 of late (luck 3). Read and counted, not tried.

### numbers

- MOST OF THE GROWTH 'ON THE LAND' IS A NAME. Farm work (own ground and hired by farms) in 100 of all hours worked, last evening before 1755 / 1760 / 1775 / 1790: luck 1 65.5, 61.0, 56.1, 52.8; luck 2 1760 / 1775 / 1790: 53.1, 46.0, 58.2; luck 3: 52.4, 52.2, 48.3. Called land in the same years: 48.6, 56.9, 68.4 (luck 1), 42.7, 51.9, 64.7 (luck 2), 38.0, 48.2, 62.5 (luck 3). These are single evenings; the-new-generation has whole years. off_the_land and each_feeds should be counted by hours.
- ON THE LAND / THE OTHERS, heads, ends of 1759, 1769, 1779, 1789. Without: luck 1 85,750/90,857, 110,764/100,002, 153,399/94,046, 200,506/92,477; luck 2 75,548/101,537, 103,732/105,655, 136,760/106,158, 182,108/99,327; luck 3 66,633/108,772, 89,821/115,765, 124,898/112,682, 170,751/102,490. With stock_in from 1760: luck 1 1769 91,981/117,539; luck 2 88,758/120,065, 105,798/133,516, 124,510/150,219; luck 3 74,833/130,059, 90,602/144,095, 113,191/156,158.
- WHAT THE LAND BEARS at first-day prices: luck 3, 1760 to 1764: 1.28 to 1.40 million pounds a year in 73 to 78 million hours, 17.4 to 18.9 pounds in 1000 hours. Luck 2, 1775 to 1784: 1.22 to 1.47 million in 72 to 85 million, 16.3 to 17.8. So an hour really worked there hardly makes less; the country grows faster than what the land bears.
- HOURS A WORKING DAY for a pair of hands, mean of the year, farmers / farm hands / others. Luck 3, 1760: own ground 2.89 / 2.50 / 0.14, hire 2.65 / 3.12 / 2.50, bench 0.67 / 0.42 / 2.13, idle 0.22 / 0.10 / 0.28. Luck 2, 1775: 2.00 / 2.55 / 0.09, 2.10 / 1.75 / 2.71, 1.27 / 0.93 / 2.13, 0.40 / 0.41 / 0.42. By month in t/*.txt.
- WHO HOLDS WHAT, families / great farms in ha, homes of farmers / farm hands, ha a home. Luck 1: 1760 180,800/393,600, 10,900/12,900, 7.4; 1775 183,000/439,000, 22,900/12,200, 5.1; 1790 276,900/404,600, 37,200/14,100, 5.3. Luck 2: 124,700/466,200, 8,800/12,300, 5.7; 217,600/459,900, 18,400/13,400, 6.7; 239,900/482,400, 33,300/14,400, 4.9. Luck 3: 106,600/459,100, 7,700/10,600, 5.5; 122,700/493,800, 16,600/13,000, 4.0; 226,900/462,400, 29,900/15,200, 4.9. A home is two grown people. There is one great farm to a town, of 14,000 to 170,000 ha.
- A PAIR'S YEAR, luck 3, end of 1759: farmers 20.5 pounds wages, 34.5 from ground and bench, 2.3 rents, for 11.8 hours a day; farm hands 23.7 and 34.4 for 11.8; shop workers 14.5 and 36.3 for 10.0. How well they live: 11.9, 12.3, 10.3.
- BORN AND DEAD in 1000 with stock_in, luck 3: 1760 land 34.1 and 17.0, others 34.4 and 20.3; 1789 land 36.9 and 17.4, others 31.4 and 21.8. The land's own increase is 2.0 in 100 a year in 1789, the others' 1.0. That is what still pushes the share up when the door is shut.
- WHAT MAY BE RIGHT: that the share does not FALL as in England while an hour of farming makes no more than before, and that on new land four in five farm. What is wrong is that it RISES: with the door shut it stands level for fifteen years.
- BESIDE LIFE: farming 37 in 100 of the labour force in 1759 and under a quarter in 1851 (Broadberry, Campbell and van Leeuwen, from a search's digest of their working papers, not opened). 46 in 1750, 36 in 1800, 22 in 1851 of the people, and each on the land feeding 2.2, 2.8, 4.6, stay from memory (Wrigley); I looked and did not find the table.
- WHAT THE OTHER BUILDERS WOULD CHANGE HERE (reckoned, not run). Cloth: spinning and weaving are part of the 14 to 18 in 100 of land people's hours that go to benches; if works take them those hours fall idle, and in the trades idle hours open the door wider, so mend the door first. Houses: with stock_in more live in towns without any new rule (7.3 > 10.1 in 100 at the end of 1789, luck 2), and the young who stay in trades will need rooms. First harvest: on planet 7 the door takes in 9,900 heads in 1750 alone, so the first year has to be looked at with it. Shop rents: I expect nothing.

### tools

- `iso-run livings`, branch look/land-hour-who-farms, last commit aa4d10b5c (crates/app/src/alone/livings.rs, crates/people/src/watch.rs). For each year: who lives from what; who was born, died and went over from one living to another and on what occasion; what those reckoned with who went onto the land; hectares, rent and beasts of families; hours by month; what the land bore and in how many hours; what a pair of each living and age has and does; how each trade looks to whoever chooses one. --now reads a kept world, --take-up goes on from it, --keep-at puts one away. Nothing in the game reads it, and 1760 lived with it gives the same yearly counts as before.exe.
- all-trials.patch in D:/WS/isostate-work/scratch/land-hour-who-farms/patches goes onto that branch and gives every test as a switch: TRY=stay, idle_once, stock_in, like, wild, real, as_they_live, both_ways, sells_out, buys, hands_garden, seats, also several with commas (as_they_live was not run). The five single patches go onto main 213d45692.
- In the same folder: vit.py (a trial from a kept world beside the same without), pl.py (the same for planets), tab.py (flows year by year), hrs.py (farm work in all hours), runq.sh with go.sh (a list of runs, so many side by side). All printouts are in t/, p/ (planets 5 and 7) and n/ (new land). My planets, programs and build folder are deleted.
- The kept worlds of the coal country (1755, 1760, 1775, 1790, lucks 1 to 3) are in D:/WS/isostate-work/scratch/land-hour-worlds, 1.3 GB, mine. I left them because the-new-generation was still running at 17:00, and asked it to delete them. If the folder is still there tonight it can go.

### unsure

- A LIFE STOPPED: stock_in from 1760, luck 1, on 30 November 1777: 'The books do not balance: books.fault.paper_without_a_purse, Project(15170): by -592414 millionths'. The trial only pays coin from one family to another, so I think the fault is main's own and rare, but I did not look. The other runs, among them stock_in from 1775 with the same luck, went to their end.
- Why hunger rises with the door shut in the coal country (most in luck 1, 100 > 919 on the mean from 1775) and falls on planets 5 and 7. The door is also the relief of the young without work. Whoever shuts it has to say what they do instead.
- Why works had 10 to 23 in 100 fewer hands with stay and stock_in from 1760, and as many or more with stock_in from 1775.
- Whether a price of entry still holds when people can borrow for it. With a beast worth 13 pounds and a gain of 10 pounds a year most would find it pays. In life lenders wanted security and a vacant holding was needed; the game has no vacant holdings, since ground is cut anew for whoever comes. stock_in has no credit.
- The creep after 1775 that remains (36.5 to 42.0 in luck 3, 42.5 to 45.3 in luck 2 over twenty years): children of farm hands stay, and farm hire pays about half as much again an hour as service or common labour. I did not find out why farm hire pays so much more.
- The planets were lived with one luck each (7:1, 5:4), new land with two lucks on planet 5 only. idle_once has two lucks; real, both_ways, seats and buys alone have one.
- Hours of farm work in the numbers are read on one day of each month or on the last evening of a year. Hired hours are what is agreed and not what is really worked.
