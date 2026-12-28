# Why does a good that costs pounds sell for pennies?

Look/pennies, 28 December 2026. Written by one reader and corrected by a second, who tried to refute it; what he overturned stands at the end under "What the first page had wrong". State looked at: merge-1 (1e6d2783e). Branch `look/pennies`, copy `D:/WS/isostate-work/copies/look-pennies`. Lives and scripts: `D:/WS/isostate-work/scratch/pennies`, those of the second reader in `skeptic/` there (`skeptic/README.txt` says what is what). Run scripts from that folder with `PYTHONPATH` set to it.

A country is written planet:luck, so 5:2 is planet 5 with luck 2. All lives are `--quick --cut 120,160 --before 0`. "Keeps" means a good that loses less than half in two years. "Cost" is the board's own: the cheapest way of making the good in that town today.

## The answer

**Nobody who has too much of a thing asks what it will fetch later. Each asks a part of last week's price, and next week a part of that.** Merchants, works, benches at home and carriers each have such a rule of their own, and none of them knows what the thing will be worth again. The one good sum the game has for it, `judging::Ahead::to_keep`, is asked for corn and other raw goods only.

* This is the cause for all goods that keep. With one sum for all four sellers (switch `kept`) and nothing else changed, prices under a quarter of cost went from 4.9 to 2.6 in 100 priced weeks (5:2) and from 4.3 to 1.8 (7:2), raw silk and coal tar left out.
* It has to be all of them. The cheapest stall makes the price, so with only the benches or only the works mended little changes, and with only the merchants (and `bids`) half to two thirds of it.

**Salt has two more causes on top, and salt is one good of 148:**

1. **The rent of a shop room runs away in every town, and all storage under a roof is reckoned by it.** On planets 5 and 7 it goes from 0.06 pounds a month to between 4 and 18, where a family pays 0.10 to 0.16. Then it "costs" more each week to keep a tonne of salt than the salt is worth.
   **Why it runs away: merchants ask for rooms for all that they would like to have, not for what lies there.** That is some 180 to 410 rooms at a middling meeting of a town and up to 5,700, where some 10 to 60 are free. Each bids up to 1.64 times what the last room went for, so the rent climbs by that every week until the purses are empty. And nothing in the game asks whether a merchant has a room: it is counted in `rent_rooms` and nowhere else.
2. **The heap of the first evening.** The pans start with 200 days of salt at the pace of a plan in which people eat 7 to 13 times the cured meat that they really cured in 1751 (5:2: 6,072 t planned, 454 t made). With 15 in 100 of that salt in the pans the heap was half as large (5:2) or three quarters (7:2), and the weeks under a twentieth of cost fell from 53 to 28 and from 48 to 16 in 100.

**The rent is the larger fault of the two, whatever salt does.** By the leases that were signed, nearly all of them by merchants, shop rents came to 124,000 to 263,000 pounds a year on planet 5 (5:2 and 5:4), which is 3 to 9 in 100 of all that is made there and in most years more than all that is invested. On planet 7 it was 21,000 to 145,000 (7:5 and 7:6). In nine countries 45 to 190 merchant houses failed in the first three years; with sane rents it was 7 to 71, and 134 instead of 158 in the one exception (5:3). This is the open line in `open/trade.md`, "Merchants' houses fail two to three times as often since ... rent is paid".

**What I would build:** rooms for what lies there, a bid that does not begin from the last bid, one sum for whatever keeps, and in that sum the knowledge that what is made all the year costs its making again when the heap is gone (switches `had`, `bids`, `kept`, `ends`). With the first three salt stood at 0.33 to 0.50 of its cost in the middle in all nine countries, before 0.02 to 0.06. The fourth has been lived in two countries only.

**Two warnings.** It does not reach Stella's goals by itself, and in the first three years it goes against one: 0.9 in 100 more people live off the land. And very dear prices are three times as common as pennies (over four times cost in 14 to 19 in 100 priced weeks, against 5 to 7 under a quarter); nothing here changes them.

## How often, and for which goods

