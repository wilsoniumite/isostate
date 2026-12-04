# The far cost

Switch: `people.far_cost`, off in `default_params()`. Code: `src/far.rs`, with one
call in the households' month (`econ::month_ledger`) and one at the year's turn
(`sim::yearly`). Test: `tests/far_cost.rs`. Built 4 December 2026 as piece S4a of
step 2 of the order of work toward a stable core (people kept by town and age).

## What it is for

A household on the island pays its town's price for everything, wherever it
lives. A family farming a square 80 km from its market buys its coal, its
bread, its building work and its Sunday at church as cheaply as one in the
market square. Lexi asked on 30 November (her note 67) why anyone would work
ground 100 km from the only town, and nothing in the rules could say why not:
living far cost nothing. Stella agreed "on principle at least" that the
distance from people and markets should weigh as a cost where people choose to
live.

This piece only measures that cost. It reckons, once a year, how much dearer
the household's basket is on each land square than in its town, and nothing
reads it: no rule, no purse and no record. The next piece (S4b) will read it as
a hand on the square doing `1/(1 + c)` of a hand's work, in the land's bid, the
wild's bid and the month's hiring. Before that, the size had to be known: does
it turn far squares wild, or only thin their hands?

## The rule

On square `s`, worked from town `t`,

```text
c(s) = max(0, (cost of the household's basket at s) / (its cost in t) - 1)
```

- **Every good the square does not yield** costs the town's price plus
  `freight_at(t) x dcatch(s) x weight`: the freight of carting a unit one step
  of path (`carriage::freight_at`, the town's own carters' wage under carriage
  in hands), times the square's path to its town (`st.dcatch`, which follows
  the roads, rivers, canals and railways of the year), times the good's weight
  in the content.
- **The goods the square yields** cost the town's price: the good of every land
  sector that holds a share of the square (grain on its farmland, wool on its
  pasture, timber on its woodland, stone, clay, ore or coal where it has a
  working), and timber where woods stand on it.
- **Each need is spread over the goods that serve it** by the logit the
  households already use (`econ::service_mix_widths`, with the content's width
  for each need), at those prices. So a household on a wooded square warms and
  shelters itself with more of its own timber, and one on open ground carts its
  fuel or its building work in. No good is chosen by hand.
- **The needs are weighed by the town's own budget shares by need, last year's**:
  what its households spent on food, fuel and light, shelter and the rest over
  the last twelve months, at the month's prices, as the month's own Engel rule
  set it (`far::note_month`). A town with no spending yet takes the island's
  shares.
- **Prices are last year's means** (`st.pbar`, a new town's as its donor gave
  them).
- **`c` is never below nothing.** The logit's mean price is not a cost function,
  so a square's re-mix can come out a little cheaper than the town's; the
  square's own goods are not given the discount of not carting them to town
  either, so they could never make the square cheaper than the town in truth.
  Holding `c` at nothing understates the gain of far living where the town's
  own produce is dear, and is named here.

It is reckoned right after the land is shared out for the year
(`land::update_land_use`), on that year's paths and land.

### What a square yields

A land sector yields its good on a square where it holds a share of it. The
land rule already sets any share under a hundredth of a square to nothing, so
"holds a share" means a hundredth or more.

Timber is yielded where woods stand on a hundredth of the square or more:
its woodland and wild shares times their cover, which is how the woods' rule
measures what stands (`woods::cover`). The hundredth is the land rule's own
floor for a share, reused: no new number. On the islands of 1760 almost every
square has that much wood standing (5,799 of 5,816 on Landfall island 7), so
the tables below read every square twice, once as though wooded and once as
though open, to show what the woods are worth.

### What a service weighs

Services (the good `services`, the need comfort: the inn, the shop, the
church, the smith's and the doctor's trades) cannot be carted. The rule treats
them as every other good: they cost the town's price plus freight times path
times their weight, which is 4 in the content. The reason for this job: a unit
of services is had by going to town for it, so its weight is the household's
journey to the smith, the church and the doctor and home again, in the same
unit as a cart's: a day's walk to town is paid for in the hours of the hand
who walks it, as a cart is paid in the carter's. Four is the content's number,
set for the cart bill, and kept: choosing another for this reading would be a
number chosen by hand for an outcome. The same holds for the other goods that
are not carried between towns (building work, weight 12, whose builders walk
out to the square; town gas and electricity, 20, which reach a far square
only by the dear road; care, 0.5, people coming to the hospital).

