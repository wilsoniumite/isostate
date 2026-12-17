# Which fuels a works burns

16 December 2026. `fuel.ration`, off in the game. It changes what a
works takes from the market after the town has divided the month's
supplies. A separate trial, `fuel.fallback`, lets buyers seek a second
fuel among what the same market still has to spare. Both are off in the game.

## Where the coal came from

The [books](accounts.md#what-does-not-balance) have a line for goods
sold beyond the stock. In the matter world, with the prices of an
established works and the game's opening stocks, Sandley on settled
area 7 opened 1762 with 0.00000166 units of coal. It made no coal and
none came by trade. Its works burnt 1,662 units. The books found them
all in the line for goods oversold.

The imbalance that drew attention to this was only nine tenths of a
trillionth of a unit. The books divide this by what was available, so
the share looked large. The real problem is the 1,662 units the books
account for perfectly. They come from flooring the merchants' stock at
zero when a works burns the fuel it wanted but could not get.

## The month

A works orders enough fuel for the output it wants. It divides the bill
for heat among fuels at their prices at the works. Say it asks for 60
units of heat from coal and 40 from charcoal. Its share of the town's
stock supplies half the coal and all the charcoal. It can get 70 units
of heat. This already limits its output to seven tenths in the game.

At that output, with the switch off, it burns 42 units of heat in coal
and 28 in charcoal. It can only buy 30 in coal. With the switch on it
burns 30 and 40. If a lack of ore halves that output, it burns 15 and
20. What it leaves goes back on the shelf. The works pays for what it
uses, including the cost of bringing it from the market.

In `econ::month_ledger`, let *s* be a fuel's share of requested heat
and *f* the town's fill for that fuel. Total heat available as a fraction
of the request is *H*, the sum of *s × f* over fuels. The output fraction
cannot exceed *H*. At the point of burning, `fuel::delivered` changes the
share of each fuel to *s × f / H*. If *H* is zero there is no fire. The
bill, the merchants' stock, the books and the series of heat by fuel
then read the same purchases. The original bids, the order in which the
town serves its buyers and the allocation of labour stay as they were.

## What to check

The test starts two copies of the same island with no coal in the markets.
Orders and the fill for every good must agree. Each works must get the
same heat from its purchases and stay within its allocation of every
fuel. A second check covers a short material, a cold furnace and a trace
of a single fuel. When the rule is off its key is absent from the written
parameters. The two golden runs check that the game stays the same.

## Sandley's island

On the same settled area 7, from 1750 to 1835 inclusive, the fuels
oversold carried heat equal to 0.927% of all heat the works burnt.
With the switch on that share was below 2 × 10⁻¹⁷. The highest value
of all goods oversold in one year fell from 0.0196% of purchases to
less than 3 × 10⁻¹⁴%. The worst relative discrepancy in the goods
accounts went from 3.90 × 10⁻⁶ to 3.19 × 10⁻¹¹. The same test for
that discrepancy is used both times.

The change assumes a works can burn each of the fuels for which it
already bids. A furnace built for one fuel may be unable to use another.
When the plant determines the fuel, that restriction belongs in the
order before the town divides the stock.

## Motors and furnaces

Electricity can run a drive, heat a furnace, or do both at the same
works. The ledger deducts any current the drive could not buy before
it adds the furnace bill. The old books still charged the drive for
its full recipe. They attributed the rest of the purchases to heat.
That could leave a negative purchase of fuel, even at a works with
no furnace. In the trial with delivered fuel on landfall area 33 the
first such town in 1904 appeared to burn −8.505 units of electricity.

Under this switch the books now take the drive's share from what the
ledger charged before it added heat. The test compares the annual
purchases of each fuel for heating with the heat recorded by the works
through 1940. The calculation reuses the table of material inputs as
each works finishes with its recipe. With the switch off the old
division between inputs and fuel stays in the record.

The goods check can still flag a very small amount. In Cragpit in
1973 the balance of town gas was out by 3.55 × 10⁻¹⁵ units. A change
of market brought the town 16.1 units, while the opening stock, output
and trade receipts together came to 0.00000241. Those three quantities
are the denominator in the check. It reported a relative error of
1.47 × 10⁻⁹. We have kept the same check.

## Both starts through 2050, 16 December 2026

Eight areas of each start, with six families. The compiled world is
the [thirty-good trial](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/matter.md#what-a-shop-opens-with-16-december-2026).
No island filled its table of works. Each column gives the result
with the switch off, then on.

| Measure | Game, settled | Game, landfall | Compiled, settled | Compiled, landfall |
|---|---:|---:|---:|---:|
| Warnings in the books | 3 → 0 | 3 → 1 | 14 → 0 | 17 → 2 |
| Largest relative error in goods | 5.83e-9 → 8.89e-10 | 1.12e-8 → 1.47e-9 | 2.13e-6 → 1.09e-10 | 1.28e-6 → 1.73e-9 |
| Coal's share of heat in 1850 | 96.5% → 97.3% | 93.0% → 93.1% | 67.7% → 68.6% | 71.3% → 71.1% |
| Mean population in 2050 | 559,615 → 556,271 | 1,589,522 → 1,601,500 | 233,574 → 232,467 | 1,575,834 → 1,630,899 |
| Years with hunger after 1900 | 1 → 2 | 0 → 0 | 22 → 29 | 12 → 26 |

The last row counts years in which a town went hungry, summed over
areas. On landfall in the compiled world, 25 of the 26 are on area
39. All sixteen trials in each world open a railway either way.

The two changes can be tried separately in the history of the work.
Changing the mix alone leaves twelve warnings on settled area 39 in
the compiled world, all for electricity. Using the deliveries to the
motors in the books as well removes all twelve. The two runs have
identical tables of employment. Some measures derived from the books
change in their last digits when a purchase moves between columns.

I would keep the delivered mix for further tests of physical inputs.
It has wider effects that call for a deliberate change to the game.
On the settled islands in the game the share of heat supplied by
electricity in 2050 goes from 22.9% to 18.2%. Reports of prices far
apart between towns rise on both starts. The game keeps the switch off.

## A second choice on the same shelves

The price of an empty shelf can still attract almost every order. On
landfall area 39 in the compiled world, a trial with rent and paced
building orders left 4.27 units of heat per head in unsold timber in an
average month of 1950. Households asked for 2.85 units of warmth and
light from gas and got 0.070. A unit of the service cost 0.018 local
monthly wages by gas and 0.045 by timber. Trying timber would use more
of a household's money for the same warmth.

The experiment takes both `fuel.ration = true` and `fuel.fallback = true`.
The market first divides its stocks as usual. Each town sets aside all
first orders, even those for plant and any part a works may leave unused.
Only the remainder of opening stock is available. The wood, coal and
other fuels stay goods in their own units. There is no separate store
of heat and nothing made this month is sold in this round.

* Households and landlords can try another good for missing warmth and
  light. They face the same prices and pay from their respective budgets.
  Their food orders and other uses of timber keep their first allocations.
* A works can try another fuel for its furnace, up to the heat its
  materials would let it use. A named ingredient such as the coal that
  goes into town gas still has to be coal. A motor still has to have its
  own run good. The works' ordinary production limits and the delivered
  mix then determine how much it buys.
* Buyers apply their usual price rule to the fuels still available. They
  ask for at most the missing heat and spend at most the money left on
  the unfilled part of that order. If buyers together ask for too much
  of a fuel they share it in proportion to these second requests. The
  market divides physical units, since a unit of electricity does not
  give the same service as light and as furnace heat.

There is just one such division. The ledger keeps the first fill for
the original allocations. It adds the replacements actually granted
and retires the corresponding unmet orders. If the second fuel is dearer
it retires enough to cover the money spent. If cheaper it retires enough
to cover the heat. Thus a buyer cannot spend the original allowance twice
or ask twice for the same warmth. Prices see the amended requests. All
ordinary purchases and payments go through the same accounts.