Merge-1, 1750 to 1752, six countries (5:1, 5:2, 5:3, 7:1, 7:2, 7:3), `python count6.py b3,base 5-1 5-2 5-3 7-1 7-2 7-3`. A spell begins under a quarter of cost and ends over half of it.

| How it keeps | goods times towns | weeks with a price | under 1/4 of cost | under 1/20 | over 4 times | ever under 1/4 | spell, middle | nine in ten under | over half a year |
|---|---|---|---|---|---|---|---|---|---|
| keeps | 4,534 | 525,315 | 5.1% | 1.6% | 17.0% | 28.4% | 9 weeks | 69 weeks | 26.3% |
| some months | 524 | 70,739 | 4.2% | 2.2% | 18.8% | 26.5% | 6 | 30 | 11.7% |
| perishes | 975 | 134,089 | 0.7% | 0.1% | 31.1% | 13.1% | 5 | 15 | 3.1% |

* **It is a matter of what keeps.** What perishes is hardly touched, and all six countries are alike (4.2 to 5.9 in 100).
* **It does not pass with the first years.** By year from 1750 to 1755: 3.4, 5.4, 5.8, 5.5, 4.5, 4.8 in 100 (5:2) and 2.3, 4.7, 5.6, 6.2, 6.1, 5.1 (7:2).
* **Which goods** (7:5, 7:6 and 5:4 together, weeks under a quarter of cost, before and with all three switches): salt 1,804 to 412, rope 1,168 to 86, spinning wheels 609 to 60, hand looms 333 to 13, windmills 251 to 11, wool 266 to 43. **Hardly changed:** scrap copper 805 to 756, raw silk 576 to 574, plant dyes 520 to 557, seed cotton 459 to 345, bones 168 to 225, tiled stoves 192 to 183. For raw silk and coal tar I think the cost on the board is wrong. The others I did not follow; families sell some raw goods by a stair from 0.6 of the last price (`people/own.rs`:260), which no switch touches.
* **Heaps are there.** In weeks under a twentieth of cost 12 years' use lay in the town in the middle, and at an ordinary price 0.75 (`python heaps.py`). But the price is too low even for the heap: 68 to 75 in 100 of the weeks under a quarter were under half of what it is worth to wait until all of it is used, at 10 in 100 a year and a family's rent (`python fair.py 100`, 5:2, 5:3, 7:2, 7:3).
* **The other side of it:** where more than two years' use of a good stands for sale, its price is in the middle 0.93 of its cost, nearly twice what such a heap is worth (`python skeptic/fair3.py`, salt left out). A heap often does not lower a price at all. Pennies are the exception.

## Two cases, week by week

**5:2, first town** (`python pen.py proofs/base/lives6/5-2.follow.csv salt 0 0 40`, and `room_shop` in `proofs/t/lives3/5-2.follow.csv`):

| Week of 1750 | What happens |
|---|---|
| 15 | 119 t lie in the town and 1.0 t a month is used. Two merchants hold 66 t. Keeping costs them 0.2 in 100 a week. They ask 0.13 pounds: sane |
| 21 | The first shop room is let, for 0.071 pounds a month |
| 22 to 30 | Merchants ask for hundreds to thousands of rooms. 0.117, 0.193, 0.317, 0.522, 0.858, 1.41, 2.32, 3.81, 6.27: each time 1.644, the first step of `market::steps` with `PUTS_OFF` 3 |
| 31 | Keeping now "costs" 74 in 100 of the price **a week**. They ask 0.021 |
| 33 | What nobody took last week counts as the most anybody would give (`trade/mouths.rs`:93), so the same rent weighs 185 in 100. They ask 0.0057 |
| 34, 35 | 1,004 and 17,670 in 100 a week. They ask 0.0005 and **0.000024 pounds a tonne**. The board says that users pay 0.09; it costs 0.32 to make |

**7:6, first town, followed by the second reader** (`python skeptic/short.py proofs/sbase/lives3/7-6.follow.csv salt 0 24 40 1`):

