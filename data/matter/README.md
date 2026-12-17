# One island economy

Start the viewer with no arguments. Start game uses the last planet and
region chosen. Planet settings opens the map on that planet. Generate
planet offers a fresh number and opens the map straight away. Edit physics is a
placeholder. Continue takes the newest compatible save. Load game opens
the list.

This is the development line towards 1.0. Keep 0.6.0 for games begun in
the earlier economy. This build keeps its games in `matter-saves`, beside
the old game's `saves`. Neither can play the other's files. The contents
of this branch will change again while the new economy takes shape.

## What to try

Start planet 7 as Settled in the sandbox. Open Markets, then Goods.
Click a group and follow a buyer back to its inputs. Select Bramham.
Its card compares the methods known here with those known elsewhere
on the island in the selected year. The live town inspection also
shows how many other markets sent grain prices that reached Bramham
and the lowest of those prices before freight. Press K for Making.
Compare what is wanted, what has been made, and what the town could
actually buy. A listing is no promise that an island can make the good.

Then try Landfall. Ships can bring settlers to the harbour. The island
has to learn for itself. Towns can teach and pass on survey results.
Merchants have the last prices the post brought them. When a town runs
short, the other towns have to hear about it before they can respond.

Open Rules in a sandbox. The five groups cover food and towns, money
and trade, industry and transport, ideas and education, and work and
pensions. Each offers four decisions. A dot marks a departure from the
game's usual rules. Take back restores the state before the last edit.

## What a new game does

* Shops bid for hands according to how much the next shift can make.
  Merchants divide stock by the return from an extra shipment. Both
  use the same local labour and goods markets as other buyers.
  If several towns offer to supply the same buyer, they share one
  order. The buyer counts its own production before accepting offers.
  Goods it declines stay with the seller.
* Five household budgets in each town choose meals and keep food for
  later. They shape the first firms and the markets of the 1740s.
  What they put away in December 1749 is there in January 1750. Each
  budget represents a fifth of the people in town. In Markets, Region
  shows how much each fifth ate last month and how many people had less
  than 82% of a ration. A town's worst month for deaths and emigration
  is the one with the deepest shortage averaged over its five groups.
  A large meal in one household cannot offset another household's hunger.
  The region names the market with the most people short of food.
  Select that town in the sandbox to see the smallest meal there.
  Compare what the group had in its cupboard and what it ordered
  with what it received. The five budgets run from smallest to largest.
  When a district changes markets, households take the same share of
  their group's cupboard as they do of its cash. The food keeps its
  original spoilage rate. Town hunger in the news still means the
  town as a whole ran short.
  Families compare the price of a ration of each food in the market.
  They can replace part of the cheapest one with milk or meat. Fresh
  and salted meat satisfy one appetite, so the cheaper one per ration
  gets the order. The earlier trial's extra grain charge is gone. The
  food table also reports how much of each group's meal came from meat
  and milk. The measure is the share of food energy.
* An increase in rent income used to let a handful of landlords buy
  hundreds of people's worth of grain. Landlords now follow the food
  appetite in the service table. At high incomes their purchases
  approach 1.7 rations per person per month. That is a limit on
  purchases. Their actual meals are outside the five household budgets.
* The household groups decide what to brew after the kitchen's order.
  The landlords decide on their food and drink together. As the cost
  of grain falls, both tend towards one load per person a month for
  brewing at home and buying beer combined. The brewhouse needs 1.2
  loads of grain for a load of beer, the steam brewery 0.92. Counting
  a load either way is an estimate. Spare money goes to other purchases.
  If a food order comes up short and the cupboard cannot cover a
  ration, a household can cook some of the grain it bought for brewing.
  It can replace only the missing part of the order, up to one ration.
  The grain has to reach that household. Bought beer stays beer.
  The food bill takes over that part of the drink bill at the sale price.
  The town's smallest meal shows how much came from brewing.
  When grain also ran short in the town, compare the loads for sale
  with the orders of all buyers. The last line shows trade after
  the sale. Grain arriving then can feed people next month. If the
  price a merchant heard from another town covers freight and pays
  better, grain can leave a hungry town as well.
* Both starts limit mining to the merchants' orders. A service can
  be sold the month after it is made. The merchant cannot keep the
  unsold part for another month or aim at two months in reserve.
* Production leads to discoveries, and machinery improves in steps in
  each town. Machines at a coal pit can take over a whole task.
* Each firm has its own review month. Towns build berths where traffic
  can pay for them.
* A works burns the fuel it received. It cannot burn missing coal and
  leave the wood behind. A new market starts with the share of machinery
  already serving its district. A mechanised pit paying royalties worth
  a whole wage still counts as working even when it hires less than one
  person. If rents go to the common fund, debts come out of future
  dividends. Households keep the dividends they have already received.
* There is no Experimental mode, imported timetable of discoveries,
  or historical calendar of laws in a new game. The two starts differ
  in their people and settlement. At Landfall freight still follows
  local prices from the first year, earlier than on the settled start.

