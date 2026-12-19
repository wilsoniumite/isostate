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

Every file here but this one is written by one command, run from the
checkout:

```text
cargo run -p isostate-matter -- compile          # writes data/matter/
cargo run -p isostate-matter -- compile --check  # writes nothing, fails if they differ
```

Do not edit them by hand: change matter, or the choices in
`crates/isostate-matter/data/choices.toml` and `hand.toml`, each with
its reason, and run the command again. A test fails when the files
here differ from what it writes. Every number chosen by hand is listed
in `docs/designs/goods-choices.md`.

The first 36 goods are the compile's: the tree's 30 and the foundry
trial's six trades. The others are named by matter's keys (`meat` is
`nat:meat`, `el_cu` is `el:Cu`; an ore or a broken ore by matter's own
name of it). `markets.csv` records each one's key, process row, load,
need, price, works size, hours, the ground it digs and its plant. The
export takes the finished goods picked in the choices and, upstream of
them, every good of matter that two works or more buy; a step one works
alone buys is folded into it. It refuses a good with no maker or no
buyer, a card that makes mass, a raw good with no ground under it and
a return on plant in 1750 outside -50 to 200 per cent a year.

`by_hand.toml` holds the hand's way of each good a works makes: the
cheapest row of matter's a person could work with hand tools and a
hearth, with its hours, the world's goods it buys, its heat and its
tools, and no plant bill or least size (docs/designs/supply.md, piece
2; `crates/isostate-matter/src/hand_way.rs`). Its head lists the goods
with none and why. Nothing in the game reads it yet: the line of ways
of supply.md's piece 3 will.

`market_tasks.toml` divides the direct work of the export's methods
between hauling, tending, clerical work, judgement and presence, from
matter's hours by class at 1750. A method matter keys by hand and
machine, or that has no hours of its own, keeps its recipe's labour.

The other market, fodder, comes from land. See the [farm bills](#farm-bills).

The crane maker (`machine_hoist`) supplies the works and the motor
works (`machine_lorry`) supplies the carters. A household no longer buys either as a general implement.
The motor vehicle and the use of rubber precede building a lorry. The
steam winder precedes building the hoist. A workshop compares the
available drives by cost. Learning about electricity leaves the steam
hoist available to a town with no power.

For these two trades a load is one machine. As in Matter,
divide the first hauling task by the machine's hands and the low end
of the hauling schedule. The crane's 18.558 hands come from the handling
calculation in `labour::hoist_handling_hands`. Each machine has one
operator. The existing coal and oil allowances are provisional.

Household service values and discovery thresholds are first
estimates. A large return on a small shop can be
a bad unit or a missing input. The first meals are almost all grain.
An inactive market is worth investigating before adding a source of
demand. A merchant or firm can still spend more than it has.

The register grows as firms open. Closed firms keep their numbers.
To reproduce a past run with a fixed number of places, give `F_max`
a positive value. In those runs, look at `works_slots_used` and
`works_table_full` before drawing conclusions about prices.

## Farm bills

Meat and milk have their own markets. The farm therefore grows cereal
alone: its card is matter's wheat by plough and sickle (the compile
with `land_alone = ["grain"]`), with the farm's year of work beyond the
field's, 441 hours a tonne in all (`WHEAT_YEAR_H_T` in
`crates/isostate-matter/src/living.rs`, after Clark's 250 bushels a
farm worker). One load of grain is 18.1 kg before milling. Four fifths reach the table,
at 3.4 Mcal/kg, so the common ration is 49.232 Mcal. An 18.1 kg load of
fresh meat supplies 45.25 Mcal. Milk gives 11.765. A load of preserved
meat supplies 48 Mcal, from 19.2 kg meat and 5.76 kg salt. Its freight
uses the input mass as a first estimate. See `write_food` in
`crates/isostate-matter/src/living.rs`.

The meadow uses the ploughed hay at three tonnes per hectare in
`crates/isostate-matter/data/diet.toml`. Both cutting hay and grazing now bid
for pasture. The map has one colour for that ground and distributes
estimated output of both goods over it. Hay has the same task shares as
grazing for now.

The meadow's card is the export's: matter's hay at three tonnes a
hectare, its hours and rent folded as any land card's, and A from the
pasture's measured 1750 in `hand.toml`. Milk and meat are priced by
the cards' recursion over the cow's rows, with hay bought from the
meadow. The salt house pays for the meat
it uses. The herd itself is still costed in separate shares for each
output. A single animal supplying several products remains to be modelled.

## A quick check while changing a rule

Run from the root of the checkout.

```text
cargo test --profile work -p isostate-core --test all one_game::
cargo run -p isostate-viewer
```

The test begins both starts, checks the rules and the groups for all
goods, plays into the second year, saves and reloads, then compares
the next month with uninterrupted play. It also checks refusal of the
earlier layout. The economic history itself is free to change. The
older release's full checks and historical expectations still need
review before a landing.