| Week of 1750 | Shop rent, pounds a month | Keeping, part of the price a week | Price of salt, pounds a tonne |
|---|---|---|---|
| 12 | none let yet | 0.002 | 0.21 |
| 24 | 0.26 | 0.044 | 0.017 |
| 26 | 0.71 | 0.56 | 0.0032 |
| 28 | 1.91 | 15 | 0.00015 |
| 30 | 5.15 | 354 | 0.00001 |
| 33 | 22.9 | they have none left | none sold |

It is the same chain with another planet and luck. It also shows what comes after: by week 32 the merchants had sold out, and **from then on it was the pans and families that kept salt at a few hundredths of its cost for more than two years**, with 116 to 246 t at the pans for 0.006 to 0.025 pounds and 80 to 116 t in private hands, mostly for less. So the merchants' collapse is a matter of eight weeks, and the years of pennies are the rules of works and benches. With the three switches the price in the same town stayed between 0.04 and 0.11 from week 16 to the end of the third year.

**Carts, planet 7.** In June 1750 (7:1, third town, week 25) a carrier put 194 carts on the stall for 0.0057 pounds each and sold 44. **Two weeks later he bid up to 2.65 pounds for 58 carts and bought 45 back at 0.75** (`python pen.py proofs/base/lives6/7-1.follow.csv cart 2 23 28`). He asks what a cart saves him that week (`Carrier::saves`), and that figure jumps from day to day. Beside it stands a second rule, half of the last price for carts he has too many of. Which of the two makes more of the pennies I cannot say: on 5:4 carts were under a quarter of cost in 19 in 100 weeks and in 0.5 with the switches, but on 5:2 they went from 1.5 to 47 when only works and carriers were mended. The thousand pounds are `saves` as well: with empty shops he asks what a cart saves him over its life.

## What was tried

Three years, weeks 27 to 156. Each cell: goods that keep but salt, under 1/4 of cost / salt under 1/20 / shop rent in pounds a month.

| Switch | What it does | 5:2 | 7:2 |
|---|---|---|---|
| none | | 4.8 / 53 / 4.9 | 3.9 / 48 / 13.6 |
| `bids` | whoever hires a shop room begins from what families pay | 4.8 / 53 / 0.17 | 3.6 / 39 / 0.19 |
| `kept` | one sum for all who sell | 2.6 / 48 / 8.9 | 1.7 / 31 / 16.0 |
| `had` | merchants ask for rooms for what lies there and is on its way | 4.1 / 29 / 0.09 | 4.3 / 24 / 0.50 |
| `dry:0.15` | the pans begin with 15 in 100 of their salt | 4.6 / 28 / 6.7 | 4.1 / 16 / 3.6 |
| `bids,kept` | | 3.1 / 2.8 / 0.17 | 2.2 / 0.1 / 0.18 |
| `had,kept` | | 2.6 / 4.3 / 0.10 | 2.0 / 8.1 / 1.5 |
| `none,kept` | merchants hire no rooms at all | 2.9 / 0.0 / 0.08 | 2.1 / 6.1 / 0.60 |
| `had,bids,kept` | | 2.8 / 1.3 / 0.11 | 2.0 / 0.3 / 0.15 |

* **`kept` alone does the general part, `bids` alone does nothing for it.** Goods that lie in a yard and pay no rent gain as much from `kept` as those under a roof (5.8 to 2.5 against 4.1 to 2.6, 5:2; `python skeptic/roofed.py`).
* **`bids` alone is a cap in disguise.** With `bids,kept` the rent stood exactly at the first step of the merchants' bids in 54 to 73 in 100 of the meetings, with 77 to 191 rooms wanted in vain (`python skeptic/top.py`): 1.64 times a family's rent, shared out by lot. With `had` beside it that is so in 7 to 9 in 100, 1 to 4 rooms are wanted in vain, and the rent is what families pay. So `had` is the mend, and `bids` ends the climb where rooms are few: with `had,kept` and no `bids` the rent still got away in two of six towns of 7:2, to 15 and 19 pounds.
* **Taking the merchants' rent out (`none`) does as well for salt,** and is the simplest. I would not, since then everybody reckons with a cost for storage that nobody pays.
* **By seller:** only the merchants' part of `kept` (with `bids`) 3.3 and 3.2 in 100, only the benches 4.6 and 3.4, only works and carriers 4.4 and 4.7, all of them 2.6 and 1.8 (all goods that keep but raw silk and coal tar, 5:2 and 7:2; before 4.9 and 4.3).
* **`yard`** (a carrier parts with a cart for no more than another costs) ends the mad prices of carts (over four times cost 12.8 to 0.0 in 100 on 5:4, 6.2 to 0.0 on 7:1), but on 5:4 9,038 carts changed hands instead of 409, and on 7:1 1,099 instead of 239: he sells them and buys them back. Not fit to be built as it stands.

