# Why do the works of a later year stop?

Look/works-of-1900, 28 December 2026, corrected the same day by a second reader. Branch `look/works-of-1900` (last commit 6b7cf78da), copy `D:/WS/isostate-work/copies/look-works-of-1900`, on merge-1 of last night (1e6d2783e, before `engines`). First reader's tables and scripts: `D:/WS/isostate-work/scratch/works-of-1900` (`out/`, `py/`, `kept/`); second reader's: the same folder, `sk/`.

## The answer

**They stop twice, for two reasons, and only the first was found by the first reader.**

1. **In the first week the plan's price stops them.** The plan of the first day gives most goods a price below what its own works need to make them (`first_prices`: the cheapest way anybody knows). In all twelve plain lives from 1900 most works fall under half of their plan within seven days. A trial that mends the price mends that week: 0.50 to 0.73 of the plan by hands, for 0.07 to 0.18. This holds.
2. **From the summer on they stop for want of stuff, whatever the prices were.** This is what leaves them standing at the end of 1901, and mending the price does not touch it. Their makers of stuff (steel, yarn, sawn timber, fuel, current) had too few orders in the spring, because everybody worked up his store; when the stores were empty, nothing came after them. On top of that **the plan burns and saws wood that does not stand**: on planet 7 it uses in a year six to thirty times all the trees of the country, and by the middle of June 1900 hardly a grown tree is left.

**What proves the second.** The mended country (price and wood) was given 60 in 100 of the stuff that its plan has works take, every four weeks from February 1900, put on the dealers' shelves out of nothing (1.6 to 2.0 pounds a head and year). In the second half of 1901 works then make 2.47 pounds a head and year for 1.03 (planet 7, luck 1), 1.23 for 0.79 (planet 7, luck 2) and 1.72 for 0.77 (planet 5, luck 1), and do not sink any more. The same country was given 1.5 pounds of coin a head and year for its families instead, so that it had more than twice its coin by the end of 1901. Works made 1.08 for 1.03 and 0.65 for 0.77. **So neither buyers nor coin hold them down after the spring. Stuff does.**

**What the first reader's mends come to**, now with a fourth luck, twelve pairs: a good first month, a better first year on planets 3 and 7 (11 to 43 in 100 more pounds from April 1900 on), nothing sure at the end of 1901, and **on planet 5 a third to a half fewer pounds from works in the second half of 1901 in three of four lives**. I would not build them alone. With the wood set right as well, the end of 1901 is better than with the price alone in seven of seven pairs (15 to 76 in 100 more pounds).

`DOES_NOT_HOLD_FROM = 1890` has to stay.

## 1. The first week

**What holds of it.** I read the code at each place, recounted, and lived luck 4 on planets 7 and 5.

* Planet 7, luck 1: planned works and pits sell for 2.98 million pounds a year, take stuff for 2.40 and pay 1.57 in wages. That leaves a loss of 0.99 million. 0.89 to 0.95 of all works hours lie in works that lose, in ten plans of 1900; without porcelain 0.82 to 0.94.
* **It is no matter of later years.** In 1750 it is 0.88 and 0.93, in 1800, 1850 and 1960 0.92 to 0.93. Works of 1750 stop in the first week too, and then come back to 0.4 to 0.5 of their plan by themselves. Those of 1900 do not.
* The step from price to cost lies between two sums of the plan and not in the works: without porcelain 1.34 to 1.77 times, and 1.03 to 1.05 from there to what a works really pays.

**What does not hold: "a run that does not pay" as the first cause of 0.84 to 0.91 of the hands** (0.74 and 0.88 with luck 4 on planets 7 and 5). The count (`py/first.py`) looks at the orders of the week before. On the first day those are the plan itself, by construction, so in the first week missing buyers cannot show. They are missing:

