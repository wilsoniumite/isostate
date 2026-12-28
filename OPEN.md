# Left open after the mending of 22 December 2026

218 findings came of the five walks and five readings, and 44 more of looking again. What
follows was asked of a crate in the very last round, when nobody was left to do it. Check
each in the code first: some were done by their owner in the same hour.

* **building**: a lane that a parish paid for is counted by the measure (`Use::Way`). Where a made road takes its place the ground is given back, however many links it had; where a lane only grows over, those metres stay `Use::Way` for good.
* **works** (the same): `roofs::host` and `roofs::firm_of` never act. In three whole regions (0.8 to 1.2 million people) not one step shares a roof or a firm on the first day: the first day has one or two works of twenty hands, cloth both times, and all others are rows of small ones, which the rule leaves out. Whoever writes the plan for the first day decides whether rows can share a roof too.
* **towns** (asked by books, market and banks): homes.rs:46 and streets.rs:252: `keep` is the bill's upkeep, which already contains the walls anew every so many years, and the same sum also ends when the walls are through. This is the double count of Z1.7, for houses. It needs one decision for all parts, see still_weak.
* **cost** (asked by works): A wish, not a fault: a public function for what a helper does in an hour in a town (`Sheet::does`). works/src/machine.rs has to repeat the power of NOVICE by hand, and would go wrong again if `Practice` changes.
* **state** (asked by works): Only a comment: the head of state/src/firms.rs says a bought firm `is run as before`. It is, but `works` now holds its price to cost and a fair return, so the chest gets less from it than a monopolist would.
* **cost** (asked by fields and trade): Wish, not a break: a door such as `pub fn does(look, town, helper: usize) -> f64` that hands out `Sheet::does`. The formula for practice with a machine now stands twice, in cost/src/town.rs and fields/src/tools.rs, and works, building and screens need it too (see also_found). With that door, `does_here` in fields becomes one call.
* **cost** (asked by ui, views, screens and app): A wish, not a fault: a public `cost::does(look, town, helper) -> f64` would give one answer for what a machine does in an hour in a town. cost and fields each have the sum, works and building lack it, and screens now has a third copy because it has no Look.

## Known to be weak

* **Prices still rise tenfold in twenty-five years on planet 5** (26 December; small region, lucks 2 to 5, 1750 to 1775, 0.17.0 beside 0.17.1, mean of the last ten years). Without the echo of `no_echo` and the pinches of cabbage the price level is 35 in 100 lower (t -5), bread and wheat a fifth (t -2.6 and -2.1), and it still goes from some 170 to
  between 880 and 1,470 where it went to between 1,300 and 2,700. So the echo was a part of it and not the most. Silver that floods the country is what is suspected for the rest, and nobody has weighed it. People, hunger and works are the same. **Not settled:** what an hour buys (`real_wage`) is lower with the mend in four lives of five on planet 5 (12 in 100 lower over lucks 2 to 5, t -1.5) and on planet 7
  with its one luck: wages fell as much as bread did, and other things did not. That may be luck. The runs lie in `scratch/manager/long` and `long2`.
* **Merchants who sold to one another** (26 December, `no_echo`; mended). Rye on planet 7 (small, luck 1) went from 4 to 1,000 pounds a tonne in 1750. Two echoes fed one another. Merchants went by what the last market in the next town had paid, and
  that was paid by merchants; and the farms, who bought most of it, took it as seed at up to 1,100 pounds a tonne, because they reckoned next year's rye at the mean of those same prices. The market knows now who buys to use a thing, who to sell it again and who to sow it, the
  board tells what users pay and what a load can bring to users here or in any other town less the way (`trade::mouths`, treaty *Who uses it in the end*), and merchants and seed go by that. Merchants laid out some 76,000 pounds a year for nobody on rye alone, and hundreds now.
  Farmers had sown six times the rye for it (1,730 tonnes reaped in 1752, and 200 to 300 without the echo). `iso-run echo` lists what goes round, and a smoke test is the alarm. **What is left:** things of which a handful is used in a year (printing presses, pumps, cotton, antimony) still go through five to twenty hands' purchases for each one used, below what users pay and for some hundred pounds a
  year in all: each merchant takes the last user's price for that of the next. And in January and February seed for spring sowing still costs up to ten times what bread corn does, for a few tonnes, in towns where nobody has kept any.
* **Forty grams of cabbage** (26 December): a price as a power law of what is wanted has a buyer at any price, so the last vegetables of a season went for 80,000 pounds a tonne in grams. Whoever buys something to eat now buys a whole pound of it, out of what he has for that want until his next trip (`Shelf::takes_whole`). They end
  near 1,200 (planet 7, small, luck 1); what homes use is the same with and without, on planets 5 and 7 for three years.
