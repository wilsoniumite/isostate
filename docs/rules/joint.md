# Goods made together: a co-product's market

`joint.enabled`, off in the game's rules (its `game()` is off too). The code is
`crates/isostate-core/src/joint.rs`; the tests are `crates/isostate-core/tests/joint.rs`. Built on 15 December
2026 as interface 2's rules for co-products ([../designs/core-interfaces.md](../designs/core-interfaces.md),
interface 2), after the probe of joint products in matter's crate
([../designs/matter-probe.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-probe.md)), whose arm B these rules are.

## Why

Since interface 1 (roles part 2, 11 December 2026) a card may list several outputs, `outputs = { wool = 1.0,
mutton = 0.5 }`, and every run is valued through one function, `content::revenue`. But a game was not made from
such a content (`content::one_output_each`), because nothing said what the market does with goods made together.
So the content nets its co-products out: the gasworks' coal is "net of the coke sold back", and food is grain
alone, since the pasture cannot give mutton.

Today's rule, with outputs added and nothing else, is the probe's arm A, and it fails in two ways. A works is
valued on its named output, so a joint run's whole cost is charged to that good: wool sat at 26.2 hours against
the programme's 2.6. And a co-product nobody wants sits at its floor of a twentieth of its base and is stocked for
ever, and its glut puts the works on short time, which is the wrong works.

## What the switch does

With the switch off nothing here is read, and a content in which a card makes two goods is refused as before. With
it on, a game is made from such a content, and the goods that any card with several outputs makes, named or not,
are listed as *made together* when the game is made (`joint::start`, kept in `State::joint`). Three rules then act
on those goods and on the cards that make them:

1. **A co-product's floor is next to nought.** A good made together has a floor of a millionth of its base price
   (`joint::FLOOR`), in place of the twentieth that rides on the cost of living (`longrun::floor`). A millionth is
   a thousand times under what the probe counted as nought. It is not nought itself because a price of nought
   has no logarithm for the price rule to step from: on its first run the sheep's island went to "not a number"
   in its second year, when the yearly averaging of a district's prices with its trade
   (`peopling::prices_go_with_trade`) set mutton's price, already at two millionths of its base, to a floor of
   nought. Its ceiling is every good's.
2. **The brake falls on each output, and what is refused is thrown away where it was made.** For a works whose
   card has several outputs, the merchants' take is read for each output on its own (`prices::take_from`: the
   town's stock of that good, its sales, and the works' make of it at full time, capacity times yield). The run is
   valued at the prices of what was taken: the works' revenue a run is the sum over its outputs of yield times
   take times price less carriage, and its use follows that margin through the usual sigmoid. It is not
   multiplied by any take: no glut of one output puts it on short time, and it goes on short time only when what
   the merchants take of all its outputs no longer pays for the run. What they take goes into their stock and the
   books; what they refuse, make times one less the take, is thrown away at the works. The merchants pay for, and
   the carters carry, only what was taken.
3. **The flow term reads what was offered.** For a good made together, what arrives in the month's price step is
   all that was made of it, kept and thrown, plus what came in from other towns. The stock takes only what was
   kept. Read as before, the refused part never showed as a surplus, and the probe found that an unwanted
   co-product's price then never arrives at nought.

**The land is braked too.** A land sector with several outputs, the pasture giving wool and mutton, is braked on
each output in the same way. Its takes are by town and good (`st.joint.take`), read each month from last month's
stock and sales; a stock under the crumb (a hundredth) of what the town's land with several outputs offered of
the good last month is no glut. Its revenue where it hires and where it bids for ground (`land::sector_bids`) is
read at the prices of what was taken, its carriage is of what was taken, and what is refused is thrown away at
the farm. This departs from the interface as written, whose flocks were works: the core's pasture is land, which
the merchants never brake, and without a brake an unwanted output of the land is stocked for ever, which is arm
A's fault. A new works choosing its site (`firms.rs`) reads its run the same way, at the town's takes.

**A card with one output keeps today's rule in every respect,** its take included: its revenue is
`content::revenue` to the last bit, and its use is multiplied by the merchants' take of its good as before, even
where that good is also made together by another card (iron, beside the coke furnace's slag). With the game's
content, in which every card has one output, the list of goods made together is empty, so with the switch on the
run is the game's to the byte (`tests/joint.rs`, on both starts).

**A pit or a quarry with several outputs is refused,** in plain words, under the switch too
(`joint::check_content`, read by `tree::files` in place of `content::one_output_each`). A deposit's co-products,
lead with zinc or copper with sulphur, come with prospecting and matter's new families; the mines' review and
their take (`mines::merchants_take`) read the named output.

## What is not built

- **The full site's auction.** A full site going to the works that bid most for it, in place of the rules of room,
  is the fourth rule of interface 2 and step 5's own first piece.
- **A price abroad** (interface 3). A co-product nobody on the island wants falls toward nought here; where ships
  can take it, its floor would be the price abroad less freight.

## Which readers of a named output read the list

Read the list of outputs, at the takes, under the switch: the works' month (revenue, use, what the merchants pay,
the carriage out), the land's month (hiring, value, carriage), the land's bids, a new works' choice of site, the
make by good into the stocks and the books, the flow term, and the weight a cell sends to market.