Services are a small part of `c` (0.003 to 0.02 at 10 to 40 path units, below),
so the reason matters more than the number.

### Its numbers

None. It reads the content's weights, props and widths, the island's freight,
paths, land shares and cover, and last year's prices and spending.

## What it costs to reckon

`far::reckon` over the 5,800 land squares a town works: 2.2 to 3.2 ms a year
(the least of 20 tries at each of 13 islands and years, on a machine shared
with three other builds; the means 2.2 to 3.5 ms). It is about 25 goods' worth
of logit a square, one exponential each, so no tabulation by town, path and
yield was needed. The month's hook is a sum over towns and needs.

## What the runs showed

All from `examples/far_table.rs` (a line for every land square at the turn of
each year asked for, with six families and the switch on) and
`tools/far_tables.py` (the tables and the chart), 4 December 2026:

```bash
cargo build --profile work -p isostate-core --example far_table
./target/work/examples/far_table.exe 7 lf7.csv --start landfall --years 1760,1800
./target/work/examples/far_table.exe 7 st7.csv --years 1850,1950,2000
python crates/isostate-core/tools/far_tables.py lf7.csv 1760 1800
python crates/isostate-core/tools/far_tables.py --spread 1760 lf1.csv lf2.csv ... lf8.csv
python crates/isostate-core/tools/far_tables.py --chart 1760 lf7.csv far.svg
```

A path unit is the cost of one step over open lowland, about 2 km; roads,
rivers and later railways and lorries make a unit longer in kilometres. Town
ground is left out.

### `c` by path units, island 7

The median over the squares in each band (4 to 6, 8 to 12, 17 to 23 and 35 to
45 units), every square read as wooded and as open, and as it is:

| | 5 units | 10 | 20 | 40 |
|---|---|---|---|---|
| Landfall 1760, wooded | 0.035 | 0.054 | 0.093 | 0.182 |
| Landfall 1760, open | 0.047 | 0.095 | 0.203 | 0.386 |
| Landfall 1800, wooded | 0.034 | 0.065 | 0.110 | (no square) |
| Landfall 1800, open | 0.039 | 0.082 | 0.159 | |
| settled 1850, wooded | 0.084 | 0.200 | 0.351 (3 squares) | (none) |
| settled 1850, open | 0.083 | 0.203 | 0.378 | |
| settled 1950, either | 0.221 | 0.408 (25 squares) | (none) | |
| settled 2000, either | 0.267 | 0.49 (14 squares) | (none) | |

Over Landfall islands 1 to 8 in 1760 (least, middle and most of the eight
medians):

| | 5 units | 10 | 20 | 40 |
|---|---|---|---|---|
| wooded | 0.021, 0.024, 0.035 | 0.037, 0.043, 0.054 | 0.058, 0.080, 0.095 | 0.058, 0.222, 0.496 |
| open | 0.038, 0.044, 0.047 | 0.076, 0.089, 0.098 | 0.164, 0.192, 0.219 | 0.286, 0.462, 0.748 |

At 40 units the spread is wide because some districts there have no farmland
of their own and cart their grain; the jump at 42 units on island 7 is those
squares.

### What it is made of