* With the price mended, works sold 0.42 (planet 7, luck 1) and 0.47 (planet 5, luck 1) of the plan in the first week. Homes bought 0.23 to 0.40 of it and should have bought 0.65 to 0.83. Works bought 0.03 to 0.09 of it from one another and should have bought 0.4 to 0.5, benches counted (`sk/sales.py`, eight lives).
* The bicycles of Stenwood (planet 7, luck 1): on 3 January people wanted 24.5 of them at up to 1.69 pounds. The plan has some 140 sold there in a week.
* **A case of my own, day by day** (planet 5, luck 1; `iso-run follow --who W522 --good tools,steel --town Eelbridge`). The tool smithy W522 in Eelbridge asks 4.03 pounds a tonne; the board says 2.91. It sells nothing before the last week of March, when it lets 8.4 tonnes go at 2.58. It pays 9 to 17 pounds a week in wages, its purse goes from 120 pounds on 7 January to 65 on 11 February and to nothing on 4 March, and its hands from 44 to none. But on 2 January the dealers asked 2.80, less than the plan's price, for 7.5 tonnes, and sold 2.6. The plan has some 26 sold there in a week. The smithy had 68.7 tonnes of steel in its yard and bought none in all that time, so the two steelworks of the town, with some 600 tonnes on offer every week, sold 0.3 tonnes on 5 January, 6 on the 12th, 1 on the 19th and none on the 26th.

So the price stops nearly all of them in the first week, and with a right price half of the work would have stopped in the second for want of orders. That is the beginning of the second stop.

## 2. From the summer of 1900 on

**The price mends itself and the works stand still all the same.** Plain program, planet 7, luck 1, by hands of the plan (`py/why.py`). The mark for whether a run pays (1: it does) rises from 0.11 on the first day to 0.54 after a year and 0.79 after two. The part of a wished run for which there is stuff falls from 1.00 to 0.57 and 0.35. Works do 0.07 and 0.05 of the plan. It is the same on planet 5, luck 1, planet 7, luck 4 and planet 3, luck 2: pay from 0.12 to 0.20 up to 0.74 to 0.79, stuff from 1.00 down to 0.29 to 0.57.

**How the gap opens** (`sk/classes.py`, twelve mended lives, all alike). From April to July 1900 makers of things for homes are back at 0.39 to 0.54 of their plan. Makers of stuff are at 0.19 to 0.49, and on planets 3 and 5 always behind the others. In the first week works buy 0.16 of the stuff that the plan has them buy and use 0.71; from February to the middle of July they buy 0.19 to 0.34 and use 0.28 to 0.39 (planet 7, luck 1; `sk/chainstock.py`). So they live on their yards: 4.9 weeks of the plan lay there on the first day, 2.3 after a year. Town stores of steel, fuel, timber and firewood held three to six months. When those are gone, in August to October, the makers of finished things fall to what the makers of stuff can do, and below it.

**Why no single gift helps much** (planet 7, luck 1, second half of 1901, pounds a head and year from plants): nothing given 1.03; things from the land, the woods and the pits 1.34; fuels 1.55; what works make for works 1.70; all three 2.47. A works needs all of its stuff at once. That is why the mend of any one chain shows so little, the wood too.

**It is not one good.** What works lacked first, by hours lost in the second half of 1901: timber, sawn timber, tools, vegetables, steel, current and diesel on planet 7; current, steel, vegetables, paper and tools on planet 5; current, vegetables, sawn timber and steel on planet 3 (`sk/roots.py`). From July 1900 on only 0.05 to 0.34 of what was lacking was not to be had anywhere in the country. The rest was on offer in the same town (0.24 to 0.53; half of it at more than the run would bear), lay there and was not on offer, or lay in another town (0.22 to 0.42) (`sk/where.py`, `sk/why_not.py`; five lives). I did not find out why it is not brought.

## 3. The wood that is not there

