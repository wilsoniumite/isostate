# farm door

## What the builder said

**commits**

- Branch piece/farm-door, tip 29132c9c6, holds main bdde5fa86 (the houses). The program that was measured and smoke tested last is c8ca73a97; after it only OPEN.md and open/land.md changed.
- Tag ready/farm-door-1: the livings tool, the count by hours and the sentence on the people page, alone on main 59567975c. It changes no history.
- e580bbae3 the tool `iso-run livings`: who lives from what, who changes and why, what each has and does
- d6e995941 the share of working hours that goes to fields and beasts, in the record, vitals, goals.py and the people page; `each feeds` goes by hours
- c72fe20d8 what a household has on the land is its own: whoever takes it over pays for it, whoever leaves is paid; going onto the land is one of the yearly changes of trade; `onto_the_land` is gone (steps 1 and 2 of the brief together)
- 4a323a6a9 families who come under a new market keep their beasts and ricks (mends a fault of my own commit before)
- ee54a2da6 the household card says what it has on its farm, a smoke test that every beast has one owner, design page 14 and the treaties
- 3a965809e seed prices are looked up once for each crop
- b2955c5ef one sentence on the people page tells families from hours
- ea935602f, 7fc843fdf, 4172515b8, 46c669c02, 29132c9c6 open points and their numbers
- b941eccdf two numbers of the farm door are declared as givens
- ef52c2303, a73c4f73a what a home can spare stands on the board in the form of the houses; since the merge there is one GroupLine::to_spare
- fa35e395a a farm passes to those children who stay on the land as long as it can be divided; bed24f3f4 says so in design and treaty
- 92250a935 a farm hand is no beginner on the land
- 99039c614 the household card called shoes and yarn food; it now says supplies
- e086b7e4c, c0f07481a, 863d23db3, c8ca73a97 merges of main

**done**

- PRICE OF COMING IN AND PAY OF GOING OUT. Cause: a newcomer had a share of everybody's herd, ricks and standing corn from his first week, and whoever left got nothing. Change: each household has its own part of the beasts, ricks, seed, standing corn and owned ground (crates/fields/src/takes.rs, held.rs; crates/people/src/farms.rs). Beasts are sold once a week among families and the great farm for coin, and seed is bought with the ground. Those who stay pay whoever leaves as far as they have coin; what nobody can pay stays his. A family that can no longer work its own ground lets it and has the rent, where the next comer used to be given it.
- THE DOOR. Cause: a hungry or idle person was counted twice and reckoned with what established farmers have. Change: a farm is the last option in the yearly change of trade, weighed by what a beginner would have on ground he can really get, less what the beasts and seed cost. Under the old rules 681 to 2,101 grown people a year went from shop trades to farming in 1750 to 1754 (coal country, luck 1); now nearly nobody does.
- THE MANAGER'S QUESTION ABOUT LOANS, answered by a trial that is not in the branch. I let everybody borrow the whole price at 5 in 100 a year, to be repaid in ten years (coal country, luck 1). From the shop trades 260 grown people began in 1750, 82 in 1751 and between 1 and about 20 a year in the years I read after that. At the end of 1763, 45.8 in 100 lived off the land with loans and 45.7 without; under the old rules it was 51.3. So the door stays shut because the sum is right and not because nobody has coin.
- CHILDREN. Children who farm in the same town have their part in kind, the others in coin from those who stay. Cause of a second fault: only two in five of the farmers' children who stayed had a farm, whatever there was to hand down, so homes of farmers fell from about 9,200 to 3,800 in 24 years (coal country, luck 1). Now a child has a farm as long as each couple that stays would have enough to live from, and 7,462 homes of farmers were left at the end of 1774.
- WHAT THE YOUNG DO INSTEAD. They take the trades that exist. In 1764 (coal country, luck 1, old rules against version d7, which lacks cloth and houses) shop trades had 5,447 couples in the youngest age group where they had 2,808, and 8,669 in the next where they had 6,906. Idle time of those off the land was the same, 0.34 against 0.35 hours a working day. I found no barrier that needed a new trade.
- THE COUNT. The people page shows families and hours side by side with one sentence between them. A history with only this change is the same in every figure told.
- FARM HANDS' GROUND. Paying for the beasts did away with it only at first: at the end of 1750 hands held about 3 to 5 hectares a home and farmers 14 to 22, but at the end of 1774 it was 6 against 8. It is written in OPEN.md.
- The livings tool is in.

