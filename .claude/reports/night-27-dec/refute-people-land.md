# refute: people+land

## coin-not-food: fact holds with corrections, cause likely, severity 5
FOOD. The account of early 1844 holds for corn by itself: 691 thousand million kcal of corn lay in the country at the end of January 1844 and 61 were eaten in that month. Say so, because almost half of the 'nine months of food' (709 of 1,590) is palm oil, which may fill only a quarter of a meal.

SECOND WAY (skeptic_people_13.py): 3,221 town-years from 1800 to 1853. What a landless head's income buys in corn goes with the share of hungry at a rank correlation of -0.64; corn in store goes with it at -0.37 and corn made at -0.16. In a joint fit, stores add nothing once buying power is in (0.378 of the spread explained against 0.375). The poorest fifth of town-years by buying power has 7.3 in 100 hungry, the richest fifth 0.6.

CORRECTIONS. (a) It is income against price, and both weigh the same (-0.73 and 0.72 in the joint fit), so dear corn is half of it. (b) 1799 is no step. Income a landless head in million kcal of corn was 3.0 in 1785, 2.3 in 1788, 4.4 in 1790 (two rich harvests), 2.1 in 1792, 1.7 in 1799 and 2.2 in 1800. From 1791 to 1799 income fell by 22 in 100 and corn rose by 69, so two thirds of that fall is price. (c) It does not hold for new markets, where food itself is short (see new-markets-starve).

CAUSE. The rule in people/using.rs is as they say. Where the coin of the landless went, which they left open, is answered in part under 'missed'.

## nobody-marries-later: fact holds with corrections, cause likely, severity 4
The marriage age holds: 25.4 years in 1750, 22.0 in 1775, 22.8 in 1853, and nine tenths of all town-years lie between 21.6 and 23.6. Across towns it goes with people a km2 at -0.01. Within one town over time it goes with density at 0.36 and with income at -0.31, so there is a faint brake, worth a few months of age.

The title's second half is refuted by their own figures and by my recount (skeptic_people_20.py). Per 1,000 people from the 1790s to 1850-53, births fell by 5.0, deaths of want rose by 3.3 and net sailing rose by 2.3, while other deaths fell. Planned families are therefore the largest brake, before hunger and ships.

I read couples.rs:38: with 1.3 bare livings as the yardstick the curve is flat for homes well above it. By my own sum a third less living lowers readiness only from about 1.7 to 1.5. That fits, but nobody has lived a century with the other rule, so the cause is likely and not proven.

## new-markets-starve: fact holds, cause doubtful, severity 4
I held each new market against the towns it was cut from (skeptic_people_08.py, 99 markets founded 1800 to 1850). In their second and third years 14.0 and 16.2 of 1,000 people died of want. In the mother towns it was 5.6 in the same years and 4.1 to 5.6 in the three years before. That is 68,000 deaths beyond the mothers' rate, near their 75,000. From the fifth year on the new ones do better than the mothers. It is not every market: 63 of 99 did worse than the mother, and 41 lost over 10 in 1,000.

Both suspected causes look secondary. (1) Merchants bringing no bread: the 41 that starved got 0.054 and 0.063 million kcal of corn a head by cart in years one and two, the 58 that did not got 0.063 and 0.074. That is hardly a difference. (2) What does tell them apart is food of their own: 0.33 ha of standing crops a head at founding against 0.41, and 0.31 million kcal of corn made a head in the next year against 0.39. Corn cost 58 pounds a million kcal against 42 already in the founding year. Over all 99 markets deaths go with crops a head at founding at -0.48 and with food made in the first full year at -0.67; the last is partly an effect, since the hungry work less.

The failing great farm may still be the way it happens (fields/ground.rs, pass_on, gives only a share of the purse). I also tried 'too many craftsmen come along': their share is high (24 in 100 against 17 in the mothers) but does not go with deaths (-0.21).

## movers-go-wrong: fact holds with corrections, cause doubtful, severity 3
Arrivals at Edraspring are right: 12,048 in 1793, 21,024 in 1804 and 30,400 in 1805, 60 to 80 in 100 of all moves in the region in most of those years. I checked what they are: nearly all moved by choice (11 came by road in 1805, 99 came home), from every town.

Two corrections. (a) At first they did go where one lived better by the game's own figures: real wage 1.13 against a median of 0.82 in 1793 and 0.85 against 0.78 in 1801; good_life was above the median until 1802. The wrong direction holds from about 1802 to 1812, not for twenty years. (b) The general sentence is too strong. Leaving Edraspring out, the poorest fifth of towns by what income buys lost 6.3 of 1,000 people a year by moving, the next ones 6.0, 4.8 and 3.7, and the richest gained 1.1. The direction is right and weak; one magnet town spoils it.

