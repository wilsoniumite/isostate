# The far cost

Switch: `people.far_cost`, off in `default_params()`. Code: `src/far.rs`, with one
call in the households' month (`econ::month_ledger`) and one at the year's turn
(`sim::yearly`); read in the month's hiring (`econ::month_ledger`), the land's
bids and the wild's (`land.rs`), the pits' (`mines::review`) and the frontier's
free land (`frontier::free_shares`). Test: `tests/far_cost.rs`. Built 4 December
2026 as pieces S4a (the reading) and S4b (the reading read) of step 2 of the order
of work toward a stable core (people kept by town and age).

## What it is for

A household on the island pays its town's price for everything, wherever it
lives. A family farming a square 80 km from its market buys its coal, its
bread, its building work and its Sunday at church as cheaply as one in the
market square. Lexi asked on 30 November (her note 67) why anyone would work
ground 100 km from the only town, and nothing in the rules could say why not:
living far cost nothing. Stella agreed "on principle at least" that the
distance from people and markets should weigh as a cost where people choose to
live.

The rule reckons, once a year, how much dearer the household's basket is on
each land square than in its town, `c`, and with the switch on a hand on the
square does `1/(1 + c)` of a hand's work there: in the month's hiring, the
land's bid, the wild's bid and the pits' ("Where it is read", below). No money
moves: the hand is paid its town's wage, and the time lost to fetching is
nobody's income. The first piece (S4a) measured the size before anything read
it: it thins the far squares' hands and turns none wild.

## The rule

On square `s`, worked from town `t`,

```text
c(s) = sum over needs n of b(t, n) x (e_n(prices at s) - e_n(prices in t)) / u(t, n)
```

`b(t, n)` the town's budget share of the need, `u(t, n)` what its households pay
a unit of the need in town (the logit's mean price), and `e_n` the logit's own
cost of a unit of the need (below): so `c` is what the household on the square
must spend more, as a share of its spending in town, to be as well off.

- **Every good the square does not yield** costs the town's price plus
  `freight_at(t) x dcatch(s) x weight`: the freight of carting a unit one step
  of path (`carriage::freight_at`, the town's own carters' wage under carriage
  in hands), times the square's path to its town (`st.dcatch`, which follows
  the roads, rivers, canals and railways of the year), times the good's weight
  in the content.
- **A good had by a journey** (services, building work and care,
  `far::JOURNEYS`) is not carted but gone for: the household goes to town for
  the inn, the shop, the church and the doctor, and the builders come out to
  the square. It costs the town's price plus the journey's time at the wage,
  `carriage.hands x w(t) x h/kappa x dcatch(s) x weight` ("The journey", below).
- **The goods the square yields** cost the town's price: the good of every land
  sector that holds a share of the square (grain on its farmland, wool on its
  pasture, timber on its woodland, stone, clay, ore or coal where it has a
  working), and timber where woods stand on it.
- **Each need is spread over the goods that serve it** by the logit the
  households already use (`econ::service_mix_widths`, with the content's width
  for each need), at those prices. So a household on a wooded square warms and
  shelters itself with more of its own timber, and one on open ground carts its
  fuel or its building work in. No good is chosen by hand.
