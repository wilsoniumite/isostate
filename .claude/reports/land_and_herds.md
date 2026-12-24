# land and herds

## What the builder said

**branch**

worktree-wf_2084868e-41c-1

**worktree**

C:\Users\wilso\Documents\GitHub\isostate\.claude\worktrees\wf_2084868e-41c-1

**commits**

15

**blocks everybody**


**done**

- ON THE HAND-IN BRANCH. Why nobody kept a cow: there were seven causes, found by reading the farmer's own sum. Every calf was reared for three years (about 7.5 t of feed where 5 is right). Hay was charged at the town's price. Milk counted only if sold sweet, and it was sour before it reached town. Farmers sold their sheep for cows that were nowhere to be had, and never bid for breeding stock. Herds were counted by summer grass and starved in winter. The price of a thing nobody brings to market stayed at its first guess. First-day prices went by food value, so animal foods stood at about a fifth of their real worth; only the first-day branch mends that last one. Region C on main as it was at my start: 10 dairy cows in the first weeks, 1,290 after three years. Hand-in branch: 378 to 2,173 in C and 655 to 2,462 in B over three years. The people die out in both cases, so do not read these as cows a head.
- Calves and breeding: the facts say how many young are brought up and what the others give (milk-fed meat, hides). Farmers decide their share week by week and send for beasts to breed from. A heifer is now valued by her milk and meat, not by what the last heifer fetched. Before that, on the trial branch in region B, the price of cattle ran up to between 38,000 and 310,000 for several readings in a row; afterwards it stayed between 10 and 122 there.
- Winter: hay, straw and grass under snow decide how many beasts a barn carries. The plough teams eat from the same barn. Meadow is worth more to a farmer who is short of hay. Beasts that cannot be fed go to the butcher before winter.
- Butter and cheese made at the farm (fields/src/dairy.rs). The rule names no good: it holds for whatever a living beast gives that spoils in days and is most of a kitchen recipe.
- Herds walk to distant grass by the season, and droves take days on the road and lose weight. Open range beyond the fences is grazed without breaking the sod.
- Woods have a keeper: farmers, an estate or the state (fields/src/forest.rs). Each fells at the age that pays him by his own patience. A state forester keeps woods until their growth matches what the town fells, and the farms pay the state's purse for the stems. State forests were seen only in runs where I taught forestry by an edit, not by a country reaching the idea itself.
- Farmland is sold for coin by farmers short before harvest and by landlords who overspent, and bought by groups with coin to spare. Nobody sells below what keeping the field is worth to him; before that change I saw the price fall to 4.7 years of rent. Region A: 33 sales in three years.
- A bank that is not repaid takes farmland for its loss, as one piece for all it had lent. NOT SEEN IN AN ORDINARY RUN: it happened only when I changed sell.rs by hand so that every farm loan was against land (28 takings on one day, on the trial branch; the change was put back). That was before takings were joined into one piece, and the joined form has not been seen happening.
- A landlord strikes out rent arrears older than half a year. The farms of one town owed over a million in old rents that nobody could ever pay.
- Milk, wool and meat are bettered apart (herd.gives and herd.meat). The split of the old single factor into 1.25 for meat, 1.25 for cows' milk and 1.1 for wool is my judgement, marked as chosen.
- Hours at sea follow the sources read in comparison/reading/herds.md: about 300 a tonne from boats and 400 from the shore. The steam trawler's hours are my judgement and are marked so.
- Picture and card: a herd stands together in one field and moves to another next month; before, single beasts were scattered one to a field. A tract's card shows winter feed, the best paid beast, who keeps the wood, when it is felled, and what a field sells for. The cut-off second column is gone. Treaties 68 to 71 are written, and OPEN.md says what is weak.

**not done**

- Hunters and herders beyond the frontier are not on this branch. They need the families' own ground, which was not in main at midnight (nor were the first-day plan's commits). They are built on branch land-herds-trial, where in three years herders took up open grass 16 times in region A, 8 in B and 39 in C. I counted those with temporary print lines in a build of that branch, since removed. Hunters there bring meat and hides only.
- Families selling their own field to a neighbour or to the town, and calves, butter and hunting as the families' own, are also only on land-herds-trial.
- Furs are not a good in the facts, so nobody sells furs. Cabins in the wild are not a thing of their own.
- No family borrows to buy land; only the farms of a town borrow against ground.
- Enclosure and commons: I changed little here. A cottager's cow on the common is on the trial branch, through the other builder's rule.
- Drains and soils (page 8): I only saw that drains get dug (17.6 ha in one town after three years, on the trial branch) and did not go through the rules.
- No run longer than three years was made on the hand-in branch.