The better name for the fault is that one town takes nearly all movers for years. The free-land suspect in moving.rs:74 stays open: in 1843 a town's `land` figure goes with later arrivals at -0.03, in 1854 at -0.18. Edraspring's crops a head fell from 0.38 to 0.19 ha while people still came.

## law-feeds-nobody: fact holds, cause proven, severity 3
begun.json has law 4 set to answer 3 on day 433. fed_by_parish is 1,349 in 1750, 376 in 1751 and nought from 1752. I recounted the two runs of 1844 from their output: hungry on the mean of five month ends 46,800 without relief and 46,100 with it; under 0.7 of the least 6,750 and 4,350, so a third fewer on the mean and more than half fewer in April and May. It is one luck, and the hungry of a single month differ by up to 8,600 between the two, so only the figure for the worst hunger is safe. Her own edit decides this one.

## too-old-for-land: fact holds, cause likely, severity 2
learning.rs:507 and :510 say what they say, and the hungry who do not farm add up to 36,725 on 31 December 1843 by my count too. That the rule shuts them out is certain. That it matters is not shown: the trial with the age set to 70 gives 44,000 hungry against 46,800 on the mean of five months, and that is less than two runs differ by in one month; 313 more alive of 2.6 million is noise. The same number (TOO_OLD) also steers learning a trade, so the trial changed more than the land. Four lucks over eighteen months, as they say, before anybody calls it a cause of hunger.

## december-for-a-year: fact holds, cause proven, severity 1
I compared the first tables with the mended ones. Hungry 1853: 114,374 and 78,071. Price level 8,752 and 7,436. Banks' losses 5.0 and 6.2 million pounds. Loan rate none and 0.093. Used capacity 0.074 and 0.070. The year 1845 is the same in both. It is already mended in laid2/figures, which hl.py reads now, so what is left is to correct every sentence written from the first tables, the first look included.

## counted-by-whole-groups: fact holds, cause proven, severity 2
On 31 December 1843 half of all people live in 144 of 5,355 groups that have anybody in them. Two groups of farmers (19,706 and 9,877 people) are 29,583 of 66,308 hungry, 45 in 100. using.rs has one figure of food for a group and one threshold. It also makes every single-month comparison of two runs unsafe.

## larder-is-nonsense: fact holds, cause likely, severity 2
The regional figure reads 5,699 weeks in 1750, 89,750 in 1790 and 240,405 in 1848 in the mended tables too. stores.rs divides by `least` held up to 0.000000001, which can do this. I did not follow a single group.

## follows-the-harvest: fact holds, cause likely, severity 4
Recounted by heads: the share of hungry goes with last year's harvest at -0.68 and with this year's at -0.31 (1790 to 1853). With a nine-year mean taken out it is -0.70 and -0.24. With the years shifted against each other the strongest of 58 trials was -0.43, so it is no chance. A good check for later versions, best used with the drift taken out.

## lives-look-true: fact holds, cause likely, severity 3
By decades from the 1760s: births 37 to 43 of 1,000, all deaths 24 to 27, deaths apart from want and fever falling from 22.3 to 18.5, growth 0.9 to 1.9 in 100 a year. Marriage is the exception they name themselves. True as a thing that works, with the note that want alone makes a quarter of all deaths after 1840.

## not-closed: fact holds, cause likely, severity 2
Summed again: 303,835 left and 80,290 came. The rule in moving.rs can do it. How much coin they took along I did not count either.

## planned-early: fact holds with corrections, cause likely, severity 2
0.375 in 1853, 0.04 in 1800, 0.15 in 1830; children to a woman 6.3 in the 1790s and 5.15 in 1850-53. 'This alone explains the fall in births' is a little too strong, since the share of women living with a man also fell from 0.80 to 0.77. Her teaching by hand in 1758 and 1771 began it, so the date is hers, while the speed of spreading is the rule's.

## oil-beside-the-hungry: fact holds, cause none given, severity 2
219,300 of 1,257,000 ha of crops are oil palms in June 1854, and the stall prices of March 1844 are as quoted. For the size of it: palm oil used is 935 kcal a head and day in 1853 by the mended tables, as much as all bread corn (949).

## clearing_gate: fact holds with corrections, cause likely, severity 3
The gate is there (choose.rs:925 and 944), 58 of 76 towns stand under it on the last day by the rule's own measure, and in the trial 67,000 ha more were turned in a month.