- **A unit of a need costs the logit's own cost** (since S4b): its log-sum,
  `e(v) = -mu ln (sum over the need's goods of exp(-v / mu))`, `v` each good's
  price a unit of the need, at the town's scale `mu = width x (the cheapest v in
  town)`, which is the scale the households' logit has in town. The log-sum is
  the cost function of the logit: its slope in each good's price is that good's
  share. Only its change from town to square is used (its level carries a
  constant its change does not), and that change is the money a household must
  be given, a unit of the need, to be as well off on the square as in town.
- **The needs are weighed by the town's own budget shares by need, last year's**:
  what its households spent on food, fuel and light, shelter and the rest over
  the last twelve months, at the month's prices, as the month's own Engel rule
  set it (`far::note_month`). A town with no spending yet takes the island's
  shares.
- **Prices are last year's means** (`st.pbar`, a new town's as its donor gave
  them).
- **`c` is never below nothing, by construction.** Every price on the square is
  at or above the town's, and the log-sum rises in every price. (S4a read the
  mean price the logit pays, which is not a cost function, and held `c` at
  nothing where a square's re-mix came out cheaper; that hold has gone.) The
  square's own goods are not given the discount of not carting them to town,
  which understates the gain of far living where the town's own produce is dear.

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

### The journey, by the era's speed (S4b)

A journey is priced at the hands' time it takes, at the wage:

```text
carriage.hands x w(t) x h(t) / kappa(t)   a unit of weight over a unit of path
```

- `carriage.hands` (0.015 / 4.49 hands for a month) is the core's own measure of
  how long carriage takes over a unit of path, the port's freight over 1750's
  wage. It is read whether or not carriage is paid in hands.
- `w(t)` is the town's wage, last year's mean: a journey costs the time of the
  hand who makes it.
- `h / kappa` is the part of the carting's cost that is still hands' time where
  the motor carries it: `h` the hands an hour of the town's carting takes
  (`tasks::cart_hands`, 1 by hand) and `kappa = h + m / wage` its cost an hour
  over the wage (`m` the lorries' cost an hour, `tasks::cart_cost`). Both are 1
  before the motor vehicle, so a journey is on foot or by cart until then.
- The path is the year's, which the lorry has already made shorter on made
  roads and turnpikes by `kappa` (`lorry::road_mult`), so on a made road a
  journey takes the time of a lorry's hands: the motor's speed as the core
  knows it.

No new number. Town gas and electricity, which are not carried between towns
either, reach a square by their pipes and wires and stay carted at the freight.

### Its numbers

None. It reads the content's weights, props and widths, the island's freight,
paths, land shares and cover, and last year's prices and spending.

## What it costs to reckon

`far::reckon` over the 5,800 land squares a town works: 2.2 to 3.2 ms a year
(the least of 20 tries at each of 13 islands and years, on a machine shared
with three other builds; the means 2.2 to 3.5 ms). It is about 25 goods' worth
of logit a square, one exponential each, so no tabulation by town, path and
yield was needed. The month's hook is a sum over towns and needs.

## Where it is read (S4b)

With the switch on, from the first year's turn that has reckoned `c` (one
year's lag, as every yearly reading), a hand on a land square does `1/(1 + c)`
of a hand's work there. It charges the hands only, not the land and not the
machines. `far::read` gives `c` where it is read, and every reader below does
what it did before where it is not.

- **The month's hiring** (`far::hiring`). A land unit wants work
  `lam x (Cc / cL')^(1/alpha)` at the cost of an hour of work with the hands'
  part dearer, `cL' = h x w x (1 + c) + m` (`far::work_cost`: `h` hands an hour,
  `w` the wage, `m` what the machine units cost an hour beside them), and needs
  `1 + c` hands for each hand's worth of work. So against the month's rule its
  hands wanted at a wage are `(1 + c) x (cL / cL')^(1/alpha)` times as many:
  `(1 + c)^(1 - 1/alpha)` where no machine holds any of the work, which is exact
  at every wage (a farm's alpha is 0.28, so 0.84 of the hands at `c` 0.1).
  Where machines hold part of it, the factor is fixed at last month's wage, so
  that the month's search for the wage keeps its one sum for each town and
  sector. The unit's work, which its output reads, is its hands over `1 + c`. A
  unit at the ceiling on yield hires `1 + c` times the ceiling's hands, and the
  machines' plant and run goods are ordered for the work done.
- **The land's bid** (`land::sector_bids`): the bid is reckoned at `cL'` on each
  square in place of `cL`, so it falls by `(1 + c)^(-(1 - alpha)/alpha)` where
  no machine works.
- **The wild's bid**, `land_fixed_cost x w`, is a cost in hands, and is times
  `1 + c`.
- **The pits' bid** (`mines::review`) as the land's.
- **The frontier's free land** (`frontier::free_shares`): there is no radius.
  Every cell of the town's market area counts, weighed by
  `(1 + c)^(-1/alpha)` at the farm's alpha (`far::free_weight`): the hands a
  farm would put on the square against one where a hand does a whole hand's
  work, which is also how far the land's bid over the wild's falls.
  `frontier.reach` is then read nowhere (a test plays an island with it set to
  no number).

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

The tables of this section are S4a's: `c` as the mean price the logit pays,
every good carted, read on the island as played without it. The log-sum (S4b)
moves them by a hundredth or less: Landfall 1760 at 5, 10, 20 and 40 units,
wooded 0.032, 0.055, 0.098, 0.174 and open 0.046, 0.093, 0.200, 0.372; settled
2000 at 5 units 0.258. The journey moves them more (S4b's own tables, "What
reading it did", below).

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

## What reading it did (S4b)

All from `examples/far_read.rs` (a line a year: the land hands, the share of
them beyond 20 path units of their market, the hands in bands of path units,
the frontier's free share and lift, `c` at 5 and 10 units, the motor's part of
a journey), each island played twice, with the switch off and on, to 2050, and
the sweep's facts, 4 December 2026:

```bash
cargo build --profile work -p isostate-core --example far_read
./target/work/examples/far_read.exe 7 lf7-on.csv --start landfall --end-year 2050 --set people.far_cost=true
./target/work/examples/far_read.exe 7 lf7-off.csv --start landfall --end-year 2050 --set people.far_cost=false
./target/work/isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled,landfall --end-year 2050 --set people.far_cost=false,true --out runs/far
python crates/isostate-core/tools/hands_picture.py 1800 hands.svg "far cost off=off/run.bin" "far cost read=on/run.bin"
```

**The journey by the era's speed, read on the island played without the rule**
(settled island 7, `c` at 5 and 10 path units, median, town ground left out;
`far_table` by decade):

| | 1850 | 1900 | 1930 | 1950 | 1960 | 1980 | 2000 | 2050 |
|---|---|---|---|---|---|---|---|---|
| 5 units, journeys carted at the freight | 0.082 | 0.166 | 0.170 | 0.216 | 0.272 | 0.295 | 0.258 | 0.211 |
| 5 units, journeys at the wage | 0.105 | 0.272 | 0.383 | 0.455 | 0.539 | 0.487 | 0.456 | 0.375 |
| 10 units, journeys at the wage | 0.216 | 0.553 | 0.593 | 0.668 | 0.794 | 0.832 | 0.642 | 0.423 |

**It does not fall when the motor comes, and it was not tuned to.** It eases
after 1960, as the lorry takes the hauling and a journey's time falls (to 0.82 of
a cart's by 2000 on this island, people-weighted, at `h / kappa`), but stays
above 1900's. Two causes, both the core's:

- a journey is hands' time at the wage, and the wage buys about nine times the
  grain in 2000 that it did in 1800 on island 7 (`wage_in_grain`), while the
  goods' freight on the settled island rides on the cost of living. Time grows
  dear as people grow rich, which is true, and the core prices it so;
- the motor as the core knows it is the lorry's hands a load, which stops at
  about 0.36 of the cart's (tending and judging stay with hands), where a car or
  a bus cut a journey's time to about a tenth of a walk's. The core has no speed
  of the motor car, and the suburbs need one. A number for it (a car's speed
  over a walker's, from the transport histories) would be the one number this
  rule may take, and it is left for a later piece to choose on its source, not
  on this table.

**The colony, on against off, Landfall islands 1 to 8** (median of the eight):

| | 1751 | 1760 | 1770 | 1780 | 1790 | 1800 | 1810 | 1820 | 1830 |
|---|---|---|---|---|---|---|---|---|---|
| `far_hands_share`, off | 0.246 | 0.150 | 0.113 | 0.083 | 0.052 | 0.029 | 0.015 | 0.005 | 0.001 |
| `far_hands_share`, on | 0.233 | 0.139 | 0.106 | 0.081 | 0.053 | 0.036 | 0.021 | 0.010 | 0.004 |
| birth lift (the ceiling's multiplier), off | 2.05 | 1.99 | 1.92 | 1.87 | 1.78 | 1.74 | 1.64 | 1.51 | 1.39 |
| birth lift, on | 2.09 | 2.03 | 1.96 | 1.89 | 1.80 | 1.73 | 1.65 | 1.51 | 1.40 |
| `c` at 5 units, on | 0.024 | 0.029 | 0.032 | 0.036 | 0.042 | 0.045 | 0.049 | 0.055 | 0.057 |
| `c` at 10 units, on | 0.043 | 0.053 | 0.056 | 0.058 | 0.070 | 0.082 | 0.093 | 0.099 | 0.107 |

The far share is nothing on every island from 1850 either way. The birth lift
is the people-weighted `frontier::lift` of each town's free share, weighed by
how far it lives off its land; with the rule on the free share counts the whole
market area, weighed, where the radius counted 20 cells, so the lift is a little
higher in the first thirty years (0.968 of the land free in 1751 against 0.936).

Land hands by band of path units, the sum of islands 1 to 8, off and on:

| | under 5 | 5 to 10 | 10 to 20 | 20 to 40 | 40 and over |
|---|---|---|---|---|---|
| 1760 | 5,209 / 5,667 | 5,429 / 5,484 | 3,677 / 3,593 | 2,180 / 2,125 | 331 / 273 |
| 1800 | 49,511 / 51,885 | 34,252 / 31,394 | 18,093 / 18,130 | 2,860 / 3,475 | 0 / 2 |
| 1850 | 305,566 / 295,886 | 86,765 / 91,048 | 15,306 / 17,233 | 74 / 277 | none |

**The answer: a band, by a cost too small to shape it.** In the colony's years
`c` is 0.03 to 0.1 within 10 path units and 0.1 to 0.2 at 20, so a far hand does
nine tenths of a hand's work, and the land rule's logit still gives every square
its film of hands. The colony grows as it did, a slow band with jumps by towns
founded ahead of it: in 1760 the hands within 5 units are 9 per cent more and
those beyond 40 units 18 per cent fewer; by 1800 the island's history has moved
(towns founded in other years and places) and the far land holds more hands with
the rule than without. An edge still needs a cost that the first hand on a square
pays before it earns, which is clearing, the study's question 1.

**After 1900, near the towns** (settled island 7, played with the rule): `c` at
5 units is 0.15 in 1900, 0.69 in 1950, 0.71 in 1960, 0.51 in 2000 and 0.36 in
2050; at 10 units over 1 in 1950 and 1960. A hand on the land round a town then
does two thirds of a hand's work or less, and the land takes more hands to grow
the island's food: land hands in 2000 are 102,800 against 81,800, nearly all
within 5 units of a market. Over islands 1 to 8 the towns' share of people
falls (0.545 against 0.570 in 1950 on the settled start; 0.563 against 0.594 at
Landfall), and 2050 ends with 1.41 million people against 1.27 on the settled
start (11 per cent more) and 1.78 against 1.80 at Landfall. The ways move with
the island: turnpikes are 5 per cent shorter in 1900 and 2000 on both starts
(every settled island shorter in 2000, by 1 to 11 per cent), made roads 3 to 6
per cent shorter, so road kilometres and turnpikes are not unchanged against
off. No money moves for the far cost itself; the ways move because the land,
the towns and the trade do.

## What worries me

- **After 1900 `c` is large close in, and the rule should not play there yet.**
  With the journey at the wage it is 0.5 to 0.7 at 5 path units from 1950 to
  2000 on the settled island played with it, and over 1 at 10 units: a
  household 10 km out paying half again for its life. The motor car and the bus
  are not in the core (the lorry's hands a load is all it knows of the motor),
  building work weighs 12 as a journey, a weight set for the cart bill, and the
  re-mix (being pushed off building work onto stone and lime) is a fifth of it.
  Played, it puts a quarter more hands on the land round the towns. Before the
  rule is switched on in the game (S6), the speed of the motor car wants its one
  number, read from its source.
- **Coal is the colony's far cost**, because the logit keeps a household on coal
  whose warmth is cheaper in town. Whether a colonist 60 km out would
  burn carted coal at all, with woods all round, is the logit's width (0.25)
  speaking, not the far cost.
- **The re-mix grows with distance** (0.05 at 40 units on wooded squares in
  1760, 0.13 at 5 units in 2000 on the settled island): with the log-sum it is
  never below nothing, the cost of a mix the household would not choose in town.
  A logit's taste for variety is a real cost of far living only in part.
- **Wooded is a hundredth of a square or more**: nearly every square of the
  1750s. A household with a few hectares of woods has all its timber at the
  town's price, which overstates what a copse gives.
- **Last year's shares, prices and land**: a square newly worked or a town newly
  founded is read a year late, and a square that changed market at the year's
  turn is read for its old town's `c` for a year.
- **The journey's motor applies to the whole path**: `h / kappa` is the town's,
  while the lorry carries it only on made roads and turnpikes. Close to towns,
  where the far cost matters after 1900, nearly every path is on made road.
- **The hiring factor is fixed at last month's wage** where machines hold part of
  a land sector's work, so a month whose wage moves far is a little off.