**measured**

- Smoke tests at the last commit, e14b41b, with main da12e95 merged: all 14 passed in 69 s.
- People on the hand-in branch still die out: region A 147.2k at the end of 1750 to 35.1k at the end of 1752, B 244k (June 1750) to 36k, C 187k to 27k. Main at my start did the same in C (about 240k to 18k). My work does not mend this.
- land-herds-trial (this work plus the first-day plan as of about 23:45 and an earlier state of own ground), end of 1750 to end of 1752: A 175.0k to 171.8k, B 245.2k to 236.4k, C 187.9k to 181.3k. Dairy cows in three years: B 581 to 2,253, C 300 to 1,111; A 871 to 5,473 in the build before. Its smoke tests: all 13 passed.
- BUT over 40 years the trial's region C falls steadily, from 187.7k (1750) to 80.3k (1789). That was one run of an earlier build (t5), without the later mends. So three calm years are not a sound country.
- Farms of region A that could not pay: 2 in an earlier trial run, 0 in the last. The runs differ in length and in several other changes, so this does not show that striking out arrears was the cause.
- Speed: a region of 5 towns took 28.8 s a year on the hand-in branch and 11 to 17 on the trial, against the bar of 6, with several builds running on the machine at the time. The fields crate alone took 2.4 to 2.9 ms a day against 2.57 before, at an early commit; I did not measure it again at the end.
- All of this is planet 7, quick, with three regions and mostly one run each.

**still wrong**

- Farmland is far too cheap: fields went for about 10 years of rent where England paid 20 to 30, and some sales in the first months were for pennies a hectare (40 ha for 4.27 pounds).
- In region A 22 to 28 in 100 of the cattle and sheep went to the butcher before winter around single towns in 1750 and 1751.
- Hay falls to almost nothing in price in region B on the trial branch, while meadow shrinks year by year in B and C on both branches. I did not find out why.
- On the card of a tract the older Rent sum still runs over the edge ("a hectar"). A horse shows as the best paid beast at 69.54 pounds a year, which looks too much.
- The run's printed news names a buyer as Group(GroupId(471)). I did not check whether the game's own page does better.
- Few animals are to be seen in the landscape: a drawn beast stands for 5 cattle or 11 sheep.
- Which woods belong to an estate is luck by the share of let land, and an estate's 4 in 100 is a guess.

**other crates**

- facts and matter: Herd has calf and reared, and methods mouths and leaves; living/herds.toml, goods/food.toml (fishing) and ideas/fields.toml (breeding) changed. cost/acres.rs, planet's card and views/making.rs follow.
- board: calls GroundForSale, GroundSold and GroundTaken; happenings WoodKept, LandSold and LandTaken, with their words in record and screens.
- people/stakes.rs, lib.rs and given.rs: groups buy land (GROUND_ASKS 0.45, my guess).
- banks/fail.rs: a lender on farmland takes the land.
- scene/wild.rs: where herds stand.
- Only on land-herds-trial: fields/open.rs, held.rs, people/usual.rs and OWNGROUND.md, which the other two builders own.

**pictures**

- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\land-herds\pics5\flock.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\land-herds\pics6\card1.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\land-herds\pics6\card2.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\land-herds\pics5\herdwide.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\land-herds\pics3\woodcard.png

**for the manager**

- The branch has 15 commits of its own besides merges and can be merged now. By itself it does not stop the dying-out. In my runs the people held for three years only with the first-day plan and own ground in as well.
- Please keep branch land-herds-trial (96deda5) until both other branches are in main. It holds the hunters, herders and families' sales. It has an older state of own ground: I tried its newer state at about 23:58, got conflicts in 9 files (TREATIES.md, fields choose/held/open, people given/learning/opening, record folk, screens towns) and stopped. It also lacks main's newest commits, and its treaties 64 to 67 now clash with main's numbers.
- For the first-day builder: my herds need two small things in fields/src/open.rs, both in commit b4e83ad on the trial branch. The calves have to be counted in what the land gives, and the first herds must be no larger than the hay carries. When I looked in the evening his branch still had a debug print in open.rs.
- For the own-ground builder: what I need of his is Held, Farm::own and Call::Claim. On the trial I added sells_here, made row public, and called range::take_up from claim.
- The fall from 188k to 80k over 40 years on the trial deserves a look before anybody calls the country stable.
- flock.png, herdwide.png and woodcard.png were made with a trial build; card1.png and card2.png with this branch.
- The harvest brief's items on calves and on fishing hours are done here.
- Housekeeping: I kept one backup file in /tmp outside my scratch folder for a while and deleted it, and I ran a delete on saves/trials/planets inside my own copy. The other builds and iso-run programs running on the machine are not mine and I left them alone. My scratch folder is still on drive C, since the note about drive D reached main only at the end.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

