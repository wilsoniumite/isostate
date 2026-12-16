# Which fuels a works burns

16 December 2026. `fuel.ration`, off in the game. It changes what a
works takes from the market after the town has divided the month's
supplies. There is one switch and no fitted number.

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