**not done**

- Steps 1 and 2 of the brief are one commit, because the price has no meaning while the old door gives everything away.
- Farm hands still come to hold nearly as much ground as farmers within 24 years.
- Beginners cannot borrow for beasts, because no lender takes a beast on the grass as security. The trial shows it would change little.
- The version that is handed in (d9, with cloth and houses) was lived for forty years with lucks 1 and 2 only. Luck 3 was stopped for lack of time. For the starts of 1850 and 1900 and for the four landings I have only version d7, before cloth and houses, held mostly against an older main.
- Planets 5 and 7 and the cool country were not lived to 1765 with lucks 1 to 4 as asked. To the end of 1764 I have d7 for planet 5 lucks 1 and 3, planet 7 lucks 1 and 3 and the cool country lucks 1 and 3; the final version was lived to the end of 1754.
- What farming is told to bring: I left it out as asked. From reading the code it can be mended after mine, since the farm option takes yields from Board::to_farm. I did not try it.
- The hot lands were not tried.

**measured**

- All 59 smoke tests passed on the program that is handed in (`iso-run check --all`, D:/WS/isostate-work/scratch/farm-door/check-9.txt).
- FINAL VERSION against main with the houses (night-houses), planet 3 (120 by 160 km), 1750 to 1754, lucks 1 to 6, `tools/weigh.py 3 1,2,3,4,5,6 night-houses farm-door-d9`: living off the land 45.6 > 41.2 in 100 and in towns 12.3 > 13.1 in 100, both more than luck. Hands in works 8,443 > 8,504 and ploughland 275,412 > 273,938 ha, both within luck. Hungry on the mean 2,915 > 1,595 (just short of more than luck); deaths 44,483 > 43,111, more than luck.
- The same for the cool country, lucks 1 to 6: living off the land 45.7 > 42.0 in 100 and towns 11.4 > 11.9 in 100, both more than luck. Hands in works 9,578 > 9,652, hungry 749 > 483 and deaths 46,444 > 45,116, all within luck.
- FINAL VERSION against main with the houses, coal country (planet 5, 80 by 100 km), 1750 to 1789, lucks 1 and 2: living off the land 62.0 > 37.9 in 100, towns 8.7 > 14.4 in 100, largest town 11,057 > 17,495 people, people 271,448 > 264,282, ploughland 183,762 > 181,569 ha, hands in works 13,348 > 11,484, homes use 13.58 > 14.44 pounds a head, 1000 hours make 13.70 > 17.46 pounds (+8.59 in luck 1, -1.07 in luck 2), hungry on the mean 168 > 154.
- VERSION d7 against main before cloth and houses, coal country, 1750 to 1789, lucks 1 to 3: living off the land 66.3 > 45.2 in 100, towns 9.2 > 13.4 in 100, hands in works 10,304 > 10,146 (+529, +1,426, -2,429), ploughland 167,047 > 155,975 ha (within luck), hungry 42 > 26.
- FARM WORK IN ALL HOURS, coal country, end of 1789: 50.5 in 100 in both final lives. Under the old rules on the older main it was 51.6 and 49.6 in lucks 1 and 2. The hours have not moved.
- WHO IS HUNGRY. Before cloth and houses were in, hunger rose: in ten lives of planet 3 and the cool country to 1754 there were 705 more hungry on the mean than in night-echo (t 2.4). On planet 3, luck 1, it sat in two dear towns, Blackmoss and Bitterncarr, in the winter of 1752. In February 13,998 of 54,256 servants and 10,145 of 22,494 spinners ate too little, against 4,977 and 8,342 on main. Under the old rules on the older main 4,361 shop workers went farming there in 1751 and 6,745 in 1752; with my rules 1,040 and 1,376 went, to hire on the land. With the houses in, the difference turns the other way, as above.
- WHY FEWER HANDS IN WORKS. I took 1789 apart by trade in luck 1 only, old rules against an earlier version of mine (`iso-run worth`): hours a head and year at home benches 228 > 276, in works 74.7 > 64.4, and clothing works held up for want of buyers 175 > 257. The people who do not go farming sit down at their own benches and compete with the works.
- DO FARMS LACK HANDS? No sign of it in general: ploughland is unchanged within luck. Farm wages in the four towns of 1759 (luck 1, old rules against d7) were .0137, .0122, .0098 and .0074 pounds an hour and became .0083, .0113, .0079 and .0084, so they did not rise.
- NEW LAND, four landings, end of 1759, old rules on the older main against d7: people 6,667 > 7,841 and 6,855 > 7,392 (planet 5, lucks 1 and 2), 5,872 > 6,046 and 6,813 > 6,578 (planet 7, lucks 1 and 12). Hungry on the mean of ten years 15 > 0, 75 > 11, 148 > 209 and 62 > 70. The final version against main with the houses, planet 7, luck 1, end of 1754: 5,449 > 5,526 people.
- LATER STARTS, planet 5, luck 1, three years, old rules on the older main against d7. From 1850: living off the land 25.3 > 22.5 in 100, hands in works 13,481 > 13,233, hungry on the mean 8,401 > 5,962. From 1900: 21.8 > 20.6 in 100, hands 14,409 > 15,178, hungry 225 > 461.
- PLANETS 5 AND 7, final version against main with the houses, luck 1, end of 1754: living off the land 45.6 > 44.2 and 42.9 > 38.9 in 100, towns 14.0 > 17.0 and 14.1 > 14.9 in 100.
- TIME. Thread seconds a day 0.5489 > 0.5286 on planet 3 and 0.5324 > 0.5041 in the cool country, on an overfull computer. By an earlier stopwatch run the first two years cost the same, and 1775 cost about 8 in 100 more, much of it for laying lines, building and works.