dc764a93a3a934b40cebf0cd0a6006156600f671 (branch worktree-wf_2084868e-41c-1). Main 7c44442 is merged in, everything is committed, and main had no newer commits when I handed in.

**smoke**

passed   64.5 s  a game saved, closed and opened goes on the same: left on 1750-02-10, the same on 1750-03-17
passed    2.0 s  every sound can be made, and all of them together play to nobody: 56 sounds, 20 beds at once, -6.8 dB
passed   66.2 s  one thread and eight live the same history: d707f55e19110671 on 1750-03-01
All of the 16 passed, in 107 s

**refuted**

- COWS. The report sets its 378 to 2,173 dairy cows in region C against main as it was at its start (10 to 1,290). Beside main da12e95, which it had already merged, there is no gain there: main ends with 2,197. In region B the gain is real, 2,462 cows against 378. What the branch really changed is that sheep and beef no longer melt away: in B 209,000 sheep against 4,300 on main after three years.
- 'Nobody sells below what keeping the field is worth to him.' False. In the handed-in build 3,090 ha round Elmcote went for 16 pounds 17p on 1 November 1751. The price followed what the farms had really left of late, and farms sell before the harvest, when next to nothing has come in. The tract's card named a different price for the same land. Mended.
- 'Farmland is sold for coin.' It was, but some of it was sold twice. When two people bought from one seller on the same day, the second entry gave the first buyer's land back to the seller. Round Elmcote a lease was written more than once on 18 days in two years, and on 1 January 1752 the seller kept 497 ha that had been paid for. Mended.
- '22 to 28 in 100 of the cattle and sheep went to the butcher before winter.' That news came in July and August, as soon as the share passed 20 in 100, and it named what the hay would not carry, not what was killed. Round Hareholt about 30 in 100 were to go in August 1750, and by November the hay was enough for all. Mended.
- The page on winters says beasts are killed when growth stops. The code began when the hay was in. Mended.
- The counts of single kinds of beast came from the board, which named every herd that had walked away after the commonest beast of the town and took pigs out of their sty. In December 1750 it showed 3,516 of 4,252 dairy cows and 35,539 of 41,467 pigs. Mended.
- 'The steam trawler's hours are my judgement and are marked so.' They are marked read_before, and rightly: 115 + 5 hours a tonne is what comparison/reading/herds.md says to take.
- Of the pictures, woodcard.png does not show who keeps the wood or when it is felled. card2.png does.
- 'A year took 28.8 s against the bar of 6' says nothing about this branch. Side by side, main's year took about as long, and the fields part is about as fast (see held).

**held**

- No cow at the start: the report's older main shows 9.9 dairy cows in the first weeks and 1,290 after three years, in its own log. I read each of the causes in the code except the last (prices by food value), which the report itself says is mended only on the first-day branch.
- The price of a heifer ran to 310,000 pounds and stays between 10 and 122 after the mend: both are in the builder's logs of region B.
- 33 sales of land in region A in three years: exactly the same in my run.
- The people's numbers for A, B and C at the handed-in commit: exactly the same in my runs. Main da12e95 died out just as fast.
- 28 takings on one day when every farm loan was forced against land: in the log. Later failures in those same runs took no land at all; I think because the price stood at nought just when farms fail.
- A bank takes land for a debt and sells it: now seen in ordinary runs. Region B, 7 July 1750: 2,253 ha round Highwath for 227,040 pounds in one piece, sold on in parts from September.
- State forests appear only where forestry is taught by an edit: none in two ordinary runs of ten years, 12 notices when taught. The state is paid for its stems once timber has a price.
- It comes out the same twice: one thread against eight for 200 days before the first day was merged, put away and taken up again for 120 days on the joined program, and both again in the smoke tests.
- Speed of fields on one thread, 200 days, final code against main ac3be77: 2.80 ms a day against 2.51 for acting, 0.50 against 0.48 at night. Before main was merged: 2.61 against 2.50.
- Milk, wool and meat are bettered apart; the split is marked chosen.
- No rule names a town or a date. Dairy names firewood as its fuel, as the crate already did elsewhere.
- In the game a buyer has a proper name. On Elmcote's card: 'Teacher, Elmcote, born from 1690 bought 239 ha of farmland round Elmcote for £752 from farmers'. Only the printed run says GroupId.

**mended**