## Where to work

`content.toml` is the Matter part of the ordinary game. It lays named
goods, land uses, services and methods over the common tree in
`../content.toml`. `tasks.toml` supplies task shares. `groups.toml`
puts the new trades into Markets and Making. The core embeds the tables
so that a saved game, the viewer and the command-line programme agree
even outside the checkout. The builder needs no path to a private world.

The first 36 goods came from the foundry trial. For the other 264,
`markets.csv` records the Matter key, process row, units in one load and
the opening assumptions. Use the key when comparing catalogues. Row
numbers can change. Start with a finished good that households or works
want, follow its inputs upstream and check that somebody can make the
first batch. The catalogue's cheapest available process in a sampled
decade supplied the first recipe. Inputs with no market of their own were
folded into their buyers where possible. Some components and co-products
are still missing.

Run `python tools/market_tasks.py` to refresh `market_tasks.toml` from
the process and output recorded in `markets.csv`. Add `--check` to check
the table without overwriting it. The game now divides the direct work
of 245 of the 263 added methods between hauling, tending, clerical work,
judgement and presence. The proportions come from Matter's estimate of
hand work at 1750. They change which tasks a machine can perform, while
the total cost of labour before mechanisation still comes from the recipe.
Sixteen methods already distinguish hand and machine work in Matter.
Another two, Spanning floor and Motor ship, have no direct hours in that
table. These eighteen keep the recipe's labour and acquire no further
machines from this table.

The other market, fodder, comes from land. See the [farm bills](#farm-bills).

The crane maker supplies the works and the motor works supplies the
carters. A household no longer buys either as a general implement.
The motor vehicle and the use of rubber precede building a lorry. The
steam winder precedes building the hoist. A workshop compares the
available drives by cost. Learning about electricity leaves the steam
hoist available to a town with no power.

For these two trades, a market load holds the fraction of a machine
in `markets.csv`. Use the reciprocal for the plant bill. Multiply the
machine bill's material mass by that fraction for freight. As in Matter,
divide the first hauling task by the machine's hands and the low end
of the hauling schedule. The crane's 18.558 hands come from the handling
calculation in `labour::hoist_handling_hands`. Each machine has one
operator. The existing coal and oil allowances are provisional.

Opening prices, plant sizes, household service values and discovery
thresholds are first estimates. A large return on a small shop can be
a bad unit or a missing input. The first meals are almost all grain.
An inactive market is worth investigating before adding a source of
demand. A merchant or firm can still spend more than it has.

The register grows as firms open. Closed firms keep their numbers.
To reproduce a past run with a fixed number of places, give `F_max`
a positive value. In those runs, look at `works_slots_used` and
`works_table_full` before drawing conclusions about prices.

## Farm bills

Meat and milk have their own markets. The farm therefore grows cereal
alone. Its coefficients and starting price come from the wheat card
before the diet was folded into it (`dd580e19` in the foundry world).
One load of grain is 18.1 kg before milling. Four fifths reach the table,
at 3.4 Mcal/kg, so the common ration is 49.232 Mcal. An 18.1 kg load of
fresh meat supplies 45.25 Mcal. Milk gives 11.765. A load of preserved
meat supplies 48 Mcal, from 19.2 kg meat and 5.76 kg salt. Its freight
uses the input mass as a first estimate. See `write_food` in
`crates/isostate-matter/src/living.rs`.

The meadow uses the ploughed hay at three tonnes per hectare in
`crates/isostate-matter/data/diet.toml`. A 12 tonne fodder works with no
land used to make the same good. Both cutting hay and grazing now bid
for pasture. The map has one colour for that ground and distributes
estimated output of both goods over it. Hay has the same task shares as
grazing for now.

The milk portion in the foundry diet uses 1.1040 hours of work and
0.6607 hours of rent for 9.595306 kg. The cow's milk takes 0.0168
hours of direct work and 0.98 kg of hay per kg. Deduct that work,
divide the remainder and the rent by the hay consumed and scale to
18.1 kg. This gives 1.8147 hours of work and 1.2718 hours of rent.
The income share of land is 0.4120. At 2.5 per 208 hours the load
costs 0.03710. Using the measurements of grazing land in `hand.toml`,
the productivity coefficient is
`208 × 5.24718^0.412 / (1.8147 × 0.418731 × 1.15839)`, about 468.
The starting quotes for milk and meat include the change in feed cost
at 0.98 and 6.5625 loads respectively. The salt house pays for the meat
it uses. The herd itself is still costed in separate shares for each
output. A single animal supplying several products remains to be modelled.

## A quick check while changing a rule

Run from the root of the checkout.

```text
cargo test --profile work -p isostate-core --test all one_game::
cargo run -p isostate-viewer
```

The test begins both starts, checks the rules and the groups for all
300 goods, plays into the second year, saves and reloads, then compares
the next month with uninterrupted play. It also checks refusal of the
earlier layout. The economic history itself is free to change. The
older release's full checks and historical expectations still need
review before a landing.