**The fault, in the code.** The plan asks whether it fells more than grows (`wanted_over`: timber and firewood together against `grows_m3`). What grows is reckoned in `fields/open.rs`, `Country::year`, line 517, on `g[WILD]`, that is on all ground on which trees could stand, as it was "before anything is ploughed". Then the same plan ploughs, mows and grazes most of it, and `settle` cuts the trees down with it. In 1900 nearly nothing is left. And the sum is made for the whole country, though each town is to fell its own.

**What stands on the first day against what the plan uses in a year** (`sk/wood0.py`; `woods.csv` of `iso-run panel` on the branch). Timber and firewood in cubic metres, without what is cut from waste:

| Start | Plan, a year | Standing, all ages | Lasts |
|---|---|---|---|
| 1900, planet 7, luck 1, plain and mended | 802,000 and 1,153,000 | 48,000 and 199,000 | 3 and 9 weeks |
| 1900, planet 7, luck 4, plain and mended | 756,000 and 1,397,000 | 26,000 and 54,000 | 2 weeks |
| 1900, planet 3, luck 1 plain, luck 4 plain and mended | 2,328,000, 2,223,000 and 1,462,000 | 1,053,000, 2,168,000 and 1,076,000 | 5, 12 and 9 months |
| 1900, planet 5, lucks 1 and 4, plain | 3,314,000 and 3,421,000 | 5,746,000 and 7,161,000 | 1.7 and 2.1 years |
| 1900, planet 5, luck 4, mended | 2,022,000 | 928,000 | 5 months |
| 1850, planet 7, luck 1 | 1,513,000 | **1,300** | 7 hours |
| 1750, planet 7 and planet 3, luck 1 | 457,000 and 1,016,000 | 3,292,000 and 7,966,000 | 7 and 8 years |
| 1960, planet 7, luck 1 | 145,000 | 2,861,000 | 20 years |

In the mended lives of planets 3 and 5 with luck 4 six of ten towns have less than a month of their planned wood standing round them, and one town holds most of the trees of the country.

**One case followed.** Planet 7, luck 4, mended: 45,500 cubic metres of grown timber stand on the first day, 6,500 on 25 February, 800 on 22 April and 7 on 17 June. In Dustfen, whose plan fells 24,000 a year, 1,679 stood. Its timber costs 0.10 pounds on the first day, 0.14 on 22 April, 298 on 12 August and 420 at the end of the year. The first year brought 8,300 cubic metres of the 376,000 planned for the country. A quarter of all that plants lacked in the second half of 1901 ends at timber, and another sixth at firewood and charcoal.

**The trial** (`TRIAL_WOOD=2` on the branch): what grows is counted on the ground that the same plan leaves to the trees, and wood has a claim on ground in the plan (`choose::lies`) as on any other day (there it is already one of the uses). Counting alone (`=1`) is not enough: with no ground to be had for trees the price of timber runs off, to 1,967 pounds in one search. With the claim it settles at 0.5 to 3.2 pounds for 0.10, the plan uses 44,000 to 416,000 cubic metres, and 9 to 68 years of wood stand on the first day.

Pounds from plants a head and year, without porcelain, at the prices of the plan with the price mended; days 7 to 91, 91 to 364, 364 to 546, 546 to 728. Hands: hours hired in works, a head and week. (`sk/final.py`)

