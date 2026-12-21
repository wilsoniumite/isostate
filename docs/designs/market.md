# Prices that ration

**19 December 2026:** [supply.md](supply.md) comes first. This page's rule is its piece 4, for what the ground gives, and this page's bench is that piece's bench. Its fourth need, the rate, is given ([given.md](given.md)).

## Today

A price drifts. It moves by how far the shelves are from two months of sales, at most about 12% a month, between a floor and a ceiling of 40 times its usual level. Merchants send away at most 30% of a stock in a month, answer a margin with a fixed 0.6, and stop buying between four and eight months of stock. None of these is a cause.

Garwick, Landfall, planet 7, August 1784: 699 loads of grain for sale, 2,922 asked for, 1,087 people short of food, and the price so low that merchants shipped 98 loads out. The price was not allowed to say what everybody in town knew.

## One question

A merchant holds sacks. For each one: **sell it here now, keep it, or send it somewhere else?** Whichever is worth most sets the price.

- **Here now** is what buyers will pay for one more when this much is on sale.
- **Keep it** is the price expected next month, less what spoils, the room it takes, and interest.
- **Somewhere else** is the last price heard from there, less the cart and the interest while it travels.

So a month in one town goes:
1. Buyers say what they want at last month's price, and how much less they would take if it were dearer. The wants already hold that ([incomes.md](incomes.md)).
2. The price is set where what is wanted equals what merchants would rather sell than keep or send.
3. Buyers are served at that price.
4. What is made comes in, and what is worth sending goes.

A shortage of bread then makes bread dear at once, the poor eat less, and grain turns round and comes back to Garwick by itself. A good that cannot be kept, such as a haircut, has only "here now". A good nobody can make has no price at all.

## What goes

`price_speed`, `price_flow`, the markup, the 12% step, the ceiling and the floor, the glut months, the two months' stock, `trade_cap`, `trade_k`, the 6% and 3% margins (a merchant's own hands and capital instead), the rule for what a town accepts, and the smoothed "expected price". The wage search keeps its bracket only as a way to search.

## What comes with it

- **A purse cannot go below nothing** except by borrowing, at interest, up to what the stock is worth. One function pays, and it refuses.
- **Freight is hands at the wage.** Done on 21 December 2026 ([rules/carting.md](../rules/carting.md)): carting costs hands at the town's wage, with no coin and no year.
- **News travels at the speed of the road.** Every letter takes one month today.
- **Gas, electricity and building work** can reach the next town where a pipe, a wire or a crew can.
- **The harvest comes in at harvest.** Farms bring grain in every month now. Once prices ration and merchants store, one harvest a year can fill the barns, and the price can climb until the next.

## Pieces

1. No price without a maker; one function that pays. Small, and first.
2. The rationing price on a bench: one town, a few goods, then a shortage, a glut, a rumour. Written as tests.
3. The same in the game, the old rule deleted.
4. Sending goods until it no longer pays, freight in hands, news by road.
5. The harvest at harvest.

## What it needs first

Built on the branch `prices-ration` on 18 December 2026 by five builders in six rounds, and parked there. The bench passes: a harvest a tenth short raises the price by three tenths, a shock dies away in seven months, after harvest the price climbs by the cost of carrying, and a stock past what is asked levels off. Merchants store over the months a stock lasts (Williams and Wright, *Storage and Commodity Markets*, 1991), makers answer at their cost, each make is paid for itself, buyers bid only what they hold, and carters are hands at the wage. The money holds every month. In the game the island dies: planet 1's settled start ends 1800 with about 6,000 people where main keeps 229,000.

Every cause the six rounds found had one shape: a curve read at one point and used far from it, or households and makers choosing again next month at a price the market has already left. The 12% step hid this by moving prices slowly enough for the choosing to keep up. Households asked of grain 53,000, then a millionth, then 67,000 loads in months close together; merchants valued next month by this month's asking and were left with goods nobody came back for, and that, not lending, is their debt. What must come first:

1. **Households choose at the prices they pay** ([incomes.md](incomes.md), piece 2): a town's markets are cleared together with the households' choice, a few rounds a month.
2. **One budget across goods.** Today each market lets the households spend their whole purse on it, and every good is then cut by the same share, so bread is cut as deep as timber.
3. **The land plans on its season** (piece 5 below): its hands follow the plan, and a plan that moves tenfold in a month asks eight thousand times the hands.
4. **The rate** ([rate.md](rate.md), R1), so that carrying a loss costs something.

Items 1 and 2 were built on 18 December 2026 under the old price step, on the branch `one-budget` ([rules/wants.md](../rules/wants.md)): a town's groups choose at the month's prices within one budget each, and the stock is shared. The clearing is one round: what a short good leaves stays in the purse. The later rounds of item 1, which spend it on what is still there, wait for the rate (item 4). Until holding money is worth something, a household that cannot have its loaf has no reason to keep the shilling, so the rounds spend it all. In a new colony, where most shelves are bare, that doubled the households' spending and the money wage, and no working of ore paid. Leaving goods no town has off the households' lists was tried too. Nobody then asked for them, and nothing called a maker to them: the settled start made 31 goods of 89 by 1775.

Then the branch comes back. Not to be done: tune the logit widths, damp the plan, or put a step back on the price. Each would hide what the 12% hid.

## Rulers

- Gregory King's old observation: a harvest a tenth short raises the price by about three tenths, and half short by several times.
- Grain prices in two towns differ by about what the cart costs.
- After harvest, grain gets dearer month by month by about the cost of storing it and the interest on it.

Each needs its source opened before it is written beside a number.