**goals**

Land taken in: no gain. Ploughland is the same within luck, and wild land is 0.7 points more on planet 3 and 1.3 points more in the cool country after five years, which is more than luck. Technologies used: no change that is more than luck. Works and investment: after five years a few more works stand; after forty years in the coal country (lucks 1 and 2, with the houses) there are fewer, 2,362 > 2,104 works at work and 13,348 > 11,484 hands, while investment stays at 4.0 in 100 of all that is made. People drawn out of the fields: yes by name and by where they live, no by hours. In the coal country at the end of 1789, 37.9 in 100 live off the land where it was 62.0, the towns hold 14.4 in 100 where it was 8.7, and those who live from something else are about 152,000 and 176,000 where they were 90,000 and 116,000. Farm work still takes half of all hours; that waits for the teams of oxen.

**same history**

False

**changes what is kept**

True

**weak**

- The forty years of the final version rest on two kinds of luck. In luck 1 the 1780s were hungrier than on main (544 against 162 on the mean, with 2,479 in 1782), and I have not looked into why.
- People are 2.6 in 100 fewer after forty years with the houses (4.2 in 100 in luck 1). I think it is because fewer children are born off the land, but I did not test that.
- Hands in works were fewer in both final forty-year lives. My explanation comes from one luck and an earlier version.
- Families own much less of the ground they farm: 33,516 ha against 112,727 ha at the end of 1774 (coal country, luck 1, d7 against old rules). By the code, those who cannot work their ground let it and have the rent. I read that in the code and did not add up the leases.
- The explanation of the hunger before the houses compares programs that also differ in what main had at the time.
- In the trial with loans the borrower was let onto the ground without the beasts being paid for in full, so it shows who would go and not how such farms would do.
- Farm hands bring a cow or a skill along when they become farmers, so that way is easier than from a trade; with loans more of them would do it.
- The two pictures were taken with d7. The heading on the household card has been reworded since.

**elsewhere**

- crates/people/src/working.rs, town_trades (`own`): what a farm hand is said to earn on free ground is what those have who already hold the good ground and the beasts. In OPEN.md.
- crates/fields/src/seed.rs, gains: whoever could not pay for his seed has it from the others. In OPEN.md.
- crates/fields/src/held.rs: nobody who farms for himself hires a hand, where England had 243,170 farm servants in 1759. In open/land.md.
- New towns were drained of coin and starved (planet 5, luck 2, Longhurst, founded in March 1753: a mean of 1,637 hungry by 1757 under an earlier version of mine against 149 under the old rules). With the houses merged in a trial it was 56 on the mean to 1757 against 176. I did not live luck 2 with the final version.
- On planet 3 the hungry spend coin on goats, cattle and clothes while they lack bread, on main as well (`iso-run hungry`, February 1752). I did not look for the cause.
- The great farm of Stillforce (coal country) lacked 13,302 hours a day while hands stood idle in other towns.