Still read the named output, and may:

- *the mines' review and take*: a pit with two outputs is refused;
- *the families' depth of a market* (`families::market_depth`): a family weighs a trade by its named good's
  market. A co-product nobody wants is thrown away and costs the family nothing; one that sells is in the run's
  revenue, which the site's sums read;
- *the year's room of a trade* (`works::town_trade`): the room is the named trade's, and the rules of room are
  step 5's to replace;
- *the facts' output of a good by method* (`facts.rs`, `good_total`): the runs of the methods named for a good,
  which are units of it wherever the named output's yield is 1, as on both of the trial's cards;
- *the record*: `run.bin` writes each method's named output, which is what the viewer draws; the list goes into the
  record with step 5's first piece, as interface 1 says.

Still read the whole run, at every output's price, as a stand-in: the weather's loss of rent (`harvest.rs`, a
watcher), the land machines' gain and the land's weights (`machines.rs`), and the plant of the works opened in
1750 (`sim.rs`).

## How the books balance

The books count as made what the merchants kept, so their goods' balance (made, received and moved against
bought, sent, spoiled and the change in stock) holds as it did, and no line was added to them. What was thrown
away never touches a purse or a stock, so it belongs to no line of the books. The rule keeps it in a table of its
own, `State::joint.years`: for each year, by town and good, what was thrown away and what was offered (kept and
thrown, by every maker). The table is born empty and is written only while the rule acts. The books' value of a
works' month reads the month's own revenue at the town's price (`accounts::Month::at_price`), which for a works
with one output is the number they computed before, to the bit; the land's reads `joint::sector_revenue`. On the
sheep's island the three balances hold to a billionth in every year to 1850 (`tests/joint.rs`).

## Its numbers

One switch, `joint.enabled`, and one number, `joint::FLOOR`, a millionth of a good's base price (above), there
because a floor of nought cannot be stepped from. The gauge of elegance rises by one, from 866 to 867, the switch
(`isostate-core elegance --against main`); it does not count the floor.

## What the tests show

On the tests' frozen island under the game's rules with six families (`tests/joint.rs`), on the sheep's content
of `tests/outputs.rs` (test yields, not the game's):

- the game is made under the switch, and mutton and slag are made and booked: what the books count as made and
  what the rule counts as thrown add up to what was offered;
- the books balance in every year;
- slag, which nothing buys, falls below a twentieth of its base inside 48 months of its first make in each town
  that makes it, the bound stated before the test first ran (its reckoning is in the test). It does so in 0 to 24
  months: the coke furnace is found in 1769 on that island, the first town's slag crosses in 24 months, and the
  others in 0 to 9, their prices having fallen already on what was carried to them;
- a coke furnace's use is the same to the bit whatever slag's price, while slag is refused; it is not put on short
  time by slag's glut; and with slag taken, slag's price raises its use;
- for iron, made together and partly refused, the month's anchor moves exactly as the price rule with the flow
  term read as offered says, and not as it would read today;
- a pit with two outputs is refused by name.

## The bar, written before the trial

Written and committed before the trial world's first run. The route's bar is that each co-product is steady within
a tenth inside 36 months ([../designs/matter-route.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-route.md)). It is read and reported, not
required: whether it is met decides whether co-products go on into the compiled world and step 5, or stay netted.

- **Steady.** For each co-product, take the ratio of its price to its partner's: coke to gas, mutton to wool. Each
  year's ratio is the island's mean across the towns that make the co-product, each town weighted by what it made
  of it that year (kept and thrown), and each town's price its mean over the year's twelve months. From the 36th
  month after the card's first make on the island, each year's ratio is to stay within a tenth (in either
  direction, as a share of the mean) of its centred ten-year mean: the mean of the eleven years from five before
  to five after, shortened at the ends of the run to what there is, five years at the least. A run meets the bar
  for a co-product when every year read does. Read in all sixteen runs: the gate's eight areas, both starts, to
  2050.
- **Beside it,** the share of town-years outside the band, each town's own ratio read against its own centred
  mean in the same way, and whether the misses fall on the yearly review's teeth (a year in which the makers'
  capacity in the town moved by more than a tenth).