| Planet, luck | Program | Pounds | Hands | Hungry day 364 / 728 |
|---|---|---|---|---|
| 7, 1 | plain | 1.12 1.06 0.59 0.49 | 2.61 1.44 0.72 0.56 | 885 / 409 |
| 7, 1 | price | 1.23 1.42 0.96 0.60 | 1.68 1.38 0.96 0.69 | 238 / 3,072 |
| 7, 1 | price and wood | 0.94 0.95 0.86 0.69 | 1.61 1.12 0.94 0.80 | 633 / 25 |
| 7, 2 | plain | 1.07 0.99 0.68 0.61 | 2.37 1.38 0.72 0.56 | 215 / 8,243 |
| 7, 2 | price | 1.19 1.25 0.76 0.50 | 1.63 1.29 0.83 0.55 | 93 / 8,273 |
| 7, 2 | price and wood | 0.79 0.83 0.74 0.78 | 1.27 1.07 0.83 0.93 | 16 / 294 |
| 7, 3 | plain | 1.13 1.08 0.60 0.44 | 2.69 1.46 0.82 0.45 | 154 / 18,234 |
| 7, 3 | price | 1.16 1.20 0.72 0.51 | 1.61 1.27 0.73 0.51 | 1,222 / 2,388 |
| 7, 4 | plain | 1.00 0.90 0.48 0.53 | 1.98 1.19 0.56 0.39 | 309 / 1,271 |
| 7, 4 | price | 1.07 1.29 0.85 0.50 | 1.44 1.21 0.71 0.45 | 514 / 1,505 |
| 7, 4 | price and wood | 1.00 1.23 1.15 0.88 | 1.37 1.18 0.98 0.83 | 186 / 31 |
| 5, 1 | plain | 0.96 1.12 1.10 1.11 | 2.41 1.35 0.97 0.88 | 26 / 229 |
| 5, 1 | price | 1.10 1.01 0.72 0.57 | 1.73 1.25 0.89 0.73 | 394 / 663 |
| 5, 1 | price and wood | 1.08 1.19 0.89 0.71 | 1.82 1.28 0.93 0.84 | 305 / 518 |
| 5, 2 | plain | 0.98 1.29 1.12 0.89 | 2.18 1.31 1.00 0.89 | 24 / 450 |
| 5, 2 | price | 1.16 1.13 0.73 0.60 | 1.62 1.16 0.80 0.70 | 276 / 139 |
| 5, 3 | plain | 1.55 1.14 0.63 0.51 | 3.55 1.60 0.75 0.60 | 387 / 893 |
| 5, 3 | price | 1.22 1.10 0.72 0.59 | 1.83 1.38 0.86 0.80 | 1,587 / 137 |
| 5, 4 | plain | 0.96 1.16 1.17 1.01 | 2.15 1.32 0.90 0.83 | 166 / 215 |
| 5, 4 | price | 1.02 1.07 0.68 0.46 | 1.45 1.11 0.67 0.59 | 212 / 49 |
| 5, 4 | price and wood | 1.05 1.06 0.85 0.62 | 1.73 1.22 0.85 0.80 | 221 / 202 |
| 3, 1 | plain | 0.94 0.96 - - | 2.12 1.13 - - | 36,782 / - |
| 3, 1 | price | 1.17 1.17 0.85 0.59 | 1.63 1.21 0.74 0.54 | 61,353 / 278,820 |
| 3, 2 | plain | 0.89 1.03 0.89 0.74 | 2.10 1.30 0.83 0.67 | 22,013 / 218,962 |
| 3, 2 | price | 1.30 1.31 0.89 0.63 | 1.78 1.24 0.78 0.55 | 710 / 9,570 |
| 3, 2 | price and wood | 1.26 1.18 1.04 0.82 | 2.24 1.15 0.89 0.83 | 956 / 51,829 |
| 3, 3 | plain | 0.81 0.88 0.71 0.68 | 2.73 1.28 0.79 0.64 | 92 / 125,381 |
| 3, 3 | price | 0.99 1.05 0.62 0.44 | 2.05 1.33 0.87 0.59 | 582 / 775 |
| 3, 3 | price and wood | 0.98 0.93 0.82 0.76 | 1.95 1.30 0.99 0.84 | 86 / 4,031 |
| 3, 4 | plain | 0.94 1.15 0.94 0.71 | 2.11 1.30 0.85 0.66 | 5,544 / 4,297 |
| 3, 4 | price | 1.24 1.33 0.97 0.74 | 1.75 1.27 0.87 0.69 | 35 / 397 |