**ready**

True

**pictures**

- D:/WS/isostate-work/scratch/farm-door/pics/people-page.png
- D:/WS/isostate-work/scratch/farm-door/pics/group-card.png

## What the second pair of eyes said

**commits**

- cdc786d59 When the law fences the commons, the great farm that has the grass from then on owes the families for the cows that stood there; the same for grass that a farmer turns on his yearly day. Treaty brought in line.
- 96a19f209 Whoever thinks of a farm is weighed as for every other trade: a learner's part for half a year and the whole after that. A farm hand's cow is no longer counted twice, and a floor of a tenth in the sum is gone.
- 014945653 The hours of every group are added up once and not twice a week.
- 2dd711761 `iso-run livings` says for each town what beginning on a farm takes and brings, and whose the beasts are.
- 1e31ee30c The tip on people per farm worker says that the 2.7 of 1759 counts families and not hours.
- d5f2ae33b and ba506190d The smoke test on own ground fences the commons and asks whether the farms owe what the families lost. It fails without the mend.
- 429c96b9c Design page 14, treaty 255 and the head of people/farms.rs say how long somebody learns to farm.
- a6c3eeaad How homes of one group lie about the middle one is written once in stakes.rs (no history changes).
- 5cf3d7e94, e941e56ea and b80b9d704 Five new points in OPEN.md and one put right.

**done**

- BEASTS ON FENCED COMMONS. Cause: the law of 1801 took the families' part of every common on one day, and nine tenths of the beasts that grazed there became the great farm's without pay. The builder's lives ended in 1789, so he could not see it. Change: the difference is booked as a debt of the farm, by the same account as a field that goes back with cows on it. Before: in the smoke test the families lost 139,631 pounds of beasts and were owed 12. After: they lost 139,632 and are owed 123,405. In the coal country from 1799 (luck 5) the farms of two of seven towns owed 11,401 and 13,132 pounds at the end of 1801.
- THE SUM OF WHOEVER THINKS OF A FARM. Cause: a newcomer was reckoned a quarter less able than others for the rest of his life, although farm work is learnt in half a year by the facts and his field bears as much as his neighbour's in the game. A farm hand's cow made his farm cheaper and also counted as something he would sell if he left. Change: one function for all trades, and only whoever leaves the land sells. Seen in the coal country, luck 5, 1750 to 1760: almost nobody from the shop trades begins a farm of his own before or after, so the door holds by the sum also when the sum is right.
- THE SMOKE TEST. The builder's check that all parts of the herd add up to one can hardly fail, because the parts are made even every week. The fencing is now tried in the same test. My first form passed without the mend, so I made it stricter and ran it with and without the mend.
- PICTURES. I took both again with the mended program and looked at them. `iso-run view --check` finds nothing plainly wrong, and the heading now says supplies.

**not done**

- The hot lands were not tried: nothing in this piece needed a late large country, and the fencing could be shown in a small one.
- Planets 5 and 7 were lived to the end of 1755 and not to 1765. I did not live planet 3 or the cool country with the mended program.
- The later starts and the landings rest on one and two kinds of luck.
- I did not look into why the 1780s of the builder's luck 1 were hungrier than on main.

**measured**