- **A control, read the same way,** in arm (b), the game with the switch off: the ratio of gas's price to coal's
  and of wool's to grain's, which no joint rule touches, each weighted by the town's make of gas or of wool. If
  those miss the tenth as often, the misses are the core's (the markup's chatter, the review's sawtooth), not the
  joint rule's.
- **Nothing lost.** No run fails; the month's money check holds (it is a hard stop); and the books' three
  balances are no worse than the game's (`books_goods_worst` and `books_income_worst`, the worst of the income and
  spending balances).
- **The cost.** Processor time within 1.1 times the game's, read as the sum of `cpu_seconds` over the sixteen runs,
  with (b) and (c) run one after the other on the same binary. If the ratio is over 1.1, the pair is run once more
  and both are reported.

## The trial

Run on 15 December 2026, after the bar above was committed (64c3fba7) and the world's numbers with it
(e1f511d7).

**The world,** `data/worlds/joint/` (`params.toml` and `tree.toml`, every number with its source in the file):

- **coke,** a unit of coal's mass (29 kg), burning at 2.23 (coal's 2.4 times 0.929, the heat of a kilogram of
  carbon against a kilogram of matter's bituminous coal by Dulong's formula), warming at 2.23, priced at coal's
  price a unit of heat (0.84), and beginning with the gasworks;
- **mutton,** a unit of grain's mass (18.1 kg), feeding at 0.817 (USDA FoodData Central's lamb against hard red
  winter wheat, 267 and 327 kcal a 100 g), priced at grain's price a unit of food (0.82);
- **the gasworks un-netted:** 1.2 units of coal baked, gross, for a unit of gas ("the gas of 1.2 units of coal")
  and 0.852 units of coke, from matter's coke oven (0.710 kg of coke a kilogram of coal). The check the brief asked
  for: the gross coal less the coke's worth as coal by heat is 1.2 - 0.852 x 0.929 = 0.41 units, against the
  game's netted 1.2. Read with the unit as written, the game's card charges its gas about three times the coal
  that matter's row says; read the other way, keeping the game's net, the gross would be 3.53 units. The trial
  reads the unit as written, so its gasworks are much cheaper than the game's (below);
- **the pasture:** `outputs = { wool = 1.0, mutton = 3.01 }`, matter's sheep's 15 kg of meat to 3 kg of wool.

**The commands.** Each sweep from the repository's root, with the planets' cache of the landing gate:

```
isostate-core sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 --standing --quiet --out DIR
    (a) main's binary   (b) this branch's   (c) --set joint.enabled=true   (d) --params data/worlds/joint/params.toml
cargo run --profile work -p isostate-core --example joint_trial -- OUT.csv [--params data/worlds/joint/params.toml]
```

The second is the trial's reader, a line a town a year for the bar and the tables below; it plays the same
sixteen runs as the sweep. (e), the trial world with `--set joint.enabled=false`, is refused with the plain
message.

**Off is main, and on with the game's content is the game.** (b) against (a): 0 facts of 16 runs differ. (c)
against (b): 0 of 4,850 and 0 of 4,857 facts differ, settled and landfall. The colony's check is 12 of 24 in (a),
(b) and (c).

**The bar's reading.** Every run is read from 36 months after its first make.

| | runs met | island years out of the band | town-years out | out in a year of the review's teeth, against out in any other |
|---|---|---|---|---|
| coke over gas | 4 of 16 | 64 of 3,474 (1.8%) | 16.0% | 41% against 7% |
| gas over coal, the game (control) | 0 of 16 | 686 of 3,506 (19.6%) | 34.1% | 58% against 17% |
| mutton over wool | 0 of 16 | 143 of 4,768 (3.0%) | 7.7% | 16% against 8% (teeth are 1.6% of town-years) |
| wool over grain, the game (control) | 0 of 16 | 446 of 4,768 (9.4%) | 12.5% | 30% against 12% |

So the bar as written, every year of a run inside the band, is met for coke in 4 runs of 16 and for mutton in
none. But each co-product's ratio misses less often than the control's, which no joint rule touches: coke's an
eleventh as often as gas's against coal, mutton's a third as often as wool's against grain. The misses are the
core's, sized:

- **coke's are the review's teeth and the first years.** A town's ratio is out of the band in 41% of the years in
  which its gasworks' capacity moved by more than a tenth, and in 7% of the others. On the island, the misses fall
  in the first years after the first make (1819 to 1830 in five runs) and in two runs' long episodes (landfall 33,
  38 years from 1877; settled 7, 1985 to 1988), when a town's gasworks closed or opened.