- A lease is written once a day with everything that was sold, let afresh, let down or taken (owners::Notary). Afterwards none was written twice, in 795 leases over two years. The sale by hungry families, already in main, goes through the same place now.
- Land is priced by what it has left its owner over three years, in one way for sale, card and lender. The card now shows 'Has left its owner' beside the rent.
- Beasts are killed for want of hay when the grass is about to stop growing, and the town is told once it is clear how many.
- Herds that have walked are counted as the kind they are.
- A sum with one column on a card has room for its unit: 'a hectare' is no longer cut off.
- Main merged several times: own ground, first day, losses, laid ways and the rest. Treaties of this branch are now 87 to 90, and years are kept in form 11.
- Brought over from land-herds-trial, since own ground is in main now: families' calves, butter and hunting; a family two quarters behind sells a field to a neighbour, who then works it, or to somebody in town; herders on open grass (9, 15 and 27 times in three years in A, B and C, counted before the first day was merged). Also what the herds need of the plan of the first day: calves counted, first herds no larger than the hay carries. As far as I see from its list of commits, the trial branch holds nothing more of this work.
- What it comes to, joined with the first day, after three years beside main ac3be77. Region A: 8,341 dairy cows against 344, 7,206 oxen against 2,532. Region C is mixed: 1,305 cows against 1,642, 34,500 goats against 2,700, 3,270 beef cattle against 8,582. People of A after ten years: 160,200 against 148,300.
- One rule for how a herd thrives and one for how crowded a common is; a dead reference in the winter page; OWNGROUND, OPEN and the treaties say what the code does.

**left**

- FAR TOO FEW BEASTS FOR THE GRASS. Region A at the end of 1752 has 143,000 ha of pasture and common for some 8,300 cows, 5,000 beef cattle, 14,300 horses and oxen and 25,000 sheep. Hay costs next to nothing, and one tract made 482 t of winter feed where 48 t was wanted. The plan of the first day seems to set the herds by what is wanted, and breeding is slow after that. This is the first thing to look at.
- Milk falls to 2 or 3 pence a tonne in some towns and a cow then costs more in work than she brings (region C, Raventhorpe, 1752, before the first day was merged). I did not find the cause.
- People still fall slowly: A from 175,100 to 160,200 and B from 245,500 to 212,700 in ten years. Main does it too, in A faster.
- The farms fail in the first summer (13 times in A and 9 in B in three years; main 8 and 13). Lenders then hold thousands of hectares, and few people have coin to buy them.
- A bank that has taken land still counts the whole debt as lost until it sells, so its savers bear a loss that is partly covered.
- A landlord who lets off rent in a bad year gets it back only when the lease is over, up to nine years or so later (this was in main). One landlord held 13,800 ha at no rent at all and sold for that reason.
- Horses are dear: up to 200 to 290 pounds each before the first day was merged, about 23 in region A since.
- Boats hardly go out: in the old state less than half a tonne of fish a month was sold in a whole region. I did not look again after the merges.
- A family's butter needs no salt. It loses 15 in 100 instead, by a bare number in the code. A few others stand outside the givens too: SALT_DAYS, HAY_PRESSES, SPARES.
- The price of a herder's first heifers goes to the great farm's purse even where a family owned them.
- On the rare day when the land market meets in the same week as the monthly round, a lease about to run out can still be written twice.
- Nobody is told when a herder goes out. Sales of land never reach the paper, only the card of the town.
- A year of region A takes 10 to 17 s against the bar of 6. Most of that lies in building and towns, not here.

**missing**

- Furs: there is no such good. Honey is sold from hives, not from the wild. Cabins in the wild are not a thing of their own.
- A family that borrows to buy land. Only the farms of a town borrow against ground, as one purse.
- An heir who divides or keeps the land: it goes to the next generation by parts, and nobody decides.
- A wood that belongs to a named estate which earns from it. Who keeps a wood is luck by the share of let land, and an estate gets nothing for its stems.
- Enclosure: nothing was added beyond the law of commons and the families' awards that were there.
- Drains and soils of page 8: nobody has gone through the rules.
- Nobody has seen the plough reach a herder's range and drive him farther out.
- A long run of the joined program: ten years is the longest.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/land-herds-eyes/pics/z/card.png: the card of a tract in July 1751, joined program: herds, winter feed, best paid beast, families' part, rent within its edge
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/land-herds-eyes/pics/card.png: rent, what the land has left its owner, what it sells for (before own ground was merged)
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/land-herds-eyes/pics/card2.png: who keeps the wood and when it is felled
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/land-herds-eyes/pics/towncard.png: sales of land as a player reads them
- The report's five pictures, all looked at: flock.png shows seven or so sheep together in one field and herdwide.png six or so cattle, as said; card1.png and card2.png show the card as said, with the cut-off rent; woodcard.png does not show the wood's keeper
