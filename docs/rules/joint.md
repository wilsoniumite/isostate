# Goods made together: a co-product's market

`joint.enabled`, off in the game's rules (its `game()` is off too). The code is
`crates/isostate-core/src/joint.rs`; the tests are `crates/isostate-core/tests/joint.rs`. Built on 15 December
2026 as interface 2's rules for co-products ([../designs/core-interfaces.md](../designs/core-interfaces.md),
interface 2), after the probe of joint products in matter's crate
([../designs/matter-probe.md](../designs/matter-probe.md)), whose arm B these rules are.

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

One switch, `joint.enabled`, and one number, `joint::FLOOR`, a millionth of a good's base price (above). Both
raise the gauge of elegance by one: the switch because the rule is born off, the number because a floor of
nought cannot be stepped from.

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
a tenth inside 36 months ([../designs/matter-route.md](../designs/matter-route.md)). It is read and reported, not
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