The parts at each distance on island 7 (means; the carting the household pays
on what it buys at the square, by good, and the re-mix, what moving its
spending among the goods of a need adds at the town's prices):

- **Landfall 1760, 20 units:** wooded 0.096 = coal 0.066, services 0.009,
  building work 0.007, beer 0.004, re-mix 0.009; open 0.202 = timber 0.088,
  coal 0.070, building work 0.020, services 0.009, stone 0.006.
- **Landfall 1760, 40 units:** wooded 0.268 = coal 0.088, grain 0.083,
  services 0.015, beer 0.012, re-mix 0.061; open 0.452 = coal 0.121, timber
  0.116, grain 0.083, building work 0.075.
- **Settled 1850, 10 units:** 0.206 = coal 0.061, building work 0.047, stone
  0.035, beer 0.015, services 0.008, re-mix 0.034.
- **Settled 2000, 5 units:** 0.288 = building work 0.138, grain 0.049, coal
  0.029, beer 0.023, services 0.013.

Coal leads in the colony even on wooded squares, because in town a unit of
warmth from coal costs less than one from timber, and the logit, at its width of
0.25, keeps much of the fuel on coal while carting raises its
price. (At the content's base prices coal's warmth is under half the price of timber's.) The woods are worth half of `c` on open ground at 20 units. Building
work, which weighs 12, leads after 1900.

### The land's bid over the wild's, Landfall 1760

The far cost applied here by hand, in the script and not in the core: a
sector's bid goes as the wage to the power `-(1 - a)/a`, so a hand doing
`1/(1 + c)` of the work multiplies it by `(1 + c)^(-(1 - a)/a)`; the wild's bid
is a cost in hands and is multiplied by `1 + c`; so the bid over the wild's
falls by `(1 + c)^(-1/a)`, which is `(1 + c)^-3.6` for a farm. The land rule
then shares the square among the bidders and the wild by `bid^(1/3)`.

Island 7 (medians of the bid over the wild's; the share of the square the
rule would work; squares under a hundredth worked; squares where the wild is
the largest share; hands on a worked square, the farm's factor):

| band, units | squares | c | bid / wild | with c | share worked | with c | gone wild | with c | wild largest | with c | hands x |
|---|---|---|---|---|---|---|---|---|---|---|---|
| under 5 | 481 | 0.017 | 5.00 | 4.76 | 0.778 | 0.775 | 0 | 0 | 12 | 25 | 0.96 |
| 5 to 10 | 791 | 0.042 | 2.12 | 1.74 | 0.751 | 0.743 | 0 | 0 | 291 | 313 | 0.90 |
| 10 to 20 | 1,564 | 0.072 | 0.50 | 0.44 | 0.680 | 0.664 | 0 | 0 | 899 | 1,031 | 0.84 |
| 20 to 40 | 2,679 | 0.143 | 0.65 | 0.36 | 0.534 | 0.503 | 0 | 0 | 1,893 | 2,202 | 0.71 |
| 40 and over | 301 | 0.517 | 1.45 | 0.62 | 0.528 | 0.456 | 0 | 0 | 130 | 207 | 0.34 |

On all eight islands no square goes under a hundredth worked, with or without
the far cost; the share worked at 20 to 40 units falls by 0.02 to 0.04, and
beyond 40 by 0.04 to 0.10; hands on a worked square there fall to 0.69 to 0.87
of what they were at 20 to 40 units and to 0.19 to 0.83 beyond 40.

## The answer: it thins, it does not empty

At this size the far cost does not turn far squares wild. It thins them: on
island 7 at Landfall in 1760 the land hands at 20 to 40 path units (40 to
80 km of open ground) would be about two thirds of what they are (0.94 of the
share worked times 0.71 of the hands on it), and beyond 40 units about a third.
The wild becomes the largest share on a few hundred more squares, so the map,
which labels a square by its largest share, would show more wild far out. But
no square is left unworked, because the land rule gives every bidder a share
by `bid^(1/3)`: a bid cut to half keeps four fifths of its share. An edge, an
island empty beyond a line, needs a cost that the first hand on a square must
pay before it earns anything (clearing woods, which on `main` costs nothing
and yields timber), not a cost in proportion to the wage. That is the study's
question 1 for Stella.

## What worries me

- **After 1900 on the settled island `c` is large close in**: 0.27 at 5 units in
  2000, half of it building work, carted at weight 12 at the town's carters'
  wage. A unit of path is longer in kilometres by then (lorries and roads), but
  a household 10 km out paying a quarter more for its life in 2000 is too much:
  the motor car and the bus are not in the reading, and the carriage of
  building work by its builders' own time is. S4b should look at this before
  the rule plays after 1900.
- **Coal is the colony's far cost**, because the logit keeps a household on coal
  whose warmth is cheaper in town. Whether a colonist 60 km out would
  burn carted coal at all, with woods all round, is the logit's width (0.25)
  speaking, not the far cost.
- **The re-mix is of either sign and grows with distance** (0.06 at 40 units on
  wooded squares in 1760): the logit's mean price is not the cheapest basket,
  so moving spending to the square's own goods, dear in town, reads as dearer.
  `c` is held at nothing for the same reason.
- **Wooded is a hundredth of a square or more**: nearly every square of the
  1750s. A household with a few hectares of woods has all its timber at the
  town's price, which overstates what a copse gives.
- **Last year's shares, prices and land**: a square newly worked or a town newly
  founded is read a year late. S4b reads last year's `c`.