* **A horse at a mad price** (26 December, `mad_prices`; a horse cost 618,791 pounds in Stella's country of 1826). Six causes, each by itself no small thing: farms that looked for one more horse offered none of
  theirs at any price; nineteen of twenty foals were killed for the hide, because all teams that could be had out of a yard counted as unsold; the old country had a third too few mares; feed and teams were
  held at 1.7 times the price of the day; a coach's horse was worth what coaches cost, which is their horses; and drills and hoes could be drawn by horses alone, so a horse was worth the spade beside ten thousand
  oxen at six pounds. A seventh of the same kind for all that works mend with: they bid so many times the price of the day. Her region lived again from 1750 (planet 1, whole, some 800,000 people), before and
  after: a head used 2.40 and 3.87 in 1764 and 2.14 and 3.75 in 1767, at the first day's prices; prices stood at 6.6 and 2.5 times those; 904,000 and 993,000 people. Small regions of planets 5 and 7 to the end of
  1756 under lucks 2 and 5: homes used 3.92, 4.08, 4.05 and 3.91 before, 4.18, 4.22, 4.33 and 4.11 after. `iso-run coin` prints for each year what stands dearest beside its cost, a horse, an ox, hay, a cart, a tonne to the next town and the works that run. Weak or left:
  - A yard is short of horses as a whole: it does not do a part of its loads by hand while the horses that it has do the rest. The handcart takes over a kind of way altogether where it is cheaper, and else only holds the fare and the bid down.
  - What a man with a handcart moves is from memory, and so is the ox behind a drill (it is derived from the draught of each beast, like the carts').
  - Farmers with a dear beast keep about half of the young to breed from, whatever the price, since the worth of a mare follows the price of her foals. So a shortage lasts for some years longer than it should.
  - Carts fall to two thirds in ten years on planets 5 and 7 and go for two to four times what they cost to make. Not looked into.
  - The alarm of `iso-run coin` still finds one: rock salt stood in Eelbridge (planet 5, luck 1) for 18 months at 454 times its cost, and china clay goes for 500 to 600 times its cost in single years on planet 7 with luck 2. A works that has
    all but one small thing for a run gives what the whole run leaves over for that thing (`works/market_day.rs`, `holds_up`), which is true for one week and is told to the country as the price. Nobody asked yet why no one digs them.
  - Salt stands at 100 to 180 times its cost in Stella's region from the sixties on, and is sold by the sixty tonnes a month: nobody makes enough of it. That is a want and no crumb, and was not looked into.
  - Camels go for 15 to 25 times what the sums say that one costs to rear, a few a month. The sums leave out most of the keep of a mother.
  - The alarm of `iso-run check` lives two years, and the old program passes it: it took a dozen years to run away. In long lives `iso-run coin` says at the end what stood so for a year. The memory of prices has a test of its own (`world/wares.rs`).
* **Matter stays** (26 December, `matter_stays`; the law stands in design page 6, the treaty under that name). What was seen in the making and is left:
  - Sorting takes its by-ore out of too little: `galena.fluorite_sorting_*` and its like take one tonne of fluorite for one of galena, though twenty go over the table
    (`matter/nature/kilns.rs`, "the rest is still what it was"). The ledger lays that at *nowhere*: 195 tonnes in eight years on planet 5. `iso-run matter --made-of` lists 300 such ways, nearly all of
    them small.
  - Old metal and broken glass are taken from a thing by its usual make-up and not by what went into this one, which leaves some tens of tonnes a year at *nowhere*.
  - Herds, standing woods and people are on no scale. A calf is made of air and soil on the day on which it is sold, and so is a felled oak. So the air gives in 1750 more carbon than it gets.
  - Whoever takes down a house for others is nobody's trade by name. Families dig in ruins as they dig clay, and a small firm may do it with hired hands, like any row of small pits. No shipbreaker, no dealer in old
    doors, and no price for old ones beside new ones: an old door is a door or it is firewood.
  - Which parts a house was built of is taken from what is cheapest today and not from what went into it then, so walls and heaps can lie some parts in a hundred apart (`--stuffs` prints both).
  - Leaner than one part in five hundred nobody has a way of picking a stuff out, and one in thirty thousand for metals. Nickel, chromium, tungsten, rubber and leather have none at all, or one kinder than life.
  - On the first day no country has heaps from the centuries before, but for the houses that lie in the grass.
* **people** (own_measure, 25 December 2026, and what the second reader saw of it): (a) **A country that opens in 1900 gets worse after its third year.** With the piece in version 0.15.0 (planet 7, lucks 1 and 2, six years) 27,500 and 57,100 of 650,000 people are hungry at the end of 1905, where 2,400 and
  10,400 of 475,000 are without it; births fall from 24 to 14 and 15.6 for 1,000 (23 without), and hardly anybody marries: the readiness goes from 0.8 to 0.1. Two things are seen. What a home has falls to well under half after the first year in either case (warmth met 0.30 after three months and 0.09 after two years), and marriages are held against that
  first year for good. And with rest and the house weighed as in England only 2,900 are hungry in 1905, with as many people (one luck): why cheap rest brings hunger there and takes it away in 1750 nobody knows. The version before with 660,000 people in it (`--full 1.4`) has 12,600. 1990 holds for its two years. (b) The ordinary home is that of the first year for good.
  If it followed what couples have over a generation, a country that grew poor would go back to its old readiness to marry, and there would be nothing left but death to hold its numbers. (c) A house takes 8.9 hours a day for a hearth in the first weeks of 1750 on planet 7, 7.1 after three months, 6.8 after a year and 7.5 to 8.3 after seven, where 5 were read and the plan reckons
  with 5: many hands find no work at home or for hire, and an hour of theirs is worth little. The smoke test asks only what it would be at the full wage of the day (4.6). In 1900 it is 15 on the first evening for 7.5. (d) A country that opens later has far more people than before (planet 7: 653,000 in 1900 for 471,000, 1.09 million in 1990 for 0.84), since people married in the
  years between as they do in a game. (e) The country's own measure is no lasting property of a country: an hour's pay is worth 0.17 of the table on planet 7 in 1750, 0.21 in 1900 and 3.8 to 4.8 in 1990, 0.42 in the cool country. From other first numbers (0.03 and 5) the search ends within 4 in 100 of the same. (f) What a day's pay buys fell by a fifth on planet 5 and in the cool country
  in seven years (six lucks; on planet 7 not at all), though a head has more, since it works two fifths longer. (g) An hour's pay is worth 1.2 to 1.4 times as much on the first evening as in the plan. (h) What a clean house and a hot dinner are worth is still told only by fewer sicknesses and a little for the table, so hours that leave the kitchen look like pure gain in every sheet.
  `iso-run worth` prints both kinds of hours beside each other for that reason. (i) Prices remembered for years are still held against today's wages (`judging/ahead.rs`, `fields/choose.rs`), and who clears land is still held back by the town's old list of work. (j) A farm is counted by the couple where a family looks for ground (`people/own.rs`, `learning.rs`: FARM_HA times `homes`) and by the
  hearth everywhere else. (k) That a new letting ends as much of the old leases seemed to bring hunger on planet 5 (four lucks): over four further lucks it does not (411 and 439 hungry on the mean of the year ends).
* **At the bench** (25 December, `at_the_bench`; why nobody made what was wanted is in `.claude/reports/why_nobody_makes_it.md`, its parts 1 to 4 are built, 5 was tried and left out). Hours in which a bench stands still
  are lent to other work of the same family, a thing is judged by one price, and where most go home without it whoever makes it works till dark. Counted again by the second reader with his mends in, lucks 1, 2, 5 and 6 on the main of six o'clock, with and without:
  made without silver in 1751 and 1752 667 and 606 thousand pounds for 451 and 442 on planet 5, 392 and 373 for 293 and 286 on planet 7; homes used 1,203 and 1,185 for 1,027 and 1,060, 704 and 731 for 641 and 683;
  without work at the end of 1752 8.9 and 8.7 in 100 for 14.2 and 13.7; 305,100 people for 305,800 and 194,900 for 195,300. On the main of seven o'clock, with what others fear and the merchants in, lucks 2 and 5, it is the same. It holds to the end of 1756 on planet 7
  (luck 5: homes 753 for 678, 208,000 people for 207,600), from 1900 on planet 5 (luck 1: 665,400 for 653,500 at the end of 1901) and from 1990 on planet 7 (luck 5: 911,900 for 900,400 at the end of 1991). Nearly all of it is the lending. By one price alone 0 to 8 in 100 more was made, with the first lot 0 to 17, and homes used no more than 2 in 100 more; that wear is a run of its own changed no total. What is open:
  (a) **In a cool country more die in the dearth that comes there anyway.** On planet 5 at `--region 48,-20,120,160` 383, 329, 384 and 368 thousand are alive at the end of 1753 where it was 382, 345, 393 and 381 (lucks 1, 2, 5
  and 6, main of seven o'clock): 2.4 in 100 fewer on the mean, though homes use 9 to 15 in 100 more in each year. From the first summer on less land is meant for corn (149,000 hectares in December 1750 for 160,000) and more sheep are kept, while a farm hand's hour costs 6 in 100 more: hands and ground go
  where they are paid better, in years in which corn is cheap, and then the harvest is short. That small people counted an hour at the bench at a day's wage when they weighed their fields was one cause and is mended
  (`own::week`; it gave back 9,000 of 16,000). That they ask for less ground when fewer hours are idle (`held.rs`, the wish) was tried and brought nothing. The rest is the round of cheap and dear corn, which others have in hand.
  Elsewhere as many or more are alive than before. (b) **Shops** seemed to lose by it on an older main (311 at work at the end of 1756 on planet 7 for 425); since the founders and merchants of 25 December are in it is the other way
  (544 for 394, luck 5, and more at the end of the third year under each of eight lucks). Planet 5 was not lived to 1756 again. (c) **Neighbours are not looked at.** What those who have sat at a bench for a season bring home for an hour that they meant to give it was tried in place of the sum on paper, over
  five pairs of runs: no more was made or used, and twice as many hours were meant for lamp oil and meat, of which a few turn over much with little work. So people still sit down to slaughter, to silk and to lamp oil in turn, 20,000 to 80,000
  hours a week, see for months that nobody comes, and get up again. The hours are not lost, since they are lent, but the place among the eight benches is. (d) **A first lot is all or a quarter.** The part of those who come that goes without, in a straight line, was
  counted in four pairs and did the same; the step stands since treaty 142 has it as well. (e) **A third of all hours at benches is sewing,** as before. (f) Looking for new work only, and never for more of what one makes already,
  since that has been lent all it can use, brought nothing either way in four pairs. (g) Landlords and dealers sit idle still: a group of 300 on planet 7 used 200 of 4,500 hours a week, and tried antimony, rope and machines in turn.
* **A country that opens later has a third more people since `own_measure`, and some of them starved** (`as_many_as_eat`, 26 December). Four causes, all of them mended, and none of them the number of people itself: (a) railways bought no coal; (b) current stood at what it cost beside the pit; (c) students of 1990 had no bread (69,000 to 93,000 of them in one country: nothing in the trunk where the law pays, every pound bid
  for the few places that there were); (d) **the farms of the first day grew too little corn.** The years between let as many live as the land feeds at 1.5 million kilocalories for each (`towns::fed`: 1.24 million people on planet 3 in 1900, where 1.1 million live; 1.10 million on planet 5, where 0.97 live), but the plan had the farms grow what mills, presses and tables ask for in a year in which every one of them runs. That was 1,466
  thousand million kilocalories for 1,624 on planet 3 with luck 1 and a fifth too little with luck 2, 0.31 million a head of it corn, and 1,692 for 1,469 on planet 5, where nobody went hungry. The farms sow so much more corn now (`OldYear::sow_more`). Hungry at the end of the first year, small regions, without and with all of it: planet 3 from 1900 105,100 -> 5,300 (luck 1) and 132,600 -> 2,000 (luck 2, without (d) alone), planet 2 from 1990 66,900 -> 30,
  the whole of planet 1 from 1900 3,700 -> 1,400 of 2.3 million; planet 7 at the end of 1905 27,500 -> 3,000 (luck 1) and 57,100 -> 12,800 (luck 2). Planet 7 from 1990 has 14,100 hungry on the last day of the year and 17 dead of hunger in it: its 41,000 students have a hundredth of a pound each in the purse by December and just eat enough, for what the state owes them comes late and their families send no more than a living. (It is one town, Torhaven, with 14,144 of its labourers, where corn costs two to four times what it does next door while a year's corn lies in the country; not the students. See below, 28 December.) **What is left: planet 3 starves in its second year**, 112,000 of 1.09 million at the end of 1901 with either luck, when the locomotives, ships and carts of the first day are worn out and the works that made them stand still (see the works of a later year), and nobody has looked at what its farmers sowed in the autumn of 1900.
  What the plan has grown of corn without the corn of (d) is no measure of what the land could feed: with 0.7, 0.85 and 1 times as many people planet 7 grew 0.86, 1.04 and 0.88 of what they eat, for the price of land settles it. So the number of people was not cut by it, though that was tried on paper first.
* **A line on which nothing goes asks less now, and the smoke test on railways passes** (`own_country`, 28 December). It had failed since people are measured by their own country and merchants ask who uses a thing in the end: four long lines were finished and 0.2 tonnes and 7 people a day went there, at 0.006 and 0.009 pounds for a tonne and a
  kilometre, for years. In that trial everything can be had everywhere at what it costs, so nobody has anything to carry between most towns but the 200 tonnes a day of the trial itself, and those would have gone by rail on a stretch of three companies' lines. But each owner looked only whether *his* was the best way between *his* two towns; it was,
  for nobody goes there at all, and so he took his toll for right. Now an owner on whose line hardly anything goes asks less until somebody comes. The line carries 67 tonnes and 167 people a day from February 1754 on (planet 7, settled). What the trial shows beside that: (a) promoters count what the *plan* of the first day has on the roads, and lay lines
  for it that carry nothing a year later; (b) whoever would best go by rail and buys no seat does not go at all, though the road is open to him (`trade`, `on_foot`); (c) the test lives more than four years before anything passes, and is the longest of all.
* **A country begun in 1900 on planet 3** (25 December). Since whoever builds pays as the work goes (`Project::takes_home`) fewer go hungry from 1900 on planet 7 (4,100 and 8,000 at the end of the first year where it
  was 23,200 and 22,000; 5,200 and 4,400 at the end of the second where it was 13,400 and 112,200), on the whole of planet 1 (91,800 for 146,900) and from 1960 on planet 5 (960 for 6,950). On planet 3 it
  is the other way: 128,800 of 764,300 at the end of 1900 for 23,700 of 766,800, one kind of luck. Nobody has looked why (`iso-run hungry --number 3 --from 1900`). With the whole of `first_bread`
  it is 13,300 hungry at the end of 1900 and 12,000 at the end of 1901, and 758,200 people are left (9,400, 9,700 and 764,800 before either; one kind of luck). So a little worse than before, and no longer much. As its second reader left it: 12,100 and 6,000 hungry, and 767,800 left.

* **The same history on every system, but for its mark** (25 December). `pack.yml` has each system live 1750 on the small region of planet 7. Windows and Linux give the same mark; a Mac gives every
  printed figure the same (people, births, deaths, output, coin, to seven places) and another mark, in the smoke tests as well. Probably its processor writes nought with another sign: the larger of nought and
  minus nought is nought there and either of them here. Not proven. Whoever needs one mark for all writes floats down without the sign of a nought (`base::keep`).

* **A country that feeds itself** (24 December, `feeds_itself`; the search before it is `.claude/reports/why_they_starve.md`). People live from 1750
  on now on sensible ground (planet 5: 294,600 at first, 305,500 after five years), on hard ground (planet 7: 187,700 and 195,900), on planet 3 (365,000 and 360,600) and for two years in a cool country where
  hardly any groundnuts grow (planet 5, `--region 48,-20,120,160`: 385,100 and 384,100, where 335,300 were left before; 369,300 after the third). What is open:
  A second look the same night found the old without children dying beside full stalls with coin in their purse, and mended two causes: they paid on for houses that they
  had ordered in better days, and whoever starved did not buy when the corn of the week was dearer than that of the week before. With that, and with who hears whom from main: planet 5
  313,900 and 311,100 at the end of 1754 (lucks 1 and 2; 300,600 and 307,100 before), planet 7 195,300 and 195,600 (196,300 and 196,000), planet 3 364,600 and 367,100 (lucks 1 and 6; 372,100 and 354,000),
  the cool country 368,400 and 367,000 at the end of 1752 (lucks 2 and 6; 361,900 and 347,600), and from 1900 on 433,200 and 417,100 at the end of 1901 (435,800 and 444,900).
  Alive is not well fed: at the end of 1754 between 28,000 and 78,000 of the 360,000 of planet 3 were hungry, and 100,000 to 190,000 of 430,000 at the end of 1901.
  (a) **The dearth of the third to seventh year** (`corn_over`, 25 December) is gone from planet 3, where a quarter to three tenths of the people went hungry in 1754 and 1755, and comes two years
  later in the cool country (planet 5, `--region 48,-20,120,160`): as deep in its worst month, with more than 40,000 hungry in 13 months of the seven years where it was 31. Seven years of each, one kind of luck a line: main of the early morning of 25 December, and the piece on the main of three o'clock. Prices are those of the cheapest corn, the mean of the towns in a month, pounds for a
  million kilocalories; corn is what lay in all stores and ricks, thousand million kilocalories.

  | | alive at the end of 1756 | most hungry in 1750 and 1751 | most hungry in 1754 to 1756 | price, lowest and highest month | corn in June 1752 and 1753 |
  |---|---|---|---|---|---|
  | planet 3, luck 6 | 329,600 -> 395,500 | 25,600 -> 15,600 | 106,000 -> 11,300 | 0.36 to 7.91 -> 0.43 to 1.77 | 202, 164 -> 306, 282 |
  | cool country, luck 6 | 300,100 -> 375,600 | 48,700 -> 6,800 | 132,900 -> 128,700 | 0.57 to 7.59 -> 0.56 to 6.08 | 60, 51 -> 211, 192 |
  | planet 5, luck 1 | 325,300 -> 324,900 | 4,400 -> 8,800 | 4,300 -> 3,900 | 0.51 to 3.14 -> 0.44 to 2.14 | 93, 89 -> 164, 121 |
  | planet 5, luck 2 | 323,600 -> 321,700 | 5,400 -> 19,100 | 11,900 -> 4,600 | 0.29 to 4.97 -> 0.47 to 1.17 | 82, 116 -> 95, 137 |
  | planet 7, luck 1 | 208,400 -> 207,200 | 2,000 -> 3,600 | 3,400 -> 1,100 | 0.21 to 1.69 -> 0.21 to 1.22 | 80, 95 -> 136, 130 |
  | planet 7, luck 2 | 205,100 -> 206,800 | 11,500 -> 4,200 | 3,400 -> 1,600 | 0.21 to 1.67 -> 0.30 to 1.04 | 142, 148 -> 162, 145 |

  Two of them until the end of 1760 beside the main of three o'clock, which burns grown trees already: planet 3 395,200 alive without the piece and 415,400 with it, at the most 67,300 and 26,700 hungry; planet 5 (luck 1) 342,300 and 343,900, 10,300 and 8,800. Corn costs 3.0 and 4.2 pounds there
  in 1760 without it, and 1.6 and 2.8 with it. A version that hardly differs had 1.2 on planet 5, and one or two thousand people more or fewer on every ground, so read nothing into less than that.

  **How much of it is the piece?** The main on the left of the table lacks the work of others that is in on the right. The second reader lived the same ground with the main of 07:00 (with fear and hope and quick shops) and with the piece on top of it:

  | | alive at the end of 1756 | most hungry in 1750 and 1751 | most hungry in 1754 to 1756 | price, lowest and highest month | corn in June 1752 and 1753 |
  |---|---|---|---|---|---|
  | planet 3, luck 6 | 393,800 -> 393,400 | 6,000 -> 13,900 | 19,800 -> 12,600 | 0.31 to 3.69 -> 0.54 to 2.71 | 220, 204 -> 273, 249 |
  | cool country, luck 6 | 318,800 -> 378,100 | 45,800 -> 11,300 | 125,800 -> 110,500 | 0.69 to 28.48 -> 0.60 to 5.03 | 83, 56 -> 205, 141 |
  | cool country, luck 2 | 342,900 -> 384,200 | 158,200 -> 28,900 | 31,200 -> 66,300 | 0.88 to 8.06 -> 0.89 to 5.36 | 90, 130 -> 102, 128 |
  | planet 5, luck 2 | 320,000 -> 323,300 | 3,600 -> 11,400 | 31,100 -> 3,200 | 0.27 to 7.29 -> 0.61 to 1.85 | 81, 120 -> 115, 142 |

  So it saves people in the cool country and keeps prices steady everywhere. On planet 3 the dearth had gone from main by then as well, by what others did or by chance: three mains of one day left 350,600, 377,500 and 393,800 there. With luck 2, which nobody had looked at, the main of 04:42 left 368,000 on planet 3 and the piece on it 391,000.

  Before, corn was sown, sold and fed by the price of the day. *Whoever had corn asked less for it each week than the week before*, down to the work of threshing it; now he asks what it will fetch later. *A farmer sowed by the price of this
  spring*, and saw when his neighbours had sown too much but not when they had sown too little. *Beasts were reckoned at the cheapest kind of corn*, of which there was a sack, and ate wheat in a dearth.
  *A town burned small trees only* (b).
  **What it costs.** Corn is dearer in the first two years than it was, for nobody throws it away, and more go hungry then on planets 5 and 7, all of them in towns where corn is on offer (1,570 and 1,670 died of hunger in 1750 and 1751 on planet 5, luck 1, and 600 and 1,080 without the piece). At the
  end of 1756 as many live there as before, within what two runs of the same program differ by. Nearly all of these hungry are in one town at a time, beside corn that costs less in the next. A part of it was the farms' own doing: they held what their fields bear against all that the town uses and
  forgot what comes by cart, so a kept tonne of groundnuts was worth 18.70 pounds to them in June 1750 where it fetched 7.62 (the second reader's mend: `TownFarm::carts`).
  **Hunger beside corn** (`bread_moves`, 25 December). `iso-run dearth` tells two things apart that look alike: who is hungry where bread would cost at least 15 in 100 less if somebody brought it, and who is hungry at a price that no cart would lower, for want of coin.
  *The carts.* A gap stayed open because each merchant took everything on the road for more than usual: a town that lives by carts has so many on the road at any time that nobody ever thought of one more, and all knew of every cart everywhere on the day it left. Now each goes by the loads
  he has heard of, beyond those of a usual month (`Common::coming`), and reckons with people who leave the dear corn for his (`trade/beside.rs`). He acts on it every week and not on a quarter of it, puts out what is to go until the next cart comes and not half of that, and sends no corn
  to another town to lie there until the harvest (two desks of one house sent the same maize to and fro; of all food that was carried 10 in 100 went both ways within a month on planet 5 and 20 in the cool country, and 3 to 11 and 6 to 18 do now). Planet 3, 1750 to 1752, the same program with merchants as they were and as they are:

  | luck | months of hunger beside cheaper bread, thousands | all months of hunger | alive at the end of 1752 | bread above what bringing it would cost, on the mean of all people |
  |---|---|---|---|---|
  | 1 | 165 -> 54 | 191 -> 98 | 382,300 -> 385,000 | 21 -> 9 in 100 |
  | 2 | 128 -> 59 | 149 -> 86 | 375,600 -> 377,100 | 14 -> 9 |
  | 3 | 284 -> 112 | 339 -> 155 | 378,700 -> 381,900 | 25 -> 10 |
  | 6 | 122 -> 69 | 145 -> 96 | 374,300 -> 375,900 | 17 -> 8 |

  On planets 5 and 7 and in the cool country the gaps close as well (from 11 to 7 or 8 in 100, eight runs of two years), but there most hunger is want of coin, and how much of it there is depends on whether one trade of a town has work: a single group of four thousand spinners
  is more than all the others. Of the hungry there no figure for a single run says anything.
  *The parish* passed by whoever had a week's corn in his rick, though a sixty-fifth of a rick is threshed in a day, and families starved beside the flour of their own bench. With both mended there were 263,000 months of hunger on those eight grounds in 1750 and 1751 where there had been 358,000.
  All of it beside the main of that morning, 1750 to 1753, thousand months of hunger and people alive at the end: planet 3 (luck 6) 222 -> 128 and 376,700 -> 382,700; planet 5 (lucks 1 and 2) 59 -> 45 and 311,100 -> 312,600, 101 -> 60 and 309,900 -> 312,000; planet 7 (luck 2) 51 -> 14 and
  199,000 -> 199,800; the cool country (luck 2) 191 -> 78 and 400,600 -> 405,200. Lived on to the end of 1756: 345,000 -> 364,500 in the cool country (luck 6), 389,500 -> 398,700 on planet 3 (luck 6), 323,300 -> 325,800 on planet 5 and 208,400 -> 209,100 on planet 7 (luck 2 each). More newcomers in trade give up (70 to 110 in four years before, 140 to 200 now). From 1900 on, two years, three runs: 1,200 to 2,500 more alive, and bread up to a third dearer on the mean of all, since the towns that
  have it cheap no longer keep it. The real wage reads lower there (0.45 to 0.65 where it was 0.62 to 0.89); see below for what that figure is worth.
  **Beside the mains of 25 December** (both with heard hope and the mends of the parish; the second with masters in their shops), lived by the second reader, 1750 to 1752. Thousand months of hunger by the price, as above; how much dearer bread is than bringing it would make it; and who is alive at the end of 1752:

  | main -> with the piece | beside cheaper bread | where it would not be cheaper | bread too dear by | alive | merchants that gave up |
  |---|---|---|---|---|---|
  | main of one o'clock, 17 grounds | 1,322 -> 870 | 816 -> 844 | 12 -> 7 in 100 | 6,071,700 -> 6,079,600 | 907 -> 1,515 |
  | with masters, 19 grounds | 1,275 -> 920 | 632 -> 871 | 20 -> 11 | 6,857,300 -> 6,866,400 | 1,404 -> 2,110 |
  | of these planet 3, lucks 1 to 8 | 875 -> 623 | 217 -> 305 | 27 -> 15 | 3,040,400 -> 3,047,400 | 590 -> 844 |
  | planet 5, lucks 1 to 4 | 102 -> 80 | 65 -> 79 | 18 -> 12 | 1,228,500 -> 1,227,800 | 272 -> 432 |
  | planet 7, luck 2 | 6 -> 7 | 18 -> 16 | 11 -> 6 | 196,100 -> 196,200 | 56 -> 73 |
  | cool country, lucks 1 to 6 | 291 -> 211 | 332 -> 471 | 13 -> 8 | 2,392,300 -> 2,394,900 | 486 -> 761 |

  What is sure is the price: bread came nearer to what bringing it costs on all nineteen grounds. All hunger together falls by a fifth on the first main and by 6 in 100 on the second, there on thirteen grounds of the nineteen, and two grounds with a dearth of their own (planet 3 luck 3, cool country luck 2) took back more than half of what the others won: one run on one ground says nothing. Half as many merchants again give up.
  *Do more people want coin?* The third column seems to say so, and it is the yardstick. Whoever has nothing in his purse was counted as hungry because nobody brought corn as long as the bread of his town was dear, and as hungry for want of coin as soon as the carts had come. Counted group by group, those who had not
  a week's bread in the purse even at what bringing it would make it cost were half of all the hungry before (977,000 months on the nineteen grounds) and are half of them now (884,000). `iso-run dearth` tells it at the end of each year. That half is no matter of trade.
  *A dearth of a whole town* is what is left beside it: Mirestaithe (planet 3, luck 3) had food for five days in its homes and for less than one in its barns in December 1751, 30,000 of 48,000 hungry, with half a pound a head in their purses, and bread at 1.45 where bringing it would have cost 1.55. Merchants there held four weeks of the least and
  asked two to five pounds for most of what they put out. Nobody had seen in September that the town would run out.
  Too much is sent now and then, as it should be: at the end of a year 2 to 19 in 100 of the food on merchants' shelves is worth less there than they paid for it (four grounds), but in the dearest town hardly ever (Badgerholt, planet 3 luck 6: 2 of 465 shelves in nineteen months).
  *What is left.* (1) Bread is still 11 in 100 dearer than bringing it would make it, and in the worst town 20 to 25. The brake on a merchant's purse (`House::pinch`) goes by the mean of what he wished to lay out: a house of Badgerholt (planet 3, luck 6) wanted dung, tea and camels for thousands of pounds in
  October 1751, got next to none, and until the new year left alone whatever brought less than nine tenths, with six thousand pounds in its purses and four to five thousand hungry in its town. Two other brakes were tried, one by what he really pays and one by the wishes of this week alone. Both left more people hungry
  (639,000 months for 435,000 on planet 3), since a house that keeps its coin for what brings most brings corn to a dear town first. (2) What a house means to sell stands in the same figure as what it sells (`Shelf::sells`), so in Badgerholt in December 1751 45 houses together believed that they sold 4.4 days' food of the town a week where it bought 1.9 of them. The second reader told the two apart (a share of the gap, reckoned anew each week and never added to the sales; the price asked by the sales alone) and lived the eight grounds: 1,131,000 months of hunger for 1,106,000, bread 9.5 in 100 dear for 8.5. No better, so it was taken back: the belief is wrong, and it is not what keeps bread dear. (3) A merchant does not see that a town will run out before its harvest: he sends when the
  price has risen, and the corn comes some weeks later (Oldholt in the cool country in September 1751, with an earlier state of the piece). (4) A quarter of what the parish and kin gave one group in the winter of 1751 went to its landlords: relief is reckoned in bread, and the landlord comes first. (5) More houses ask for partners in vain. (6) Farmers sell in one
  market all year, though the next may pay half as much again: nobody takes a cartload there. On foot it does not pay: a sack on the back costs some ten hours' wage less there and is two days on the road, so whoever has work stays, and whoever has none has no coin for it either.
  *Riots, a council that buys corn, a price for bread set by law:* the law knows none of them, and nobody does anything of the kind. The parish makes up the loaf (page 12), and that is all.
  **The real wage** of 1900 and 1990 reads lower with the piece (1.00 and 1.06 where it was 1.24 and 1.09; 1.18 and 1.10 where it was 1.58 and 2.26; planet 7, lucks 1 and 2). It says nothing of who can buy more: each run measures it beside the mean of its own first year (`people/living.rs`, `First`), and
  corn that no longer falls within that year does not raise it. At the end of 1990 (luck 2) wheat, maize, flour, bread, meat and milk all cost less with the piece.
  **The cool country** still loses people in 1755 and 1756, and lived on until 1760 it has a third dearth then (92,100 hungry). It eats a third more than it reaps from the second year on and lives on the two great harvests of the first morning, and what it reaps hardly grows at twice the price: a crop there takes about as much
  plant food out of the ground as it brings, and clover takes a quarter of the ploughland. Whether such ground feeds 390,000 people at all is not known.
  **Merchants and mills keep little over.** A farmer with coin in his purse asks for his corn what it is worth to keep it, so there is nothing to be had for less by buying it up; a house would only buy where farms are short of coin, and they seldom are. No town has a granary.
  **The rule of the first morning** (`held::sows_the_rest`) carries nothing from 1750 on planets 3, 5 and 7 any more, tried with earlier versions of the piece: without it 391,000 live there at the end of 1756 and 390,500 with it (planet 3), 320,400 and 322,200 (planet 5, luck 1), 206,600 and 206,800 (planet 7, luck 1). In the cool country it still
  holds up the first two years (366,100 and 391,200 at the end of 1751) and costs some of it later (362,300 and 353,700 at the end of 1756). *Tried again on 25 December (`first_people`), when the plan had horses and machines, people at rest and
  barns that hold what a country eats of one harvest:* **it still cannot go.** Without it 1900 on planet 7 has 469,500 and 468,200 people after two years, and 476,200 and 479,700 with it (lucks 1 and 2; 13,800 and 14,800 dead in the second year for 9,000 and 9,400). The cool country has 391,200, 392,200 and 392,800, and 395,000, 394,500 and 395,300 with it
  (lucks 1, 2 and 3; 2,200, 2,000 and 1,200 more dead in the second year). What it does: the plan ploughs more than it sows, and the rule sows the rest with bread. In the cool country (luck 1, with an earlier state of that day) the first harvest is 235 thousand million kilocalories of corn without it and 458 with it. People eat 161 and 218 of them in that year, and the second harvest is 323 and 261. So the plan sows
  enough for a year in which all goes well, and nothing over. What a farmer sows for a bad year is no line of the plan yet; that is what has to come before the rule can go.
  **The barns of the cool country are still too full on the first day.** Since that evening they hold only what a country eats, sows and feeds of one harvest (`fields/open.rs`, `eaten_of_a_harvest`; where the fields bear no more than that it cuts nothing, as with luck 2). Even so 411, 432 and 428 thousand million kilocalories of corn lie
  there in January (lucks 1, 2 and 3), and people eat 223 to 253 of it in the year. One cause is seen and not mended: the farms hold all that is left of the harvest, and homes, works and merchants have their own stores on top of it, 85, 23 and 7 of the 411. What is laid in there on the first day (`people/opening.rs`, `laid_in`; the works, trade) should come out of the barns.
  To look at all this again: `iso-run food --quick --number 3 --cut 120,160 --before 0 --luck 6 --months 84`; and `iso-run follow --who farms --good wheat --thinks barn` says what a farm thinks its corn is worth, and why.
  (b) **Firewood** went from two pence a tonne to a pound and more because a town took it from small trees alone: round Badgerholt (planet 3, luck 6) the last of 160,000 tonnes of them was gone after fifteen months, with 600,000 tonnes of grown trees
  standing there. A stem that nobody wants for timber is cut up for the hearth now. By itself that kept 25,700 more people alive on planet 3 until the end of 1756. Coppices stand on 3,000 hectares there in 1756 where they had 25,000 in 1754, and on 22,500 in the cool country where they had 82,000. Firewood still costs ten times what it did, 0.05
  pounds in 1750, 0.73 in 1754 and 0.49 in 1755 on planet 3 (a sixth and a ninth of wheat; 1.60 in 1754 before), as the woods are felled faster than they grow. How dear it was beside wheat in England was looked for and not found: only that G. Clark's price history (2004) has it, as faggots, and that it rose tenfold between 1540 and 1620.
  **What rots** at home is dried, pressed, churned and smoked with idle hours (`people/putting_by.rs`). Of fruit, beets and vegetables 48 to 59 in 100 rot in a year on planet 7 now where it was 55 to 77; by weight as much as before, since more is planted (orchards
  bear for the plan's dried fruit). What holds it back is hours: the trees and the beets all come in the weeks of harvest when hardly anybody sits idle. Of what beasts give as much goes bad as before, 17 to 25 a year of 150 to 180: some of it in larders that
  buy for a week what is bad after five days, a third in the farms' barns, where nobody churns or salts more than the milk that is too far from town. Vegetables are not soured: there is no such good.
  (c) **A country that begins in 1900 lives now** (`first_bread`, 25 December), on the small regions of planets 3, 5 and 7. The whole region of planet 1 does not.
  Thousand people after two years, the hungry of the last month in brackets, small region. The first figure is main before any of this (b6bda764), the second main with the two mends that were taken in first
  (coin on building sites, and current: `ready/first-bread-1`, at 4cf26a50), the third the whole piece as its second reader left it, before the merges of the morning:
  1900 planet 7, luck 1 463.7 (39.9), 467.6 (4.8), 470.9 (4.6). Planet 5, luck 1 538.7 (39.5), 659.5 (23.2), 677.2 (0.9); luck 2 537.1 (109), 662.0 (19.5), 695.2 (2.5). Planet 3, luck 1 764.8 (9.7), 701.1 (112), 767.8 (6.0).
  So on planet 7 nearly all of the gain is coin and current, on planet 5 a good part is the plan, and on planet 3 the plan mends what those two alone had made worse.
  Beside the main it was merged into (65962412), luck 1, main and then with the piece: 1900 planet 5 653.4 (31.5) and 673.8 (4.2), planet 7 469.7 (12.7) and 471.2 (3.1); 1850 planet 7 318.9 (13.6) and 319.2 (9.6); 1750 planet 7 192.0 (2.4) and 192.4 (1.3);
  1990 planet 5 1,171.8 (1.3) and 1,177.9 (2.1). With other luck: planet 3, luck 2 700.1 (68.4) and 790.4 (11.6); planet 5, luck 3 582.6 (48.7) and 680.2 (4.0).
  1850 on planet 7 stands on an edge with luck 1: 36,000 were hungry in its second winter on that main, 30,000 with the piece, and 95,000 to 115,000 with earlier plans of the piece, which had 4,000 hectares of beets and 20,000 under the plough less. There is no corn to spare in it.
  Of a thousand people 109 and 135 died of hunger in the two years on planet 5 from 1900 before any of this, and 3.8 and 4.9 with the piece as it was handed in; on planet 7 5.6 and 13.9, and 3.3 and 4.3 (`iso-run lives`).
  **Planet 1 from 1900, the whole region**, after one year: 1,612 of 1,686 before and 1,579 now with luck 1; 1,608 of 1,719 before and 1,640 now with luck 2. One better and one worse, so nothing is shown but that it still starves. As the second reader left it, beside the main it went into (luck 1): 1,612.8 with 110,000 hungry on main, 1,603.0 with 180,000 with the piece. In 1900 122,700 die and
  38,800 are born (luck 1). It is another cause than on planets 5 and 7: there people starved beside corn, here there is none. All corn there is falls from 560 to 197 thousand million kilocalories from January to June, and the harvest comes in October.
  What was wrong, the largest first. *Coin.* Every building site had all of its coin from the first day; 7,400 of them waited for boards and pipes and held 844,000 of 1.3
  million pounds at the end of 1901 (planet 7), and households 66,000: nobody was left to buy with, and people starved beside corn at a third of its price. *Current.* It counts as a
  fuel, and the power stations waited for current to heat their boilers with; 176 works stood still for want of it (planet 5). *Hand spinning.* Makers of the plan who had not got the newest
  way were put back to the oldest, so 23 to 27 in 100 people lived by the wheel and nobody bought their yarn. *Oil.* Four fifths of it came out of cotton seed of which there was a tenth. *Machines.* Farms chose
  tractors by what one would cost if somebody made it. What is left:
  **People eat sugar, oil and tins in the plan and corn in life.** A head of 1900 means to eat 0.23 to 0.25 of its 1.1 million kilocalories as oil, 0.19 as sugar, 0.09 to 0.14 out of tins, and
  0.10 to 0.13 as bread, flour and maize; in Britain flour gave 35 in 100 in 1909-13 and potatoes 6. Fat and sugar are at the most that a whole people has ever eaten (`stirs_in`, wants.toml). It is so in 1750 as well (0.21 oil, 0.14 sugar,
  where England had 0.03). The purse does what the budgets say; the prices are not those of the budgets. In hours of common work the plan of 1900 has flour as dear as it was in Britain about 1904, but meat at 0.6 of that,
  sugar at 0.7, tins, fruit and greens at a fifth (my sums from pence a pound, from memory). Fields and works give them so cheap; what the way to the town, the market and the shop took of the price of a cabbage is nowhere in the first prices.
  And the works that make this food run at a sixth of the plan: on planet 5 38 of 159 thousand million kilocalories of sugar in the first year, 4 of 59 of tins, 4 of 68 of flour. So the country lives on corn that it did not mean to eat.
  **`held::sows_the_rest` cannot go yet.** Without it planet 7 of 1900 has 439.4 thousand people after one year and 376.5 after two, and 193,000 are hungry in the first December (luck 1; with it 470.3 and 467.1; 373.4 after one year before
  this piece; tried again by the second reader: 426.0 and 364.9). On planet 5 it does next to nothing any more: 674.0 and 669.2 without, 674.8 and 669.5 with it. The rule fills a field up to seven tenths, and there the plan has that much on nearly every field. On planet 7 the plan has 0.49 hectares a head
  under the plough and sows 0.28. That much lies bare because the search for the rent never
  sees it: as long as one crop finds too little ground that suits it (potatoes, oats), farms with nothing sown do not count among the fields there are (`open.rs`, `as_wanted`, `lacking`), so the rent stays where it draws too much
  under the plough. Whoever mends that takes the corn away that planet 7 lives on. In 1950 and 1990 it is more than half of the ploughland. The rule can go when the plan's bread is bread.
  **Works lay nothing in.** Beets are rotten by March and greens within weeks, but a works makes what is asked for this week. So sugar gives out in spring and there is no tin in the shops, while the plan counts on both. It is to be mended in `works`.
  Leaving works that run for less than half of the year out of the plan was tried and taken back: 1900 lost by it (584.8 for 669.5 on planet 5, 452.2 for 467.1 on planet 7).
  In the plan whoever has a campaign lays in what rots until its end (`campaign_months`): a third more beets, twice the greens. For a night the plan also laid out his plant for those months in which his stuff costs least (`Seasons`, changed by the second reader). But what a plant does in a year
  stands in the facts with its campaign in it ("Magdeburg about 1850, a campaign of four months", `sugar.beet`; a cannery "busy for the months of harvest"), so the season was counted twice: every sugar house of 1850 was laid out for one month, twelve times too large, and did less than a tenth of what it could
  on the first evening (planet 7, 20 of 20). The same rule had post riders and coaches whose horses eat mixed feed ride for one month of the year, and inns that serve cabbage open for five to seven.
  **Tobacco.** It has 1,000 to 1,500 hectares in the plan of 1900 and ripens on 63,000 (planet 7) and 90,000 (planet 5) in the second year; on main it was 49,000 and 13,000. `fields/choose.rs`; not looked into.
  (d) **Food that is no food yet.** Field beans give fodder and nothing for the table, though peas and beans were the bread of the poor.
  (e) **Relief** needs a council with a purse. Where none stands nobody is fed. Works pay for the ground they stand on and not for what stands
  there. The road to another town, kin and begging are what is left without the law, and begging brings nobody a penny: it is only told.
* **Towns lost people to the land: most of it was the count, and in the largest region they still shrink a little** (25 December, `towns_hold`; `iso-run streets` tells month by month who lives in the streets and who on the land, whether heads, streets or
  rooms elsewhere made the difference, who came and went, who was born and died there, what each town makes; treaty **Where somebody has his room**). In Averil Taronmeet went from 26,645 people in its first week to 16,081 in June 1750, and its streets
  had been laid for some 15,700: nobody had gone. (1) Servants were counted by the rooms of the few of their trade who rent, and on the first evening nearly all of them were taken to live in, so three stood in a room. (2) Every room of a
  market was like any other, so a clerk whose lease ended got one in some village: of the clerks, doctors and officers of planet 5 86 in 100 lived in its towns in January and 35 in December, and twice as many farmhands. (3) On the first evening the streets were filled to the last room while three in ten stood empty in the villages. Now (Taronmeet 14,064, 16,313 in June and 17,674 in December):

  | in the streets, of 100 people | 1 January 1750 | end of June | end of December | end of 1751 |
  |---|---|---|---|---|
  | Averil, before | 21.6 | 12.4 | 12.8 | |
  | Averil | 11.9 | 12.2 | 12.6 | 11.8 (second pair of eyes) |
  | planet 5, before | 14.1 | 11.4 | 11.0 | |
  | planet 5 | 10.5 | 11.4 | 11.2 | 11.0 |
  | planet 7, before | 13.6 | 10.9 | 11.5 | |
  | planet 7 | 11.0 | 11.4 | 11.4 | 11.8 |

  (The rows "before" are the board's count, which put servants where few of them were; by the tool's count planet 5 had 13.1 and planet 7 13.6 on the first day.)

  (4) Nobody built in the streets of a town, where a room lets for a third to a half more than in a village: whoever thought of it saw all the houses of the villages waiting before him for the same doors (`would_come`). Now he counts those who build where rents are as high (`Today::still_take`). To the end of 1754, planets 5 and 7: rooms built in the
  streets 1,300 and 1,700 where it was 330 and 320, in the lanes 7,900 and 7,600 where it was 12,700 and 13,000; of a hundred people 11.2 and 11.8 live in towns, and it would be 9.9 and 10.3. Those are one luck each. After the
  second pair of eyes, with two lucks each: 1,250 to 2,000 rooms in the streets, 5,800 to 13,200 in the lanes, 10.6 to 11.0 of a hundred people in towns. So the towns about hold their part and do not gain.
  **In Averil (4) does nothing for two years:** of all rooms begun in its streets 21 were finished by the end of 1751, 5,100 waited, and 2,200 of 114,100 were gone. Its towns went from 128,700 people at the end of 1750 to 121,900 a year later, and
  Taronmeet from 16,647 to 15,569.

  Left open: (0) **Clerks and masters are no more in town than before.** Of those who live by an office 35 in 100 were in the streets of planet 5 at the end of 1750 before the piece, 37 after it and 27 at the end of 1754; on the first day it is 42 now
  and was 86. Of those with a business 27, 36 and 15, and on the first day 4, for the owners of the merchants' houses are only found when these first pay out (`trade`, `find_owner`), so nobody knows yet that their work is in the town. Only farm people left
  the streets for good (4.0 in 100 of them before, 1.8 now). Half of those bound to the town live in lanes from which one can walk to work (`TownLine::near`), and offices are founded in the villages; which of the two it is was not followed. What a master owns is weighed by parts, and
  these are a thousand of a merchant's house and some hundreds of a farm (`near.rs`, `works_at`). (a) **Whoever builds in a town is served no sooner.** He counts only those who build in the streets, but at the joiner's whoever has waited longest gives most (`building`, `go_on`): half of the houses finished in the streets took 19 months and in
  the lanes 16 (planet 7; planet 5 18 and 18; `iso-run housing`), and all of them had meant to wait for a season. Tried: he counts whoever will still give more than he by then. In four runs 320 to 530 rooms were built in the streets, and they were
  finished no sooner. (a2) **What is finished in the streets are sod houses and log cabins**: on planet 5 at least 1,750 of 1,905 to the end of 1754, and of 634 plain town houses that were begun one, while 579 were given up. Why fewer rooms were built in all in the two runs above is
  not known; with two lucks each it is no rule. (a3) **In the first two years old houses in the streets are pulled down for better ones that then wait**: 1 to 2 in 100 rooms of a town are gone for so long (`streets.rs`, `replace`, believes the mason's four months until enough houses have been late). Tried and left out: of a kind that nobody has built yet he thinks as of all others here; on planet 5 more rooms were built by it and on planet 7 fewer, one luck each. (b) What the plan of the first day gives a head in rooms is less than what
  stands there (see *A roof of one's own*, a), so in Averil three rooms in ten are empty in the first week, in streets and lanes alike, and let by June. (c) `STREETS_OR_LANES` (how unlike families are in what the one or the other is worth to them) and `MOVES_FOR_WORK_WEEKS` are guesses that carry weight. What a room in the streets has beside its rent and the way to market is not in the choice: the parks and churches there (`treats`), a well at the door, and more fever and smoke. (d) Merchants let two in three of their carters go
  between January and April 1750 (59,900 hours a day in the streets of planet 5, 22,600 in April): that is most of the work that is only in a town, and the first day may give them too many (`trade`). (e) A family is one lot: a carter's wife who spins goes where he goes, and a farmer's daughter in service in the town
  is of the town only while she lives in. (f) A town of 1750 bears 45 and buries 35 to 46 of a thousand in a year, the land 43 and 24 to 27, so it takes in a few and hardly lives by them yet. In Averil its towns buried 50 and bore 46 in 1751, most of it one town with a fever.
  England about 1750 had 15 to 21 in 100 in towns of over 5,000, a tenth of all in London; no region has such a town, so 12 in 100 is no fault by itself (`IN_TOWNS`).
* **Who hears whom** (24 December; `iso-run hears`, treaties **What is told from town to town** and **What brings word of others**).
  (a) What a thing costs that is not sold in a town but fetched from another is still reckoned by today's price there (`cost::town`, `elsewhere`):
  asked for every good and town it would take a tenth of a day. Whoever builds or adds up a bill knows too much by that. (b) Founders elsewhere do not know of a mill that was begun since
  the news left, and count one that has gone cold since; one that was pulled down or came to another town's market since is gone for them at once.
  (c) That somebody could not pay is heard elsewhere as late as other news, but only the last time counts for that (`cost::trust`, `believed_by`), and that he
  is behind today everybody sees at once. So are a university's fees seen, and the shortage of an ore in the whole country (`knowing/search.rs`, `wanted`).
  (d) A telephone or a telegram needs a set or an office at both ends and no line between the towns: nobody pays for one but by the wear of the wire. No office was
  founded in six years from 1838 (wire works stopped for want of nails and boards); a country that opens in 1845 has some, and the others follow within weeks.
  (e) Homes of 1900 hardly buy telegrams (0.01 a head in a year, where Britain sent two), so news is older there (3 days between two towns) than in the
  region of 1850 (under a day), where they buy 0.16. (f) How much each way weighs is guessed: `TALK_HOME`, `TOLD_WITHIN`, `MASTERS_HEAR`, `OWN_KIND`, and `afar` in
  the facts. (g) Works, offices and merchants buy letters or none, and no telegrams: what a merchant hears by wire he has from his family's own. (h) New ideas take a tenth
  to two fifths longer from town to town than by the factors that are gone: half of the towns 4.9 years after the first where it was 4.6 (1800 to 1849), 2.4 where it was 1.8 (1900 to 1949).
  Watt's engine took 3 and Newcomen's 8. (i) The moods of two towns do not rise and fall together in 2000 any more than in 1750 when a made-up fright asks the page
  (`iso-run hears --moods`): what comes from elsewhere is 37 in 100 of what a farmer hears then and 5 in 1750, and a fright in the largest town is felt thirteen times as strongly in the
  middle one, but each town's own frights still weigh most. (Nor is it, by now, for the fear of losing coin: *What others have been through*, h.) (j) A harvest that failed in the largest town of a region of 1850
  moved no price anywhere, since there was corn enough: that days do there what weeks do in 1750 is shown by the news and not by a price.
  A second pair of eyes added: (k) still known everywhere on the same day: what each market
  in reach would pay a farmer who thinks of selling there (`fields/choose.rs`, `gate`), and whether a part is for sale in the town for which somebody reckons (`works/demand.rs`, `part_costs`).
  (l) A spoiled harvest beside the same year unspoiled, planet 5, three kinds of luck: wheat goes up there by two to twenty times from September. In two of the three it goes on to
  other towns, two to five times as dear, after three to nine weeks, and to the last after ten or more; in the third nowhere to speak of. Much corn is dear in November without any
  spoiled harvest, so a run alone shows nothing. (m) No edit cuts a road, so what lies behind one is seen only when ice does it.
* **What others have been through** (25 December; `iso-run fears`, treaties **What one believes before one has lived through it** and **What is bought to lie somewhere**, design
  page 22; planet 5 is `--quick --number 5 --cut 120,160 --before 0`, six towns, ten in 1950 and 2000). (a) **From town to town it changes next to nothing,** and the page says so. The harvest of the
  largest town spoiled in 1750 and 1751, three years, four kinds of luck with hearing and four without, by the second reader on the last form: at the worst its people reckon with 4.2 to 6.3 weeks of hunger a year where it was 4.2,
  and in 21 other towns the part that is only heard rises by 0.0 to 3.8 days (16 of them under one), for which they would have up to 6 days of corn more. 300,400 people live at the end, and 300,500 where nobody hears anybody. In the last year 18.9 weeks of corn lay in the larders of the other towns, and 17.3 with nobody
  hearing anybody: more in three kinds of luck, less in the fourth, so nothing to go by. Page 22 wanted the next valley's larders fuller. To get that the share of talk would have to go up threefold or more, or a hunger would have to be told more than calm years are, and neither was done.
  (b) **Works do go by it:** after three years they reckon that what they lack is lacking for 10.1 weeks where it is 8.2 with nobody telling them (four kinds of luck), since a new shelf begins with what the market has lacked and not with three weeks. That is nearer to the truth, and what
  they keep hardly changes (3.1 and 2.4 weeks). (c) **Moods of towns** go together in 2000 where it is about coin, and that comes of hearing. What people reckon to lose of a pound
  lent on something new, without the straight line on which it climbs everywhere from the first day on (`--moods loses_venture`), goes together by 0.11 in 1750 (six histories), 0.16 in 1850 (four), 0.28 in 1950 (two) and 0.55 in 2000 (four, 0.47 to 0.63). With nobody hearing anybody it is 0.20, 0.16, 0.22 and 0.19 (0.05 to 0.33). It sways by a hundredth or two of
  a point in a hundred, which no rate of interest shows. The fear of hunger does not: beyond what calm years would leave it goes together by 0.12 to 0.45 in 1750, 0.06 to 0.08 in
  1950 and 0.14 to 0.15 in 2000 (0.21 to 0.47, 0.10 to 0.16 and 0.10 to 0.17 with nobody hearing anybody), since there is next to no hunger in those years to be told of. The 0.00 of `iso-run hears --moods` was for the most part the made-up fright, a hunger for each town by itself: then a mean of eight towns is nearly calm however far one hears
  (`comparison/toys/fear-told.py`, six draws: 0.10 in 2000 for families and 0.16 for firms, 0.03 in 1750). With half of the hungers in common it is 0.59 and 0.66, and 0.51 in 1750. (d) **Stores that took themselves for a shortage:** about half of all that was wanted in vain in the first two years was only to lie somewhere (0.46 to 0.56 of its worth in eight histories). It no longer counts
  as run short. Four years on two planets under four kinds of luck came out alike with it and without on planet 7 (14,800 and 15,300 deaths of hunger) and with more deaths on planet 5 (23,400 and 19,800, more in three of four). So the whole piece was held against main there under eight kinds of luck, three years: 3,640 and 3,500 deaths of hunger in the mean, more in five and fewer in three, and 305,400 and 305,700 alive. That is nothing, so this was a loop, and a weak one. Banks: planet 5 from 1850, six years, four kinds of luck, ten banks shut in two of them. From four weeks before to thirteen after, what is said of safe loans went down
  by 0.03 points of 100 there and by 0.01 elsewhere, and other banks asked 0.16 less. In the seventeen weeks before it had gone up by 0.04. Under a law on interest it could not have shown in the rate anyhow. What is said of shares goes from nothing to 0.4 to 0.7 in the mean town (1.5 at the most), of safe loans
  from 0.40 to 0.44 to 0.56, of ventures from 1.00 to 1.02 to 1.10, of goods on trust from 2.00 to 1.95. With nobody telling anybody (three kinds
  of luck) families reckon to lose 0.20 on shares where it is 0.28, banks ask 10.7 for ventures where it is 10.3, and as many people live. (e) Nobody is told, and nobody remembers: what merchants lost on the road, and what bills came to beyond the plan (`Board::came_to` is known everywhere at once). (f) How far somebody goes by others falls with the years he has seen, by `HEARD_FOR`, a guess of ten years. `OWN_KIND` and the shares of
  `knowing::hearing` weigh in it as well. Whoever hears less of a hungry town is calmer: with the second kind of luck Crosshaven heard most of hungry Cuthfork
  (25 words in 100 for its masters) and took 3.8 days a year of fear from it, Halstaithe (21) 1.9, Eadforce (24) and Blackford (11) 1.1, and Stillhaven (8) 0.7. No town was cut off altogether by ice or a range in these histories. **What savers lost with a bank** is the first thing to add: when a bank breaks theirs is the loss of which a whole town speaks, and as it is nobody hears a word of it, so page 22's sign (loans dearer in the next town) cannot come. It wants a row of its own in `judging::On`, since years of coin that lay safely in a bank would else make people think that no loan on a farm is ever lost. (g) A year of 1900 and one of 1990 on both planets came out as in main (469,600 and 469,800 people on planet 7 in 1900, 636,400 and 635,100 on planet 5; in 1990 837,300 and 839,300, and 1.20 and 1.19 million). With a second kind of luck, and once more with the bold founders on both sides, it was the same: never more than 2,000 people apart. But what an hour buys at the end of 1990 was a quarter to a third less than in main in three of those six pairs (1.25 to 1.61 where main had 1.91 to 2.26) and alike in the other three. Nobody has looked why. It costs 3 in 100 of a year,
  nearly all of it the second slips for what is to lie somewhere; telling and hearing take under a thousandth of a second a day with 24 towns. (h) Hope, what savers lose with a bank, and whether bad news is told more than good are in since the noon of that day: *What works brought and what banks took*, below. Until then one lender's loss was told as if all of the town had lent and lost. Now he has as much of the talk as he is of the people, and **with that (c) no longer stands**: the fear for ventures goes together in 2000 by 0.53 and 0.35 where people hear (two kinds of luck, three years) and by 0.53 and 0.32 where nobody does, and in 1750 by 0.35 and 0.20 (eight histories each, from -0.08 to 0.62). What went together was how loudly a single loss was told.
* **What works brought and what banks took** (25 December; `iso-run fears --founded`, `iso-run together --rush`, the edit `coin` with `to = "bank"`, treaties **What savers lose with a bank** and **What came of a works**, design pages 11 and 22). Planet 5 is
  `--quick --number 5 --cut 120,160 --before 0`, planet 7 the same with 7; the twenty years were lived on the main of seven in the morning, four kinds of luck on each planet, each beside the same with nobody hearing anybody. (a) **What is heard of works is disappointment.** Of works that were
  past the day on which they were to stand by a year, 102 of 6,423 on planet 5 and 37 of 2,048 on planet 7 have kept more than their founders' sums had said, 93 of those 139 where the plain sum had said that nothing would be left over. (In these histories a founder whose plain sum was below nought was held to that loss, and 160 works that stood idle or lost coin were told of as successes. Since the noon of that day such a sum promises nothing. It moves the mean by 0.2 in 100.) On the mean, by the pounds in them, they kept less by as much as if all they were to sell had fetched 44 in 100 less (planet 5) and 41 less (planet 7). So whoever thinks of
  founding something reckons after five years with 6 in 100 less than his sums say, after ten with 10, and after twenty with 15. In one town of one of the eight histories (planet 7, luck 4, Ulfmouth from the autumn of 1751 to the spring of 1753) people were brought to hope for up to 2.8 in 100 more of one kind of thing, and nowhere else for as much as 0.1. (b) **And it changes nothing that can be told from luck.** In a history where people hear 2,148 works were founded on planet 5 and 747 on planet 7, and 2,149 and 757 where nobody does. 189 and 125 founders were ruined, and 183 and 134
  where nobody hears; 374,400 and 236,400 people live at the end, and 371,300 and 234,800. With everything heard but what came of works (planet 7, three kinds of luck) 811 were founded where it is 792, 151 founders ruined where it is 129, and 25 to 28 tailors began in one year where it is 17 to 27: if hearing of works does anything it makes founders a little more careful, and three histories do not show that. A sum that promises fourteen times its outlay in takings is not stopped by 15 in 100. The works that were founded came out no nearer to their sums for it (44 and 41 in 100 short, and 44 and 40). (c) **No boom, and so none that feeds itself.** The same thing is founded many times at once with and without
  hearing: 14 to 27 tailors in one year on planet 7 and 14 to 26, 30 to 49 of one kind on planet 5 and 26 to 50 (tailors, iron founders, silver mines). What does it is that all of them see the same shortage. In the made-up country (`together --rush`) at most two or three are founded within three years, heard or not, since each counts those that are rising; people are brought to hope for
  3 to 8 in 100 more at the most and 6 to 15 less at the least, and that turns twice in a hundred years. (d) Who lost: eight to nine tenths of the coin that is gone with shares belonged to those who live on business or on property, and as much of what is out does. (e) **The founders' sums are the thing to mend,** and this piece only shows it. After five years of planet 7 (one kind of luck) 120 works were past
  their day by eight months: 54 stood half built, and of the 45 that could make what they were founded for 24 had less than half of the stuff for it and 26 did not want to make a tenth of what they could. A founder asks what the cloth costs and never whether there is any more of it to be had, and half of what he plans is never finished. By their sums they were to take some 14 pounds a year for each pound of outlay, and those that stand sell for 80 to 95 hundredths of a pound.
  In June 1754 a firm of Torhaven on planet 7 has twelve charcoal furnaces begun side by side, none of them finished: each founder joined the row with one more, and nobody asks what became of the last. (f) **A bank that breaks takes others with it, by the coin they kept there.** Until now a bank counted on what lay behind another's shut doors as if it could fetch it. Planet 5 from 1850, the till of the largest bank emptied week after week from July: it shut after a week and the second bank two days later, for £70,000 of the £73,000 that it had lay there; so it does where nobody
  hears anybody. On the ground of the noon four other houses had coin there, and two of them shut after it within six days. If the smaller one is robbed instead it fetches its £70,000, and the larger lends nothing on ventures for half a year, again heard or not. In 2000 (one history) the largest shut, two others had coin there, and neither fell. (g) **Of the next town's families nobody comes for what he has heard.** In the 400 days in which the smaller bank was robbed not one household fetched a pound because it feared more than everybody sees (`Group::keeps_at_bank`),
  and three kept a few pounds in the drawer that they would have brought; nor did one where the largest was robbed. What is said there is that 0.05 in 100 are lost in a year. (Their savings had first been told as 9 in 100 lower than where nobody hears. They were 8 lower on the day before the robbery, and go up and down by that much all the year.) Interest does not rise: in 1850 the law caps it at five, so banks lend less, and in 2000 the bank that was left asked 11.5 where it had asked 11.4. What would hold up a sound bank that is out of coin (another bank, the state, insured savings) is not there; nobody lends to a bank. (h) Banks of 1850 pay savers next to nothing (0.01 in 100), and their tills hold as
  much coin as they owe or keep it with one that does, so there is little that a run could break. (i) A family fetches its savings when the fear, beyond what the bank pays, is worth an hour of its time by the next month, and 3 in 100 of it a week (`QUEUES`, which has a source). Notes it goes on using. What it is worth to have coin out of the house, safe from thieves and fire, nobody has reckoned: with banks that pay nothing, that is the only
  reason to have any there. (j) **Bad news is not told more than calm years,** since nobody was found who has measured it (page 22 has what was found). In the toy a week of hunger told ten times as often as a calm one brings an old farmer's family next door to keep nothing more, and a young one two weeks of corn. Bad articles are passed on 1.9 times as often as good ones, which is the nearest figure there is; at three times the old farmer's family still keeps nothing more. (k) When a works is taken down it stops disappointing anybody, so in the long run those that stand are told of more than those that failed. (l) A year of 1900 on both planets and
  one of 1990 on planet 7, beside main: 473,800 and 472,900 people, 676,200 and 674,600, 850,000 and 850,700; as fast as before. (m) Read again by a second reader the same day: whoever is asked for coin for a works multiplies what is promised by his own temper alone and not by what he has heard of works
  (`people::stakes`), so only founders have learnt anything; a bank that has lost what it kept with another goes on keeping its balance with the largest it trusts, whatever it has learnt to fear (`Bank::keeps_with`); and over thirty years the
  map 'Works beside their promise' lags so far behind that in June 1753 all towns lay beyond its red end. What `cost::part_had` does by itself cannot be told from luck (planet 7, two kinds of luck, five years: 203,000 and 203,300 people, 202,700 and 203,200).
- **The great works in the cool country, a suspicion.** Six kinds of luck, 1750 to the end of 1754, against the same program without them (25 December, evening): as many alive (-800 of 410,700, t -0.5), and more hungry on the mean of the year ends (3,500 where it was
  2,000, t 2.2) and in the worst year (12,000 where it was 7,300, t 2.1). Both are far below the 24,600 of that afternoon. If it is real, look first at what councils lay by for quays and at ground that is staked before a line begins.
- **What heard hope costs the cool country** (planet 5, 48,-20; six kinds of luck, 1750 to the end of 1754; 25 December). With it 74 fewer works stand of 1,126 (fewer in all six), and on the mean of the year ends 6,100 are hungry where it was
  4,400 (more in five of six); those alive do not differ from luck (1,100 fewer, spread 2,800). That is what it is meant to do: they hear that works disappoint, and found less. The cure is `true_sums` and not deafness. On planets 3, 5 and 7
  nothing of it is to be seen. `cost::part_had` as it is since that piece may add to the hunger (1,100 more, spread 1,400: not decided). What halls reckon with (`WareLine::going`) was suspected of it and is not told from luck.
* **What is kept** (24 December; `iso-run stores`, treaty **How much is kept**; planet 7 is `--quick --number 7 --cut 120,160 --before 0`). Thirteen guesses (`LARDER_WEEKS`, `HOARD_WEEKS`,
  `SPOILS_A_WEEK`, `KEEPS_BY`, `CUSHION_YEARS`, `PURSE_YEARS`, `LAY_IN`, `SAFETY` and `PURSE_WEEKS` twice each, `ON_STOCK`, `LEND_ON`) gave way to one sum and twelve of
  its own: four of what one has heard of shortages in general, five of a hunger and how it is remembered, `IN_A_HURRY`, `ENOUGH`, and `STEPS_AHEAD` in `people/making.rs`. So there is one rule now, and hardly fewer guesses.
  **The dinner is not in it.** The piece was built and measured with people really eating; since main has taken that out until the country feeds itself, it is out here too. Beside the main of 24 December, 23:00, the
  piece changes little without it: 195,000 alive at the end of 1751 with it and without (four kinds of luck), 477,500 and 476,900 after the first year from 1900 (three), 862,400 and 862,500 after that from 1990 (two).
  Everything that follows is with people really eating, on the main of 21:30. **More people live by it.** End of 1751, eight kinds of luck: 167,700 without and 172,400 with it, more in seven of eight; four of
  these eight were tried on this ground for the first time by the second reader (169,200 and 172,500). With the mend that follows, four kinds of luck: 169,300 without the piece, 175,900 with it before the mends and 174,500 after them. After four years, two kinds of luck: 154,300 and 169,800 without, 172,400 and 175,500 with it. The country shrinks either way, for people have no coin for the corn beside them.
  **That the price of corn swings less is not sure.** The spread of its logarithm over four years was 0.79 and 0.54 without and 0.34 and 0.38 with it on the two kinds of luck it was built with (on the ground of the afternoon). On two new ones it was 0.89 and 0.40 without, 0.52 and 0.37 with it, and 0.75 and 0.40 after the mends; and a version that
  let the works begin with less on the first day had 1.10 and 0.53. Two or three weeks at a hundredth of the price make half of such a figure, so look at the course as well. It was never more than without the piece by much, and from one week to the next it moves about as much as before.
  **The first year from 1900 was worse for it, and why is found.** 443,900 alive without and 439,400 with it (four kinds of luck, fewer in three). The one sum took off the coin that a works needs what its stuff would bring in a hurry, also the stuff that it only meant to have; and it asked for no coin for
  the week that comes. So by the end of the year nearly two thirds of the works, by what they lay out, kept nothing, sent all of it up to their owners once a month, and were neither helped by them nor lent anything, since both go by a part of what is kept. With that mended 448,800 were alive.
  In 1990 the first year is no worse (planet 7, two kinds of luck: 853,700 and 870,800 without, 849,600 and 873,100 with it; the hungry go up in one and down in the other); on planet 5 24,700 were hungry where it had been 7,100, one kind of luck, not looked into since. **The first day of the works** still
  has the coin of eight weeks (`FIRST_STOCK`), though they keep two or three; what is over goes to the owners in the first month. To let them begin with what they keep was tried and taken back: it took five weeks of their outlay in coin
  out of the country, and 2,000 fewer lived at the end of 1751. It belongs into the plan of the first day, which would have to say who has them instead. Of stuff they have what they keep since 25 December (`works/edit.rs`, `stand_up`).
  In the judge's trial country, where the hungry are fed, it lives as long as without the piece (some 201,000 after five years). What is weak: (a) *Homes would have
  eight to fourteen weeks of corn and have two or three*: there is none to be had at the usual price. When new corn comes in the region holds six to seventeen weeks of the least, seed and
  the beasts' corn among them; Saxony had one, England one to three. It was no less before. (b) *What is remembered* is what the market gave (`cost::runs_short`), and short is less than three quarters
  (`ENOUGH`): whoever pays three tenths more for a year remembers nothing of it.
  (c) *The hurt of a dear week* goes by the part of the purse that a want takes. Corn is only 13 to 20 in 100 of what homes lay out here, so doubling it hurts 2.7 to 5 times, and near 2.2 nobody keeps any.
  (d) What the usual price is followed the last three years, so in a dearth of some months the dear price became the usual one; since 25 December it is what people remember of ten years (`WareLine::long`). (e) *A works* thinks of
  everything it takes as if it alone could fail, and of a lost week as lost, though a mill that stands idle two days in five could make it up. (f) *A house or a mill* that could be sold does not count
  as coin; goods do, for six tenths (`IN_A_HURRY`). (g) Farms no longer sell by the calendar (treaty **What a sack is worth that is kept**). (h) *Banks* keep their till by a rule of their own, and councils keep nothing. (i) It costs some two milliseconds a day on one thread, of about ninety (`people` 13.4 and 15.3 without and 15.0 and 16.3 with it, `works` 2.1 and 2.5 without and 2.8 and 3.1 with it).
  (j) *Two weeks of bread and rent* (`KEEPS_BACK_WEEKS`) are still kept back beside the drawer, a second answer to the same question, and what a house pays of its stock with coin of its own (`OWN_PART`) is a third. (k) *The memory of a works* fades in ten years, whoever works there. (l) *What works and benches ask for their
  stores* is counted by the market among those who went home without, so a town that fills its shelves takes that for a shortage.
* **What a yard cannot carry** (25 December, `trade/carrier.rs`). A carrier with a last plank of a barge kept his loads for fourteen years, where one without any handed them to the next town.
  What his family itself can drive goes on any day now (`look_over`). That he buys carts and hires hands for what waits at his door, and not only for what he carried last month, sounds
  right and was tried for five years on planets 5 and 7 with two kinds of luck: the roads carried an eighth less, so it is out again, and nobody has looked why. Towns just founded still
  say that loads wait for hundreds of days (Broadholt and Eadforce on planet 5, up to 1,500 on the mean of a year).
* **Every need has more than one way** (24 December, by whoever saw to it). (a) What still carries much: a land without clay goes
  without 253 goods, one without limestone without 187, one without building stone without 183. Every region that planets 7, 1, 2 and 3
  offer has all three. Of small ores only chromite with platinum sand is left (jet engines, and so airliners). (b) `ward_care` still cannot be begun
  in 1750. (c) Horses in front of carriers' carts and the teams of the farms eat oats and nothing else, so a land where no oats grow
  has them dear; coaches and posts have a second fodder. (d) A thing that is bought by councils (school laptops, scanners, carts for
  night soil) or by families for a bench at home is no first outfit yet: `state` and `people/making.rs` buy it as they wear it out.
  (e) A works that waits for the whole of its outfit lives on its coin meanwhile, and one that founded for servers which nobody makes shuts
  when it has none left. (f) In a country of 1950 warm water lies in the streets of half of the towns. In history that was so in few
  countries then: the first day goes by what would have paid by that year, and nobody was too poor in councils or coin to begin.
  (g) The generations after 2026 (`knowing::AFTER_TODAY`) are guesses in kind as well as in number: layered solar cells, stacked chips, three steps of
  AI models. (h) Pits are now opened under other towns for the works that want their ore (borax, fluorite and barite were seen), but several
  firms that begin in one spring each dig a pit of their own, since none of them sees what the others have only begun; and they close
  with the works that they were dug for. (i) Bones broken or ground for the fields, as in Yorkshire
  before 1842, were taken back: what falls off beside something else has no more of itself, and the plan of a first day in 1850 bid for
  bones until they cost fourteen million hours a tonne, with no potatoes in the ground. They still go into superphosphate, glue and
  matches. Whoever mends the plan (`works/usual.rs`, `new_and_plain`: a part of all goes by the old way whatever that costs)
  can put them back. (j) The rounds of that plan (`world/begin.rs`) stopped as soon as the ground was let for as much as there is of it, three times running.
  In 1900 that was so after five rounds with orchards everywhere and no corn, and in a trial more than half of the people were gone within a year. Now they
  go on until the fields bear half of what is eaten. And people were parted between fields and towns by a plan of fourteen rounds, in which the fields of 1950
  bore an eighth of what is eaten: so a seventh of the hands were lacking there from the first day. Now that plan goes to its end as well, and the
  second goes on from it. (k) For some ten rounds nobody grows corn at all, since wool, tallow and eggs fetch thousands of hours by then: the plan finds its way out by itself, but whoever
  mends the prices of what the ground limits saves a third of an opening. (l) Smoke is never washed: a station that does it pays more for its coal and its limestone than the gypsum
  brings, and no law asks for it (`flue_gas_washing`). It belongs to the laws on foul air. (m) Current that a recipe names itself (`electric_kwh`: light, chemistry, but also the
  sorting machines of a post office) still stops everything: without current a post office of 1950 sends nothing. What hands can go on with is what stands as `power_kwh` and the work of
  helpers.
* **Where the coin lies** (24 December, `law_and_offices`, on the main of that evening; `iso-run upheld --purses` prints it, and the page of money shows it; small regions of planets 5 and 7, two lucks each, `--cut 120,160 --before 0`). It is why more than half of all families have nothing to spare for lessons or a
  doctor. On the first day families and farms hold seven tenths of all coin; three years later 14 and 30 in 100 on planet 5, 27 and 41 on planet 7, and 54 to 78 families in 100 have less in the purse than a month's bread and rent. 36 to 53 in 100 of all coin lie
  in the purses of things that are being built, and 15 to 32 with merchants and banks. What is being built is houses: 10,500 rows of log cabins, cottages, sod houses and houses on posts on planet 5
  and 7,000 on planet 7, and most of them have stood still for 500 to 900 days for want of sawn timber, doors and glass, with nearly as much coin in the purse as they still need. (Before `own_roof` the menders' yards held another £80,000 to £120,000 on planet 5
  for orders that they could not work off; that was not looked at again.) So it is not lenders that are lacking (`coin_at_work`) but boards and nails. (Since 25 December nobody begins a house for which he could not have the doors in time, and a hundredth of all coin lies in houses: see *Houses to let*.)
* **Banks** (the same day): a small region of planet 5 or 7 has one bank or two from 1750 to 1753; planet 7 of 1900 still one, and planet 5 of 1960 two, which lend by agents in the other towns (£39,000 and £62,000 in the first year). Each owns some £10,000, so to one name it lends £2,500 at the most. At the end of 1960 on
  planet 5 18 borrowers had loans of both banks, a slaughterhouse for £23,900 among them; before, none ever had. As long as the law caps interest at five in a hundred nobody rides to another town to lend: a loan there would have to bring what the ride costs. (In one trial they rode for nothing, and within three years the coin was gone from the till at home.) More houses that take savers' coin are what is lacking. On planet 7 with the first luck the only bank loses what it owns on half built houses: it shut in August 1752 here, and on `main` it had lost more than half by December; with three other lucks neither lost anything.
* **What `law_and_offices` left open** (the same day): (a) `sea_cable` and `radio_telegraph` let telegrams and calls go to a town to which every way goes over the sea (`wire.over_sea`, `knowing/hearing.rs`); no trial region had two such towns, so nobody has seen it. A wire still needs no poles between two towns on the same land.
  (b) Nobody insures a house, a ship or a harvest, so `banking_insurance` is bought by banks alone. Whoever buys land or a house pays for the deed (`state/deeds.rs`); whoever inherits, marries or lends on a pledge pays nobody. (c) A family that borrows on its field has been seen (1 to 5 loans at a time in an ordinary run, £12 to £170 each). It pays in one sum when its corn is sold, and is given time once; after that the lender has as much of the field as it owes. With the harvests of two years taken away by an edit four families lost 0.5 to 13 ha for £17 to £50 each
  within three years on planet 5; in an ordinary run of three years none did. (d) New land has neither council nor government in its first fifteen years on planet 5: its 4,000 people do not grow in number, and the largest town would not keep a clerk. Whether they live is luck: at the end of the third year, over fourteen kinds of it, between 2,500 and 4,200 are left, 3,560 on the mean, and 3,600 on `main` of the evening (2,300 to 4,100).
  With sellers who reckoned to lose a fourth of everything that they let go on trust, which was a slip, it was 3,940: so bread and seed sold on trust have a part in it, which nobody has followed. (e) An old country of 1960 begins with £138,000 in the government's chest and only half of the clerks that it needs, and has spent nearly all of it by April (planet 5, one luck). Since it pays its own desks first it recovers: clerks see to 0.5 of its dues in April, 0.9 in September. Its schools do not: 20 in 100 town children have a place at the
  end of that year where `main` of the evening had 37 (and 45 in summer both), for a town is paid for the teachers it has and a tenth more, so one that has lost them for want of coin hires them back slowly. Why so many teachers leave in the first summer was not followed.
  With the food of 25 December the same year has 7,300 to 12,800 hungry of a million from July on, where `main` had 390, and planet 7 from 1990 has 2,200 where `main` had 170 (one luck each; as many die as on `main`). Since taxes and relief go as far as the government's clerks do, a country that opens with too few of them is poor and gives little for half a year: of 7,400 hours a day of clerks
  on the seventh day 5,300 are left on the 28th, while the government offers a clerk 0.009 to 0.010 pounds an hour, has 70,000 to 100,000 pounds in its chest and gets nobody. If it needed a third as many clerks 300 would be hungry. Two places to look: why the clerks of the first day leave it (as on `main`, where nothing hung on them), and `Hall::took_on`, which halves what a hall
  offers as soon as anybody at all comes. (Lowering it only by the part of the gap that was filled had all clerks there by September, but made teachers dearer under a school act and brought no more of them, so it was not kept.)
  (f) The laws whose answers move nothing in 1750 (interest, holidays, work kept for people, what owners owe, loans on houses) have a sum as soon as there is something to count: in 1900 only holidays have none, which were free by custom already, and who has a voice, which moves no coin.
* **Banks, notes and prices** (24 December, by whoever built them, and by whoever checked them). (a) That every bank shut within two to
  six years was the pay of its clerks, and is mended: with the usual givens the two banks of the small region of planet 7 stand from 1750
  to the end of 1763. Now they mostly have no clerk at all: they want some 300 hours a day, one for each of a thousand small loans, at up to 0.15
  pounds, and an hour of a clerk cost more (seen before `schooling`; in June 1751 the one bank of the small region that lends hired its clerk at 0.0086 since). Nothing is worse done for want of
  them, though a bank whose ledgers nobody keeps should lose by it. And they lend less every year (£100,600 in 1754, £22,000 in 1763, with £325,000 in
  one till), since thirty hours of a clerk at that wage are more than five in a hundred of a small loan. (b) An attorney opened a bank by himself in January 1755, in a run with
  a law of ten in a hundred; under the law of five none was seen to. (c) Savings can be put only into the bank of one's own town, though its
  notes pass in towns round about. (d) Only families, merchants and works bring notes back when a bank is talked about; farms,
  councils, builders and the government keep them until the doors are shut. (e) Whoever is called on for the debts of what
  he owned pays out of his purse, month by month for six years. His houses and his land are not sold for it. (f) Where the
  law lets lenders ask owners for as much again as they put in, what was put into a firm is guessed (`Called`, half of what was
  lost), since nobody writes it down; for banks it is known. (g) A maker looks at the mean price of his town, not at each of his rivals'
  doors, so in a town with two very unlike sellers the dear one learns slowly. (h) A house that opens its doors again
  has little of its own and may shut them within weeks (seen once, 35 days). With one bank in a region it has nobody to keep
  a balance with, and most of the region's coin comes to lie in its till: £64,000 of £150,000 that it had in one run. (i) One price that
  farmers cannot get rid of: oats at some £1,700 a tonne were seen in one town for months before raw goods answered the heap
  (`Habit::of_the_day`); prices of raw goods that only crumbs are sold of can still run far off. (j) An attorney has next to nothing to do
  where he is the only one: in June 1753 four of the five that were looked at in the small region minded no loan at all, and Figcote's minded five of 54 pounds together, while 41,000 a month
  were asked for there and nothing offered. A family lends only what it has beyond half a year of its income. Landlords there take in 3,700 pounds a year and have
  540 to 750 in the purse, so none of them ever has any to lend. What neighbours lend one another (17,000 pounds in the region) they lend in the two towns with a bank.
  Who saves, and how much, is for `households`. (k) Where no other bank has the coin for its ledger a dead bank is wound up for as long as its borrowers pay:
  one that shut in May 1755 was still not done at the end of 1763.
* **Masters in their own shops** (25 December, `own_masters`; `iso-run run --works` says how they live, what small shops end of, how many are handed on and how many are opened beside others). What is weak:
  Ten years on planet 7 (`--cut 120,160 --before 0`, lucks 1 and 2), counted by the second reader after the mends below, beside main of the same morning: 220,400 and 219,600 people for 218,700 and 218,000. A country of 188,000 opens with 1,050 small shops
  for 300, since things that are also made at home are made in shops as well, and has 900 and 900 at the end for 920 and 870. 694 and 651 of them shut in the ten years, for 1,278 and 1,089, and of other things: 514 and 460 because the family gave them up for something better, 82 and 59 because they could not pay
  and nobody brought coin, 51 and 62 because nobody came after the master, 10 and 7 for want of stuff; on main 475 for want of stuff, 289 and 211 without an heir, 247 and 143 without coin. That is 7 in 100 a year, and 5 change hands, nearly all of them after a master who has died or rests; Preston had 2 to 4 and 12 to 14 (`comparison/reading/markets.md`). On planet 5 1,029 and 1,063 shut for 1,387 and 1,725, and 1,430 stand at the end in both for 1,120 and 1,460 (339,300 and 340,200 people for 336,900 and 336,100).
  **What the second reader found**: a shop was judged by its last thirteen weeks, so whoever pays for flax or pigs in one season and sells in another gave it up in the wrong one. Of 716 given up in four years 551 had left more in the year than anything else would have, and the next family of the trade
  took on 514 of them the same day; so 22 to 24 in 100 changed hands. It is judged by a year now (still a sixth of those given up on planet 5 were good ones by the books of the works, dried fruit above all). What came from home was not taken off what a shop leaves, and whoever thought of taking one on held the year's coin against the hours of that one day.
  On the first day a master gives his shop 11 hours a day and has 1.4 hired hands; ten years later 3 hours and half a hand, since stuff is not to be had and shops stand still. In June 1753 benches at home still make 70 in 100 of all shoes and 95 of all tools (the page of a good says it). Before the mends 18 and 17 of 227 and 246 works that could not pay at least once in ten years failed more than three times, for 99 of 231 and 67 of 176. A day takes 4 in 100 longer to reckon.
  (a) A row of small shops is one purse, one store and one price, so a master who is good at it or a drunkard is not to be told from his neighbour, and in a bad week all of a row
  stand still a little and not one of them wholly. (b) There is no clothier who brings yarn and fetches cloth. The rule by which hours go where they bring most is there (`people/making.rs`, `people/shop.rs`),
  goods on trust let a spinner have wool before she has paid for it, and a works can be founded for anything that is made at home. What is lacking is a ware: hours between two meals, in one's own kitchen, by trade. Only hours that somebody could leave the house for stand on the
  market for hands (`working::offer`), so a master has to pay for those, and rent for the room. With such a ware a works for yarn or linen would need neither rooms nor wheels of its own, and it would be the clothier. (c) What hands make at home a master can have made by hired hands in rooms (`with_hired_hands`), and after ten years two in three of all small shops do
  that: clothes, shoes, linen, sugar, tools, woollen cloth. In four pairs of four years homes used 1, 3 and 1 in 100 more in 1751 to 1753, and 0.1 to 0.5 in 100 more people were alive at the end; that is not above the noise. A charcoal clamp and a field kiln get rooms by the same rule, for the facts do not
  say what is done under the sky. (d) **Merchants pay rent now, and some cannot.** They never had rented a room, because one had to have been let once before anybody knew what it costs (`trade/purses.rs`, `rent_rooms`). Since shops rent some there
  is a price, about 0.18 pounds a month, and merchants rent some 2,000 rooms in a year. Of their houses 193 and 304 could not pay in 1751 to 1754 (planet 7, lucks 1 and 2) for 70 and 162 on main; without any need of rooms it was 112 and 174, and it is 165 and 175 since only what goes in sacks, boxes and barrels wants a roof
  (`Good::under_a_roof_m3`; coal, timber and stone lie in the yard). So rent is a part of it. The rest nobody has looked for: 90 and 77 houses stand after five years where it was 108 and 88. (e) A journeyman's bed and board is only a tenth of his wage in the
  country of 1750, where Campbell has a third (`comparison/reading/spending.md`), because a trade is paid some three times what common work is. So few live in. (f) What the masters of a trade have against somebody new is one figure, how much there is to do in their shops. They have no hall, no
  fee and no quarrel with the next town. (g) A shop of one's own is bequeathed whole to one heir. Nothing goes to his brothers. (h) Dealers are not asked for coin for a works. They hold 56,000 to 109,000 of some 500,000 pounds (planet 7, 1750 to 1753, `iso-run coin`), and by their own sum all of that is for stock and for the weeks to come; of what
  is beyond they pay a quarter to their owners every month (`trade/purses.rs`), and these are asked like anybody. Whether a house should keep as much is another question. (i) Nobody knows whose son somebody is: whoever lives by the trade in the town and was born twenty years or more after a master who has died counts as his child and has the shop for nothing (`people/shop.rs`, `hands_on`), and only somebody nearer in age pays for the
  benches. So a journeyman hardly ever pays: of 135 shops whose masters had died or rested in four years on planet 5, 120 went for nothing. (j) What wants a roof goes by how a carrier charges for it, so nails, looms, hides, lathes and cardboard lie in the yard beside the coal (`Good::under_a_roof_m3`). (k) Four numbers stand in rules without a name: half of
  what was asked is enough for whoever takes over what has failed (`works/ending.rs`), a bill without walls is a twentieth of the whole at least (`works/prospect.rs`), a boy more comes in four months (`works/masters.rs`), and a hired roof is never worn by more than half (`works/year.rs`).
* **Small works: what they end of** (24 December, `on_credit`; looked at in the middle of planet 7, `--cut 80,100 --before 0 --luck 1` to `4`, with
  `iso-run run --works`, which says how works stand and counts what every one of them ended of). Goods on trust did not keep more of them: 107 stand after five years with it, 111 without it
  (`--given cost::given::STANDS_OUT=0`) and 100 by the program before it, the mean of four runs each (from run to run it is 75 to 145). In the larger region (`--cut 120,160`) they go from 337 at the end of 1750 to 201, 189 and 257 at the end of 1752, 1755 and 1759. Fewer shops close (484 against 585 in all), above all fewer for want of something to work up (119 against 207), and fewer are opened. What had emptied their purses was something else. Shoemakers had paid
  1.4 times what they sold for to hands who sat there, while thread, tools or leather were not to be had. Small shops pay by the piece now. Of the shops that ended 40 in 100 had ended for want of coin; it was 18 with that alone changed, and 5 when only those are
  counted so who still meant to make something. Of the rest 35 in 100 find nobody to buy what they make, 25 look for something for months in vain, and 25 have an owner
  who gives up or dies. (a) What is not to be had is mostly small: thread, tools, barrels, sawn timber, rags. Nobody's bench made it, though thousands of hours were idle (mended for the most part on 25 December, `at_the_bench` below). (b) What nobody buys is mostly made at home for less:
  shoes from a bench sell at 0.04 to 0.06 where a shop needs 0.09, because hands at home reckon their hours at next to nothing. (c) A shop had no master who worked in it himself, and all its hands were paid every Saturday (mended on 25 December, above).
  **Counted again by the second reader** on the same region, with later beginnings and the mends below merged in, four runs each: 154, 118, 100, 94, 116 works at the end of 1750 to 1754
  with trust and 153, 124, 107, 94, 98 without; 524 shops closed with it and 474 without, 138 and 103 of them for want of something to work up. That is the other way round than above, so neither the number of works nor of
  what they end can be laid to trust by four runs. Nor to pay by the piece: with small shops keeping their hands as mills do (one trial, four runs) 93 works stood in place of 92, and 28 shops closed for want of coin in place of 11, of some 500.
* **Goods on trust, what is weak** (24 December). (a) Families are bad payers: they pay some 67 in 100 pounds on the day, works 99, merchants 81 to 84, and farms lose 9 to 12 in 100 of what they let out, where books of the time say one to three
  (from memory). Some are benches that buy something large (meat on the hoof, tallow, timber) and have eaten the coin when the bill comes, but the largest bills that stand unpaid are for fuel and light on the slate, of labourers and servants with an empty purse. A seller remembers it and asks more of families for it, and sells them nearly as much all the same: a bench pays the dearer price as long as it leaves something. (b) Whoever has been given time and still has things
  worth more than he owes is given time again and again; nobody takes goods in place of coin. (c) Of small works' coin, stock and claims some 7 to 18 in 100 is owed to them, against 37 to 47 around 1700 (`comparison/reading/trust.md`).
  They sell mostly to families, who pay on the day unless the purse is empty. (d) Builders, councils, carriers and the government buy nothing on trust, and a timber merchant of 1750 lived by builders who did. (e) Bills are passed on only
  above the smallest loan (5 pounds) and only where a bank or a neighbour with coin is. (f) Nobody draws a bill on a house in another town. (g) With more to buy with, prices of corn could be driven up in a lean year; four pairs of runs showed no such thing beyond the
  noise, which is large: the hungry of one year go from 30 to 14,000. (h) Nobody remembers a loss longer than the debt: once it is written off, or the shop has its next owner, the same sellers let the same shop have goods again next week, a fifth of what an old
  customer gets. One firm failed fourteen times in five years, seven times since a works fetches on trust only what it has hands for. (i) A seller takes half of what the plant cost for something that he could hold on to; the bank reckons what the same works would bring, often
  a few pounds. (k) Merchants pay 53 to 81 in 100 on the day, and a merchant whose load does not sell leaves thousands of pounds behind. (l) Bills are hardly ever passed on: 170, 0, 6 and 155 pounds stood so after five years. (m) A bill runs 60 to 180 days in 1990 as in 1750.
* **What a family asks for the corn it sells (24 December, for whoever merges `harvests`).** Watched with `iso-run ways --quick
  --number 7 --cut 120,160 --before 0 --to 1751 --quiet --stall maize,Stenwood` after `money`: 5.93 pounds a tonne on 4 January, 1.53 on the
  25th, 0.25 in May, with 5,760 t offered and 160 sold in the month. `people/own.rs` `sell` asks parts of the last price. `harvests`
  puts the work of threshing and carting under it, and since 25 December it asks no less than the sack is worth if it is kept (treaty
  **What a sack is worth that is kept**), like the great farm. What is still lacking: what it is worth in a beast of its own. And
  whether anybody would rather eat maize at a pound than oats at twenty is for `households`.
* **Coin stands still (24 December, for `money`, `true_bills` and `first_morning`).** Seen in twelve years of the small
  region of planet 7 (`run --quick --number 7 --cut 120,160 --before 0 --to 1762 --books`): there are 602,000 pounds in
  the country, and of twelve banks nine let their savers wait. The largest has lent 248,000, 113,000 of it given up for
  lost, and half a pound in its till. Nearly all of what is lost lies in buildings that stopped: a foundry stands in the
  books with a bill of 2.3 million pounds and nothing done, a printing works with 449,000 at 82 in 100. So people have
  savings they cannot spend, and in one of two runs through twenty unseen years hardly any coin changes hands at the end.
  36,800 of 85,900 houses stand empty.
* **What a household does with a shilling and an hour** (24 December, `people` shelf, purse, using, hours). (a) **Cloth is
  wanted now, and less of it is made than wanted.** The plan of the first day gives the wheel and the loom their work again. In
  a region the makers used to fall away within months: weavers waited for the milk in which linen is bleached, and eighty-five
  groups doubled thread that nobody spun. Both are mended (`making.rs`: what wears holds up nothing; a bench makes its own stuff where
  nobody has it for a sensible price, and reckons with what can be had). In the small region of planet 7 people buy half as much
  clothing at the end of 1750 as the plan has, at twelve times its price, beside 40,000 hands who look for work. A group
  sits at several benches since, and a part of those at one leaves it at a time. (b) The
  weights of the wants follow from budgets that were read, but at prices of a unit of which only those of food were
  read; the rest are from memory. The shares in a game follow what things cost there: drink costs a sixth of its true
  price in work and takes one to three in a hundred and not eleven. (c) How soon somebody tires who has only the least (`TIRED`, `RESTED`) is from
  memory of Fogel, and it makes hunger worse: whoever eats too little earns less. (d) The split of the gap in women's
  pay between strength and closed doors (`WEAKER`, `KEPT_DOWN`) is half and half by choice. (e) The women of a group fall back
  on a trade of their own now (`Group::hers`) and crowd into those that ask for little strength; that this presses the pay there has not been
  looked at over years, nor how much of `KEPT_DOWN` it makes needless. (f) What a clean house does for health
  (`CLEAN_SAVES`), a hot dinner for the table (`HOT_DINNERS`) and a good table for the sick (`TABLE_HELPS`) are guesses; no run has
  been long enough to show them. (g) No stove but those three takes a fuel of its own; peat and brown coal have only the open fire. (h) **Beer is drunk less than before**, and
  not more: the plan of the first day has 9 kilograms a head where it had 47 without this piece, since the table and the coat take the coin. In June 1750
  the largest group of the small region meant to give half of its purse to drink, because tea was the only one on sale: a want that is soon met
  (`sates` 2 for drink) takes more of a purse the dearer it is, and nothing says that it can be done without. (i) **Nearly half of the rooms stand empty on the first
  morning**, 474,000 of 1.12 million on the whole of planet 7, where it was 1 in 100. `towns` lays out nine rooms to ten people (`ROOMS_A_HEAD`), and people want six, at
  200 hours of work a room (`FIRST_ROOM_HOURS`, from memory). At 85 hours they want as many as stand, for 7 in 100 of a labourer's purse, which is what
  the page has. The plan finds the rent of a field and not that of a room: it should. (j) **The year of work shortens from the first month on**, by some eighteen hours a year in the
  small region (2,668 to 2,577 in five), and Mondays off grow from 32 to 40, where the sources have them go until 1800. An hour's pay buys about as much worth as an hour of
  rest there, and people go out for it at 1.7 times that (`TOIL`). (k) **What the ground leaves is dear in the plan and reaches nobody.** It is 1,070 hours of common work a hectare farmed on the
  whole of planet 7, 240 without this piece, and England paid some 280: people want meat, and meat takes ground. But those who own stand at the least that the plan allows them
  (`works/usual.rs`, two in a hundred of what the others earn), at four pounds a head; it was 75 before the harvests came in, and is 10 without this piece. (l) A purse that does not reach
  for the least is planned to half as much again as it holds: bread for all of the coin set aside for it, and bacon beside it. (m) More than half of the clothes in the plan are of skins.
  (n) The year of work has been watched through three centuries on its own only (`iso-run purse --hours`), and in a region for five years.
* **who marries, what people die of, who moves** (`people`: couples.rs, dying.rs, moving.rs, season.rs; 24 December;
  `iso-run lives` prints all of it by the year). (a) A couple belongs to one group, and a group to ten years of birth. So
  a husband five years older than his wife stands in her group or has none: the counts are right for a town and rough
  for one group. (b) Nobody dies of "work" by the site: a man is as likely killed in a clay pit as in a deep coal mine
  (`killed` in facts/people/trades.toml is by trade). (c) The four numbers of a famine (HUNGER_KILLS, HUNGER_BITES,
  HUNGER_BREEDS, HUNGER_WEAKENS) were fitted by hand to Ireland, Sweden and a guess, with what people ate then from memory.
  Where some have nothing at all to eat, as in the small region, hunger itself still kills far more of them than its fevers do.
  (d) Coal is counted where it is bought: a works that burns coal of its own firm's pit, and a power station, smoke
  over nobody. (e) Tobacco is smoked at some eight kilograms a year for each grown person, five times what England had: it is
  the cheapest pleasure on the shelf. The rule for its deaths is right for a kilogram and will show it. (f) Those who come
  hungry by road are taken in by whichever household does common work; there is no poorhouse and no begging, and the
  parish has no say. (g) What people who sail take along is their share of the purse, at least the price of a passage. What they
  own in shares and houses stays with the others of their group. (h) Not seen in any run: deaths lowered by newborn wards,
  serum or midwives (no goods). With all of medicine known long before the first day, cigarettes and safety at work were seen to act.
  (i) The hungry who sit round a market cross are drawn by the mean of the last twelve months, not by who came this month. (j) When land goes to another market its
  people take their year along (`Counted::take_from`), but not their kin: the old town keeps the whole list of who went where. (k) Births
  stand at 34 to 42 in a thousand and 5.1 to 6.0 to a woman over fifteen years, above England's 34 of 1750: `ready` stands at 1.3 to 2.4, since people reckon as
  living far better than as children in the first years. (l) By 1930 the ideas leave 0.31 for the small if people have all of them, where the head of
  facts/ideas/health.toml aims at 0.4: the childhood vaccines stand under one date, 1923, and most of them came after 1950.
* **School, and the learned half of the country** (24 December, `schooling`; `iso-run schooling` prints lessons, trades and who pays for
  study, month by month; all on the small region of planet 7, `--cut 120,160 --before 0`). Lessons were sold in every month that was looked at from 1750 to 1754 under four kinds of luck, mostly 1,000 to 5,000 pupil months
  in thirty days with about as many asked for in vain, where they ended within a year; the plan of the first day has 3,000. They thin out later, under one kind of luck to 350 to 560 from 1767 to 1774 and under another
  hardly (1,800 to 5,300). It is not that parents wish for less: from 1766 on two in three of the months that children should have are in families whose purse holds no more than the bread and rent of the next weeks
  (`buying::keeps_back`), where it was one in five in 1753, and those do not come to market. Why so many purses run empty in the 1760s is a matter of money and was not followed. What is left: (a) **They come and go.** A whole group sits at one bench and holds it, after its first four
  months, against the best that might be hoped for elsewhere, which is ten times what anybody really gets (`making.rs`, `choose`, the branch by the cube). So a dame teaches for some months and the next
  one begins some weeks later, and in May 1750 only 330 to 2,000 months were sold. Who keeps a bench is `leaves_its_plan`'s. (b) **A school act teaches at once and builds slowly.** Since `law_and_offices` children are taught in the churches of the town and its
  villages from the month in which an act is passed, by teachers whom everybody pays: with the act of 1921 set in 1750 there were 1,560 teachers at the end of that year on planet 5, where there
  had been 39, and 18 in 100 of the town children had a place; 27 to 44 in the four years after (one luck). Twenty-two years of it on planet 7 made 36 in 100 readers of 17. The taxes are then five to ten times what they were in 1750. The
  houses still take years: what holds them up is timber, glass, lime and doors that nobody sells. Nobody has followed a child from there to a clerk's desk. (c) **Nothing values reading for itself.** Parents weigh what trades pay
  and what they had themselves. Without a law 16 in 100 read in 1750 and 19 in 1774 (one luck), where England had half of its men from the start. (d) **Doctors** have a good of their own since `law_and_offices` (`doctors_visit`), so a visit has its own price and is no hour of a midwife. Families have little coin for them (see **Where the coin lies**), but they no longer die out: of 131 on the first day of planet 7 there are 63 to 142 in the
  sixteen years after, with some 150 learning it, since somebody who has read enough sets up as one where the last has died and is asked for in vain (`people/working.rs`, `calls`). Nurses go the same way, only slower: 1,245 on the first day, 98 after twenty-five years of that act and 118 without it. (e) **Engineers**: a works founded or opened with a new way of making wants some (11 of them in 1900, 67 hours a day), and
  ten people had become engineers a year later; then those works stood still. In 1750 no works is large enough. The plan of a later first day has no engineers, scholars or students. (f) **One student** went from a country
  with schools put down by hand in 1870 and all places paid, and was a chemist in 1877 (seen with an earlier program of this piece, not tried again). More would go if anybody hired what they learn. (g) A council is paid for the teachers it has and for the roofs over them, and its rate counts on what comes in (`law_and_offices`). (h) **Clerks**: nobody learns a trade of some years any more for what might be given for a thing that no neighbour lives by, so the
  copying of books no longer draws them; and presses are founded within the first year on both planets. Some 1,100 of 1,370 who live by it have work after six years on planet 5, and 780 are learning. (i) **Beside the program without it**
  (no law, `main` 0.12.0, lucks 9 to 12, which nobody had used before): 222,700 people at the end of 1760 where it has 223,700, single lucks from 220,500 to 225,500 on both sides, so neither better nor worse. Two famines of earlier versions of this piece were never followed to their
  cause. (j) **High schools**: of a year of children at twelve as many go on as have had the first school whole (`learning::in_high`), so 50 to 240 months are asked for in thirty days without a law, nearly all in vain, at 1 to 5 pounds a month: a tutor has to be a teacher by trade. Who sits in
  the high school of an act was not looked at. (k) Guesses that carry weight: SPARE_STUDY (evenings are half of all study in 1750), PATRONS_GIVE, HANDS_AN_ENGINEER, FINDS_THE_REST, CALLED_A_WEEK.
* **Houses to let** (25 December, `houses_finished`; `iso-run housing` prints all of these figures, `--towns`, `--kinds` and `--rows N` more of them; small regions of planets 5 and 7, `--quick --cut 120,160 --before 0`).
  On the main of that morning (`2f3d0d0f`, means of lucks 1, 2, 5 and 6) 122,600 houses were begun in three years on planet 5 beside 74,000 that stand, and 59,100 on planet 7 beside 43,000. 7,500 and 700 of them were finished, 70,000 and 36,600 stood open, and 9.4 and 6.6 in 100 of
  all coin lay in them. Now 20,200 and 8,900 are begun, 8,300 and 2,000 finished, 10,000 and 4,900 stand open, and 0.7 and 0.9 in 100 of the coin lies in them. As many people live, and all have a roof. In the first year from 1900 it is 46,000 begun before and 4,700 now (planet 5, luck 5; 39,100 and 1,400 on planet 7), from 1990 on 94,600 and 10,800 (43,200 and 3,800); 0 to 18 were finished in those years before and 3 to 55 now, which is as good as none. England had 0.9 houses under way for a hundred that stood, and got 1.6 to 1.9 more a year
  (counts of 1811 to 1831, `comparison/reading/houses.md`).
  **Building to let goes by fits and starts.** In six of those eight runs there is half a year, and in two of them a year and more, in which fewer than twenty houses are begun in the whole region; then some thousands again within a few months. To 1757 (luck 5) it was 9 in all of 1756 on planet 5, and 500 to 1,200 a year on planet 7.
  Whoever would build hears that he would have his doors or his glass in ten years, or that nobody can say when, and all of a town hear it on the same days. It is (b) that has to be mended, and not the rule that says so.
  (a) **Why so many seemed to pay.** A room lets for some 1.1 pounds a year and has to bring 0.4 to 0.9; it costs 3 to 6 pounds to build. So by the sum a third more rooms than there are would pay, and nothing told a builder that nobody could finish them: a crumb that was sold counted as plenty,
  rows at a stand counted as no rooms, and lanes by the fields counted on the walk that they save, which no tenant pays for. (Three in five of the houses that are still begun are such lanes: 58 and 61 in 100 on planets 7 and 5, luck 1. Every field is looked at once a year, and there are many more fields than streets.) About 23 rooms were wanted in vain in a town with 64,000. The rule has changed and the sum has not: rents are still about
  twice what a room has to bring, and whoever fits numbers should look at the bill first. A cottage of three rooms costs some 9 pounds here; an estate steward of 1775 reckoned with 50 to 70 (from memory of N. Kent, not looked up).
  (b) **Doors and glass are what a town grows by.** 100 to 300 tonnes of doors a year at the best and 1 to 11 in a bad one are made in the whole region, and mending alone would take some 340 (houses standing, 0.27 t each, sixty years). What comes of them goes to fewer rows now: of the houses with doors a fifth is
  finished in three years, 270 of 1,560 on planet 5, where it was 170 of 39,000. All others that go up are of turf, which needs no door: 7,100 of 7,400. (c) **Turf houses to let.** No landlord in an old town built rows of them; whoever lived in one had put it up himself. One line in `facts/builds/homes.toml` (`for_oneself = true` for
  `sod_house`) says so. Tried: then 200 to 650 houses are finished in seven years and nobody begins one after the first, with as many people alive and nobody without a roof. It was left out until somebody makes doors, and should go in then. (d) **Orders do not reach the joiner.** Whoever hears that the
  line is long goes away, and only the rows that stand open and the menders ask. That he should order all the same, up to what a town needs that only replaces what falls, was tried: a tenth to seven tenths as many houses were finished, since the orders themselves kept the line too long. Real
  orders, with a day on which they fall due, would be another thing. (e) A plank door without glass, as a second way at the bench, was tried in the facts and changed nothing that luck does not. (f) **Timber holds up most of the rows that stand open** (planet 5, luck 5, end of 1751: 160 of 262 rows lack timber for
  the part at hand, 47 bark for the roof, 15 doors, and 42 have their stuff and wait for hands or coin). `iso-run housing --rows` and `stuck` name glass for a third of them, because they name the good of which least is there, also of a later part. A house waits for its panes as well; in life one hung shutters and moved in. That was tried in `building` (what is made of a clear stuff holds up
  no other part, and a house that lacks nothing else is handed over) and no more houses were finished, since the timber for the hearth was lacking too. (g) **Hardly anybody goes on from half-built walls.** On planets 5 and 7 (luck 5) 6,000 and 2,700 houses were given up with walls standing in seven years, and 357 and 25 were taken on; in the first three years next to none. Of a hundred who walk past such a row 97 would have to wait too long for doors or glass themselves.
  A half-built row is looked at once a year, by whoever walks along its own street, and taken on only by somebody who would build the same kind there; and the owner who sells counts on three tenths of what he laid out, which hardly anybody has ever been paid. (h) Rows of the first ten days of 1750 are the ones that stand open longest: on the first evening the plan has joiners at work, and
  a month later they have no glass. (i) **Whom the dearer or the cheaper room touches has not been looked at.** After seven years on planet 5 (luck 5) 324,000 people live on main and 318,400 and 321,300 with this piece (before and after a later merge), one luck each, and nobody has asked why. Rents there say
  nothing about the houses: they follow the silver that is found, 3.0 million pounds of coin against 1.9 and 4.3, and 0.86, 0.73 and 1.55 pounds a room. On planet 7, where the coin stays the same, a room is cheaper than on main though fewer are built.
* **A roof of one's own** (24 December, `own_roof`; `iso-run roofs` counts who rents, who owns, who has nothing over him, and what stands
  empty, `--towns` and `--kinds` in rows and `--where` with places to look at). (a) **Why so many rooms stand empty on the first morning:** a third of them, 219,000 of
  613,000 in the streets and lanes of the whole of planet 1. `towns` lays out nine rooms to ten people (`ROOMS_A_HEAD`), and by the plan people would have six, at 200 hours of work for a room and year
  (`FIRST_ROOM_HOURS`, from memory). With 85 hours one in a hundred is empty (small region of planet 7: 1,374 of 154,616 against 52,576). The rent falls within weeks, people take more, and after a year 13 in 100 are empty. Whoever fits numbers begins
  with those two. (b) **One room is like another in the market.** A family rents rooms and not a house, so a group can have half a room a head in ten streets; and what a cabin is worse than a cottage is one share of the rent (`CABINS_ARE_WORSE`). (c) **Which tract a family farms nobody knows** (`fields`
  holds ground by town and group), so a new house stands where houses are lacking most by the ground that families work there, and not on the very field that was cleared. (d) A house goes with the ground when it is handed down. When a
  hungry family sells a field it stays in it as a tenant, and nobody notes whose the walls are; it only builds nothing more there, for a tenant reckons with the years of his lease. (e) **Hardly a house from a mason is finished** (`ProjectWhat::Farmhouse`; small region of planet 7): 52 were begun in two years and
  every one stood still at a quarter done, waiting for doors and windows, which benches make 2.5 tonnes of in a month where builders ask for 125 a week. With doors, glass, sawn timber, lime and nails given to every town each month (`iso-run roofs --give`) 28 of 44 were finished in three years. The houses that landlords build wait for the same.
  (f) **What stands on a house.** When it is bought the rest is owed to whoever sold it, and after a year without a payment he has the house and the debt is done with. Whoever is poor and has a house with nothing on it asks for a loan on it on the day on which loans meet (`people/roofs.rs`, `borrow_on_them`): nine such in three years on the whole of
  planet 1, 1,315 pounds, eight of them from banks; none in the small region of planet 7, where on a usual day 6,000 pounds are asked for and nobody lends. A bank takes no house from a family: it gives time or writes the loan off (`banks/fail.rs`). Nobody borrows on his house to found something. A society of builders is no body with members: the idea and the law change what is asked on
  the day and for how long, and nothing else. (l) **Nobody builds his own house on a plot in a street** with his hours and a joiner's; there he puts up a cabin where no room is to be had, or buys what a landlord built. (g) A flood does nothing to a farmhouse, a net of gas or
  current does not reach it, and its walls leave no scrap when it falls. (h) A farm on whose land nobody lives is drawn as a yard with barns and no house. (m) **Whoever goes along with the land rents on in the old lane.** Until 24 December those who came to a new market with their fields left their rooms with the old one, and stood without a roof at once: 14,600 people at Lianafell in 1752 with 342 rooms (planet 1, luck 1), and 1,751 froze at Snowstead two winters later. Those who own the house they live in go along when their own lane does (seen by a second pair of eyes: 8,400 of 45,700 such houses on planet 1 were held for owners who had stayed behind) and are else taken to be among those who stay, and whether that is so nobody knows. (i) Nobody is seen at the building of a cabin: it stands on one evening. (k) Guesses that carry weight: LIE_IN_A_ROOM, TAKES_IN, ROOF_FIRST, OWN_MASTER, BUILDS_A_YEAR, NO_ROOF_KILLS, A_ROOF_DRAWS,
  WINTERS_AT_HOME, SELLS_A_QUARTER and who owns on the first day (`cost`, OWN_LAND to OWN_OLD).
  (n) **On new land half of the rooms in the streets stand empty beside a rent of five pounds a year**, several times that of the old country (there about a pound) (planet 1 quick, `--start new --settlers`, 1754: 1,900 rooms on offer and some 50 let in a week, at 0.42 pounds a month), since families have cabins of their own by then and the landlords hardly come down. Houses there are offered at hundreds of pounds a room, because nobody sells for less than a twentieth of what the house would cost to build (`towns/sale.rs`), and a cottage is reckoned at 5,700 pounds there and a farmhouse at 62,000, for want of doors and glass. Why the rents hardly come down nobody has looked at.
  (o) **Nobody was seen to go home for the winter** (`WINTERS_AT_HOME`): 60,000 people brought to a small town in November (`iso-run roofs --people 60000 --on 1750-11-10 --into Darkholt`, planet 7, region 55,-40) had 14,900 without a roof after three weeks and none after seven, with and without that rule, for they have no kin elsewhere, and whoever has a cabin in three weeks does not leave. Cabins go up in the frost out of logs, and not out of turf or clay. A second pair of eyes brought 40,000 to new land in October and 60,000 to a half settled country in November and saw it act in neither.
  (p) (Mended 25 December, `first_people`: families of new land have a cabin on their ground on the first morning.) What the sum of whoever thinks of a house by his field (`people/roofs.rs`, `wishes`) still lacks is the walk from the lane to the field every day. (q) The logs, the clay and the straw of a cabin cost the hours of winning them, and no wood has a tree less for it (`fields` keeps the stands and hears nothing of cabins).
  (r) Whoever puts up a cabin in a street builds on ground that somebody holds, asks nobody and pays nothing. (s) (The plan of the first day had become slower with rent and bread found together. It is as quick as before, 24 December, `SPEED.md`.)
* **ground of one's own** (`OWNGROUND.md`): (a) Inherited land does not run out by family: all of a group hold alike, and a farm hand's group that has come to enough ground is still called farm hands. (b) (mended 25 December: whoever has no work beside free land goes onto it within weeks, `people/learning.rs`, `onto_the_land`.) (c) Rent of a family's ground follows one figure for the whole town (`leaves_m2`) and not the goodness of its tracts. (d) What families burn is still bought: they should cut their own firewood on common and waste. (e) They own no teams, so nobody has a cow and an ox of his own to sell in a bad year. (f) Councils tax the great farm by what its ground should leave; with little coin about, that is more than it takes in (seen in 1751: £300 to £700 a month from a purse that took £300). (g) With the new share of people on the land there are 1 to 2.5 hectares of fields to a head of them, and in February 1750 still 35 to 60 in a hundred of their hours are idle. (h) When a town's farms hire nobody for some weeks, the idle go on asking most of the wage they remember: they come down over `HOLDS_WEEKS` (20) and stop at a fifth of it, while an hour more on their own ground brings a twentieth. In a town of the small region farm hands offered 200,000 to 300,000 hours a month from December 1750 to May 1751 and next to none were sold, beside unthreshed ricks. Since families bring in all of their own harvest it is seen less, but another town had such a year in 1751. What somebody holds out for should be worth no more than the chance of getting it. (i) On new land the farm that hires has next to no coin and hardly breaks ground any more (25 December); what it does break still belongs to nobody of those who work it, and such ground should go to whoever would hold it (`would_hold`).

What each mender said of their own work, before anything had been run. Check in the code first.

**facts and matter**
* **Goods weigh too little against wages**, as `comparison/reading/ways.md` says too. By `iso-run matter --real` things come to 0.28 of what they sold for, in the middle of sixteen, when the price is turned into hours by a labourer's wage: corn and coal of 1750, tunnels and a lock 0.28 to 0.47, bricks 0.57, but bar iron 0.19, steel rails of 1902 0.13, a tramway 0.12, meat 0.10 and light in 1800 0.03. A sum in hours leaves out the road between one works and the next, stocks that lie about, merchants, taxes and tithe, and the land that lies fallow beside the corn. The region adds all of these by itself when it runs; nobody has yet looked at how much of the gap is left then. **In a region that runs nothing can be read of it yet** (24 December 2026, with posted prices, small region of planet 7, the last price at eight year's ends over the common wage of that day, in hours a tonne): bricks 190 to 540 (really 28), wrought iron 840 to 15,700 (3,165), wheat 23 to 200 (1,527), oats 1,500 to 23,400 (912), a tonne-kilometre by road 5 to 20, or 9 to 32 hours a ton-mile (really 3 to 4), where the sum in hours says 0.8. So what is made and what is carried stand far above life and corn far below it, and none of that says whether the hours in the facts are right. Horses, where one is sold at all, go at 110 to 600 pounds and once at 600,000, where 15 are usual; I take that for the main reason why carting is dear.
* Tallow and hides are reckoned at a quarter of what the meat beside them costs by the tonne (`matter::closing::BESIDE`), one number for straw, hides, manure and slag, while its own source line says that tallow and hides stood above beef. With meat too cheap besides, a candle of 1800 costs a thirtieth of what it did. The young of whatever is kept for milk are shared out by the same quarter: a goat of 1750 comes to two hours and a buffalo to 76, beside an ox at 901.
* `charcoal.kiln`, the brick beehive, needs 14 hours a tonne from memory and no idea, beside 77 that were read for the clamp. So nobody of 1750 would build a clamp. It was common only in the nineteenth century.
* A digging recipe is written out for classes of richness, and one class holds all that lies within two and a half times of its leanest (`spine/lodes.rs`, `classes`). A small step in the richness that is ordinary can move it into another class: nickel ore went from 5.5 to 4.0 in 100 as read, and its cost from 129 to 638 hours of 1750, since the poor and the ordinary stand in one class now and are reckoned at their middle.
* A hearth in the yard takes as many hours for a tonne of tools as a smithy does now (1,516, counted in a shop that laid steel into its axes), and asks for no steel and no building. So no smithy that makes tools stands on the first day, where five did in the usual small region. Either the hearth is slower or what it makes is worth less, and nobody has read which.
* The lining of a railway tunnel is asked to carry 60 t on each metre (`arch_tunnel_rail`, from memory), which brick in lime cannot do at all; the tunnels of 1840 were lined with it.
* Hewing in mines is still paid as a labourer's hour, though words/en/ideas.toml says the miner hews coal and ore and is paid above a labourer. To give it to the miner, the tunnel machines must first be kept out of the mines. `Helper` can name trades and recipes but not builds, so this needs a list of builds on `facts::Helper` that `cost::packed` and matter's closing.rs both read.
* Recipes with craft carter, seaman or farmhand (carriage.cart, two of the posts, fish.shore, fish.boats, fish.ponds) still give their hauling to the labourer, so a forklift may help a cart or a post rider. For the farmhand a plain change would do harm: closing.rs does not look at `does` outside farm work, so plough teams and forest harvesters would help in fish ponds.
* Sinking shafts, opening pits and boring holes (shaft_mine, open_pit, quarry, diggings, sluice, borehole_metre) also name the miner but are no way pieces. Their hauling stays with the labourer, so a rock drill does not help to sink a shaft.

**planet, land and ways**
* A new line is held against the outlines of yards with its whole width and a margin. Only along an old track is it not: a yard whose wall stands within half a road's width of one can still be refused at the staking, since the new road is 7 to 9 m wide and the track 5 m. Houses along a street are still looked at by the middle of the line, every fifteen metres.
* **What still keeps a village without a lane** (24 December, first morning of the small regions: 3 of 634 villages of planet 7 and 10 of 1,033 with a settled start, 49 of 944 of planet 5, `ways/line/level.rs`). Some ten lanes, and all villages beyond
  them. (a) In half of these cases a public house of the parish stands so near to the village's own spot that the lane, once its corners are rounded, comes nearer to its wall than half its width and two metres. Nobody sells such a yard, so there is no lane at
  all, though a cart would pass along the wall. (b) The others are coasts of planet 5 where the land falls by forty to eighty in a hundred down to the water, and the search from afar still lands a boat there. It looks at the ground every 75 m, and
  where a boat could land better a kilometre on it does not see that it should.
* **A steep lane costs a cart only its climb.** Where the land leaves no other way a lane goes up as much as 28 in a hundred (12 of 3,300 km on planet 5), for a team that takes half its load and goes twice. Nobody pays for the second turn (`trade`, `Rate::tonne_m_up`).
* A turnpike along old tracks now costs its ground, so fewer will pay than before. That is the true bill, but the numbers for tolls and parish purses were guessed without it.

**books, market and banks**
* The two findings pull against each other. For plants (works/src/prospect.rs:246), homes, quays and field works, a_year is also told after `bill.upkeep`, which renews every part, so by the reasoning of Z1.7 those should not end with their materials either. I carried out Z4.6 because `building` and `towns` reckon the same way, so lender and asker now agree, but for such plans it values poor stuff somewhat lower than the reasoning of Z1.7 would. It is plainly right for finished houses, where KEEP_UP is a flat share whatever they are built of. My view: write a treaty that upkeep renews all parts, and let every plan whose a_year is after upkeep be valued over one common horizon in banks, building, works and towns.
* For a standing works the material is a guess from today's prices. If timber has become dear since it was built, a timber shed is valued as brick. A material on WorksLine would settle it.

**judging, and what is learnt of losses** (24 December, by whoever built it; `iso-run loans` prints interest beside losses)
* **Under a law on interest a banker's memory hardly shows.** It cannot show in the rate, which stands at the 5 in 100 that is allowed. It should show in how much he lends on a thing (`Bank::lends`), and that never goes below nine tenths of the usual for a safe loan: `banks/lend.rs` takes it that nothing can be lost of a loan that is a tenth smaller (`AT_RISK_SAFE`, what is lost of a safe loan in a bad year). In the runs from 1750 banks lost some 2 to 17 of every 100 pounds owed on safe loans in a year, and went on lending at 5. How much is lost *of a loan that fails* is a second figure to learn, by the same sum: (lost on those that failed) / (owed on them). Then that tenth is only what is believed at first.
* Nobody writes down what a share promised, so a share that pays four where twelve were promised teaches nobody anything. Only coin that never came back counts.
* `iso-run loans` counts a debt as lost on the day on which it is let go, also where the lender has the ground or the house for it. People and banks do not (`fields::estates::taken`, `banks::paid_in`).
* **More firms do not fail because of the memory of losses** (looked into on 24 December 2026 with `iso-run ventures`, planet 5 from 1850, ten years, four kinds of luck). What was counted before were happenings, and one works that nobody can keep alive fails again and again: 64 times in ten years for one gasworks. Counted by works 438 failed at least once with the memory and 459 without it. In each of the eight runs a handful make most of the noise, so a mean of four says nothing. They fail of the same things either way: no orders, a price that does not pay a run, a plant that never got finished.
* Merchants and landlords remember no loss. Promoters of lines (`building/company.rs`) reckon with the usual patience and not with what the town asks (`cost::partners_ask`).
* Four crates still draw a patience of their own for people who are not families: trade, building, fields and banks. The spread is given once now (`judging::UNLIKE`), but trade (0.25), building (0.2) and fields (0.25) keep theirs. `said_once`.
* Floods are remembered by a sum of their own (`building/walls.rs`).

**founders who are wrong now and then** (24 December 2026, by whoever built it; `iso-run ventures`, `iso-run together`)
* **What the three do in the region** (ten years from 1750, two planets, four kinds of luck, with all three and with none, on main of the night of 25 December 2026). With them 4,463 works were founded (3,647 without) and 1,725 stand after ten years (1,690). So they change which works there are, and not how many. 196 were founded against the sums, and 65 of them stand. 56 by somebody who saw far, and 24 stand. 978 with a step of their own, and 102 stand. The first earn 2,649 pounds a year together, the second 3,971, and the third lose 699, where all others earn some 520,000. More coin was laid out for it: 5.2 million pounds (3.6). Shops that join a row of small ones are not in these figures: of 504 plans begun in three years on planet 7, 318 did that.
* **Most of those third ones were silver works,** 460 in one country, each with a lead furnace, founded at a price for galena at which a few tonnes were sold. That is mended (`demand::is_enough`: whoever wants more than is sold round about has to make it too), and founders go by what families say that they can spare (`GroupLine::stakes`). Four pairs of countries were lived after that, one on planet 5 and three on planet 7: 2,373 founded and 702 standing with all three, 2,332 and 790 without. 47 of 169 against the sums stand, 13 of 40 that counted on others, 28 of 214 with a step of their own, and four silver works among them on planet 5 where there had been 460. 4.2 million pounds were laid out for it, and 2.6 without. In one pair of the four more works stand with it, in three fewer. So in ten years errors cost coin and works, and whether they bring something that nobody would have begun shows only later, if at all: nobody has lived it for fifty.
* **The News has not yet told of a true folly.** It told of eight in those runs. A second reader followed five (planet 5, lucks 2 and 4: two that were told, three that would have been), and none was one: iron and cloth works that stood idle, in years in which iron and cloth cost two to four times what their founders had reckoned, and a theatre said to live on a candle works that made next to nothing. Now it is told only of a works that makes as much as the other uses, while people pay less for it than it was to cost (`works::folly`). With that nothing is told in ten years of either country. Page 23 has the story, and the region has yet to show it.
* **Founders ask families what they would give, and 1990 is another country for it.** With `GroupLine::stakes` in place of what lies beyond half a year's income 14,800 children are born in that year on planet 7 and not 12,100, and an hour buys 1.49 in place of 1.67 (one luck; against main 14,800 to 12,000 and 15,300 to 12,600 on two). People have more in that year than they are used to, and births follow that. Nobody has looked further on than one year. Looked at for five years on 25 December (planet 7, luck 1, before the first plan had shops for bench trades): it is the first two years only. Births go 14,500, 17,600, 13,800, 10,900, 9,400 with masters and 13,700, 16,900, 13,500, 10,500, 9,200 without, since people reckon with what they had in the last three years (`USUAL_YEARS`) and the first months bring more than the plan had said. What is wrong is the rest: in both countries people live to 62 in 1990 and to 49 in 1994, more than half of the works are gone and 40,000 to 50,000 of 850,000 people with them (**G3** in ROADMAP.md).
* **What stands before boldness.** On main of the evening before, when half of all food cost nothing, one plan in ten stood after ten years, and hopes decided nothing: prices lay so far from costs that whoever looked about found something that seemed to pay ten times over. On main of the night half of what goes to the builders is finished. Of what stopped the rest two in five are a bank that had waited too long, more than a quarter prices that had fallen since, a sixth stuff that was not to be had (cast iron, lime, glass), and one in eight coin.
* **Two plants are harder to finish than one.** While founders took the plan that was worth most, a tailor began with a weaving shed, and of 198 such pairs 6 stood whole after ten years. Now they begin simply where that pays and think of the shed when the shop stands. Nobody learns how many plans are never finished (`building::unforeseen` learns only what bills come to).
* **A crumb of everything for every household** (Stella, 19 December 2026: "every single good has a tiny, tiny amount of demand from every household"). There is a liking for 37 new things now, and none for coal, ore or iron. After ten years on planet 5 177 of 406 goods are sold somewhere, 3 are asked for in vain, 187 cannot be made with what is known or to be had, and 39 have no price though everybody can work out what they would cost. For those 39 crumbs would give a price. It would be the price that whoever buys crumbs makes up, and what it cost to make them is on the page of costs already, where founders look now (`CostLine::earnest`). As custom a crumb feeds nobody: a pit is not dug for a shovel of coal a house. In time a bid takes 0.6 to 1 millionth of a second at the market alone (`iso-run market`, 10,000 buyers). Every group bidding for every good once a month is 6 million bids a year in the small region, a fifth of its year, and 145 million in a grown one, some 90 seconds of work where the whole year is to take 24. One buyer a town for all its people would cost nothing. My advice is to leave it at the 37.
* Seven kinds of error are possible and one is built: a founder is wrong about what a thing will fetch, and not about what it costs, how long it takes or whether it will be finished.
* Nobody tells how large the errors of founders are: HOPES_DIFFER (0.15) is a guess. Whoever looks for a source: what new firms expected to sell and what they sold.
* A works that already stands makes for itself one thing a year at most, and opens a pit only for what it buys most of (`year::pit_of_its_own`).
* What the page of costs calls earnest takes engines and wheels as they cost today (`Closing::wheels`), so coal that is dear for the engine only is not seen through.

**cost, knowing and state**
* A hall looks at the posts of a trade once a week, on that trade's market day. Until then it still counts people who left or cut their hours during the week.

**people**
* (Mended, `BookAct::Bequeath`.) Government stock is not handed down. `can_pass` covers shares and farm leases only, so when holders die the stock stays with their group until that group folds into another. What has been paid back in coin is handed down. Ending and agreeing anew, as is done for shares, would pay the loan off, so this needs an act in the books that changes who is owed.
* Interest is entered evenly week by week from the promise, while the coin comes each quarter. In the quarter in which the state first fails to pay, up to three months of interest have been counted that did not come. The slow mean corrects it over about a quarter.

**works**
* If the price of an input and of the product move apart between two monthly reckonings, the plan of the week (`pays` in week.rs) still compares today's income with a cost up to a month old. That was so before.

**fields and trade**
* A new town takes over the tools of the town its land came from, with that town's `does`, until its own first weekly look, at most seven days later.
* Cost and the farms now agree on what a machine does in an hour, but not on the waiting for it: cost reckons whole machines on a farm of fixed size, fields spreads the waiting over the hours of the season and halves it where the machine already stands in the yard. So the posted cost of corn and the farmers' own sum can still differ somewhat.

**building and towns**

* **Ways that get built (24 December 2026).** In a run left alone nothing beyond stone on short stretches is laid before the
  country is richer; each kind was watched in a country that is given what it lacks (`iso-run ways --trial KIND`). There
  companies or councils laid every kind but the motorway, which nobody there has the traffic for. Motorways
  are seen in an opening of 1990, airfields nowhere (see **Nobody lays an airfield**); no live year has been watched in which one was laid.
  A pipeline takes about half a year from the first spade, a canal or a railway one to three. With true bills the trial of a
  railway opened two lines in each of two builds, four to five years after the first day, and with posted prices one within
  seventeen months. A canal is thought of there only with 2,000 tonnes a day (`--tonnes 2000`), since the councils have bettered
  the roads first; it was thought to cost 507,365 pounds, met four troubles, opened after four years of work for 470,453 and
  carries 860 to 930 tonnes a day.
* **A canal once stood still for good** (planet 7, `--trial canal`, an earlier build): 63 of 100 done, "no lime to be had" for
  three years, though lime was sold and the company had coin. Four other runs of the same trial finished in one to two years
  and it could not be made to happen again under watch. Lime spoils in the yard and is bought anew each week, and clay at
  twice its remembered price is refused for some two months before it is paid (`project::go_on`, `waited`): begin there.
* **True bills (24 December 2026, `building/src/unforeseen.rs`).** (a) No source was read for mills and mines: they have the
  error of the lines, and half of it for what stands on ground that one can walk over (MILLS_SURER, a guess). (b) Only the work
  grows. That land and law cost more than was thought, and that a line takes in less, is not drawn; what goes by it comes out by
  itself. (c) What was thought and what it came to differ by more than the hidden error where builders bid against one another
  for the last nails: in two years of the small region 430 purchases of large works stood above three times the usual price,
  15,000 pounds for what usually costs 1,800. A builder gives up to a week of standing still for a crumb, and a founder who
  expects 160,000 pounds a year of a workshop of 77 loses 3,000 with each week. The rule holds; what founders expect does not.
* **Who lives along a line (24 December 2026).** In the small region the landed have hardly any coin and those with coin hold
  hardly any ground: of those who could have put coin into one road the largest held 2.9 of 100 of the fields of its town. So no
  line was seen built for their sake alone. They were seen to pay: 894 and 177 pounds of a list of 31,000, which was not filled.
  Merchants were asked 209 times in two trials and gave nothing. They reckon by what goes between the two towns now, and in a
  trial, where everything can be had everywhere, that is next to nothing; in a region left alone it is some tens of tonnes a
  month, and there no line got as far as a list. With a hundred times the gain they paid as they should. Works, which gain as
  much by cheaper coal and carting, are not asked. Travellers' savings are in `Gains::person`, and nobody counts them yet.
* **Hops** are those from town to town. Villages on the way have no stop: `ways::reaching` would have to bring their people to
  the train. With towns 45 km apart those are most of the journeys of 15 to 25 km by which real lines lived.
* **Markets, and what is left of `few_markets`** (24 December 2026; `TOY.md` has the counts). (a) Farmers still go to markets
  further off than the nearest: the mean way of the whole region goes from 17 to 28 km in five years, and in the small region 19 in 100
  go further than they would have to, by 24 km (`iso-run towns` says so now). It was thought that gaps in prices
  which merchants leave open were the cause. They are not: merchants close them now (next entry) and the way is no shorter. What such a tract has
  left over is next to nothing, some pounds a year of several hundred that it sells, so a small difference decides.
  (b) New towns hardly grow in their own streets: a post with 20,000 people round it has 2 to 1,000 in the place itself, for
  rooms are let where they stand, and nobody who deals there thinks of living there. So a post becomes a town seldom.
  (c) What is bought seldom does not yet draw people to the larger towns. In January 1755 eight of the eighteen markets of the whole
  region from which people went sent them to a smaller one, the two largest among them.
  Up to eight homes in ten go in some years, since after the first year many towns lack pottery, lamps, bottles or cloth
  altogether, and where they go changes from year to year with what is on the stalls. Their hours on the way are in their sum and are not taken off their day.
  (d) Cottages for a works are rare. Left alone the small region had no works that asked for them in five years. Of weaving sheds set
  down by hand in the country in four trials 11 asked and one had a row ordered; most of the others were refused because the lane
  was laid through the yard of the works itself. It leaves the yard on the other side now, and in one of those trials three rows are
  ordered where there was none (`run --works` lists them). All three stand still at 12 to 34 in 100 done after one to two years: the bills
  of the first two have grown to 7,000 and 7,800 pounds, where rows of that size are planned at 500 to 800. Nobody has seen anybody
  live in one. (e) Of rows given up half built 3 of 130 were
  taken on in four years: with a third of all rooms empty the rest is not worth its cost. (f) People who come along
  with their land keep their kin on the list of the old town. (g) When a merchant follows his customers his stock follows by cart
  within a week or two; until then the stalls are empty and people live from their larders.
  (h) Half of a family's debts on trust ought to go along with the half of it that goes. They stay with those who stay, and as much
  coin with them. (i) Where a tract changes between two markets that both have landlords those of the new one have it afterwards, as before;
  only a town without any takes the old ones over. (j) People who move into a post bring nothing to eat: at Winterham
  up to 81 of 5,500 were hungry in its first year, 72 of them such newcomers. (k) A hall may stand unfinished for years, for want of timber or
  because the rest is not worth its cost. The market goes on beside it. (l) (Tried anew on 25 December, `first_people`: hands who would come after their customers count now, `towns/founders.rs`, `hands_for`, and they come, `people/along.rs`. Before that:) On new land a post could hardly begin. In the small region
  some 11,000 to 15,000 people live nearer to each of a handful of villages than to any market, which are more than 60 km off, and
  have done so for twenty years. The rule asks for people with a room in the village and for two dozen hands there who do not farm,
  and out there all of them farm. Whether dealers and a smith would come with the market is not asked. (m) No market beyond `FAR_KM` counts
  for a farm while another is nearer, whatever the sum says. It is still needed: without it the mean way is 48 km after five years instead
  of 28. A ship is why. With water counted at no less than a cart costs, and without the cut, it is 33 km; with both it is 29 to 30. (n) Bare guesses that are no givens yet: 1.25, 4.0, 0.25, 0.02 and 14 days in
  `people/journeys.rs`, 800 and 1,500 m in `towns/cottages.rs`, 600 m in `towns/founders.rs`, 400 m in `building/ruins.rs`. (o) Everything
  that was counted over five and twenty years is one run of luck.
* **Gaps in prices between towns, what is left of `gaps_close`** (24 December 2026; `iso-run gaps` finds them and says what each merchant answers).
  Two causes held most of it back. The carriers were ruined: of the five yards of the small region four had no coin left between April 1750 and April 1751
  and never carried again, and the fifth lay still for half a year, for they paid 60 to 200 pounds a tonne for oats at a fare reckoned with 8 to 20. And a merchant who sold a little of a thing somewhere
  never asked again whether more of it would sell there, or whether it lay cheaper in another town. Four kinds of
  luck over five years, with and without the mends, are in the table under this entry.
  **What holds back most is still the carters' room** (second look, same evening). The tool said "is sending some" of every load that a carter had cut to a part, so
  the want of carts looked cured. Named by itself (`Says::FewCarts`) it keeps 2 to 69 in 100 of the worth from moving, by luck and year (small region, four lucks, 1750 to
  1754), and 2 to 49 when dung is left out (two lucks). On the roads the yards take 3,100 tonne-kilometres a day in 1750 and 1,700 in 1754. **And dung was half to nine tenths of these pounds in 1750
  and 1751** in three lucks of four: the farms bid a quarter more than last week's price for what they lacked, every week, so it climbed from a penny to 60 to 500 pounds a tonne, and families laid out
  70,000 pounds a year on it in Torhaven alone. Mended when this was merged: each tract knows what a tonne of lime, fertiliser or dung adds to its harvests (`Farm::feeds_worth`), and goes without where it costs more.
  In one luck its dearest price at the end of 1750 fell from 154 to 16 pounds a tonne, and some thousand tonnes are on offer where it was a dozen. Sixteen is still a hundred times
  what it costs: for a few tonnes a week it is worth that to fields of something that is itself far too dear (see h); nobody has followed which.
  **And second the merchants' own price** (`Says::ShelfFull`, 28 to 87 gaps at a time and up to 36 in 100 of the worth): the goods lie in the dear town, and whoever has them asks the going price and no less.
  In 1751 a house of Longworth had 100 to 165 cattle standing in Stenwood that had cost it 1.2 pounds, asked 2 to 3 and sold 7 to 30 a week. That gap stood over 43 weeks on end in the program first
  handed in and over 130 after the second look, 92 in main. He is alone with them there, and nobody undercuts him (e). In 1900 the towns lie much closer (0.09 to 0.19 after a quarter of a year). What is weak:
  (a) **Carts and horses, mended the same night** (piece `carts-and-horses`; figures under the second table). Nobody made carts because a bench that had sold none for want of iron
  believed that nobody wants one, because founders read the price of three years, because timber stood unfelled for want of coin to hire an axe, and because a carrier bid half
  as much again as the last price and no more. Nobody sold a horse because the farms led every one that they bought onto the grass to breed from, counted what they
  would like to have and not what grew up, and in the end killed the foals for their hides. A yard whose hay had run out bid for none, since it had carried nothing. What is still
  weak there: a horse costs 100 to 370 pounds in the middle town where it takes 3 to 16 to rear one. There are some 150 to 500 with the farms of a town, a third more come in a year at the most, and rich families bid
  hundreds for one to ride (`people`). Each kind of beast is asked for with all that a yard lacks, so the same want stands on the
  board for horses, oxen, buffaloes and camels at once. A steer drew a cart on the day on which a carrier bought him; he has to be broken first now, by the farms or in the carrier's
  own yard (`YOKE_DAYS`, `YOKE_HOURS`). The hundreds of oxen that seem to stand for sale in a town are the teams of its farms, offered at the three hundred pounds that one saves them (`iso-run gaps --watch`), and so
  carriers get few. (b) **Places on the cart** are bought, and a cart that goes
  home light takes a load for less, but that is little: 3 to 14 tonnes a day in a whole country. Why it is no more nobody has followed.
  (c) Oxen go at two thirds of the pace and eat hay (`draught`, `fodder`). (d) What merchants asked for to carry off is counted apart (`WareLine::to_carry`), but
  the price that stands for those who went without (`turned_away`) still has their bids in it. (e) **Second houses** open and end. Since 25 December a house is judged by what
  it earned and not by what its shelves mean to sell (`House::stock_taking`; `iso-run shops` counts them and says what each lives on and what came of those who set up). On planet 7 their number goes up and down between 135 and 205 from the third year to the sixteenth (down by 36 in 1764 alone, a bad year) and
  on planet 5 it stands at 390 to 430 from the sixth on; before, there were 377 and 917 after fifteen, more every year, and three in five of them had gained less than half a common living. Of those who set up half still stand after three years, four in ten after four and one in three (planet 5) to ten (planet 7)
  after ten. In life (`comparison/reading/markets.md`, owners who still have the firm) it is a third after four years and a fifth after ten as well, but there a third are gone after the first, and here nobody gives up before he has stood for two. One house stands for many alike: there are 780 to 1,700 people to each, where England had 43 to a shop and 220 to a merchant's family in 1759.
  Prices lie no further apart with fewer houses (`iso-run gaps`, planet 7 under two lucks to 1756 and planet 5 under one). Weak still:
  whoever sets up hopes for one to four livings a year beside his own keep, and the middle one has gained nothing when a year is over (`trade/rivals.rs`, `thinks_of`): every gap that he sees he counts as open for a year, whatever others see in it.
  After ten years the oldest house of a town deals in nearly everything. That is no slip of whoever takes over a house: of 172 that ended in six years 27 left him a kind of goods that was new to him, and in all 27 nobody else in the town dealt in
  it any more. Ore, chemicals, machines, fuel and metal do not feed a house of their own in a town of 1750, and end up with a general merchant; but it is always the richest who gets them.
  How many new things a house begins in a month still goes by what its shelves mean to sell (`House::starts`), and not by what it earned: in the first year there is nothing earned to go by.
  A house is judged by a year's gain that glides, stock at today's price included, so 15 of those 172 gave up though their last 52 weeks had brought half a living.
  `RIVALS_DAYS`, `LIVES_ON` and how much a newcomer thinks he will take (`ENTRY`) are guesses.
  (f) `ENTRY`, `BEND`, `ONE_SENDER`, `DROVERS` and the step by which fares and `House::pinch` move are guesses, and how fast a gap closes follows
  from them: some weeks to a quarter of a year. (g) Merchants lose a third to two thirds of what they have in 1750, before they find their trade.
  (h) Potatoes were seen at 30 to 40 pounds a tonne beside maize at one to three: whoever wants them in the ground wants them at any price
  (`fields`, `people`). (i) Farmers cart at what their own team costs them since that night. (j) The map of prices shows what a crumb went for.
  Small region of planet 7, mean of four kinds of luck, before the mends and after them, by the program of that afternoon (`iso-run gaps`). What goes from town
  to town is worth 3,100 to 4,000 pounds a week in every year; before, it fell from 2,800 in 1750 to 700 from 1752 on. The spread is that of the
  logarithm of the price in five towns, so 0.5 is a dearest town at some three to five times the cheapest:

  | | 1750 | 1751 | 1752 | 1753 | 1754 |
  |---|---|---|---|---|---|
  | maize | 0.19, 0.15 | 0.40, 0.39 | 0.50, 0.43 | 0.57, 0.53 | 0.58, 0.51 |
  | wheat | 0.22, 0.17 | 0.49, 0.29 | 0.50, 0.37 | 0.47, 0.42 | 0.52, 0.35 |
  | rye | 0.53, 0.33 | 0.57, 0.55 | 0.72, 0.67 | 0.80, 0.60 | 0.85, 0.66 |
  | oats | 0.41, 0.32 | 0.64, 0.47 | 0.71, 0.37 | 0.72, 0.39 | 0.93, 0.55 |
  | cattle | 0.74, 0.40 | 1.03, 0.51 | 0.59, 0.42 | 0.38, 0.29 | 0.41, 0.39 |
  | meat | 0.26, 0.22 | 0.59, 0.52 | 0.52, 0.38 | 0.32, 0.29 | 0.37, 0.30 |
  | milk | 0.32, 0.31 | 0.27, 0.27 | 0.20, 0.22 | 0.25, 0.27 | 0.26, 0.29 |
  | butter and cheese | 0.10, 0.12 | 0.14, 0.26 | 0.36, 0.26 | 0.30, 0.23 | 0.34, 0.28 |
  | firewood | 0.80, 0.70 | 1.05, 0.81 | 0.75, 0.56 | 0.64, 0.46 | 0.67, 0.57 |

  Wool, the tenth, is left out: from 1753 on too few towns sell any. After the second look (ports that had stopped taking loads, and shelves that counted the same buyers every week) the
  same four lucks sent 3,400, 3,900, 4,200, 5,100 and 5,500 pounds a week, by sea a quarter to three quarters more tonne-kilometres, and the spreads are no different beyond the noise.

  **After the piece `carts-and-horses`**, mean of four kinds of luck on two small regions (`iso-run gaps`). Three figures stand in each place: the program that the piece began from; the same with
  its mends; and with `own_roof` merged as well and its last mend, that merchants and farmers go by what a market says and not by what a crumb fetched there (`WareLine::told`). The price of a
  horse is that of the middle town, freight stands beside what the way costs, and a spread is as above:

  | planet 7 | 1750 | 1751 | 1752 | 1753 | 1754 |
  |---|---|---|---|---|---|
  | carts made | 785, 825, 840 | 44, 644, 346 | 101, 863, 703 | 120, 615, 484 | 172, 275, 122 |
  | horses that came to market | 619, 847, 856 | 58, 168, 171 | 62, 188, 252 | 70, 104, 104 | 28, 86, 93 |
  | pounds for a horse | 73, 559, 335 | 104, 596, 324 | 139, 583, 354 | 140, 507, 368 | 129, 438, 374 |
  | oxen broken in | 0, 34, 0 | 0, 419, 190 | 0, 648, 1668 | 0, 560, 698 | 0, 495, 98 |
  | freight, times its cost | 1.0, 1.3, 1.2 | 1.2, 2.8, 2.7 | 1.7, 2.3, 2.9 | 1.8, 1.8, 1.7 | 1.8, 1.4, 1.1 |
  | tonne-kilometres a day by road | 3101, 3120, 3138 | 3024, 3149, 2950 | 2953, 4708, 3342 | 2940, 5234, 4332 | 2809, 5278, 3624 |
  | pounds a week from town to town | 3318, 3097, 2294 | 3517, 4237, 3475 | 4308, 5506, 3435 | 4952, 6948, 2902 | 5858, 4927, 2157 |
  | spread, maize | 0.19, 0.18, 0.14 | 0.36, 0.37, 0.29 | 0.48, 0.44, 0.42 | 0.56, 0.44, 0.48 | 0.52, 0.41, 0.51 |
  | spread, wheat | 0.17, 0.21, 0.24 | 0.31, 0.28, 0.40 | 0.43, 0.47, 0.57 | 0.54, 0.48, 0.61 | 0.48, 0.51, 0.55 |
  | spread, cattle | 0.45, 0.15, 0.14 | 0.39, 0.21, 0.20 | 0.37, 0.34, 0.25 | 0.82, 0.26, 0.24 | 0.30, 0.21, 0.26 |
  | spread, meat | 0.21, 0.30, 0.25 | 0.45, 0.57, 0.56 | 0.47, 0.65, 0.64 | 0.33, 0.52, 0.53 | 0.33, 0.31, 0.30 |
  | spread, butter and cheese | 0.12, 0.12, 0.11 | 0.23, 0.19, 0.20 | 0.28, 0.25, 0.27 | 0.23, 0.31, 0.24 | 0.24, 0.31, 0.21 |
  | spread, firewood | 0.53, 0.49, 0.45 | 0.80, 0.63, 0.76 | 0.57, 0.74, 0.96 | 0.41, 0.69, 0.90 | 0.45, 0.71, 0.90 |

  | planet 5 | 1750 | 1751 | 1752 | 1753 | 1754 |
  |---|---|---|---|---|---|
  | carts made | 1338, 1417, 1422 | 225, 746, 493 | 484, 1133, 609 | 395, 719, 414 | 419, 384, 294 |
  | horses that came to market | 1350, 1718, 1820 | 20, 324, 347 | 389, 378, 362 | 318, 239, 186 | 753, 191, 175 |
  | pounds for a horse | 98, 194, 102 | 116, 226, 111 | 112, 225, 105 | 124, 183, 106 | 121, 156, 81 |
  | oxen broken in | 0, 109, 1 | 0, 479, 333 | 0, 602, 1140 | 0, 970, 562 | 0, 502, 262 |
  | freight, times its cost | 1.2, 1.6, 1.5 | 2.4, 2.7, 2.4 | 3.0, 2.3, 2.4 | 2.6, 1.6, 1.8 | 2.5, 1.2, 1.4 |
  | tonne-kilometres a day by road | 5745, 5675, 5609 | 5822, 5530, 5222 | 6537, 7431, 5899 | 7628, 8383, 6368 | 6925, 7802, 5806 |
  | pounds a week from town to town | 6416, 5670, 4638 | 10707, 7963, 7148 | 11610, 8455, 7295 | 11012, 9970, 8496 | 10538, 6641, 4871 |
  | spread, maize | 0.21, 0.25, 0.23 | 0.42, 0.42, 0.35 | 0.54, 0.53, 0.43 | 0.56, 0.54, 0.47 | 0.52, 0.52, 0.48 |
  | spread, wheat | 0.37, 0.43, 0.38 | 0.55, 0.68, 0.54 | 0.54, 0.62, 0.55 | 0.57, 0.61, 0.52 | 0.71, 0.53, 0.51 |
  | spread, cattle | 0.59, 0.26, 0.23 | 0.51, 0.27, 0.19 | 0.53, 0.31, 0.24 | 0.44, 0.35, 0.23 | 0.51, 0.78, 0.37 |
  | spread, meat | 0.19, 0.19, 0.23 | 0.35, 0.31, 0.27 | 0.47, 0.37, 0.32 | 0.35, 0.44, 0.44 | 0.36, 0.43, 0.53 |
  | spread, butter and cheese | 0.07, 0.07, 0.07 | 0.14, 0.10, 0.07 | 0.14, 0.13, 0.07 | 0.12, 0.17, 0.15 | 0.23, 0.19, 0.24 |
  | spread, firewood | 0.73, 0.57, 0.59 | 0.90, 0.40, 0.34 | 0.61, 0.42, 0.38 | 0.67, 0.39, 0.46 | 0.65, 0.41, 0.43 |

  **Like with like, by a second pair of eyes** (25 December). The table sets a program with `own_roof` in it beside one without. Beside main of the same evening (with who hears whom), two kinds of luck, main first
  and the piece after it: tonne-kilometres a day by road on planet 7 3021, 3171 | 3016, 3026 | 2518, 3418 | 2194, 4064 | 2298, 4432, and on planet 5 5958, 5642 | 5893, 5532 | 6492, 6982 | 8852, 7294 | 8237, 7538 (1750 to 1754).
  So it was `own_roof` and not the piece that took trade away. What a tonne-kilometre is asked for, in hundredths of a pound: 0.7, 0.9 | 0.9, 2.0 | 1.2, 2.8 | 1.8, 2.1 | 2.1, 2.0 on planet 7 and 0.8, 1.4 | 1.7, 2.2 | 2.9, 3.2 |
  2.9, 3.6 | 2.6, 2.4 on planet 5: dearer for four years and as dear in the fifth. That freight comes down to its cost is in good part because the cost has gone up, by four to nine tenths by 1754. Slower beasts are some of that,
  and nobody has taken the rest apart. Hay at 48 pounds a tonne in 1753 and at 423 in 1754 and rice at thousands are in main as well.

  Cattle lie much closer. Corn does not, beyond the noise, though carts are there and freight comes down to its cost: the want of room on the carts kept 12 to 37 in 100 of the worth of all gaps
  from moving before and 0 to 25 after, and what is left is held by merchants who have as much on the road as they can sell or think that it would not pay. In 1750 and 1751 freight is dearer than before, since every carrier now asks for all that he lacks and farmers bring more to be carted. Rice at hundreds to thousands of
  pounds a tonne is most of the pounds in every list of gaps. **And it is the crop that makes dung dear** on planet 5: in 1750 and 1751 a tonne of dung was worth 1.3
  pounds on the mean and 11 at the most to whoever had rice in his fields, beside 0.1 to 0.3 with most other crops (rye and tobacco went to 12 and 6 in a few places). On planet 7 it was vegetables,
  2.3 pounds on the mean and 26 at the most. Why rice is so dear nobody has followed.

  `comparison/reading/markets.md` has no figure for how far prices lay apart between towns, and one is wanted before this is fitted. What it has fits half: tonnes fall by 1.2 to 1.5
  in a hundred for each one in a hundred further (whole region, two runs), and Wolf found 1.36 for Germany by rail. Of what a load fetches 31 to 41 in 100 (there; in the small region 16 to 65 from one December to the next) is more than it cost
  where it was bought, and the shop is not in that; in the America of 1869 shop, wholesale and carriage together kept 32 to 33, and the shop 23 of them. So the way and the merchant take two to
  three times too large a part, as (a) says and as things cost too little beside wages.
* **Hours on the way.** FAR_PART (the share of free hours that leads to another town) and OWN_LINES, TALKED_OF, LOST_COUNTS,
  MERCHANTS_KEEP and the pace of a ridden horse are guesses. The nearest school and the way to work are reckoned from the size of
  the town and not from its map. Rich and poor have the same hours, and differ in what they ride.
* Stone comes in short stretches that touch nothing: a stretch ends where a village takes half of the load off (`stretch::along`).
* A railway between towns has a station at both ends. Roads to a works are laid. A branch of rails into its yard is reckoned
  without a cart at that end since the night of 24 December. In four trials such a branch was laid, of 1.3 to 3.9 km
  (`iso-run ways --trial railway`). Works change what they do and rest often: one of the four carried half a tonne a day,
  since its works had come to rest before it opened, another 126. With all that came in on 24 December two were laid in eleven years: to Oakridge (1.5 km,
  with a rope; 162, 12 and 61 tonnes a day) and to Ludley (4 km; 117, 222, 145 and 116).
* **Sidings are few in a country left alone**, because nobody there can pay for rails before it is richer.
* **Great works, on 25 December 2026** (whoever built them; `iso-run ways` tells all of it, `--trial` in a country that is given what it lacks).
  (a) *Why no railway opened.* Since the night before farmers had taken for sold what was asked for in vain, a field was let for a thousand times what
  it bears, and the ground of a line went from 559 pounds to 317,000 in a quarter of a year. Then the promoter counted on coin that no bank may lend, on people by a
  guess of his own, and on bankers who would not ride there; its ground was built over while it waited for a court; and its owners were asked for more
  once in twelve months. Held side by side over four years (planet 5 with two kinds of luck, planet 7 with three), twenty lines opened where the program before it, with the farmers' prices mended
  already, opened eight. But on the last evening eight of the twenty carried more than thirty tonnes a day, and seven of the eight had before. A branch of 800 metres into the yard of a works carried 395 tonnes a day
  two years after it opened, of which the works itself sends and takes 22: the rest are strangers' loads that change from the rails to the road in its yard, as if that were a station, and nobody asks its owner. A
  pipeline carried 88, a power line 911 megawatt hours.
  *Why most of them stand empty.* They take in from nothing to a tenth of what they were drawn up on (P3715 of planet 7: hoped 136,254 pounds a year, had none). In the trial everybody has coin, and droves of
  buffaloes and cattle go to and fro between the towns, up to a hundred times the usual trade; the promoters took one month of that for a year of it. They go by a year now (`Board::goes_between`), and hope for
  23,000 pounds a line where it was 40,000 (four of these five trials); still five of the fifteen lines that opened then carry less than a tonne a day. What is left: a promoter counts for a line between two towns whatever passes on the quietest stretch of the way that joins them today,
  and most of that gets off before the end; and `cost::along`, by which those along a line put coin in, still takes a month for a year.
  (b) *The best canal of 1790.* On planet 7 it is Swallowcote to Greyclearing, 67 km: 355,000 pounds for 9,900 a year, so nobody builds it, and rightly. On
  planet 5 it is Broadholt to Camaneholt, 41 km: in the opening 8,200 a year for 41,000, which would pay, and nobody had the coin; five years on 5,700 for
  103,000, which would not.
  (c) *What a country of 1790 has to put into a line* is next to nothing: of 50,000 pounds in the purses of Greyclearing people would put 1,100 into one
  thing that earned without end. Shares are sold in every town that has heard of it, and more is called for as the work goes on. Nobody signs today for coin that he will only have next year,
  the state stands behind no interest and gives no land.
  (d) *Quays.* Old harbours open with one, at the beach before the town. A dock had been laid every ten years on the river beside Eelbridge, for ships that lie before its beach; now one is laid
  on the water by which the loads come. But the carriers know only a bare bank and a quay: what a dock or a port should save beyond a quay (`DOCK_SAVES`, `PORT_SAVES`) stands in the council's sum and in no fare. On planet 7 Dunerwood's carries all that lands there, on planet 5 the dock of
  Eelbridge 39 to 49 tonnes a day. One costs 130 to 150 pounds a metre, for the facts know only a wall nine metres high, and a boat of 1750 wants two metres of water. By 1900 the
  railways have the trade, and hardly anything is landed on either ground.
  (e) *Trams* pay nowhere on these two grounds, in 1900 or 1950: nine homes in ten lie within 1.4 km of the market, and there a bicycle or a bus is as quick.
  (f) A council saves for a quay, for rails or for a road round the town beside what the law orders (`Board::town_works`). It was seen once, with the givens set so that no other way
  was open (planet 5 from 1800, quays worth nothing before the first day, three months to save): Eelbridge began its quay in 1802 and was still paying for it in 1804. No town came to it by itself.
  (g) *How a quay looks.* The plot lies some metres behind the beach, and so a built quay is drawn as a paved yard with a lighthouse and a store: no wall stands in the water, no crane and no ship at it.
* A canal and a railway were seen to be given up, six and a half and seven years after they opened. The canal never had any traffic,
  because no road led to its quay (mended since). The railway of 97 km lost its traffic: its £53,141 a year stood on the 400 tonnes and
  400 people a day that the trial sends, and those are on no road or rail any more at the end of 1755, a year after it opened: all along the old
  road 370 to 400 tonnes a day are gone at once. (So the printout says; most likely the trial was run with `--stops 1755`.) In its last year it brought
  £23, and it was closed in November 1761.
* **Wagons on a rope**: one slope for each line, at one of its ends, on rails only, and 120 m long at the least. In a trial a company laid
  one of 750 m by itself, on a branch to a works, and each opening from 1900 to 1950 that was looked at has one or two of 500 to 1,100 m where a line comes to a town: also under
  electric trains, of which nobody has asked whether they were still wound up on ropes. What goes up it counts it as four kilometres; in the
  picture there is the engine house, and no rope and no wagon that hangs on one, and where another line crosses the slope both are drawn at one height.
* **Whoever raises the land leaves the roads where they were**: a road through a new hill of 200 m lies in a trench as deep (`shape` in
  `iso-run edits`).
* A hole for a well or for ore is lined with iron pipe over its whole depth, so most of them stop for "No pipes to be had" or
  because the coin runs out. Really only loose ground is lined.
* Who plans a line counts all that passes on the quietest stretch of the present way, but for carts to market (`Link::near`).
  What turns off to a third town on the way is still counted as going all the way.
* A road that sets out along a street may go some metres up it and back again (`bends::round`): both old ways are followed.
* A toll is not told from a turnpike's length: whoever goes round a gate by a lane is not modelled.
* A wire's worth is what those offer who went without (`turned_away`). Where a town has never asked, promoters suppose
  half as much again as it costs elsewhere.
* A way drawn by hand that nobody knows yet is priced by its hours, as if everybody knew it. Goods that are bought today keep
  their price of today.
* least_own guesses at the bank from outside: the usual patience, the pencil's weeks, the life of the first metre-build. A bank much less patient than usual still lends less than the owners count on. The margins (DEARER, and OWNERS_PUT above the least) cover a line that such a bank finds worth about 0.15 of its bill less.
* A line under way that runs short soon after its owners were last asked waits until ASKS_AGAIN (1 year) is over, unless what is wanting is a crumb (DEARER of its bill): that is asked for at once.
* Lines that only just pay now need 0.55 to 0.65 of their cost from owners, so in poor regions fewer of them will be founded. That follows from what banks lend and is not a fault of the sum, but it will show in the histories.
* On a bettered track the few metres in front of a works' gate are left out of the road's ground as well, since they lie within the margin of its yard.

**world, record and game**
* An earlier day is told in two steps (treaty on the day on show). Until its month has been lived again, which takes as
  long as the days from the kept year before it do, only what the record keeps by the month is of that month: how income
  is made up, what a works has in its yard, why people die, and the land and the course of the ways themselves are of the end
  of the year, and the line over the panel says so. `NOT_PUT_BACK` in `record/src/then.rs` lists the figures.
* A month looked at in a year long gone (more than ten years back) is held only while somebody looks back. The map of
  another year beside the one on show is always told from the record alone.
* What a group gave up when it grew dear stands on its card (`people/table.rs`), a head, by whole years: not before two are over, and nothing of
  the year that goes on. Whoever comes to a group eats at its table, and what he had before is not mixed in; a group of a kind that a town did not have begins an empty one.
* **What a town is known for** (`record/known.rs`) is what it sends to other towns of the region, by worth at prices of three years. Nothing here goes overseas, and
  a town that lives by its court, its garrison or its scholars is known for some good all the same. In a country with a horse at a mad price for years three towns of six
  are known for horses. On the first evening it is what the plan lets go to and fro, on planet 5 clothes, groundnuts and sugar beet.
  (Since the afternoon of 25 December it goes by five years and not by one: 11 changes of name in place of 17, five towns looked at five times from 1750 to 1754.) Before, it did not stay: looked at five times in three years (planet 7, 1750 to 1753) each of five towns had been known for three or four goods, Torhaven for sugar beet, horses,
  books and water buffaloes. Twelve months are a short memory for a name, and what goes to and fro really does change that fast.
* **How large a run of a price is** (`marks::price_matters`) hangs on one guess: that it is as hard as hunger where half of a living is gone, and less by the root of it. Nothing was fitted.
* Fevers are told together, with the names of those that went about, since nobody counts which of them killed whom (`board::DIES_OF`).
* The reason of a hunger is looked for in an order (`people/sickness.rs`, `why_hungry`): stores that would last less than six weeks, then dear food, then no work, then no
  coin. The six weeks are a guess, and what lies in the stores is counted with the seed corn.
* **A flood below some 45 years of pay is no headline.** Of five in the first year of planet 7 none cost more than 170 pounds, and they stand on the card of their town.
* What became of the children of a group is counted by the trade they left home with (`Group::sent`). Where they are now, and
  whether they still have that trade, is written down nowhere.
* Where a coin history has the town but no figure for some month, that month's shade is made of the histories that have one, as before.
* A town founded after the parting on another spot, or a works, way or group begun on another day, has another key and so counts as another thing. Such figures get no shade, even where a person would call them the same.

**ui, views, screens and app**
* A street's card names its tenants from the leases (`towns/src/card.rs`). A group has rooms in many streets, and as many of
  its people are counted in each as it has rooms there. It takes what is let and does not look for a street: the rich live
  where rooms were free when they looked.
* A road is told as one thing between the two towns whose shortest route leads over it. What it saves is reckoned by a tonne of
  sacks from market place to market place, with it and without it, times all that passes; whoever only uses a part of it saves
  less than that.
* A film takes about a second for each year at 1280 by 720, so one of three hundred years takes some minutes, in which the
  window answers slowly.
* A machine nobody knows is shown at its full rate and one just learnt at its practised rate, so the figure jumps up on the day the idea arrives. The two stand apart on the page.
* The outline has the panels' orange (201, 96, 42), while draw marks pieces in a lighter orange of its own (0.93, 0.50, 0.16). A chosen street or site can show both at once.

**pipes, water and floods** (23 and 24 December 2026)
* In a hundred years of the small region of planet 7, with people living on it, nothing was laid in a
  street: no gasworks was founded, and no council had the coin for a water works. Relief and wages
  take all that the rate brings. (An earlier run of 105 years said nothing at all about it: the country
  had starved, and one person was left by 1765.) Where five gasworks were put down by hand in 1750, the
  firms of three laid mains of their own by 1753, 2.3 km in 17 streets of Greyclearing, and about a
  quarter of the homes before them were joined twelve years later. In a second such run no firm did.
* River walls wait for coin as well. With 80,000 pounds a month given to each council and floods made five
  times as frequent, some twenty to forty went up in two years, round villages and before towns; by
  themselves four in eight years of planet 3 at one time, and none in twelve since the first day has its
  plan. Each stretch of river asks for itself, so two walls may close round one village.
* A works, a shop or a farm buys gas and current wherever its town has any, whatever lies in its street.
  Only homes are held to the net.
* What a flood does to the fields is reckoned from the mean slope of a tract, and the picture and the
  houses go by the ground itself, so the hectares told are not quite those one sees under water.
* A river is judged by the share of its water that falls inside the region; what comes from outside
  never floods.
* Farmers begin dams for their fields (two on planet 1 in 1757, one on planet 3 in 1758) and give them up
  within weeks as too dear, before anything is bought. The bill follows the price of clay and stone, and
  that moves by a factor of three to fifty between the plan and the first look at the market: 4,800
  pounds and then 249,000, 54,000 and then 133,000. In eight years such dams were reckoned at anything
  from 2,000 pounds to 1.3 million. The same prices decide on every river wall. No lake stands for fields.
* **Power dams.** No company has been seen to build one, and none stood on the first day of 1950 on the three grounds that were looked at. `iso-run water
  --current` says why, valley by valley. On planet 5 the best give 1,200 to 4,200 kilowatts and a megawatt hour for 0.12 to 0.23 pounds, on planet 7 90 to
  900 kilowatts for 0.16 to 0.86, in the mountains of planet 1 (30,-60) 250 to 1,100 for 0.38 to 0.47; the plan of the first day counts on gas and oil at a tenth of
  that, which nobody raises, and the stations stand empty after a year. Where a dam would pay the town has a third to a half of the coin. The plan asks for a valley
  now and builds a dam where that is the cheapest (`works::water::fall_for`); nobody has seen it choose one by itself. Made to choose (the price of all other current taken thirty times),
  it put up eight on planet 5, and until the evening of 25 December none of them gave anything: beside the heaped wall the water was thought to fall 1.3 metres, and the turbines asked for diesel. Mended:
  they gave 55 to 802 megawatt hours a week. The figures above are from before that: a megawatt hour of falling water comes to a tenth less now in 1950 on planet 5 and to a third less on planet 7, and in 1900, when
  wheels and those who mind them were dear, to a fifth of what it did (0.07 to 0.17 pounds where it was 0.41 to 0.89). So **the first day of 1900 on planet 5 has two power dams** by its own choice, 350 and 265 megawatt
  hours a week at the end of the year. Weighed over five kinds of luck, two years from 1900: 1,500 fewer of 690,000 alive (t -1.5; -3,900, -4,000, +1,000, -400, -400), a suspicion and no proof. The bill of
  14,000 tonnes of cement for ten megawatts at thirty metres is 40,000 cubic metres of concrete, from memory within what real dams of that size took, and was left.
* Trams are laid by hand in the smoke test, and carry people. No council has laid one yet (see **Great works**). A tram whose town has
  no current goes on running.
* **Water from the tap (25 December 2026).** Of seventeen water works of 1900 on planets 5 and 7 none lifted anything for a year: for want of
  bleach, of diesel, of a pipe that only wears out. Nearly all of them pump now. What is left: where the pumps want current they get the little
  there is; a hall has no wheel in the river (`river_kw` is nought in its sums); and people still buy half of their water by the pail.
* A flood drowns what lies behind a wall that closes round a village on flat land only up to the wall in
  the picture; beyond the houses it stays dry there too. The turning ends of a wall go over side streams.
* What a flooded hectare was worth is read from what its farmer last reckoned to sell from it. Where a
  price has run away floods look dearer than they are, and walls along the fields go up for it.

**ice, low water, ditches, bridges, wells, lakes, buses and fish** (24 December 2026, by whoever built them)
* **Nobody wins ground from a river.** A town takes ground by the water that is flooded like any other, so a wall opens no
  new ground to it, and there is nothing to weigh against what the land would sell for. Cutting off a loop wants a
  river whose line can change: in `land` (cells, tracts, banks), in `ways` (boats and bridges on it), and in every wall and
  dam that is kept by its metres along the river. Not begun.
* Merchants mean to lay in 5 to 13 weeks before a winter, and what really lies on their shelves hardly follows it: more
  than that lies there unsold in most towns all the year. Families and farms lay nothing in.
* Lakes and the sea freeze by the weather for boats, and by a monthly rule in the picture.
* The paper never has a word of the ice: whoever tells of it gives it a weight of one at the most, `record` counts six
  tenths of that, and a headline begins at one. It stands in the list of what a town has done, among everything else.
* Whoever looks for a line reckons with the depth of the water under a bridge and not with how wide it is, since he does
  not know that before he is across. Over a deep bay he may still lay a bridge of miles: on planet 7, region 48,20, the
  state has a road of 8.5 kilometres in 1930 of which 5.8 hang over the sea beside the coast (it would have paid, by the
  loads of the first day).
* `rail_bridge_metre` can be chosen, and one was raised in that region for a while. With the first day as it is now no
  railway of 1930 crosses water wide enough for it, there or in region 30,-60. No smoke test asks for either great bridge.
* A ditch that nobody scours and a mill that nobody minds cost hours, and where the hours are lacking no harvest suffers.
* The fuel of a pump house is that of a farm's engine for the same hours, which is too little.
* The wells of an old country are in the list and not on the land: nothing stands there, and nothing is seen of them.
* A village has a well or has none. It does not run dry, and how many houses draw from it is asked once. On new land one
  takes three years or more to be finished, for want of stone, rope and hands like everything that is built there; and
  where the farms have little coin hardly one is begun (planet 7, region 14,-65: two for sixteen villages in four years).
* What springs give a town (`WELLS_M3_S`) is the same everywhere, in a desert and on chalk.
* A lake of a town lets down the same all through the dry months and is never found empty. No town has been seen to build
  one by itself. From 1950 on three of thirteen towns wanted one that would have paid (up to five times over), and each
  saved for the school first that the law asks for; since 25 December a town may save for a lake beside that, and nobody has watched one fill yet. The rules have run by hand (smoke test).
* Buses are not drawn in the streets. At the end of 1950 they ran in two of twelve towns of region 30,-60.
* **Nobody has a car, in any year.** Homes of 1970 and of 2000 (small region of planet 7) open with more than one bicycle a
  head and not one car among 129,000 people. Only the car that is built one by one has a price on the first day, 53 pounds;
  the one from the line and the modern one have none, though both are known. So councils, who lay a car park by the cars that their
  people own, lay none. In a trial where one in eight had a car, four of eight councils
  wished for one before anything else, found the ground, and had no coin for it.
  (The picture counts what people own since 25 December, `About::owns`, and no longer last month's sales. `state/council.rs` still counts in the stores
  itself, when it thinks of building.)
* A town's bus lines come and go with the month in which they are counted, and nobody mourns them.
* Boats that do not go out keep their hands for as long as they are hired, and pay them for nothing.

**what only works together, and what councils and laws do** (23 December 2026)
* A founder thinks of two halves and never of three. A wireless wants a set, a broadcast and
  current, so it waits until a station stands. Nobody has watched that chain to its end.
* A station and an exchange were founded for homes in trials where every founder looks at something
  new (`works::given::CURIOUS=1`; it is one in four otherwise). Neither was built within the year. The
  founders had put 387 and 280 pounds into the building; the station's builders then asked for loans of
  5,000 to 27,000 pounds, the exchange's for 11,000 to 46,000. Lenders read a plan before
  they lend on it now (`banks::read`) and would give them little: the
  plan keeps what it was to earn on the day it was made, while its bill follows the prices.
* What a founder reckons with is what homes would give *today*. In a town that has just had coin
  given to it by an edit prices run away within weeks, and a plan that paid in February pays no
  more in April. Trials with edits should give little coin and look early.
* What a founder of a gasworks or a power station expects of homes is what they would give for gas or
  current. That they also pay for being joined, and that the mains are his to lay, he learns only when
  the works stands (`works/demand.rs`, `building/nets.rs`).
* A plant of sun or wind sells by the week and needs its battery or its oil engine from the first
  kilowatt hour. A little of it in a large net would need neither. The market has no hours of the day.
* A telephone exchange takes current, a kilowatt hour a month for each line, and makes nothing where
  none is sold. A founder builds a generator with it; one that the player sets down by hand does
  not have it and stands idle, whatever coin it has. The first ones ran on jars of zinc.
* A works that is set down by hand within a week of the town hearing of the idea gets one pound: what
  its parts cost is not worked out until the town's costs are (`works/edit.rs`, `stand_up`).
* The one station of the trials that could be traced from its founder to its last day, a picture
  house's own, made current on 7 September 1750 and failed on 21 October owing 1,708 pounds.
* `the_crafts` stops the mills where the same good is also made by hand. A lorry without a driver in
  an open pit, and a tractor without one, are helpers of miners and farmhands, and the law on
  driving does not reach them.
* What is stolen goes from merchants only. Works, homes and barns lose nothing.
* What offices make is bought by merchants (`office_work`), banks (`banking_insurance`), and firms, the court and the registers of sold land and houses (`law_accounts`), a few
  thousand hours a month in a small region: enough for benches and for no office house in 1750. Nobody insures anything.
* NO_COURT, STOLEN, WATCH_KEEPS, LAMPS_KEEP, STALLS_SAVE, NO_DESK and the evenings of park, church and
  library are guesses or from memory.

* **Where coin lies now** (26 December, `nothing_stuck`; `iso-run coin` prints all of it: whose the coin is and what of it nobody has touched for a year, the purses in which most lies still,
  what each bank reckons with, and what of all that wants mending is done). (a) *The yards are empty, the tills are full.* On planet 5 the menders have 1 to 3 in 100 of all coin where they had up to 20, on planet 7
  1 to 2 where they had 17, and on Stella's planet 1 to 3 until 1770 and 7 by 1780, where they had 49 in 1764. But a bank lends only to somebody who asks and can pay it back, at five in a hundred by the law of 1750, and he is soon
  found: on Stella's planet in 1758 the largest till held £3.9 million of £11.5, offered all of it, lent £8,400 in a month and had nobody go away without a safe loan. So coin is not stuck by being
  asked for in vain any more; it is saved by those who have more than they spend, and nobody has a use for it. Whether bankers with idle coin should ask less than the savers' three in a hundred and their losses is not decided, nor who
  else would borrow: councils and the state could. Ventures are another matter: there £154,000 a month was asked for in vain in one town, and a banker of £11,000 is right not to lend it. Banks own as little as on the day on which they
  opened, since their owners take home what they earn. (b) *Banks lose much*: one learnt within three years on planet 7 that it loses 13 in 100 a year on safe loans, mostly to merchants against goods, and then lends less, rightly. Whether the pledge is read too
  kindly has not been looked into. In each of three lives of Stella's planet most banks fell between 1760 and 1775, and with this rule works and merchants lose their coin there as families do. (c) *Mending waits for timber.* A quarter to a half of what wants mending is done, and most of the rest waits for
  timber, boards and doors, which the sites that rise bid away from the menders. The old yard finished its orders with less work than they took: when it was rich it took so much off the price of an order that a tenth of the work counted as all of it. So its houses were
  sounder than they had a right to be (72 of 1000 far gone in 1758 on Stella's planet, where it is some 135 now, and 550 by 1780). That country goes under with the old program as with the new: timber at forty times its price, a real wage of a fifth, tens of thousands hungry from 1758 on, and nobody has looked for the cause. (d) The great farms keep fourteen weeks' outlay in hand all the year round (`KEEP_WEEKS`), also when the harvest has just been sold: that is most of what
  lies still in a country without banks. (e) Coin put by for a works, a firm or a company stays on the site for a year when that stands still. (f) *The same field was let again every week* in some towns
  (mended by `as_many_as_eat` and `own_country`, 28 December: when ground was let anew one old lease gave way by no more than its own size, and only rich towns were measured again. By 1854 the farms of Stella's long game paid rent on 7.15 million hectares
  where landlords had 2.85, on 973,146 leases. A landlord has one lease in a town now, and beside it at the most the one that runs out, and rent that is behind for more than half a year is lost: treaties *One lease for each landlord* and *Rent that nobody has*).
  (g) *Coin that goes round makes things dear.* In one life of planet 5 to 1775, with one luck and by the program some hours before the last, food cost twice as much in the 1770s as in 0.15.0 (11.1 times the first price where it was 5.4), fields let for
  3.4 pounds a hectare where it was 0.9, half the families had less than a month's income in hand where it was one in fifteen, and 283 works ran in 1775 where it was 747; the real wage was the same, wages in all were 5 in 100 higher, and nobody went hungry in either. The silver came four years
  earlier there. Whether this is luck, the silver or the rule has not been weighed.

* **The country in figures (26 December 2026).** (1) What the board says was made in the first months is the plan of the first day and not what anybody made (`world/wares.rs`, `stands_good`): on planet 5
  (`--quick --cut 120,160 --before 0`) output stands at 11.5 million pounds a year at the end of January 1750 and at 2.4 in June, for the plan has thirty times as many horses, clocks, lamps, stoves and jewels made as are
  made afterwards (horses 1.8 million a year in January, 55,000 in July). So the mean of 1750 is nearly twice too high, on every line that has output in it, and hard times are reckoned from the second year on.
  (2) `output` leaves out rents, trade, carriage and the state's own work; an economist would have them in. (3) How unequal wealth is goes by coin, savings and shares: nobody names a price for the ground and the houses of a
  family. (4) Prices of a single market day make the price level jump by a tenth from month to month in so small a country; "Over twelve months" on the page smooths it.

## The look of towns, after the twenty faults of 23 December 2026

The full list is in `.claude/reports/townstrue.json`. From afar a town keeps its true size, as decided
that evening (ROADMAP.md). The orchards are mended in part only, and what else is open stands here as
well:

* **Orchards have several patterns and still no cause and no limit.** By its builder's count one trial had
  164 km2 of them beside 4,099 km2 of ploughland, and a town of 2,000 at Reedlinn is ringed by them.
  Whether so much fruit can be eaten or sold was not looked into (`fields`).
* **A straight line still runs through a large city where one size of patch meets the next.** Leaves
  hide it in summer. Over a city of 300,000 in 2040 the ground turns from green to red-brown by some
  nine points of 255 within one row of the picture, from 8 km and again from 15 km. Half of it is the
  roofs, which close their gaps and get deeper all at once. A greener ground alone moves the line and
  does not take it away.
* **The parks are pale, sharp-edged squares again once their trees have shed their leaves**, seen from
  10 km and more (Brandley in the leafless months).
* **The outline of a large city is a round one with an even edge**, though it reaches out along its
  roads a little: at Reedlinn a single arm stands out.
* **Between the towers and the terraces there is only a thin belt of flats.** Round a court (4 to 6
  storeys) they win over a terrace only where a room saves some 85 hours a year, one street in
  twenty about 1900, and offices take many of those: 60 blocks, two rooms in a hundred, in a city of
  300,000 in 1950. What a journey and the custom of passers-by are worth (`TOWN_TRIPS`, `CUSTOM_HOURS`)
  are guesses, and they say how broad the belt is.
* **Nearly half of all rooms in a city of 2040 are in council estates** (45 in 100). The sample reckons
  in hours and knows no council that has to find the money.
* **How much floor shops and offices want, and how long after an idea people build with it, is given to
  the sample by the year** (`towns::sample`), from memory. Where they stand, how high and of what is
  reckoned. A game founds them in `works`, and nobody has seen the middle of a city grow in one.
* **Carts drive on over the water beside the ferry** where a road crosses a bay (`traffic`; Cypresshaven,
  planet 7, 120 by 160 km, at the mouth of its river).
* **A town at the edge of the region is laid out beyond it**: a house and a tree of Windstrand stand in
  the water past the cut (planet 7, 120 by 160 km; `towns::layout` or `scene::places`).
* **Few works have a siding**: eight in twelve towns of 20,000 in 1900, and five of the twelve have any.
* **A great pit is a bare sheet from afar.** At a kilometre across, with one road round it, it looks
  like a missing tile beside a town of 1750 (Stratcreek and Ulfkopje on planet 7). It is laid by `mines`.
* **Shadows cost the most in a large city**: 14 to 22 million triangles in the shadows and 1 to 3
  million in the picture, between 2.5 and 15 km over a city of 300,000. It was 12 to 19 before the
  greens and trees came.
* Slabs still have an end wall without a window (`drawn`).
* How the old towns were built has changed with this, and with it the first year of a game: five in a
  hundred fewer people at its end, on six seeds out of six, in a country that starves either way.
* The region of planet 7 that was looked at has no frost. Snow on roofs and slush in the streets
  were looked at before the last merge only.

## What is new, and who goes by it

* **trade, building, towns, state** use what their town knows from the first day on: a carrier takes the
  first lorry as soon as it pays, builders hire every machine there is, houses and schools are built in the
  newest way known. The rule they could ask stands in `cost` (`pace`, `takes_to_it`), and the board has a
  kind for their users to be added to (`board::Users`).
* **people**: what has to have a wire or a pipe comes at a pace of its own (`JOINS_YEARS`), and founders
  reckon with `FILLS`. Both are straight lines over years and could follow the same S.
* **works**: a machine does as much in one works as in the next (`cost::Sheet::does` goes by the town),
  while hands differ (`Workplace::knack`).
* **fields**: a farm of a hundred hectares and one of a thousand are one size, and all farms under the plough
  of families are taken to have ten hectares (`USUAL_SMALL`).
* **Machines go by their good.** A works that has looms of the first kind has iron ones on the day on which it
  takes to them, for nothing, and so with a reaper that binds or a tractor on air tyres. Only the pulled combine
  is a good of its own.
* **Hands at a bench** are never asked whether a machine would pay them: the card says that it would not.
* **What an idea would bring a town** (`knowing/gain.rs`) is reckoned for a shop that runs a machine all year.
  So the iron loom paid 3 to 88 times over in eleven towns, sellers went there at full speed, and no shop in
  them was large enough to have one.
* **Farms of the old country** begin without the drills that some of them are taken to have, and few are made:
  of the sowing between a tenth and a fifth was done by drill, up and down for fifty years, and no S.
* **Large before small** shows in the trial alone. In the region works, farms and tracts of all sizes stood
  within a few hundredths of each other.
* No region has lived long enough to show a whole S of a machine. `iso-run taking` shows the rule alone beside
  what was counted, and `iso-run run --ideas` who goes by what in a region.

## Numbers to look up or fit when tuning begins

* **The land** (planet, 23 December 2026). The causes are real, the sizes were chosen by trying
  some eighty mixtures on planets 1 to 8 and looked at once more on 9 to 16: SWELL 500, SWELLS_LAST
  15, HEAT_LIFTS 1000 (1,600 by memory of the source), CUTS_SHALE 1 (granite is then cut at a third
  of the least its source gives), CHALK_FALLS 20, STREAM_BEGINS 100, MELTS 20, HILLSIDE_KM2 2,
  CREEPS 0.1. Middle height is 217 m where the Earth has 376, land over 2,000 m 1 part in 100 where
  it has 6, coal under 2.4 parts in 100 where page 3 says 4. The builder's guess at the next cause:
  the floor of the sea grows too old (270 to 310 million years, the Earth's 60 to 80), so little of
  it sinks and arcs add little new land. That would move the continents.
* **Herds and land** (fields, people): there is no fur among the goods, so hunters bring meat and
  hides alone. Land is bought by whoever has more coin than half a year's income, at 0.45 of what he
  asks of a mill (`GROUND_ASKS`). In the first years few have that, and a field then goes for some ten
  years of what it has left of late, below which nobody sells, where England paid twenty to thirty; and
  that is far less than the rent it should bear, so it is a few pounds a hectare. No family borrows to
  buy one. A bank that has taken land for a debt still counts the whole debt as lost, until it sells.
  An estate asks 4 in 100 for its woods (`ESTATE_WAITS`), and which woods are an estate's is luck by the
  share of let land.
* **The first day** (world, works, people, fields): BEAST_WORKS (6 years for an ox) and GROUND_HOURS
  (200) are from memory.
  **Why hands are idle, as a sum** (`iso-run morning --plan`; coarse planet 7, 1.2 million people, hours a head
  and year, of 1,586 in all): the house takes 456, the land 412, hire 207, benches 328, and 183 are left
  over. Where the land is good (120 by 160 km) the land takes 333, benches 410 and 209 are left. On the land it is about
  what is known: 412 hours a head on fields and with beasts, and Allen's days for 1750 come to some 440 by our
  own reckoning. So the rest is missing beside it, or people of 1750 were idle for as long: no source for
  their idle hours was found. Three causes are seen in the plan:
  (1) goods weigh too little against wages, so what is bought asks for few hours (`comparison/reading/ways.md`);
  (2) those who own have 0.7 to 2.0 pounds for each head of all and buy goods for two thirds of it: the table of wants is
  soon full for them. Servants who live in take a part of the rest (26 to 70 hours a head of all), rooms and houses another;
  (3) those for whom there is no work are planned as if they were paid. That closes as long as all of it is spent, and since 24
  December those who own do spend it (a landlord need not save for his old age). Paid by the hour they work the plan
  sinks round by round to nothing, so it was tried and taken back.
  By month the land asks for between 59 and 121 in 100 of the hours of those who live from it on the whole of planet 7, and for 54 to 103
  in the small region, April most in both. In a month over 100 the towns have to help, or something stays undone: families
  leave their weeds.
  Rent as the plan finds it is 166 hours a hectare in the small region and 306 on the whole of planet 7 (planet 4 was not looked at again); England
  paid some 280 in 1750 (Clark 2002, reckoned here from pounds an acre).
  **How far a true opening reaches.** Looking for work, in 100 of all hands, on the first morning, after a week, after a
  month and at the end of March, main of 24 December five in the morning (money in, no first evening) and then with it:

  | Ground | without | with the first evening |
  |---|---|---|
  | small region, two lucks | 80 59 40 28; 76 66 35 33 | 57 53 20 23; 57 50 18 16 |
  | all of planet 7 | 85 56 36 29 | 60 53 29 35 |

  At the end of 1750, 1751 and 1752 it is 39, 26 and 30 in the small region, and 51, 49 and 45 without; at the end of 1750 on
  all of planet 7 40 and 50. After twenty unseen years (`--before 20`, small region, two lucks) nothing of it is left: 121,900 and
  134,600 of 192,700 people live with it and 115,200 and 132,000 without, and 59 and 60 in 100 look for work, 43 and 50 without. What is asked for in vain by the end of March is nine tenths of all with it and without.
  **Where the days leave the plan** (24 December, `leaves_its_plan`; `iso-run morning --plan --streams` says it good by good,
  job by job and trade by trade). Of what the plan uses in a month so much is used, in 100 by worth, after a week, a month, two
  months and at the end of March, small region of planet 7 with four lucks, and all of planet 7:

  | | luck 1 | 2 | 3 | 4 | all |
  |---|---|---|---|---|---|
  | before (main of 07:52) | 81 64 52 41 | 84 64 49 29 | 81 59 42 32 | 82 60 44 30 | 82 60 40 25 |
  | main at 0.12.1, which has `schooling` | 82 65 58 49 | 86 66 43 30 | 81 59 41 31 | 82 61 44 18 | 82 60 41 24 |
  | now, with it as well | 86 66 58 50 | 86 67 55 46 | 84 65 56 47 | 86 67 55 48 | 84 62 48 39 |
  | and with the dinner (below) | 87 76 70 62 | 87 76 68 59 | 86 74 67 61 | 86 75 67 58 | |

  It does not stay there: 39 at the end of June and 41 at the end of the year (luck 1, before the last merge). Prices more than three times off at the end of March: 13 to 19 of some ninety goods on main at 0.12.1, 6 to 12 now. Each figure is held against the plan of its own
  day, and the plan is another one now: at its own prices it uses 11 pounds a head and year where it used 19. Six of that went when the ground was laid out by its
  farmers (cheaper corn, and none for sties that lose money), and one and a half when hours at home were priced at what they are worth. As many or rather more look for work than before: 19 to 20 in 100 at the end of March in the small region and 27 in the whole one (15 to 21, and 20, on main at 0.12.1). That is because the plan
  has 78,000 people on the land of the small region where it had 130,000, and 105,000 who live by a trade where it had 53,000. Before, whoever
  lived on the land cleared the waste and nearly all of them were at work; now little of it pays. And trades sell half
  of what the plan has, so 15,000 to 17,000 of theirs look (14,000 to 17,000 of half as many). The people are nearly as many (two lucks, end of 1752: 197,700 and 197,000; 199,000 and 198,700 on main). The faults that were found, each
  with its sum in the commit that mends it: the first morning had no week before it, so every bench stood still on it. The plan ate
  apples in May. It laid the ground out by knobs, 1.06 million hectares under the plough for 0.6 that were sown, and farmers began to turn it
  over at once. A family had one bench. Milk soured from day to day while a town met once a week to buy it. A goat's milking was charged to her
  wool. Yarn spun between meals was planned at a day's wage. A works that takes forty days to make bacon or a year to
  make leather opened with nothing begun. Families ploughed before they threshed, and half of all corn lay in their ricks through the
  hungry months. Their longer hours on small fields (`SMALL_HOURS`) were not in the plan. Farms opened with half of all coin. A
  mill that stood idle four days in the week asked twenty pounds for oil that cost it nine. Ground was broken by the
  prices of the month. A fifth of the last harvest was missing from the barns. And hours at home were counted at a day's wage
  when it was reckoned what is left for those who own the ground, so that of the whole region's landlords none could keep a servant.
  **The dinner.** The food, the fuel and the wear of a family's week are one run in the books, and a run does as much as its scarcest thing allows.
  When the milk was drunk in the morning nothing else left the larder in the evening, but the family was full. So of 1.02 million kilocalories that a
  head is said to eat in a year 0.35 left a larder when it was found; with the last code of the branch 0.46 to 0.65 of 1.0 to 1.1 in the first year (small region, luck 1). About half of all food costs nobody anything, and every figure of hunger,
  of the price of corn and of what a wage buys has been read in a country that eats for nothing. The mend is one commit on the branch
  `piece/leaves-its-plan-dinner`. With it the small region goes from 190,000 to 175,000 to 187,000 at the end of 1750 and 141,000 to 165,000 a year
  later (four lucks), and of 480,000 in 1900 275,000 are left after a year. It waits because the country of 1900 has to live (477,000 of 480,000 are left without the mend), and
  it ought to be the first thing that the next piece on food takes in. What the country lacks, on the small region in 1750 with the dinner, million
  kilocalories a head and year: 1.25 come off the land and the plan has 1.43; 0.25 rot, of which the plan knows the fruit only; and oil, bacon, butter, flour,
  sugar and fish are pressed, salted, churned, ground and landed at a third of the plan, so people eat twice its corn, and corn is five times as dear by July.
  **Still apart, the largest first.** (a) *Hands on the land.* It takes 475 hours a head in the first year where the plan has 340 to 370: 55 for
  clearing and marling where the plan has 8, 70 for picking (50), 105 for ploughing (100), 37 for sowing (16). Ploughland grows from 57,000 to
  100,000 hectares in ten months, tobacco from 1,400 to 17,000, at the prices of three years too, since a dear spring is in those. The
  families' own ground asks for twice the hours that they have from February to October. (b) *Homes.* The first rent of a room
  is 1.20 pounds a year (`FIRST_ROOM_HOURS`, 200 hours from memory), and a new one costs 0.27 at the edge of a town
  (`Curve::edge_room`). So building pays four times over: 3,400 houses are begun in the first year, a seventh of the bills is
  spent, and 170,000 of 570,000 pounds lie in the purses of building sites by December, 50,000 more at banks. (Since 25 December whoever builds pays as the work goes. From 1900 on that halves
  what lies there, 435,000 to 313,000 pounds at the end of the first year of planet 7; in 1750 it changes little, 126,000 to 122,000, since those sites do go forward, slowly.) Without any new house the year was no better, so
  it is not what starves anybody. Rents at cost would ask for many more rooms than `ROOMS_A_HEAD` lays out, so either the wants or the bills are
  off: nobody has looked at which. (c) *Loads.* Between towns 1.1 pounds a head and
  year go in the plan, and 0.2 to 0.9 at the end of March; carriers still begin with more hands than they keep. (d) *The first evening* finds work for 103 of the 176 hours that
  farms want in the plan and for 132 of 178 elsewhere. (e) *Benches* stood at half of their hours at the end of March, most for want of stuff:
  a chain from fleece to coat has four markets, one a week, and each looks at last month. Such hours are lent to other work since 25 December (`at_the_bench`). (f) *Feed.* A farm bids up to
  what a beast is worth to it, so barley went from 3 to 40 pounds a tonne in a hungry August with 3,300 pounds of the farms' coin behind it. People's own horses
  were not looked at, nor ploughs and horses that nobody offers. (g) *Cane* goes bad in days and is cut in one month. The plan of 1900 had a
  fifth of all food from it and not a stalk came to a mill; it is left out of the plan now, and in life nobody can press it either.
  (h) *Light.* Those who own have 61 pounds a head in the small region, and 22 of them go on lamp oil: more than a tonne a head and year. With the oil and the seed
  for it that is 3.0 of the 10.9 pounds that the plan uses a head. Without these three goods 45 in 100 of the plan is used at the end of March and 36 on main, where it is 50 and 37 with
  them (luck 1, by the first prices). They save nothing since their rents go on when they are old (`purse::stops`), and light is the want that goes on longest. `lamp_oil` gives
  3,000 units a tonne, which is a flat wick with kerosene; the lamp of 1750 is a saucer of rape oil (`oil_gas_lamp.saucer`) and gives perhaps a third of that (from memory). On all of planet 7
  they have 22 pounds a head, and lamp oil is 5 in 100 of it. (i) *Eight benches* (`making::BENCHES`) is a bound that decides 2,700 times in the first
  year of the small region: a group sits at seven of them on the mean after three years. (k) *Time.* A year of the small region takes a third longer than on main (8.6 to 10.2 seconds, 6.8, run in turns): `people` acts for 11 milliseconds a day where it took 6, for its many benches, and
  `building` for 13 where it took 7, for twice as many sites. (l) *Horses* cost 150 to 2,100 times their first price at the end of March (11 to 95 on main), for hardly anybody offers one and those who own have the coin.
  **What a hall bids for a post** (`state`, `Hall::to_market`) is the wage of the day and a little more for each week in vain, and
  the wage of the day is what it paid last. The taxes follow the bill (`treasury::needs`). So where one post too many is wanted, the wage of
  clerks has no end: a hundred times the usual and more within some weeks at the seat of planet 7, whenever they run short. The plan had half of the clerks that
  the laws want, and by December an eighth of all coin lay in the treasury. The plan is mended, and so is the loop (`schooling`): a hall
  offered for the first of its clerks four times what the last one had cost, was mostly the only one who asked, and paid that. It says one
  wage now, by the mean of years, and puts it up by a twenty-fifth in a week in which nobody comes and there was coin for him. What it pays for
  goods is still the last price and up to four times that, with the same end where only a hall buys (linen for a hospital at 33,000 pounds a tonne, 1871).
  Tried and taken back: asking the plan what chance of a place farm people have (`FIRST_PLACE`). With so many
  idle an hour of one's own is worth so little that families hold every field, and nobody is hired.
  A landlord's or a merchant's debts do not stand on the first day: banks open with coin of their own and
  lend from then on. Soldiers are named by no page of the design and have no trade in the facts; surveyors
  have the engineer's, and nobody hires one in 1750; the plan has a parson for each church of a
  town (`PARSON_A_SEAT`) and does not count those of the villages (`state::usual`). The first weeks of the menders' yards go into an order
  that mends nothing (`Menders::as_ever`): what those weeks should have mended is not known.
  Weak besides: of what those who earn have, 56 in 100 go to food and the table in the plan, as the sources have it. Trees are what the whole country lacks most, and not each town. Swine eat
  half as much corn as people. Idle hands make what is asked for in vain (people, making.rs) only where nothing at all
  that is made in the town would pay them, and that is hardly ever so.
* **Harvests** (fields): (a) The likeness of two districts is one number for a whole region, however far
  apart they lie: nobody has measured how it falls with distance inside a country. Rain and warmth
  know nothing of each other, where a wet summer is a cool one in the west of Europe. (b) What a crop
  fears is sourced for hay, wheat, barley, oats and rye; for the other thirty it is from memory. Blight is
  not in: potatoes only fear a wet August like anything else. (c) New ground begins without mould. The
  black earth of a prairie holds more than a dunged field, and bore for decades without any; no figure
  was looked for. (d) The plan of the first day no longer stands on a
  knife's edge between corn and fruit: it knows what an apple costs in January, and how the ground lies follows from what each
  use leaves on it (`choose::lies`). (e) What pigs and hens are worth in the plan is reckoned by their meat, tallow and hides together, and
  yards differ in what a pig costs them (`SHEDS_DIFFER`, a guess), so nobody plans sties that lose money. In a dear year their number grows tenfold all
  the same. (f) The plan ploughs what it sows and a tenth more for fallow.
  (g) Corn and milk in many towns sell at
  what the flail, the pail and the cart cost and for no more: the farms bring far more than the towns
  buy, and most of the country eats its own.
  (h) Goats crowd out cows, also in a cool country: 180,000 to 320,000 of them in one region after five
  to twelve years. A goat gives as much milk for an hour's work as a cow and wants no corn; what kept them
  out of England is in no rule. (i) The young of a herd that could have been grown up by now are not
  counted by age, so a herd answers a good price in the same year.
  (j) Towns say often that seed is lacking, each about once in three years: mostly flax, hemp, rice, oats and
  potatoes, sometimes rye. Where it lacks a tonne of it is worth ten to twenty times its corn, for that is what
  a field bears from it, and so the price of all corn of that kind goes there for some weeks: barley 132 pounds,
  rye 418, rice 368 in the first two years, where 8 is usual. Barley lies in the houses meanwhile, and nobody
  there thinks of selling it (`people/own.rs`). (k) A tract's `Harvest` counts only what still stands on
  it. When all but a patch of millet at the edge of its range is in, a warm summer reads as 236 in 100.
  (l) What people themselves bid for the feed of their horses has no ceiling, with the harvests and without: where oats
  or hay run out the bid grows nearly threefold each week, on five kilograms sold. Oats stood at 26,470 pounds a tonne in
  Greyclearing on main and at 2.6 million with the harvests, hay at 286,000 (`iso-run follow --good oats`, planet 7, `--cut 120,160`,
  spring of 1750). It is not the seed: the farms bid 14 to 45 pounds on those days. (m) The two lines `fields` of the stopwatch come
  to 1.6 seconds a year on one thread where main has 1.4 (region 48,20,120,160): the season is worked out for each field once a week.

* **What falls off beside something** begins cheaper than its users would pay (straw 0.6 hours a
  tonne, bark 0.1), because the cost of a run is shared by worth and the main thing is worth more
  than it costs. Scrap begins at the walk with the barrow, and no dearer than a quarter of what
  iron costs (31 hours a tonne in 1750).

## Wishes for the picture

**Work in the fields** (`fields/afield.rs`, `scene/fields/work.rs`, `crops.rs`), 24 December:

* Wool comes in all the year in `fields`, so there is no week of shearing and nobody is seen at it.
  The same holds for milking: the hours of it are in the day's work with the beasts, and one line of
  cows on their way home stands for them. Hedging and spreading have hours in the farms' backlog and
  no place, so nobody is seen at those either.
* Each crop is ripe on one day of the year in all tracts of a climate (`Slot::reap`), so all the oats of
  the country are gold and then stubble at once. In life hill and valley are some weeks apart.
* Most of what is meant to be sown is not (`fields/grow.rs`: whatever is not in the ground in its weeks is
  left). On planet 7, region 48,76,70,80, some 20,000 of 68,000 hectares of spring crops came into the ground in
  1750, and about half in 1751 to 1753; rice was meant for 7,400 hectares and stood on 740. The picture shows it
  since 24 December: wide ground at rest, and corn on a part of it. It is not the seed, of which they had
  all, and not the farms that hire, whose ploughing was all done. It is the families: in March 1750 round the
  town of middle size there, their part asked 181,000 hours of ploughing and 27,000 of sowing a day, and all
  their hands had 35,000. Ground was only ploughed in the very weeks in which it was sown. Now it is opened up
  to 120 days ahead (`OPENS_AHEAD`), with the same hours in all. Of a hundred hectares whose weeks of sowing were
  over, 7, 6, 6 and 11 were left unsown round that town at midsummer of 1750 to 1753, where without it 24, 8, 11
  and 15 were (`iso-run follow --thinks fields`: `left` beside `stand`). Most of the rest that is meant and does not
  stand is no lack: rye, wheat and oats that came into a plan after their season and wait for the autumn (`wait`),
  12 to 20 in 100 of all. What is still missing: an hour of the families counts a quarter of a farmhand's wage in
  what they mean to grow (`small.hour`), and that the weeks of sowing are dearer than the rest of the year is
  in no sum of theirs, so they still mean to sow more than they can. The picture does not show who ploughs
  ahead: `afield.rs` tells of teams on ground that is being sown only.
* The hands that pick fruit are in the ledger, some twenty on a tract for four weeks, and nobody is seen in
  an orchard: `scene/fields/work.rs` knows ploughland and meadows only.
* A rick yard has room for six to eight ricks. A farm with more corn or hay than that shows a full yard
  from July until spring, and not how it shrinks (`Crew::stead`).
* While the calendar runs, a camera that stands still over a valley has 110 to 220 of its 325 patches laid
  anew every day, at some 55 thousandths of a second of one thread each: the tonnes on the roads near by,
  what a town's market says of its shops and cars, and the hands and herds of the farms are a step further
  every day (`things::changed`). Dressing them for their fields is a fiftieth of that.
* A wagon goes from a field to the rick yard in a straight line and through the hedges on its way. If a
  yard or a river lies in the way there is none.
* What a tract holds is handed out to its fields afresh whenever a farmer changes his mind
  (`fields/plan.rs`, `hand_out`). Woods stay now, but an orchard or a pasture may still change places.
* When the calendar runs fast a field is ploughed in a few seconds and the team moves on by a band
  at a time. It does not glide.
* Whoever looks back at an earlier day sees the fields as a usual year has them, with stooks and hay but
  with nobody in them: the board of that day is not kept, only that of the year's end (`game/past.rs`).
* `iso-run view --as-if 1965,combine,sprayer` draws the land as if its farms had such machines. Nothing
  later than horses has been seen in a game that came there by itself.

**What jumps while the eye moves** (`scene/stage/tree.rs`, `draw/patches.rs`), 25 December. Patches change places by degrees,
the best patch there is shows in each square, and what the eye goes to is made first. `iso-run view --script` takes films of it
(`roll NAME`). What is left:

* After a great turn of the wheel in 1950 one still looks at large houses for a third of a second to a second before the fine ones are
  laid on the card. A patch is some 4 MB of ground, since each triangle where two inks meet has corners of its own.
* A patch of the size of 8 km takes 130 thousandths of a second to be made in 1750 and 330 in 1950, five times as long as one of 16 km, and holds the picture up
  the most when one goes out.
* A long pull along the land by a key runs before the fine patches at the edge one goes to.
* **A picture still costs more while the eye moves**, since fine patches are seen where coarse ones stood and patches change places by degrees. The two
  wide sheets of shadow take turns since 25 December and only one of two changing patches throws into them. That helps less than was hoped.
  `--flight`, the same program with and without it by turns, ten runs each on a busy computer, middle one of the ten, thousandths of a second: the whole middle picture
  9.3 for 10.5 in 1754 and 14.7 for 16.6 in 2015 (telling the card what to draw 3.3 for 3.9, and 6.2 for 7.5); the slowest one in twenty is as slow as
  ever (17 and 26). Against the program before it, with the wires, wakes and dust that came the same day, hardly anything is left of it: 10.9 for 11.4 in
  1754, and 18.6 for 17.6 for the slowest one in twenty (six runs each). What is left is gathering for the eye and the two near sheets, and what the driver does
  with some 2,400 orders. A second reader's five flights by turns say less: 14.6 for 15.7 in 2015 and 14.3 for 14.2 in 1955. Tried and left out: threads
  of their own for the sheets, and one line for a patch seen all of it, for hardly any is.
* Whoever opens a game near the ground and turns the wheel out within five seconds sees coarse ground without houses at the edges for a third of a second
  (`Stage::under`, `looks/just_opened.txt`).

**Junctions, wires, wakes and what else was drawn last** (`scene/things/junctions.rs`, `overhead.rs`, `play.rs`, `drawn/wayside.rs`), 25 December:

* Nobody drives on a slip road. Cars go along the links of the ways, and those meet in the node: they go round the island of a
  roundabout, and over the bridge at a crossing.
* **Most roads still cross a motorway on the level.** Of 78 nodes where a road meets a motorway that goes on, 17 have a bridge and slip roads in planet 5
  begun in 2015 (`--quick --cut 120,160`), and 9 of 64 begun in 1955. At nearly all the others the two meet at less than 45 degrees, where a bridge would have to be
  longer than 180 metres; at some the bank would stand where houses are, or the road ends before it is down again. In life the road is bent so that it crosses
  square. That would have to be done in `ways`, when a motorway is laid over a road, or its line drawn otherwise near the crossing by `scene`.
* **A motorway can end in the sea.** Its last node lies in the water off a town and so does the end of its bridge (planet 5, `--quick --cut 120,160 --from 2015`, as 0.13.0
  made it, near 46.6,50.7). In the same country one runs along the bed of a stream for some hundred metres (22.1,-5.9), and the water stops square at the tar. Both are how `ways` lays
  the line, and both were there before junctions were drawn.
* A junction is found once for a sight and is part of no page of the board: nobody pays for its bridge.
* The board over a motorway shows lines and arrows and no names.
* Coal drops stand in the goods yard of a station, or beside the line before one that has none (under 6,500 m2, as most have). The ground there is nobody's in the books,
  as under a petrol station.
* A pitch takes a part of a park or of the ground of a school. No council lays out a field to play on for itself, and a park of one
  hectare has no room beside its bandstand.
* The crevasses of a glacier are blue strokes along its heights, in groups, and from 6 km they look a little like contour lines.
* A glacier lies on its bed like a cloth: the ground under it is as high as the rock, and its tongue has no thickness.
* Dust goes by the usual weather of the month, as the rain in the picture does, and not by whether it rained today: there is none in a month of 40 mm or more.

* Canyons and tablelands come out of the ages on planets at full size: 34, 29, 10 and 9 km of canyon on planets 5, 1, 3 and 7, up to 15 km of it in one
  piece and some 340 m deep, and 5.5 to 8 in 100 of the land is high and level. `iso-run look --counts` says where they lie. On a coarse
  planet (`--quick`) there is none: its points are three kilometres apart, and a gorge has no room between them. On planet 7 the 9 km lie in
  pieces of one or two, so the only canyon that one would call so was seen on planet 5 (19.15,59.63). Dry blocks that keep their flat top while one river saws
  down are still not a thing that the ages make on purpose.

* The relief hardly shows: the globe is coloured by climate with a faint shade, and trees hide the
  tablelands from afar. A stronger shade of the hills in scene and draw would show what planet now
  makes.
* The crowd in the sounds comes from people() in sound/src/made/towns.rs, one number for a town.
  Nobody has listened yet.
* Solar panels stand square to the street of their field and not to the sun. `Making::vessels` in
  scene would have to turn what is a `PanelRow` to the south, or to the north in the other half.
* A mill made into flats is drawn (`Style::MillFlats`), and nobody makes one yet: that waits for the
  rule by which works become homes.
* A country mill has 310 m2 of ground (`facts/goods/food.toml`), and everything stands on its ground two
  and a half times larger than life. So it is drawn as a tower three metres wide. The mill would have to
  reach over its edge where the field beside it is free, or be given the bank and the pond it has in life.
* A wind farm shows as many turbines as can turn inside its yard, mostly one. In life they stand in the
  fields of others, and `begin` in building asks for no such ground.
* Each small picture is painted when a page first shows it, some three thousandths of a second each.
  A page of forty new ones stumbles for a tenth of a second. If that is felt, paint them on another
  thread and let `ui` show the quiet square until they come.
* Seven settings of a planet have no row of small planets yet: ages, stiff crust, sky squeeze, river
  load, wandering rivers, cold spells, oil. From afar they show too little; a cut or a valley would do.
* A town laid out for 2020 (`view --town`) still has its workhouses, and `view --cut` means two
  things: how much of the region is lived, and that the land is cut open.

## What the player has now, and where it is thin (23 December 2026)

* **Settlers from over the sea may go** (Stella, 24 December: "I kind of want to remove settlers generally"; a wish and not yet an order). Then nobody sails away either, who takes his coin out of the country (`people/passing.rs`).
  One thing first, once people really eat: does empty land fill by its own children? In one run of two years (one kind of luck, eaten for nothing) some 4,000 people on new land had 141 births and 116 deaths in a year, 35 and 29 in a thousand;
  at that pace they are some 26,000 after three hundred years. The American colonies doubled in about 25 years, mostly by their own children (from memory). If births do not answer to good empty land, settlers have been hiding it.
* **The two limits on a wage are on no screen** (24 December). Stella's paper: a wage stands between what a machine would cost that does the same and what one could live on without the work. `Hour::gives_way_at` (`cost/src/lib.rs`)
  knows the first and nobody reads it. A line on the card of a trade and of a town would show where each kind of work stands between the two.

* A ready planet is carried as a number and settings, and made when it is first wanted: a minute or
  two on many cores, perhaps five on a small computer. A coarser net gives another planet, so it
  cannot be shown early. A packed copy can bring them made, at 260 MB each.
* **A first game does not start in seconds, as page 18 wants.** Since 0.11 no years are lived before the
  first day, and what is left is the making of the planet, the first time only (one and a half to three
  minutes), and one plan for the region (some 18 seconds for a million people on eight threads that are not
  disturbed). What would help most: a packed copy brings each ready planet with a region already
  begun, kept as a game of 1 January 1750.
* With years lived beforehand (`--before 20`) a region still opens nearly empty: the first ready planet
  had nobody left on 1 January 1750 on the 24th of December, before the plan of the first day was in.
* On the same region with the program of main before the sourced numbers the world stopped on 30
  September 1743: a bank reckoned with something that is no number. Another run of luck lived on. Not
  looked into: `iso-run run --number 21 --days 1`.
* A world gets no quicker beyond sixteen threads, and the game gives it no more (`game/src/inside.rs`,
  `MOST`). What holds them up is in SPEED.md: a few long chains in `building`, `towns` and `fields`, and
  what one thread alone writes and sorts.
* On the day in January 1750 on which the lanes to the villages are laid a whole region stands still for some
  seconds: four thousand lanes are looked for at once. They could come a hundred a day, but then the carts
  of the first months find other roads, so it is another history.
* What happens hangs on what towns are called: `people`, `banks`, `trade` and `fields` draw their luck
  by a key made of a town's name (`key_of(&first.name)`). Another word in the list of names is another
  history. A key made of the place would not be.
* `World::keep_year` is known by the number `FORM`, which somebody has to raise. Where that is
  forgotten a game says "Whole" on the page of kept games and is lived again when it is opened.
* Countries on the map are kinds of ground (moor, woods, vale). Woods are guessed from rain and soil and
  not from the trees that `fields` puts there, so a wood can have a name and few trees.
* Hills, bays and rivers cannot be renamed by the player yet. Only the first page of a game's own words is
  in the language of the reader: names are English in every language.
* The script for macOS and the workflow have never been run. That for Linux was run on Windows with a program
  that was built already, and packed as it should.
* Deaths beyond the usual are told against 35 in a thousand a year at most (`marks.rs`), by memory of
  Wrigley and Schofield.

**Later life** (students, cures, old walls, work by wire; what the second reader saw on 24 December)
* A university is known by the places it offers, and with the learning times of the facts hardly anybody
  of 1750 has the seven years of school that come before it. With the real numbers one student has gone and finished so far (see **School**).
* A works that was made into flats stands for ever, even where the flats were given up or have fallen. If a
  founder and somebody who lets rooms want the same walls on one day, the second pays for walls that he
  does not get.
* Nobody asks whether old walls suit what goes in: a charcoal furnace moved into a coach works.
* Foul ground and its cleaning do not exist.
* How far old walls, students and work by wire slow a year down has not been measured against a program without them.
* `iso-run view --edits` does not live the same history twice; without edits it does.

**A later beginning** (24 December, planet 7 quick, 120 by 160 km, a quarter of a year lived in 1750, 1800, 1850, 1900,
1950 and 1990; `iso-run morning --from 1950 --plan --days 0,30,90` says all of it)
* The page of beginnings says since 25 December that a country from 1890 on does not hold yet (`beginning.rs`, `DOES_NOT_HOLD_FROM`). **Whoever mends that takes the line away.**
* **A country that opened in 1900 starved in 0.12.0** (mended the same day: `people/shelf.rs`, `bought_for`, and `fields/open.rs`, `as_wanted`). Its first day had no ploughed land at all, and of 479,900 people 113,800
  were left after the year. Where rooms were dear an inn was visited for its bed, so that every rented room was thought to come with a dinner and people meant to eat a fifth of what a body needs; and a country without a
  field was counted as having enough of them. `morning --plan` says now what a head means to eat; sixteen countries of four planets, 1750 to 1990, mean to eat 0.8 to 1.1 million kilocalories and have fields for it. What is
  not looked into: the purses of a planned year are settled in six rounds, rent and the rest in turns (`people/usual.rs`, `buys`), and a few in a hundred still cost more than they have.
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
* Whoever is at rest, the hours that people of that year work, and horses and machines on the farms are in the plan since 25 December (treaties: *The year of work of a later start*, *The machines of a later start*, *Who is at rest in the plan*).
* Fevers of the first years (mended on 25 December): nobody had been vaccinated on the first day of 1950, nobody made a vaccine, and nobody had ever had a fever, in a country that has stood for centuries. As soon as the plan had machines and the people of 1950 lived in towns (508,000 of 700,000, where it was 110,000; planet 7, luck 1), fevers took 5 in a thousand of them in the first year. The fevers lived through counted for nothing until that night: they were reckoned on an evening on which no town had a street on the board. Now up to 45 in 100 of a town of 1900 are safe from throat fever and hardly anybody in a small town of 1750 from anything, since next to none begins there by itself. What is left out of the sum (`people/sickness.rs`, `lived_through`): what one town sent to another, and that the towns were smaller and their water worse in the years before.
* **Where the orders of a later year fell from the first week on** (`as_many_as_eat`, 26 December, planet 5 from 1900, followed through the first ten weeks: bread, shoes, soap, yarn, cloth, sugar, current). Four things were found, and two of them are mended.
  (1) *Railways without coal,* mended. Since anybody had heard of diesel engines coal was worth nothing to a railway (`Carrier::saves`), so none bought any, and from March on trains stood still with loads that waited for thousands of days. (2) *Current that did not pay,* mended. It stood in every town at what it cost beside the coal mine, so of 37 power stations 24
  made nothing from the first morning on, and whoever needed current lacked it from the third week. The plan looks now for what current and gas cost in each town (`World::put_made`; the smoke test on 1900 asks for it). (3) **Everything else still stands at what it costs by the best way in the whole country.** On the first evening 45 to 52 in 100 of what works make fetches what it costs them, less 15 in 100, and
  `week::run_line` makes next to nothing of the rest: in the first two weeks of 1900 bakers wished to bake a third of what was asked for, spinners a tenth, and the hands went home. With the mean cost of all ways as first price for everything it was 75 in 100, and small regions did far better (planet 7, luck 1: made in the first year 5.9 for 3.1 million pounds, 22 and 88 hungry at the ends of two years for 368 and 819).
  But on the whole of planet 1 corn became half as dear again beside the oil of palms and olives, the plan fed the country on oil, and 111,700 were hungry and 60,100 dead after a year for 2,800 and 36,700. So whoever takes it up has to ask first why the plan lets a country live on oil. (4) **What stands in a yard or a works wears out and is not made again.** In the second year from 1900 on planet 3
  carriers had half of the locomotives, electric trains, steamships, carts and horses that they need and less, and freight stood at five to twenty times its cost (`iso-run gaps --number 3 --from 1900 --to 1902`, seen with the prices of (3)). That a works whose run brings in just what it costs should make all that is asked of it was tried once more on top of all this, and again
  nothing was better for it.
* **The works of a later year stop in the ninth week**, as it was seen before that (`late_works`, 25 December). On planet 7, 1950, one works in sixteen does less than a tenth of what it could on the first day, one in seven after six weeks, and six in ten in the
  middle of March (`iso-run morning --number 7 --from 1950 --streams --days 0,14,42,70`). In a whole year it is better than it was: at the end of 1950 74 to 93 in 100 of the works with ground of their own stood still and now 64 to 73, and 32 in 100 of all of them for want of stuff where it was 61
  (three kinds of luck on two planets; `iso-run run --works`). The works lose their orders evenly from the first week on: on planet 5 they make 0.81 of what they could on the first day, 0.57 after two weeks, 0.38, 0.26, 0.19 and 0.14 after ten, and what a thing costs them climbs meanwhile to two and a half times, for
  their crews stand about. **What was tried and is not it,** each by itself, planet 7: ventures (`INTO_ONE` at nought: 1,161 of 1,863 still in March, and 1,152 with them); four weeks of stuff in every works, which nobody had to buy again for a month (a reserve and a part of a lot now: 1,214); the
  weeks of sugar and shirts that lie in every house on the first morning (none of them: 1,131, though families then buy 60 to 70 in 100 of what the plan sells them and not 28 to 52); the corn that nobody planned (`held::sows_the_rest` left out: 1,210, and 177,600 hungry in December, so it stays); that a works whose run brings in just what it costs makes half of what it is asked for (`week::run_line`, `EITHER_WAY`: on the first day everything
  costs what it costs, so all of them ask one another for half; with all that is wanted made at that price 1,096 stand still in March, and after a year hunger and output are what they were, so it was left as it is, though it looks wrong).
  **What is seen beside it:** families take in a third more than the plan has it and still buy less than it says, in 1950 and not in 1750 (0.9 of it from the third week on); the hands of farms have a tenth of a year's work in January, where the plan spreads their pay over the whole of it; and from March on most of what people ask
  for they ask in vain, so by then it is the works that cannot, first for want of current and coal. In 1750 the same happens, and less of it: 82 in 100 of the plan are used in the first two weeks and 65 in March.
* **Four years on a later country is better off on one ground and not on the other** (second reader, 25 December: `iso-run run --from 1900 --to 1904` and 1950 to 1954, main before this piece against it, two kinds of luck on each planet). On planet 7 the hungry of four
  Decembers together are 55,200 and 70,600 before and 14,600 and 16,300 after from 1900, 9,400 and 48,700 before and 17,900 and 21,600 after from 1950. On planet 5 it is 7,900 and 6,500 against 10,500 and 3,800 from 1900, and from 1950 400 and 3,400 against 2,400 and 7,200,
  with 16,000 and some 20,000 fewer people at the end. Works sell one and a half times to four times as much in the fourth year from 1950, and still two in three small ones and nearly nine in ten large ones stand idle on the last day.
  **Silver floods planet 5 in every later year:** a tonne costs 500 to 4,000 pounds to make and the mint gives 8,800, so in four years 2.3 to 2.8 million pounds of new coin come to 1.9 million from 1900, with this piece or without, and from 1950 1 to 2.2 million before it and 4.8 after, for silver works run better too.
  Wages follow slowly, and what they buy falls to a tenth to four tenths of the first year's. Here a pound is so many grams of silver for ever (`treasury::mint`); in 1950 nobody coined silver for whoever brought it any more, and whether a later country should is not decided. What falls on planet 7, where little silver is, from 1.1 to 0.5 in 1900, is not explained by that. All of this was lived before the parts of `first_people` on later years were in (treaties 256 to 258 and 262).
* The plan of a later year closes as well as that of 1750 since 25 December: 96 to 99 in 100 of all that is used, 36 to 68 kg of meat a head, half a tonne to a tonne of sugar beet, in 1850, 1900, 1950 and 1990 on both small planets.
  What was wrong in it is told in TREATIES.md (*A price of the plan can fall*, *Not every furnace burns the same*, *As deep as its years*). What it still has too much of is not known; nobody has held it against the tables of a real 1900 or 1950, but for coal:
  1.2 tonnes a head in 1950 where Britain burned four.
* Sixteen of the largest works of planet 5 in 1950 lack current at the end of the year for each that did not, and power stations lack coal while pits lack the coin to hire: a pit that has sold little for three months has nothing to pay a thousand hands with
  when it is asked for ten times as much. A works offers for the smallest thing what stands still without it (`market_day::holds_up`), so that is no longer what stops them.
* A works that has no wheel, and to which water would be cheapest, waits for a water wheel in a country where nobody makes any (four works of 1,897 in 1950): `cost::power` asks of the fuel whether it can be had, and not of the engine.
* Those that stand still from the first day are telegraph offices, graphite, ethylene, candles and drainpipes, about 1 in 15 of all: the plan gives nearly every town a plant of its own, and the smallest there is could make many times what a town uses.
* **No debts stand on the first day.** Companies that laid a railway in 1870 have shares and no debts, no farm has borrowed on its fields, no council on its waterworks, and all savings lie in drawers: in the first two weeks people carry
  them to the bank. Banks there are as many as there were since 25 December, one in every town from 1812 on (`banks::LATER_BANKS`), but each begins with 10,000 pounds, which is meant for 1800. The treasury of 1950 holds since the year of work is that of 1950: 134,000 pounds on
  the first day, never below 66,000 and 115,000 at the end of the year (planet 7, one kind of luck).
* **No power line lies between two towns of a later first day**, for the plan has every town make its own current (`works/usual.rs`, `travels` leaves out what comes by wire). A company that opened the first line would find nobody who sells.
* **Late things, followed from their maker to what they change** (25 December, planet 7, 2010 for two years and 1950 for two; `iso-run coin --out`, `follow --good`, `ways --net`). *They work:* antibiotics are made (0.02 tonnes in 1950, 0.2 in 1951, some 4 in 2010), merchants bring them, families and councils buy
  them and half of all goes into cures. Industrial robots are made, 130 in 2010 and 28 in 2011, and stand on farms and in works. Motorways lie there, 193 km in 2010, and in 1990 they carry two tonnes in three (that some of it goes in containers follows from what the lorries cost and is shown nowhere); canals and railways have been given up by 1970.
  Buses run in the streets, trams between towns in 1950 (40 km). A school law holds, for half of the children after its first quarter of a year (96 places for a hundred children on the first day of 1990 and 50 from April on). *They hardly do:* rented computing has a hall, which sells 46 hours in January 2010, asks for two and closes in the winter,
  for nobody needs it whose clerk can write by hand; work by wire is not to be seen; solar panels, wind turbines, telephones and laptops are sold from stock, and in the second year a thirtieth to a sixth is made of what the first year made. *Nobody:* one student in a country of 844,000 people of 1990, and no study sold before November; no container ship and no port for containers, for no
  region of this size sends anything overseas; no artificial minds, which come after 2020.
* The years between are gone through for the country as one place. No town of it has shrunk, no pit has closed, no
  works has a story, and no street is older than its houses. And not all of it follows from what is known here: how many people
  study and read, how many rooms a head has, how far from the middle people live and how many houses one builder puts up
  goes by the year (`knowing/past.rs`, `towns/sample.rs`), as it was in the countries that went first.
* What lies there on the first day differs from one year of opening to the next, because each has its own plan:
  on this ground 46 km of railway in 1850, 170 in 1900, 248 in 1931, 178 in 1950 and none in 1990, but 295 km of motorway.
  It is also another with each change to the plan of the first day: 1950 had 42, 178 and 192 km of railway in three builds of one afternoon.
  Prices and loads of the first day are used for all years before, so what was dear in 1840 and is
  cheap now looks as if it had been worth building then. What it goes with is of its year.
* **No railway is left in 1990.** Lines of the years before ask tolls and are given up like any other since 24 December. Those of 1950
  carry 36 to 1,790 tonnes a day, and forty years later all have been given up for the lorry. With another plan of the first day most were gone by 1940. A lorry costs
  about 0.02 hours of work for a tonne-kilometre here, and really cost about 0.06 in 1950: that is a matter of the facts (`facts/ways.toml`) and was left alone.
* Now and then a station of the years before stands where no road gets to: one of those of 1950, at the end of a line of 42 km that carries 930 tonnes a day.
* **A canal goes round in rings where the land falls faster than its locks can follow each other** (`ways/line`): it was seen to dive under itself. Such
  a plan is thrown away now, and there is no canal there; a flight of locks would be right.
* Canals and railways of the years before may run through streets that were built after them: a town grows without looking what lies in its way.
* **Roads round a town are few and short-lived.** One round Wulfcote was reckoned for 171 tonnes a day, carried 218 as soon as it lay in 1910 and
  247 in 1920; then better roads came elsewhere, half of it went another way, and in 1930 no load goes there. In the last opening of 1950 that was
  looked at one round Greyclearing carries 98 tonnes a day and one round Stenwood nothing. None has been watched in a live year, and no ring.
* **Nobody lays an airfield on a region of this size.** Stella is content with that; what might be done about such things one day stands at the end of `TOY.md`. Three airways lay in the opening of 1990 and carried 0, 0 and 27 people a day, because
  the sum took everybody who passes on the quietest stretch of the road between two towns. It takes those now who go from the one to
  the other (`Board::travels`, `traffic::case_by_air`), and between towns more than 100 km apart that is some 45 a month.
  Really people fly further than the ground reaches, and nobody here travels beyond its edge.
* To begin in 1900 takes a minute on this ground and nearly two on the whole region of 34 towns, in 1950 a minute and a half and
  three, in 1990 a minute and a half and four: half of it for the plan, which is made twice, half for the ways.
* New land that opens in a later year has no works, as in 1750, and has brought what a year takes of all that asks for one. Nobody has looked at it: whoever lands in 1950 would bring most of what he needs by ship for years.