The title is wrong: families with idle hands may break new ground and do. people/own.rs:139 sends a claim and fields/held.rs:914 to 951 and :1029 turn wild into plough and pasture without asking the gate; only the yearly reckoning of the farmer is shut. In the 37 towns blocked both in 1843 and 1854, 139,000 ha of wild were lost and 65,000 gained from 1844 to 1853; in the tracts where wild fell, 37,600 ha more were fields, 54,000 grass and 17,300 wood (skeptic_people_19.py). Families in blocked towns still have 22.9 million hours to do on what they claimed.

Of the 67,000 ha of the trial 42,000 are pasture and only 20,000 plough or orchard, 1.6 in 100 of the crops, with the clearing given away for nothing. Fields grew as fast in blocked towns as in open ones and as many starved. So it is a real fault with little shown harm, and not a 5. That it is the cause of the wild near markets is likely; that it holds food back is not shown.

## old_pounds: fact holds, cause proven, severity 4
The code is as they say: with `years` set the price of the day weighs about a sixth and the ten-year mean the rest (choose.rs, judging/ahead.rs from_then_on), while work is counted at today's wage. The trial is strong: from the same evening before 1755 there are 381,500 and 478,100 ha of crops in 1755 and 367,600 and 512,400 in 1756, and the run without the change follows her game within about 1 in 100. Proven in direction. The size is an upper figure, since SPELL also steers barns and merchants.

It bites while prices run away, about 1756 to 1780. Prices stop rising steeply after 1790 and later fall, and then the same rule errs the other way: farmers reckon with too high a price. It saved nobody in the trial (1,024 and 1,162 dead of want in 1756), so 4 and not 5.

## first_day_twice_the_corn: fact holds with corrections, cause likely, severity 4
I added up the twelve months of 1750: 703 thousand million kcal of corn reaped, 174 eaten, and 421 used in every way together (eaten, sown, fed, worked up, rotted). That is 1.7 times what is used, not nearly twice; stocks rise from 261 to 536.

Her laws do not explain it. The run without them has 686,000 ha of crops in 1750, 469,000 in 1751 and 413,000 in 1752, hers 704,000, 549,000 and 454,000 (yearly means). Main falls as well: 702,000, 491,000 and 454,000. That the rule sows_the_rest does it here was read and not tried. OPEN.md (about line 168) has the trial for another country: 235 without it and 458 with it in the first harvest. So likely, and close to proven.

## ground_let_twice: fact holds with corrections, cause likely, severity 3
Counted again with a script of my own: 7.15 million ha let, 3.29 farmed, 2.90 that should be let; 974,763 running leases, 36 in 100 of all running promises.

What it does NOT do is double the rent. All rent due from farms is 29.7 million pounds a year, and 2.90 million ha at the median rent of about 10 pounds would owe 28 million, because each lease is marked down to what the ground leaves. 'Missed 25 payments on the mean' is a few very old ones: the median is 7 and a third never missed.

The second of their two rules is well supported: in the quarter of towns whose farm has most coin a hectare the ground is let 1.01 times, in the poorest quarter 3.3 times (skeptic_people_07.py), as it must be if only a farm with coin measures its leases again (owners.rs:196). Their suspicion that the leases empty the purses is doubtful: rent due goes with coin at -0.05. It is more likely the other way round, the empty purse leaves the leases unmeasured. So it is a matter of speed and tidy books more than of hunger. Taking the mend from the waiting branch is right.

## plough_back_to_spade: fact holds with corrections, cause doubtful, severity 3
Horses in stores and prices are right (38,087 in 1750, 369 in 1800, 225 in 1853; 9 pounds and 71,000 pounds as mean of 1853). Teams do 2.3 and 2.4 in 100 of the ploughing in 1843 and 1854.

Left out: oxen in stores ROSE from 374 in 1750 to 12,561 in 1760 and 25,115 in 1780, and were 13,000 in 1853. So part of the early fall of horses is a change to oxen, and the puzzle is why an ox at 47 pounds does not plough.