**Nine countries, before / `bids,kept` / `had,bids,kept`** (`python skeptic/sum9.py`). The first reader had 5:1, 5:2, 5:3, 7:1, 7:2 and 7:4; 5:4, 7:5 and 7:6 are new, and so is the whole third column.

| | 5:1 | 5:2 | 5:3 | 5:4 | 7:1 | 7:2 | 7:4 | 7:5 | 7:6 |
|---|---|---|---|---|---|---|---|---|---|
| others under 1/4, % | 5.4 / 2.3 / 2.6 | 4.8 / 3.1 / 2.8 | 5.9 / 2.5 / 2.7 | 5.7 / 2.2 / 2.4 | 4.3 / 2.4 / 2.8 | 3.9 / 2.2 / 2.0 | 4.0 / 2.1 / 2.2 | 4.3 / 2.7 / 2.5 | 4.3 / 1.8 / 1.9 |
| salt under 1/4, % | 91 / 29 / 35 | 81 / 33 / 19 | 70 / 27 / 12 | 97 / 42 / 19 | 84 / 37 / 16 | 90 / 39 / 23 | 89 / 45 / 36 | 81 / 43 / 22 | 94 / 50 / 16 |
| salt under 1/20, % | 56 / 1 / 3 | 52 / 3 / 1 | 50 / 2 / 1 | 75 / 11 / 8 | 45 / 0 / 0 | 48 / 0 / 0 | 54 / 5 / 2 | 48 / 0 / 0 | 55 / 3 / 1 |
| shop rent | 18.2 / .18 / .15 | 4.9 / .17 / .11 | 8.4 / .16 / .10 | 13.3 / .17 / .10 | 12.2 / .20 / .13 | 13.6 / .18 / .15 | 5.1 / .19 / .15 | 4.2 / .18 / .12 | 5.9 / .22 / .10 |
| houses failed | 190 / 81 / 40 | 178 / 47 / 34 | 158 / 54 / 134 | 172 / 45 / 71 | 45 / 29 / 19 | 84 / 53 / 29 | 49 / 14 / 19 | 89 / 43 / 35 | 93 / 55 / 7 |

**By the goals** (`python goals2.py`, `had,bids,kept` against merge-1; the tool calls a difference more than luck from a t of about 2.4 with nine countries, and of 4 to 5 with three):

| | nine countries, 1750 to 1752 | three countries, 1750 to 1755 (5:2, 5:3, 7:2) |
|---|---|---|
| ploughland | 141,327 to 146,256 ha (t +4.5) | 148,027 to 149,534 (t +0.4) |
| works at work | 1,700 to 1,711 (t +1.3) | 1,887 to 1,895 (t +0.2) |
| hands in works | 2,971 to 3,045 (t +0.9) | 3,291 to 3,188 (t -0.6) |
| invested, of all that is made | 5.2 to 5.1% (t -1.4) | 5.4 to 4.9% (t -2.3) |
| people who live off the land | 44.7 to 45.6% (**t +3.4, worse**) | 41.9 to 42.7% (t +1.7, worse) |
| people in towns | 9.7 to 9.7% | 9.9 to 9.7% (t -1.4) |
| hungry, mean of the years | 101 to 51 (t -1.9) | 204 to 56 (t -1.8) |
| coin that lies still | 8.7 to 10.8% (t +2.2, worse) | 13.2 to 15.5% (t +1.5) |