"Price" is all four mends of the first reader, as on the branch: `--given TRIAL_PRICE=4 --given TRIAL_STALE=1 --given works::given::TRIAL_CREW=1 --given works::given::TRIAL_NONE=1`. Wood adds `--given fields::given::TRIAL_WOOD=2`.

* **The wood against the price alone:** in the second half of 1901 more pounds in 7 of 7 pairs (15 to 76 in 100) and more hands in 7 of 7. From April to December 1900 a third fewer on planet 7 with lucks 1 and 2, elsewhere 11 in 100 fewer to 18 more.
* **It is a part of the cause and not the whole.** The works still sink, by 18 to 42 in 100 from the rest of 1900 to the end of 1901, except on planet 7 with luck 2 (6). When wood no longer binds, fuel oil, diesel, current, brass and lubricating oil do.
* **On the plain prices the wood alone does nothing** (planet 7, luck 1: 0.45 pounds for 0.61 at the end of 1901, porcelain counted).
* **It explains some of what the first reader could not:** why planet 5 did worse with the price mended. Its plain plan leaves 5.7 to 7.2 million cubic metres standing, the mended one 0.9 with luck 4, and 0.15 to 0.39 million a year were felled there in 1901 for 0.36 to 0.84 (lucks 1 to 3).
* **Lived, the woods still go.** People fell four to thirteen times what the honest plan has (planet 7, luck 1: 401,000 cubic metres in the first year for 47,000), since the market price falls back to the cost of axe and cart within weeks: nobody asks anything for the tree. That is open in `open/land.md` ("woods are felled faster than they grow") and belongs to whoever mends that.

**From 1750, wood alone on the plain program, two years, luck 1:** pounds from plants in the second year 0.48 for 0.51 on planet 7, 0.47 for 0.47 on planet 5, 0.46 for 0.49 on planet 3; homes use 3 to 10 in 100 less in it; people the same; hungry at the end 575 for 66, 12 for 0 and 228 for 4,211. About twice as much wood stands at the start on planet 7.

**By the four goals** (`sk/vit.py`, `iso-run run`, luck 1, 1900 and 1901; one life each, so only a first look):

| | Planet 7: plain | price | price and wood, 1900 | Planet 5: plain | price, 1900 | price and wood |
|---|---|---|---|---|---|---|
| Fields, thousand hectares | 452, 468 | 422, 414 | 498 | 619, 610 | 459 | 536, 631 |
| Ideas in use | 101, 98 | 103, 100 | 101 | 103, 102 | 101 | 102, 104 |
| Works | 2,425, 2,245 | 1,798, 1,717 | 1,717 | 3,079, 3,017 | 2,446 | 2,392, 2,433 |
| Hands in works, thousand | 18.6, 6.9 | 16.2, 9.1 | 13.9 | 26.1, 15.2 | 22.5 | 23.3, 14.6 |
| Invested, thousand pounds | 395, 445 | 468, 405 | 565 | 582, 1,171 | 734 | 641, 1,243 |
| Part of the people in towns | 0.53, 0.54 | 0.52, 0.52 | 0.57 | 0.39, 0.36 | 0.54 | 0.65, 0.62 |

The price mend by itself opens with less land under the plough, a quarter less on planet 5. With the wood it is less so, and on planet 5 the country takes in 95,000 hectares in 1901 where the plain one gives up 9,000.

## 4. More that was wrong or missing on this page