The feeding rule is real (held.rs fills the bin only with tail corn beyond the family's own bread; grow.rs loses beasts fed under 0.85), but the figures for it are of 1854. Nobody showed it at work from 1756 to 1780, when 9 of 10 horses went, and it does not explain the oxen. The harm is not visible either: 0.18 to 0.20 hands a hectare in every decade with and without teams. That may only mean that the figure counts heads and not hours.

## full_land_no_better_hectare: fact holds with corrections, cause none given, severity 4
Crops a head 0.40 ha in 1760, 0.39 in 1800, 0.44 in 1853 and 0.18 to 0.20 hands a hectare throughout: right. The oil figure is from the December tables; the mean of 1853 is 935 kcal a head and day used and not 1,003.

That towns with least land go hungry holds over the whole time and less steeply: 1800 to 1853, under 0.34 ha a head 4.4 in 100 hungry and 7.1 of 1,000 dying of want a year, over 0.49 ha 1.4 and 3.5. Land a head explains 9 in 100 of the spread of hunger between town-years, what the landless' income buys 37 in 100. So land is one cause of a low income and dear corn, and not the whole of hunger.

## fields_without_seed: fact holds, cause likely, severity 3
Their count of the last harvest of each field comes out the same when run again (76,800 of 755,900 ha; rice 75 in 100 bare, rye 38). A second sign from elsewhere: a tonne of rice cost 238 pounds in 1853 where wheat cost 78 and millet 60, so rice really is scarce beside bare rice fields. That is two crops for the most part; without rice, rye and cassava 5 in 100 are bare. I did not read seed.rs myself and followed no single field.

## orchards_without_trees: fact holds, cause likely, severity 3
The figures agree by another way. In 1750 `fields` adds up to 938,000 ha over all tracts while `field_land` (what stands) is 704,000, and the evening before has trees on 41,700 of 314,000 ha of orchard. It misleads whoever reads the first decade, our first look included. Whether it costs food after 1751 is not shown.

## wild_is_mostly_mountain: fact holds, cause proven, severity 3
Done again without round limits, by where fields really stand (skeptic_people_18.py). Wild ground within the range of warmth, rain, slope and soil that holds nine tenths of the fields on each count is 551,000 ha or 6 in 100 of the dry land; within the range that holds 96 in 100 it is 989,000 or 11. Near a market 150,000 to 270,000 ha. Their 939,000 and 226,000 fit. What keeps the near part wild is only in part the gate, see there.

## rent_mean_misleads: fact holds, cause likely, severity 2
1850: mean 330 pounds a hectare over farmed ground by my weights, one tract alone 72 in 100 of it, median 10.9; 1853 mean 55, median 10.9. (Theirs: 224 and 9.8, weighed by all area.) Show the median.

## rings_and_soil_work: fact holds, cause likely, severity 3
From the record and not the last state. 1853: median rent 19.1 pounds a hectare within 2 km of the market, 16.3, 14.9, 12.7, 9.3 and 6.8 beyond 40 km. Fields are 57 in 100 of the farmed land within 2 km and 30 beyond 40 km. The order is the same in 1800 and 1850. It deserves to be kept.

## MISSED BY BOTH (severity 5): Closed merchant houses hold 9.0 million pounds, more than all families together, because of the order in which they pay their debts.
June 1854: 39,076 houses that have ended still have open purses with 8.98 of about 41 million pounds; all families have 5.8. On 31 December 1843 it was 4.11 million in 30,653 houses. By the books they could pay 8.95 million of the 10.33 million that they owe on trust at once, and do not. House 584 ended on day 5517 (1765) and has had 62,763 pounds lying in one purse ever since, beside 68,700 owed to 69 merchants. CAUSE, followed in single cases: `clear` (trade/src/purses.rs:324) first moves the coin of all desks into the home purse, then ends each debt; but the books pay a debt out of the purse in which it was made (books/src/act.rs:582 `end`, deal.from_purse), and that one has just been emptied. Of the 10.33 million owed, 10.32 stand against another purse than the full one, and 98 in 100 of those purses hold under a penny. As long as there is coin and debt the house may not close, so it asks again every month for ever. `clear` is word for word the same in main 0.17.1. Another side of this review (money) has scripts on it too. It answers a good part of what coin-not-food left open.

## MISSED BY BOTH (severity 5): Families' share of all coin falls from 60 in 100 in 1760 to 14 in 1853, and merchants' rises from 4 to 44: that is where the coin of the landless went.
Figures living_coin, coin_merchants, coin_works beside money_base (skeptic_people_22.py). Families 21.4 of 35.7 million pounds in 1760, 13.2 in 1780, 10.0 in 1800, 11.7 in 1820, 9.8 in 1840, 5.8 of 40.7 in 1853. Merchants 1.3, 3.8, 3.5, 8.0, 12.9 and 18.0 million. A head living by a trade had 23.6 pounds in 1760 and 1.6 in 1853. Coin that nobody has touched for a year is a third of all coin in 1853 (13.6 million). It is a steady drain over ninety years with no step at 1799. About half of what merchants hold at the end is in closed houses. That refilling families' purses would end the hunger is likely and not tried.

## MISSED BY BOTH (severity 4): New markets are founded with too little cropped land for the people who are cut off with them.
99 markets founded 1800 to 1850 (skeptic_people_12.py). The half founded with under 0.36 ha of standing crops a head lost 12 to 20 of 1,000 people a year to want in the first three years on the mean, the quarter with over 0.41 ha lost 3.4. The 41 that starved made 0.31 million kcal of corn a head in the first full year against 0.39 in the others, and got nearly as much by cart. Their mother towns were short of land and hungrier too, so part of it is where markets are founded. In Leofwater 15,600 of the 33,000 who came along lived by a trade, in the region 19 in 100; over all new markets that share does not go with deaths. Which rule in people/along.rs or towns/founders makes the cut I did not follow.

## MISSED BY BOTH (severity 4): For years on end one single town takes more than half of all people who move in the whole region.
skeptic_people_15.py: in 31 of 103 years one town had over 30 in 100 of all arrivals, in 17 over half; Edraspring 80 in 100 in 1805, before it Windheath 33 to 36 in 1759 to 1765 and Elmley 42 in 1783. The heading of people/moving.rs names three things that should keep a whole region from running to one town (few look round on a day, places count who came yesterday, rents rise). In this game they did not. Apart from the magnet, moving goes the right way: the richest fifth of towns gain and the poorest lose. Suspects not followed: kin and news both draw more to where many went before, and nothing in the sum falls as the ground there fills up.

## MISSED BY BOTH (severity 2): The woods grow from 50,000 to 750,000 hectares while the country goes hungry, more than all ground newly put under crops since 1772.
Sum over all tracts of the record (skeptic_people_04.py): woods 50,000 ha in 1750, 355,000 in 1798, 750,000 in 1853; fields 353,000 ha in 1774 and 1,250,000 in 1853; grass 1,521,000 and 1,858,000. In the 37 blocked towns 17,000 of the 110,000 ha of wild that went from 1844 to 1853 became wood. The land side names 456,000 ha of state forest as an oddity. How much of it is good for corn I did not count.

## MISSED BY BOTH (severity 2): Many sentences of this review still stand on the December tables, and some figures of a single month are decided by two or three groups.
The land side's 114,000 hungry in 1853 and 1,003 kcal of oil a head are December; the year has 78,100 and 935. Two runs from one evening differ by up to 8,600 hungry in one month. Whoever compares two runs should use means of many months, deaths of want or people alive, and more than one luck.

## Connections
- Hunger has two kinds in this game, and the two sides each describe one. In standing towns it is a small income against dear corn (people: coin-not-food; -0.64 over 3,221 town-years, stores add nothing). In new markets it is too little food grown for the heads that came along (land: little land a head). New markets have about a fifth of all deaths of want from 1800 on, so neither side's sentence covers all of it.
- Land a head works on hunger through price and income, not beside them. In a joint fit land, income and price each keep a weight (-0.38, -0.73, 0.72), and income and price weigh twice as much. 'The country is full' is thus a cause farther back, and 'no coin' the last step.
- The great farm's empty purse stands behind three findings at once. It hires few hands, so its clearing list outlasts 40 days and the gate shuts (clearing_gate; the quarter of towns with most farm coin has 9 of the 147 million hours, the other three quarters 43 to 49 each). It never measures its leases again (ground_let_twice; let 3.3 times against 1.01). And a new market begins with a share of nearly nothing (new-markets-starve). The leases are effect and hardly cause: rent due does not go with coin (-0.05).
- Both sides contradict themselves on size. Land calls the clearing gate a 5 and shows that fields grew as fast and as many starved in blocked towns as in open ones. People says that hunger and ships are the main check on growth, and shows that planned families took more off growth (5.0 of 1,000) than hunger (3.3) or ships (2.3).
- The first fifty years on the land are two faults in a row and not one: too much corn from the first day halves the fields by 1752 (also without her laws, also in main), then remembered prices in old pounds hold them down from about 1756 while money loses its worth. Hunger stays small in just those years, so neither is a cause of the hunger after 1799.
- Edraspring shows the marriage and moving findings and the full land together: 21,000 to 30,000 people a year came, crops a head fell from 0.38 to 0.19 ha, nobody married later, and 11,900 died of want there in 1807. Nothing in moving or marrying asks how much ground there is for one more mouth.
- Which of her edits matter here: no relief from 10 March 1751 (proven, about a third of the worst hunger in a five-month trial), planned families taught in 1758 and 1771 (the date of the fall in births). Fencing the commons and rent for everybody do not explain the fall of the fields: the runs without them fall the same.