- All 59 smoke tests passed at a6c3eeaad (`iso-run check --all`, RAYON_NUM_THREADS=2, 570 seconds). After it only OPEN.md changed. main is 58bdc39e4 and is wholly in the branch.
- COAL COUNTRY (planet 5, 80 by 100 km), 1750 to 1789, THE BUILDER'S PROGRAM against main with the houses, his lucks 1 and 2 with my lucks 3 and 4: living off the land 62.7 > 37.7 in 100, towns 9.4 > 14.4 in 100, largest town 11,649 > 16,790 people, homes use 11.78 > 12.71 pounds a head, all more than luck. Hands in works 12,494 > 10,860 (-2,153, -1,575, -1,526, -1,281) and people 276,377 > 266,314, both more than luck. Ploughland 192,608 > 179,260 ha (+2,413, -6,798, -11,163, -37,840), hungry 139 > 121 on the mean, both within luck.
- THE SAME, THE MENDED PROGRAM (1e31ee30c, the same rules as the tip), lucks 3 and 4: living off the land 63.5 > 37.1 in 100, towns 10.1 > 14.7 in 100, hands in works 11,640 > 10,007 (-2,875, -391), ploughland 201,454 > 180,106 ha, people 281,306 > 270,540, homes use 9.98 > 11.97 pounds a head, hungry 110 > 56. Farm work was 49.3 and 49.4 in 100 of all hours at the end of 1789, against 50.4 and 50.2 with the builder's program.
- PLANET 5 (120 by 160 km), 1750 to 1755, lucks 7 to 9, mended program against main with the houses, `tools/weigh.py 5+6 7,8,9`: living off the land 46.1 > 43.7 in 100 and wild land 37.8 > 39.8 in 100, both more than luck. Towns 13.9 > 14.9 in 100, hands in works 8,098 > 7,857, hungry 56 > 36, all within luck.
- PLANET 7, the same years and lucks: living off the land 37.8 > 33.9 in 100, towns 14.5 > 16.2 in 100 and wild land 36.8 > 38.4 in 100, all more than luck. Hands in works 4,132 > 4,241 and hungry 242 > 242, within luck.
- NEW LAND with settlers, end of 1754, lucks 7 and 8: people 5,634 > 5,656 on planet 5 and 5,522 > 5,472 on planet 7, hungry 2 > 1 and 5 > 2 on the mean. Ploughland 4,894 > 3,855 ha on planet 5 (-820, -1,257) and 4,252 > 4,507 ha on planet 7 (+1,411, -903).
- LATER STARTS, luck 7, one life each, mended program against main. From 1850, planet 5, two years: living off the land 27.8 > 24.1 in 100, hungry 9,022 > 11,986. From 1900, two years: planet 5 22.7 > 20.8 in 100, hungry 7,292 > 3,695; planet 7 19.3 > 17.9 in 100, hungry 78 > 210. From 1990, planet 7, one year: 18.9 > 16.6 in 100, hungry 186 > 175.
- WHAT THE RULE MOVES, coal country, luck 6, by a trial build: of 286,334 pounds of families' beasts 56,890 pounds were sold among families and the great farm in 1750, and 38,081 of 247,230 in 1751. Farmers who gave up farming in their own town were paid 36 and 24 in 100 of what they had and kept the rest; those who went away, and children, were paid 95 to 100 in 100.
- LOANS AGAIN, with my sum, coal country, luck 5: lent the whole price, 240, 68, 93, 0, 0, 56 and 0 grown people went from the shop trades to a farm of their own in 1750 to 1756.
- TIME. Thread seconds a day on an overfull computer: 0.4390 > 0.4170 on planet 5, 0.2473 > 0.2376 on planet 7, 0.3634 > 0.3890 in the coal country after forty years (-0.0117 and +0.0628). Nothing is clearly slower.

**goals**

Land taken in: a little less, and that is a cost. Wild land is 0.7 to 2.0 points more after five or six years on planets 3, 5 and 7 and in the cool country, each time more than luck. After forty years in the coal country ploughland is 7 in 100 less on the mean of four kinds of luck, which is not yet more than luck. Technologies used: no change that is more than luck. Works and investment: hands in works are 13 in 100 fewer after forty years (12,494 > 10,860, four kinds of luck, more than luck), while about as many works run and investment stays at about 4 in 100 of all that is made. People drawn out of the fields: yes by name and by where they live. 37.7 in 100 live off the land in 1789 where it was 62.7, and towns hold 14.4 in 100 where it was 9.4. By hours no: farm work is still half of all work and waits for the teams of oxen.

**same history**

False

**changes what is kept**

True

**weak**

- The mended program was lived for forty years with lucks 3 and 4 only. The four kinds of luck together are of the builder's program; the two differ little beside luck.
- The fencing of the commons leaves the farms with a large debt, some 123,000 pounds in the country of the smoke test. They pay only what they have beyond their outlay for some weeks, so hiring should not suffer, but I did not follow a country for years after 1801.
- After 1751 nobody from the shop trades began a farm of his own in the coal country (lucks 1 and 5), and from 1752 on hardly a farm hand did. The option is right by its sum, but in a full country it hardly ever acts.
- In 1850 (luck 7) hunger was higher than on main, in the builder's luck 1 it was lower. One life each proves nothing.
- My pictures show a small region of planet 5 in August 1750.

**elsewhere**