So for the goals it is no gain that can be shown over six years. It is a mend of a fault.

* **Why more coin lies still: it is the merchants' own, which used to go in rents.** On 7:4 at the end of 1752 merchants held 85,400 pounds instead of 47,000, and 32,700 of that had not moved for a year instead of 12,000; all coin that lay still rose by 20,000 in the same time. On 7:6 with `bids,kept` 27,900 instead of 10,700, and all of it by 23,600. Nobody asks dealers for coin for a works (`open/trade.md`), so it has nowhere to go. That would be the next piece.
* **Why more people stay on the land: likely because corn pays better.** With a sane rent merchants give more for wheat: the middle price rose in eight of nine countries, by 5 to 24 in 100 with `bids,kept`; with `kept` alone by 1 and 8. Bread cost about the same in the five countries I looked at (`python skeptic/corn.py`). I have not followed a family that stayed for it.

**After the first three years** salt sinks again in some countries: 0.63, 0.43, 0.40, 0.24, 0.20, 0.17 of its cost from 1750 to 1755 (5:2, `had,bids,kept`), but 0.63, 0.47, 0.33, 0.33, 0.34, 0.68 on 7:2. The cheap years become "what it always cost". The switch `ends` (what is made all the year will cost, once the heap is gone, what it costs to make) mends that. With all four switches, six years each, two countries:

| | salt beside its cost, 1750 to 1755 | salt made in 1751, t | towns that ran out | houses failed by 1752 |
|---|---|---|---|---|
| 5:2, before | 0.49 0.04 0.02 0.09 0.09 0.92 | 68 | 7 of 8 | 178 |
| 5:2, `had,bids,kept` | 0.63 0.43 0.40 0.24 0.20 0.17 | 341 | 2 of 8 | 34 |
| 5:2, all four | 0.47 0.39 0.42 0.40 0.41 0.45 | 189 | 2 of 8 | 27 |
| 7:2, before | 0.18 0.07 0.03 0.02 0.06 0.26 | 7 | 4 of 6 | 84 |
| 7:2, `had,bids,kept` | 0.63 0.47 0.33 0.33 0.34 0.68 | 362 | 4 of 6 | 29 |
| 7:2, all four | 0.52 0.37 0.33 0.26 0.38 0.58 | 192 | 1 of 6 | 11 |

**The heap does not go sooner.** Pans that get a better price make more: 114 to 365 t a year where 143 to 199 t are used (5:4). At the end of 1755 770 t still lay in 7:2 instead of 319, and 641 instead of 317 in 5:2. That is the plan of the first evening, and only the plan can mend it.

## When it runs out

At the end of these lives towns pay 3 to 120 pounds a tonne for crumbs of salt. **It has not run out in the country: it lies unsold in the next town.** On 7:2 in autumn 1755 (merge-1, week 290) two towns had 92 t on their stalls for 0.000006 and 0.013 pounds while two others paid 118 and 16. How many towns run out in six years, before and with `had,bids,kept` (`python runout.py`): 5:2 seven and two of eight, 5:3 three and two of nine, 7:2 four and four of six.

* Nobody brings it, because merchants go by the price of the month and of the last years, which says 0.04 to 0.5, and in one of the two dear towns no merchant thought about salt at all in those weeks. `iso-run gaps --good salt` (7:2, `skeptic/gaps-7-2.txt`) puts such gaps under "nobody paid that price for a month in the dear town".
* Founders do the same. `works/demand.rs`:265 (`buyers_with`) mixes the month, the last three years and last year; Halbury (7:2) paid 31.3 pounds for 0.35 t a month and a founder reckoned with 0.36, against 0.40 that it costs.
* The amounts are small, a tonne or two a month. So the high price is a crumb, and not a town without salt for want of a maker. I did not try a mend.

## What it was not

