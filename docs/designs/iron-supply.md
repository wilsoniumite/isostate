# Why the furnaces on area 5 went cold

On landfall 5 a unit of iron cost 492 hours of work in 2050 when
the works bought their coke, and 1.8 hours when they made it.
The [two islands](matter-compile.md#running-the-two-islands) have the
same 31 goods and six families. Only the two furnace bills differ
at the start. Quantities below are monthly means for the year unless
a month is named. A unit of iron is 18.1 kg, a load of coke 29 kg.

## Who got the bricks

In 1855 buyers asked for 55,786 loads of coke. The ovens had room
for 36,656 and made 30,123. At the ovens the market could supply
96% of the coal asked for. At the furnaces it could supply 91% of
the ore and 66% of the coke. These shares weight a town by the
capacity of its works.

Another 184,984 loads of oven capacity were on order. Of the 46,246
due for purchase each month, 188 were installed. A works adds capacity
in proportion to the value of the remaining bill it has bought.
Valuing each missing delivery at the town's price, bricks accounted
for 94% of the missing increase.

| Buyers on the island in 1855 | Bricks asked for | Bricks received |
|---|---:|---:|
| All buyers | 826,664 | 1,038 |
| Of which, works buying plant | 815,499 | 0 |
| Of which, coke ovens buying plant | 48,480 | 0 |
| Of which, brickworks buying plant | 4,670 | 0 |

An unpaid order asks again next month. Steam breweries alone asked
for 401,389 bricks a month. The brickworks had capacity for 1,675
and were themselves waiting for another 11,599. In 1900 the ovens
received 127 of the 116,745 bricks they asked for.

## What happened to the quarries

At the close of 1901 the [station charge](../rules/haulage.md)
put the railway on a separate layer of the map. A load pays to
get on and off the train. In January 1902 the cheapest journey
from a Langside stone pit cost 0.000691 per unit against an expected
price of 0.000565. Both pits kept part of last month's crew. Neither
could hire a new hand. The clay pit faced the same difficulty.

Repeat the December review with `haulage.handling` off, keeping
road wear as it was. The cheapest stone journey then cost 0.000131
and the pits could hire throughout 1902–05.

| Monthly output in 1905 | With the station | Without |
|---|---:|---:|
| Langside stone | 10,559 | 2,332,672 |
| Langside clay | 105 | 14,913 |
| Iron on the island | 248,221 | 349,706 |

This changes routes across the whole island. Even without the charge
iron output was below the 373,823 made in 1901.

## If plant takes an equal share

The [day's trade comes first](../rules/tree.md#plant-waits). Repeat
January 1855 from the same stocks with `tree.plant_waits = false`.
Of 1,012 bricks sold, works buying plant now take 989. Six go to
brickworks and 62 to ovens. Everyone else together gets 23. Household
grain purchases are unchanged that month. Over the year the ovens add
451 units of capacity a month instead of 188. Iron rises from 85,772
to 85,910, while grain output falls by 1.6%.

Changing the queue from the start changes the whole history.

| Monthly iron output | Day first, 1900 | Equal shares, 1900 | Day first, 2050 | Equal shares, 2050 |
|---|---:|---:|---:|---:|
| Buy coke | 372,566 | 3,447,389 | 32 | 2,231,246 |
| Make coke inside | 2,231,011 | 788,673 | 9,812,414 | 5,649,264 |

In 1800–2050 the number of town months below a food ratio of 0.82
fell from 59 to zero with bought coke and from 14 to two with coke
made inside. The towns themselves changed. On the second island
population in 2050 fell from 2.70 million to 1.76 million.

These trials leave the game's rules alone. The next question is how
much of the outstanding plant the owners would still order at today's
prices, before asking builders and households to give up their bricks.