* **The mended plan breaks on planet 3 in two of four lives, not one.** Luck 3 makes 308,000 tonnes of petrol; luck 4 makes 402,000 at 0.008 pounds a tonne and burns them in power stations and pits. It takes 1.98 million tonnes of crude oil for that, of which 8,600 are made. The price of a fuel still jumps from round to round. The first reader's second mend cures it for hydrogen and not for petrol.
* **"Planet 5 made half as much in the second year"** is a third to a half once porcelain is left out, which the mended plan prices at 25 pounds a tonne for 0.9. It is a real loss all the same: a quarter to a half of it is cotton, yarn and cloth, in the three lives looked at.
* **What homes use up is the same with and without the price mends** when the wear of what stood in the houses on the first day is left out (planet 7, luck 1, food and table together 1.54 pounds for 1.56 in 1901).
* Hydrogen in four of nine starts, the crew counted into each run (`run_line`), and works that did not hear of orders with an empty shelf (`had_none`): I read these, and they do what the page said. I did not try them apart from the rest.
* Locomotives, wagons and ships: right. No plan of 1900 (twelve looked at) asks for a railway locomotive or a wagon, and for a steamship every four years at the most.

## 5. Suspected and ruled out

* **Buyers and coin, after the spring:** ruled out by the gift of coin, on two planets.
* **Price under cost as the reason for 1901:** ruled out by twelve pairs, and by the plain lives, in which it goes away by itself.
* **Coin that a run needs, loans called:** 0 to 0.03 of the plan at any date. In week nine most coin of farms, dealers and works goes into the banks at once, but they hold notes for it and can pay as much as before.
* **Hands:** 0 to 0.03.
* **Building sites that hold the country's coin.** They hold 0.84 of 2.9 pounds a head after one year and 1.25 after two (planet 7, luck 1, price mended). It looks bad and may matter later, but more coin for families did nothing.
* **Works that open with too much stuff:** four tenths of it gave 0.43 for 0.39 in the first month and less afterwards (first reader, one life). I do not count this as settled: nobody has tried the stores of dealers, which hold more.
* Machines that are all new, the price on the door on the first morning, a run that just pays being made by half, saving, new ventures, masters who take coin home, how fast makers forget: no change, one life each, first reader.

## 6. Not known

* Why the stuff that lies in the same town or in the next is not bought or brought. About half of what was on offer in the town cost more than the run would bear. This is where I would look next.
* Why homes buy in the first week only a third to a little over a half of what the plan has them buy of works, at the plan's own prices.
* Whether the trial in the wood does well on other planets and over ten years; it was lived for two.
* Why planet 3 starves in some lives and not in others. It goes with the corn grown in 1900 (first reader, seven lives). The wood takes ground from the corn: with it 51,829 and 4,031 are hungry at the end of 1901 where it was 9,570 and 775. That may be luck, and has to be looked at.

## Seen beside it

* **Games that stop because a purse holds less than nothing, by millionths of a pound:** merge-1 on planet 3, luck 1, on 31 January 1901 (two building sites, by 0.003 and 0.011 pounds, first reader); planet 7, luck 1, in December 1900 with stuff given (a building site, by 62 millionths); planet 7, luck 1, with price and wood, in `iso-run run` (works 259, by 8 millionths). They belong to the brief on pennies.
* `iso-run morning --streams` and `iso-run food` net what works take and make under one name, so they understate yarn, cloth and steel (`Heard::sum`, `world/ear.rs`). Not checked by me.

---

# Brief for a builder: the plan fells only wood that stands

**Lane B.** Crates `fields` and `first_day` (until this morning the plan lay in `world/begin.rs` and `works/usual.rs`; line numbers below are of main at 213d45692). It changes the first day of every game, 1750 too. Nothing that is kept changes its form.

**What is wrong.** The game begins with a plan of a usual year: who makes what, by which way, at what price. The plan must not use more of a thing than there is. For wood it asks how much of what grows is felled (`first_day/usual.rs`:263, `wanted_over`; `grows_m3` at 275), and makes wood dearer until it is enough. But what grows is counted on all ground that could bear trees before anybody ploughs it (`fields/open.rs`:517, `g[WILD]`), and the plan then ploughs and grazes that ground. So a country of 1900 saws and burns up to thirty times its trees in a year. By June none are left, timber costs hundreds of times its price, and everything that needs boards, charcoal or paper stops.