* **The market's meeting** (`market/meet.rs`). It takes the lowest ask that is needed, or lets the price climb where all is sold. The asks and the wishes are at fault.
* **The mad rent, for goods other than salt.** See `bids` above.
* **What was left on the stall counts as worth** (`trade/mouths.rs`:93). It carries the fall from week to week, but alone it changes little: switch `left`, 5:2, salt under a twentieth in 49 in 100 weeks, before 53.
* **The weekly write-down of what a shelf cost** (`trade/sack.rs`:176). It stood at 0.035 pounds when the merchants asked 0.00002.
* **Works that end and sell off.** They had the cheapest one on the stall in 2 in 100 of 5,517 low markets (5:3, `python low.py`). Homes had it in 53, merchants in 35.
* **Prices remembered wrongly.** While the price fell the memory was right (0.10 pounds); no seller went by it.
* **A general fault of the first day's plan.** In the middle, goods that keep are planned at 0.8 to 0.9 of what 1751 used; 14 to 21 in 100 of them, salt among these, at more than twice.

## What would a merchant of 1750 have done?

This is reasoning, not a source. He would have put it into a dry barn at a barn's rent and asked a little less than the pan-master must have, so that the pans go cold first and his heap goes slowly. At a family's rent a tonne costs about 0.04 pounds a year to keep, a fifth of what it costs to make. A heap of one year is then worth some three quarters of its cost, of three years a little under half, of seven years about an eighth. He would not have bought the second year's salt, and he would never have sold for nothing, since the last tonne will be wanted again at the full price. With `had,bids,kept` the price of salt beside a heap of over two years on the stalls comes near that: 0.7 to 2.1 times what such a heap is worth in the six countries I held against it, before 0.03 to 0.14 (`python skeptic/fair3.py 5:1,5:4,7:1,7:4,7:5,7:6 hbk`).

## Brief for a builder

**What you need to know first.** Isolated State has no price rule: each seller puts an ask on the tray (`tray.ask`), each buyer a list of up to four steps (`tray.bid`), and once a week each ware meets in each town (`market::meet`). What everybody can see stands on the board (`board.wares[(town, ware)]`: `price` the last market, `going` the month, `slow` three years, `long` longer). Read `BUILDERS.md`, the doors of `trade`, `works`, `people`, `cost` and `judging`, and three treaties: *What a sack is worth that is kept* (222, `treaties/land-and-farms.md`), *How much is kept* (194) and *Which price to go by* (104), both in `treaties/prices-and-trust.md`. This is a change of lane B. My trial code is on `look/pennies` behind `market::follow::tries`; take the sums from it, and leave the pen and the switches (`market/follow.rs` and all that calls it) out. Lines below are those of merge-1.

**Part 1, shop rooms. It stands alone; tag it first.**

1. `trade/purses.rs`:260, `rent_rooms`. Count what lies at the desk and is on its way (`self.lies(look, at) + s.road`), not `s.want` (:269). That is the rule of `BUILDERS.md` that meant and had are two things. (`had`)
2. The same function, :264, and `works/premises.rs`:85. Nobody begins from what the last one went for. My trial begins from what families pay for a room in that town (`cost::room_from`). What a room costs to build and keep would be the better beginning; `towns` knows it (`towns/rooms.rs`:245) and the board does not. (`bids`)

Check: `room_shop` beside `room_home` in `iso-run run --lines FILE`, in every town; merchant houses that failed (`merchant.house.failed` in `--told FILE`).

**Part 2, one sum for what keeps** (`kept`; `cost::if_kept` in my `cost/ahead.rs`). `Ahead::to_keep` with the town's stock over the town's use as the weeks until the last of it is sold, and the room held against the *usual* price instead of this week's, or the cheaper a thing gets the less it seems worth to wait. Nobody asks less than that:

| Who | Where | What goes |
|---|---|---|
| merchants | `trade/sack.rs`:282, :299, :314 | the write-down at :176 to :179 |
| works | `works/market_day.rs`:120 to 134 (`floor`) and :205 | the root of the heap, and 5 in 100 off each week |
| benches at home | `people/making.rs`:754 | a least of nought for all but the main product |
| families with raw goods | `people/own.rs`:260 (`STAIR`) | the stair from 0.6 of the last price. **Not in my trial**; look at dyes, seed cotton and scrap copper before and after |
| carriers | `trade/carrier.rs`:716 | half of the last price. Leave :703 (`saves`) for a piece of its own: `yard` makes carts go round and round |
| firms that sell out | `works/ending.rs`:107 | half of cost. Not in my trial |

A works never asks more than its own cost for it (`kept.min(costs)`), or the sum would become a floor. Extend treaty 222 instead of writing a new one.

**Part 3, what comes after the heap** (`ends`; `cost::when_it_is_gone`, called in `if_kept` and at `trade/sack.rs`:299). For what is made all the year round, `usual` is what it costs to make, whatever it went for in the cheap years. It is one line inside the sum of part 2 and belongs into the same commit. Lived with the rest in two countries only, so weigh it with more.

**For others:** cured meat in the plan of the first day beside what people cure, and with it the salt that `works/memory.rs`:545 (`lies_in`) lays into the pans; coin of merchants for works; why salt does not go to a town that has none; the prices over four times cost.

**Measure** against the program you go into, six kinds of luck at least, planets 5 and 7, three years, and three of them for six: the table of nine countries above, the goals, `iso-run echo` and `iso-run dearth` to 1752. I ran both once (5:4, all four switches; `skeptic/echo-5-4-*.txt`, `skeptic/dearth-5-4-*.txt`): merchants bought 36,000 and 52,000 pounds of goods from one another in 1750 and 1751, before 43,000 and 40,000, so no echo of note; months of hunger in 1750 2,300 before and 500 after. Look first at people who live off the land and at coin that lies still.

**What it could break.**

* Landlords lose shop rents that are some fifty times too high, 21,000 to 263,000 pounds a year in the countries counted. These are mostly families in the towns.
* Merchants keep that coin and do not know what to do with it.
* More corn is stored and wheat is dearer at the farm, by 5 to 24 in 100. More people stay on the land in the first years.
* Heaps of the first evening last longer, because their makers go on.

## What I am not sure of

* `had,bids,kept` was lived for six years in three countries only, and `ends` beside it in two. The nine have three years.
* Shop rents are counted by the leases signed (rent times rooms times twelve, `python skeptic/rooms.py`), not by what was paid; houses that fail do not pay.
* Whether better corn prices keep people on the land is a lead, not a proof.
* 5:3: with `had,bids,kept` 134 houses failed, nearly as many as before (104 of them in 1752). Not looked into.
* Why scrap copper, plant dyes, bones and tiled stoves stay cheap.
* **Merge-1 itself stops on planet 7, luck 3, on 31 January 1753: "The books do not balance ... A purse holds less than nothing", five building sites by 1 to 18 millionths of a pound.** Seen by the first reader in his copy and with the untouched `night-own/iso-run.exe` (`run --quick --number 7 --cut 120,160 --before 0 --to 1754 --luck 3`, `old-7-3.txt`). It has nothing to do with this question and neither of us looked into it.

## What the first page had wrong

* It said that two faults do it together and neither alone. That holds for salt. For the other 147 goods the missing sum does it alone.
* It gave the climbing bid as the cause of the mad rent. The first cause is what merchants ask for; the climbing bid only carries it. With its mend (`bids`) the rent was a cap.
* It did not see what the rent costs: failed houses, and up to 9 in 100 of all that is made.
* It said that salt runs out because founders remember the pennies. The salt lies in the next town, and merchants go by the same memory. The place it named (`cost/town.rs`:388) is not asked by founders; `works/demand.rs`:265 is.
* It gave the half price as the reason for the 194 carts at 0.0057. That was `saves`; half of the last price would have been 0.53.
* What it said of `ends` holds, and more clearly with `had` beside it.
* Its two open questions, why more coin lies still and why more stay on the land, now have an answer and a lead.
* More works at work (+25, t 3.0) did not hold with the three switches (+11, t 1.3), and more ploughland did not last six years.