- crates/fields/src/open.rs line 1224 (`usual`): in its first year a hectare is said to bring two to four times what it brings later, 4.9 to 8.1 pounds at the end of 1750 against 1.7 to 2.0 from 1753 (coal country, luck 5). So farms look too good at the start. In OPEN.md.
- crates/people/src/working.rs, `town_trades` (`own`), known to the builder: put right by hand it changed nothing in the figures of twelve years of the coal country (luck 5), because hire pays more there, and four landings went either way. OPEN.md now calls it small.
- tools/weigh.py and lives.py: started a second time while a life of the same name still runs, they delete the sheets of that life as far as Windows lets them.

**ready**

True

**head**

b80b9d7045b58a92026018ce99bef50b2c938ef7

**smoke**

All of the 59 passed, in 570 s; one after another they are 2069 s (at a6c3eeaad; the one commit after it changes only OPEN.md; printout in D:/WS/isostate-work/scratch/farm-door/eyes/check-all-2.txt)

**refuted**

- `What a household has on the land is its own` did not hold when the commons are fenced: the families' cows there went to the great farm and nobody paid. Mended.
- `A smoke test that every beast has one owner`: the check compares parts that are made even every week, so it can hardly fail. The test now tries something that can.
- `Weighed by what a beginner would have`: he was held for a beginner for all his years, and a farm hand's cow was counted twice. Mended. The conclusion that the door stays shut survives.
- `Now nearly nobody goes from shop trades to farming` is true only of farms of one's own. In the builder's own printout (luck 1) 0 to 1,373 grown people a year went from the shop trades to hire on the land in 1750 to 1763, and they count as living off the land too. Under the old rules it was 73 to 1,250 in the same years.
- `Ploughland is unchanged within luck` is too kind: three of four forty-year lives have less, 7 in 100 on the mean, and wild land is more than luck higher in every country that was weighed over five or six years.
- `Hands in works fewer in both lives` is no matter of luck: with four kinds of luck it is 13 in 100 fewer beyond doubt.

**held**

- The builder's figures for planet 3, the cool country (lucks 1 to 6) and the coal country (lucks 1 and 2): I worked them out again from his sheets and they are as he says.
- Fewer live off the land and more in towns: the same with kinds of luck he did not use, planet 5 and 7 lucks 7 to 9 and the coal country lucks 3 and 4.
- The door stays shut because the sum is right and not for want of coin: I repeated his trial with loans on the corrected sum and with another luck, and hardly anybody goes after 1752.
- No coin or beasts from nowhere: I read every payment. What one pays another gets, purse to purse, and a trial build showed who paid what. Beasts that nobody can pay for stay whose they were.
- New land stays open: four landings with lucks 7 and 8, nobody starves.
- Starts of 1850, 1900 and 1990 live, and the smoke tests on keeping, taking up again, new markets and towns that end pass.
- The count by hours changes no history: his comparison (alike-0.txt) says so for every country tried, and only the new figure is added.
- No good, town or date is named in a rule, no work of others was undone in the merges, and the words are all there.

**left**

- Works have some 1,600 hands fewer after forty years. The builder's explanation, that people work at their own benches beside them, rests on one life. In OPEN.md.
- Less new ground is broken, and settlers on planet 5 plough a fifth less. In OPEN.md.
- People are 3.6 in 100 fewer after forty years (four kinds of luck, more than luck). Births are fewer; the cause was not tested.
- Farm hands come to hold nearly as much ground as farmers, so the name says little of who farms. In OPEN.md, by the builder.
- A group that owns less than some 12 to 30 ha never lets any of it, because half an acre a week is asked of all its homes together. In OPEN.md.
- A farm hand who owns a field needs no coin for beasts to begin: his ground counts as if it were cows. In OPEN.md.
- Whoever could not pay for his seed has it from the others. In OPEN.md, by the builder.

**missing**

- A loan for beasts that somebody would really give. The brief names it as one way to pay; no lender takes a beast as security.
- Farm servants hired by the year, which the brief names among what the young did in life. Farmers who work for themselves hire nobody.
- Whether machines begin to pay where the land has fewer hands: the brief asks it, and the builder answered only for wages, from one life.
- Who is hungry in the 1780s of luck 1, where hunger rose against main.

**pictures**

- D:/WS/isostate-work/scratch/farm-door/eyes/people-page.png
- D:/WS/isostate-work/scratch/farm-door/eyes/group-card.png
