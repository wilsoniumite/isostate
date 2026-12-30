# Pits that stand idle beside people who go without

30 December 2026, at night. The question left by [what-a-cart-costs.md](what-a-cart-costs.md): why do new works with a good price sell so little? Nearly all of them were pits.

## Counted

A country at New Year 1843, 0.18.24, all pits (`raws.py`):

* 640 were warm; on the middle they sold **a tenth** of what they could dig. 190 of them sold less than that although coal, clay or stone went for more than a tenth above what it cost them.
* Most of those had a heap lying there, asked *less* than the going price (0.84 of it), and still had a floor of half of that.
* The town, meanwhile, went without. Brown coal in the largest town: twelve pits could each dig 391 tonnes a week for three hundredths of a pound a tonne. They asked seven, sold 10 to 50 tonnes a week, and people there went without **105,000 tonnes a month**, four and a half times what they bought. At five hundredths a pit would have sold all it could dig and earned some six times as much.

First guess, and wrong: that their price does not answer the heap. It does (`habit.rs of_the_day`). But a pit whose heap is too large digs less until it is right again, and then its price stays where it was.

## The cause

Works with a price on the door have a rule for that since long ago: whoever stands idle has goods to sell even if his shelf is bare, and comes down towards what it costs him (`market_day.rs after`, `idle`). Raw goods were left out, because what has a price of the day comes from harvests, and what a harvest cost is spent. **A pit is no harvest.** It is dug anew every week, and what next week's digging will cost is not spent yet.

## What was done

The same rule for both. What a pit takes its coal to be worth comes down towards its cost and margin, by as much as it stands idle and by the weight that its owner gives to costs. Fields and herds have their own markets and are not touched.

## What came of it

New Year 1840 with it, beside New Year 1843 without (the same country, other years, so only the large differences count):

| | without | with |
|---|---|---|
| of what they could dig, pits sold, on the middle | 0.10 | **0.30** |
| good price and hardly any sales | 190 | 97 |
| pits that get less than a run costs | 136 | 84 |
| brown coal dug, tonnes a week | 2,800 | 8,700 |
| brown coal people went without, tonnes a month | 104,000 | **2,800** |

Three histories of four years from 1836, new beside old, by whole years:

* made in an hour: more in all 12 years, +5.5 in 100 on the mean. **Part of that is only coal counted at the prices of the first day**: homes use 1.2 in 100 more.
* people in the works +7.6, power from steam +15, laid out for new things +13;
* somewhat fewer works (-1.7): the dearer pits close.
* More people went hungry in 9 of the 12 years, mostly in the first two: at the worst 8,289 of 800,000 where there had been 896. Looked into afterwards (first history, `iso-run hungry`): nearly all of them were carpenters in one town, Halmouth, in one winter, and a tenth of that town went hungry in the same winter without the change. They earned more than before, not less; bread there had become dearer, since more people had something to spend. An old weakness of the largest town (`OPEN.md`).

## What is left

* Anthracite: 17,500 tonnes a month lacked and 257 of 1,453 dug a week.
* Clay and building stone: a sixth of what could be dug is sold, and hardly any is lacked. Too many pits for what is built.