**The change, in this order, each a commit.** The first two are on the branch behind `TRIAL_WOOD`; take the switch out.

1. **What grows is counted on what the same plan leaves to the trees.** In `Country::year`, inside the closure given to `asked`, the ground of a tract is already laid out as it will be. Take what is left wild, idle or wood there (`g[WILD] + g[WOOD] + g[IDLE]`), times the trees that its kind bears and its growth a year, and times `every`, since one farmer answers for five. The loop at 512 to 520 goes.
2. **Wood is one of the uses among which the plan shares out ground.** `choose::lies` (`fields/choose.rs`:303) weighs plough, meadow, pasture and orchard. On any other day a farmer weighs wood as well (`uses[WOOD]`). Let it weigh the same list; what falls to wood simply stays as it is. This takes out an exception, and without it the first change drives the price of timber to thousands of pounds.
3. **Each town fells what stands round it, or pays the way from where it stands.** Not tried yet. In the plan every town fells exactly what it uses; in five to nine of the ten towns of planets 3 and 5 less than a year of that stands (luck 4). What is dug has the rule already: the nearest pit and the cart from there (`dug_for`, `first_day/usual/digging.rs`:80). Wood should go by the same function.

**A check worth having,** cheap, on the plan alone, as a smoke test: in no start from 1750 to 1990 does the plan fell in a year more than an eighth of the wood that stands in the country. (With changes 1 and 2 it is 1 to 11 in 100 in nine plans of 1900 and 1750.)

**Measure.** Merge `iso-run panel` with it: it writes `woods.csv`, how each town's trees stand week by week. Then `python sk/wood0.py FOLDER` against the table above, and `python sk/final.py`. Lives: planets 3, 5 and 7 from 1900, four lucks, two years, side by side with the program it goes into; planets 3, 5 and 7 from 1750 by `tools/weigh.py`, four lucks, six years; one life of 1990, as `BUILDERS.md` asks. Hold pounds at one set of prices, without porcelain, and not shares of a plan.

**What it could break.**

* Timber costs 5 to 32 times as much on the first day of 1900, so potteries, glass and town gas are laid out for other fuels, and towns with their mills shift. On planet 7 plants make a third less in the first year with two of three lucks.
* Woods take ground from the corn: look at hunger on planet 3 first, where two of two pairs ended with more hungry people.
* From 1750 there is more wood and less ploughland at the start. Look at land taken in over six years.
* On the plain prices it does nothing by itself in 1900. Its good comes with the price mend. So build both on one branch and weigh them together, and merge the price only with it.

**The price mend, if it is built with it** (first reader's brief, which holds in its code):

1. A thing fetches on the first day what it costs there by the dearest way by which the plan still has it made, with the maker's margin. The rule stands for current and gas alone; take out the test on wire and pipe (`Plan::made_at`, `first_day/usual/making.rs`:387), and let `dug_for` take the last pit that is needed and not the nearest. `first_prices` (`first_day/begin.rs`:647) stays as the first guess.
2. The rule for by-products and the rule for scarce things in `think_out` (`first_day/begin.rs`:348 and 358) each keep a mark of their own for what a thing costs when it is made for its own sake (`alone`).
3. A week's making is weighed against what one more run costs, without the crew (`works/week.rs`:281, `bears_times` in `works/market_day.rs`).
4. **Before it goes in, the plan of planet 3 with lucks 3 and 4 has to come out without mountains of petrol.** A test on the plan alone: nothing that is used in the plan is made there to less than half, and nothing is made to more than twice what is used. Without that the mend swaps one false plan for another.

**What it will not do.** The works of 1900 will still sink in 1901, though less. The larger part of that comes from stuff that is there and is not bought or brought, and whoever takes that up should begin with `sk/roots.py`, `sk/where.py` and `sk/why_not.py`, and with the two trials that settle what is looked for: stuff given, coin given (`sk/edits.py` writes the files for `--edits`).
