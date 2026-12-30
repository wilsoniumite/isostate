# Works that sell out and stay small

30 December 2026, at night. The question left by [works-without-a-penny.md](works-without-a-penny.md): with 0.18.23 the purse is no longer what holds most of them back. What does?

## Counted

A country of 1843 that has lived four years with 0.18.23, looked at every week for ten weeks (`how_long.py`), larger works only, without those that live by the harvest:

* about 3,260 works; **330 stood still in all ten weeks though a run would have paid**. 26 of them for want of coin.
* 86 lack stuff (silver, leather, poultry and others).
* 86 are cold, have coin, and would make nearly twice what their whole town buys: mostly in order.
* 95 are warm, have coin, and *do not wish* to make more. That was the riddle.

## Two guesses that were wrong

* **No manager, no works.** Of 181 works that wished to run and did not, 49 lacked a manager more than anybody else. But whoever is there lends a hand (`week.rs staffed`), so that alone stops nothing.
* **They are only just starting up.** Some are: most of the 181 were idle for three weeks or less. The 330 are not.

## The cause

`wish.py` says of every works with a good price and a small wish which term made it small (three weeks, 481 works):

| | works |
|---|---|
| sold nothing of late, and the shelf is empty | **243** |
| much lies on the shelf | 161 |
| a cheaper bench under the same roof makes it | 59 |
| other | 18 |

A works planned by its own sales. If it sold out it hoped for a fifth more than it had sold, and believed a quarter of that: five in a hundred a week. The least it makes is six in a hundred of what it could. So a works that had once shrunk had an empty shelf every week, a price half as high again as its costs, and needed more than a year to come back. Its part of what people asked for in vain went by what it *offered*, not by what its halls could make.

Made little, so had little to sell; had little to sell, so sold little; sold little, so made little. The same circle as with the purse, without any coin in it.

## What was done

`works/src/market_day.rs could_sell_more`: whoever sells out asks what a founder asks (`cost::more::Market::room`): at a price that still covers what a run costs, how much more would the town take? He counts on the part of it that belongs to somebody whose halls are as large as his, and on no more than he can make. It is the same answer that founders, by-products and pipelines have had since 0.18.22, now for those who are there already.

## What came of it

Five histories of four years each from 1839, new beside old, by whole years (20 years compared):

* people working in the works: more in 17 of 20 years, by 3.7 in 100 on the mean;
* made in an hour: half a per cent more; machines and halls in use 3 in 100 more;
* larger works that stand still on New Year though a run would pay, without the harvest trades: 759 with 0.18.22, 656 with 0.18.23, **555** now.

**And what it cost.** In the second year more people went hungry in all five: 78, 159, 796, 52 and 182 where there had been 0, 19, 122, 38 and 0, of 800,000. In the third and fourth years it was as often fewer as more. Many works that begin again at once buy at the same markets as those who eat, before the farmers have noticed. That is what a sudden boom does, and it was not mended.

## What is left

About 150 of the 555 have an empty purse, about 100 lack stuff, and most of the others would make more than their town buys. None of these is one large fault any more.
