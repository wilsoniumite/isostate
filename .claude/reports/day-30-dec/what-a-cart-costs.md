# What a cart costs, and what its founder thought

30 December 2026, at night. The question left by [what-buyers-would-pay.md](what-buyers-would-pay.md): why does a run cost a new works more than its founder reckoned? 900 decisions of 1836 and 1837 in the first country, and what 208 of the works that came of them paid half a year to a year later (`parts.py`, `right.py`).

## Counted

* On the middle a measure cost 1.12 times what was reckoned, and a quarter of all works paid 1.42 times as much or more.
* Nearly all of that lay with **pits**: 1.33 on the middle of 54, against 1.05 for the 154 others. Where a small works had become dearer by three tenths or more the largest part of it was carrying in 27 of 46, stuff in 17.

## The cause

Two rules for one thing. A works pays for its carts by the road from its gate to the market (`works/road.rs look_up`). Its founder went by `mine::cart`, which looks up what a tonne costs *from the tract*, and that is a farmer's way: from the middle of the field, over hedges and soft ground, to the first lane. Of 5,484 works of 1836, real beside reckoned:

| | works | real road / founder's rule, a tenth, a quarter, the middle, three quarters, nine tenths |
|---|---|---|
| pits by the town | 344 | 0.05, 0.09, **0.19**, 0.32, 0.79 |
| pits among the villages | 606 | 0.18, 0.33, **0.58**, 0.94, 1.82 |
| others by the town | 3,408 | 0.09, 0.15, **0.25**, 0.63, 1.81 |
| others among the villages | 1,126 | 0.13, 0.26, **0.48**, 1.39, 4.31 |

So founders took carting for two to five times as dear as it is in most places, and for up to four times as cheap in some. Whoever looks for the best of many places picks those where he errs in his own favour, so the pits that were opened were mostly of the second kind.

## What was done

`works/road.rs tonne`: whoever thinks of founding asks the road that his carts will go by. It takes a fifth of a millisecond, and founders ask some hundreds of times a day. Where people dig for themselves (`commons.rs`) the farmer's way stays.

## What came of it

* Pits dearer by three tenths or more than reckoned: 32 of 54 before, **2 of 49** after. The middle one now costs 0.86 of what was reckoned: a founder takes all of his load to the town, and some of it goes to the villages.
* For the country as a whole nothing that could be told from chance (three histories of four years): works that run +2.0 in 100 on the mean, made in an hour +0.2, laid out -4, hunger in no direction.

## What is left

* The others are right on the middle, and one in five is still dearer by three tenths or more, mostly for stuff that has become dearer since.
* Only 14 of 49 new pits, and 54 of 147 others, run at a tenth or more of what they could. That is a matter of buyers, not of costs.
* The same field path is what a farmer reckons with. There it is meant: `trade/given.rs OPEN_HARDER`, "hedges, brooks and soft ground", a guess.