- **mutton's are the harvest.** The pasture's land barely moves (teeth are 1.6% of town-years). Mutton feeds beside
  grain, and the ratio's yearly deviation follows grain's price's own: a correlation of 0.70 by run (0.34 to
  0.88), and 64% of the ratio's missed years are years in which grain's price was itself more than a tenth off its
  mean. The worst year is 13 to 19% off.

**Nothing lost.** No run of (d) fails and the money check held in every month. The books' worst goods' balance over
the sixteen runs is 5.0e-9 against the game's 3.5e-8; their worst income balance is 1.4e-13 against the game's
2.2e-14, both the rounding of sums of money, so it is worse by that alone. Processor time, (b) and (c) one after
the other on the same binary: 2,503 s and 2,193 s (0.88), and (d) 2,445 s (0.98).

**The tables** (median of the sixteen runs, by decade):

| decade | coke / gas, island | mutton / wool, island | thrown: coke | gas | mutton | gasworks' runs a year, trial | game | mutton's share of food | pasture's share of the land, trial | game |
|---|---|---|---|---|---|---|---|---|---|---|
| 1750s | | 0.285 | | | 0.000 | 0 | 0 | 0.44 | 0.48 | 0.44 |
| 1810s | 0.495 | 0.285 | 0.40 | 0.82 | 0.000 | 0 | 0 | 0.40 | 0.47 | 0.42 |
| 1850s | 0.588 | 0.337 | 0.000 | 0.001 | 0.000 | 56,650 | 7,071 | 0.28 | 0.46 | 0.40 |
| 1910s | 0.646 | 0.044 | 0.000 | 0.000 | 0.000 | 1,359,967 | 297,708 | 0.10 | 0.46 | 0.45 |
| 1950s | 0.735 | 0.027 | 0.000 | 0.000 | 0.000 | 4,136,300 | 1,332,836 | 0.05 | 0.47 | 0.47 |
| 2010s | 0.899 | 0.027 | 0.000 | 0.000 | 0.000 | 5,964,813 | 422,472 | 0.05 | 0.46 | 0.47 |
| 2040s | 0.934 | 0.027 | 0.000 | 0.000 | 0.000 | 5,175,058 | 258,445 | 0.05 | 0.46 | 0.46 |

(The full tables, every decade, with the median town's ratio and the range across runs, are in the trial's notes.)

- **What is thrown away is the opening's.** In the first decade of gas, 82% of the gas and 40% of the coke is
  thrown away (the first works overshoot their towns), and from the 1830s next to nothing. One run throws 98% of
  its gas in the 1930s: its gasworks run on for their coke where gas has lost its market, as coke ovens flared
  their gas. Mutton is never thrown: it is wanted, at a price that falls.
- **Mutton is the island's second food, and its price falls toward a fortieth of wool's.** A pasture at 3.01 units
  of mutton a unit of wool feeds 44% of the island in 1750, 28% by the 1850s and 5% from the 1950s, as grain gets
  cheap and wool dear; mutton's price over wool's falls from 0.29 to 0.03. The pasture holds 48% of the land's
  ground in 1750 against the game's 44%, and the same from 1900.
- **The gasworks are four to twenty times the game's.** With the coke credited and the coal read gross, gas is
  cheap: the island runs 5.2 million gasworks' runs a year in the 2040s against the game's 0.26 million.
- **Grain and the hands on the land.** Grain's people-weighted price is under the game's in 28 decades of 31, by 5
  to 16% before 1920 and 17 to 28% after, with a second food beside it. The hands on the land are within 9% of the
  game's to 2010 and 10 to 12% over it from 2020.
- **The twelve standing facts** (against the game, (d) against (b)): on the settled island 9 of 12 inside, with the
  chained real wage of 1900 over 1750 down 17%, towns in 1900 up 17% and the first railway 22 years later; at
  landfall 9 of 12 inside, with the people of 1800 and 1850 up 18% and 13% and the railway's length in 1900 up 19%,
  every area the same way: mutton feeds a colony. The colony's check is 13 of 24 (12 in the game).

**What it says for the route.** The rule does what the probe's arm B did: a run is valued on its whole revenue,
the unwanted share of a co-product is thrown away and no glut of one puts the other's works on short time. Its
co-products' ratios are steadier than the game's own pairs of goods, but the bar as written (every year of a run
inside a tenth) is not met, because no pair of prices in this core is that steady: the review's steps move a
town's gasworks by a quarter at a time, and the harvest moves food's prices. A bar read as the share of years
out, beside the core's own pairs, is what the trial can pass.
