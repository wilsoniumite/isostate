# The far cost

Switch: `people.far_cost`, on in the game's rules since 4 December 2026 (S6).
Code: `src/far.rs`, with one
call in the households' month (`econ::month_ledger`) and one at the year's turn
(`sim::yearly`); read in the month's hiring (`econ::month_ledger`), the land's
bids and the wild's (`land.rs`), the pits' (`mines::review`) and the frontier's
free land (`frontier::free_shares`). Test: `tests/far_cost.rs`. Built 4 December
2026 as pieces S4a (the reading) and S4b (the reading read) of step 2 of the order
of work toward a stable core (people kept by town and age), and the same day
given the journey at the motor's speed ("The journey", below).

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
  `carriage.hands x w(t) x go(s) x journey weight`, `go(s)` the journey's own
  path: walked, and on its made roads at the motor's speed as far as the motor
  has spread ("The journey", below).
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

### What a journey weighs

Services (the inn, the shop, the church, the smith's and the doctor's trades),
building work and care cannot be carted: they are hands' time had in person.
Until the journey at the motor's speed (below) they were weighed by the
content's weights, which are cargo weights set for the cart bill: services 4,
building work 12 (so that it is not shipped between towns), care 0.5 (so that
the hospital is not carried to the patient). As journeys those numbers mean
nothing, and building work at 12 was a fifth to a half of `c` near the towns
after 1900.

**A journey good weighs its base price, in units of weight a coin of grain's**
(`far::journey_weight`; grain weighs 1 and costs 1 in the content): services 3,
building work 2.2, care 3. No new number. The reason: the journeys a journey
good takes go with the hands' time bought (a tradesman's day at the square, a
visit to the doctor, an errand on market day), and its price is what measures
that time; so a coin's worth of it takes as long to fetch as a coin's worth of
grain, the good the cart bill was set by. As a check of size, not a setting:
`carriage.hands` is a hand's time over a path unit of about 2 km, and at
1750's wage (4.49 coins a month) a coin is about a week of a hand's time, so
this is one walk to town and back, a path unit each way, for each week of
hands' time bought: the market day, or the builder who lodges at the farm
through the week.

Town gas and electricity, which are not carried between towns either, reach a
square by their pipes and wires, not by anybody's journey, and stay carted at
the freight by their weights.

### The journey, at a walk and at the motor's speed

A journey is priced at the hands' time it takes, at the wage, over its own
path:

```text
carriage.hands x w(t) x go(s)   a unit of journey weight
```

- `carriage.hands` (0.015 / 4.49 hands for a month) is the core's own measure of
  how long carriage takes over a unit of path, the port's freight over 1750's
  wage. It is read whether or not carriage is paid in hands.
- `w(t)` is the town's wage, last year's mean: a journey costs the time of the
  hand who makes it.
- `go(s)` is the journey's path from the town to the square
  (`far::journey_paths`): the carting's path of the year (`st.pred`), step by
  step, each step over the ground re-weighed at a walk, with every road at the
  port's multipliers and without the lorry's cut, which is freight's; and on
  a made road or a turnpike that times `1 - s x (1 - MOTOR)`. A track and open
  ground are walked. A step by train, boat, river or sea keeps the cost it has
  in the path: the motor does not hasten it. Tolls, fords and a trunk road's
  cost are scaled with the step they are on.
- `s` is how far the motor has spread at the town: the share of its carting's
  hauling its lorries did last month (`far::motor_share`, the `lorry_share` the
  Traffic view shows), nothing before the motor vehicle is found. The motor car
  is not in the core; the lorry is, and it spreads as the island takes to the
  motor.

**`MOTOR` is 0.127: a journey by motor takes 0.127 of the time of the same
journey on foot.** Its source is the Department for Transport's *National
Travel Survey: England 2015* (published 8 September 2016), its key facts by
mode: a walking trip went 0.92 miles in 18 minutes (184 miles in 200 trips a
person a year), 3.07 miles an hour; a trip by car or van, as driver or
passenger, 8.83 miles in 22 minutes (5,159 miles in 584 trips), 24.1 miles an
hour; and 3.07 over 24.1 is 0.127. It was chosen because it is a survey of the
journeys people make, timed door to door, so that the parking, the town's
streets and the waiting are in it, which a history of the car's top speed
(the twenty miles an hour of 1903, the thirty in towns of 1935) is not; and
because it is of the motor fully spread (three households in four had a car),
where the rule spreads the motor by the core's own share, `s`. The walk's
miles count walks within other trips too, which makes the walk a little fast
(3.07 against the usual 3 miles an hour), so the number leans to the motor
doing less. The cart is taken at the walk's pace, as it always was here: a
horse and cart go at a walk. The number was written down, with this source,
before any table below was read.

Before the motor the journey's path is the carting's (the test holds them
equal on every square); the lorry's cut, a quarter of its saving on tracks
(`lorry::SURFACE`), is freight's and is not the journey's.

### Its numbers

One, `far::MOTOR` (above). Beyond it, it reads the content's weights, base
prices, props and widths, the island's freight, paths, roads, land shares and
cover, the lorries' share of the hauling, and last year's prices and spending.

## Its facts

Under "People and towns", while the switch is on:

- `far_hands_share_Y` at the facts' years (the run's first, every fifty
  years to 1900, every ten after, and the run's last: `facts::marks`), the
  share of the land's hands (each square's land hands as the year began,
  `cell_labor`, the same in all twelve months; town ground left out) working beyond 20 path units of their
  market (`far::FAR`), the year's mean of the series `far_hands_share`;
- `far_cost_20_Y`, `c` on every land square worked from a town, read as
  though it lay 20 path units from its town (by cart and by journey), at its
  town's prices, units and shares and with its own yields, the plain mean over
  the squares, as the run's last turn of the year reckoned it (`Y`, the run's
  last year); and taken apart as above (`far::parts_away`) into
  `far_cost_20_remix_Y` and the carting of each good, `far_cost_20_<good>_Y`,
  which sum to it. It is read so, and not on the squares that do lie 20 units
  out, since from about 1900 none do (`far_hands_share_Y` is nothing on every
  island, both starts): what it says is what a square that far out would pay
  for its distance in the island's last year.

## What it costs to reckon

`far::reckon` over the 5,800 land squares a town works: 2.2 to 3.2 ms a year
(the least of 20 tries at each of 13 islands and years, on a machine shared
with three other builds; the means 2.2 to 3.5 ms). It is about 25 goods' worth
of logit a square, one exponential each, so no tabulation by town, path and
yield was needed. The month's hook is a sum over towns and needs. With the
journey at the motor's speed `far::reckon` costs what it did (settled island 7
in 1900, 1950 and 2000: least of 20, 6.4 to 6.9 ms against main's 6.5 to 6.7
on the same busy machine); the journey's paths (`far::journey_paths`) are one
pass over each town's tree of paths a year, as the year's traffic makes, and
were not timed apart.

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
  There is no reach in the frontier's numbers: the far cost is the one way
  distance thins its free land.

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

*Measured under the people's older rules, before 4 December 2026's move: the
yearly net rate with its ceiling, the transition's fall in births and the hands
counted the older way. Those rules are gone (git's history keeps them); what
the game does now is on [played.md](played.md), "What eight islands show".*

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
`far_table` by decade; S4b's journey, `h / kappa` over the whole path and the
cart weights, which the journey at the motor's speed replaced, below):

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
| birth lift (the old rate's ceiling's multiplier), off | 2.05 | 1.99 | 1.92 | 1.87 | 1.78 | 1.74 | 1.64 | 1.51 | 1.39 |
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

## The journey at the motor's speed: what it did

*Measured under the people's older rules, before 4 December 2026's move: the
yearly net rate with its ceiling, the transition's fall in births and the hands
counted the older way. Those rules are gone (git's history keeps them); what
the game does now is on [played.md](played.md), "What eight islands show".*

From `examples/far_read.rs` and the sweep, 4 December 2026, each before (S4b's
journey) and after (the journey walked, at the motor's speed on made roads,
weighed by its base price):

```bash
./target/work/examples/far_read.exe 7 st7.csv --end-year 2050 --set people.far_cost=true
./target/work/isostate-core sweep --seeds 1-8 --rules game --families 6 --start settled --end-year 2050 --set people.far_cost=false,true --out runs/far
./target/work/examples/far_table.exe 7 st7.csv --years 1900,1950,2000
```

**`c` near the towns, settled island 7, played with the rule** (median, town
ground left out; the motor's share is the people-weighted `motor_share`; the
journey over the walk is the median at 5 units):

| | 1850 | 1900 | 1920 | 1940 | 1950 | 1960 | 1970 | 1980 | 2000 | 2020 | 2050 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 5 units, before | 0.091 | 0.148 | 0.306 | 0.599 | 0.686 | 0.713 | 0.642 | 0.534 | 0.509 | 0.405 | 0.357 |
| 5 units, after | 0.057 | 0.111 | 0.129 | 0.159 | 0.197 | 0.249 | 0.251 | 0.266 | 0.255 | 0.227 | 0.240 |
| 10 units, before | 0.195 | 0.271 | 0.447 | 0.967 | 1.145 | 1.158 | 1.025 | 0.950 | 0.745 | 0.752 | 0.586 |
| 10 units, after | 0.150 | 0.207 | 0.229 | 0.363 | 0.436 | 0.491 | 0.439 | 0.452 | 0.474 | 0.410 | 0.456 |
| the motor's share | 0 | 0 | 0 | 0.24 | 0.42 | 0.59 | 0.75 | 0.88 | 0.93 | 0.94 | 0.94 |
| journey over walk, 5 units | 1 | 1 | 1 | 0.979 | 0.964 | 0.948 | 0.936 | 0.929 | 0.910 | 0.914 | 0.911 |

Taken apart at 5 units (means): 1900, 0.112 = building work 0.032, coal 0.023,
beer 0.018, services 0.014, re-mix 0.011; 2000, 0.259 = building work 0.079,
grain 0.063, coal 0.032, services 0.030, beer 0.026, re-mix 0.012, care 0.010.

**It no longer climbs to two thirds, and it stops rising when the motor has
spread, but it does not fall below 1900's.** `c` at 5 units is a third of what
it was from 1940 to 1990 and stops rising at about 0.25 to 0.27 from 1960 to
1990, as the motor reaches nine tenths of the hauling, and eases to 0.23 by
2020. The weight did most of that: building work as a journey weighs 2.2, not
12. The motor itself does little, because it has little road to run on: on
island 7 at 5 path units a journey goes about a ninth of its walk on made road
or turnpike (its time falls by 9 per cent at full spread), half over squares
with no road at all, and a third by train, boat or the station's charge
(measured along the paths in 1950 and 2000). The core lays a road where
traffic wears one, and a farm three squares off the turnpike has no lane. So
living out of town still grows dearer as wages rise, more slowly, and the
journeys' part (building work, services and care, 0.046 of `c` at 5 units in
1900 and 0.12 in 2000) grows with the wage in grain.

**People, settled start, mean of islands 1 to 8, millions:**

| | 1800 | 1850 | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|---|---|
| off | 0.200 | 0.359 | 0.672 | 1.020 | 1.154 | 1.270 |
| on, before | 0.197 | 0.351 | 0.657 | 1.034 | 1.243 | 1.406 |
| on, after | 0.198 | 0.356 | 0.669 | 1.030 | 1.180 | 1.301 |

**The 11 per cent was the transition reading a large `c`.** The fall in births
of that time (`docs/rules/transition.md`, retired) kept a share `F` of each town's income term,
falling as `z`, the share of its people on town ground times its baskets a
head, rises. With `c` near two thirds round the towns, the land took more hands
(the farm's share of hands 0.139 in 1960 against 0.119), the towns' share of
people fell (0.545 in 1950 against 0.570) and so did income a head (real income
12.2 against 13.8): `z` in 1950 was 6.8 against 8.1, `F` 0.37 against 0.28,
births 16.6 a thousand against 15.5; and the crowding term, which reads the
same share on town ground, took fewer lives (deaths 11.5 a thousand in 2000
against 12.0). That was the transition doing what it said of a people living
more on the land and less well, a consequence of `c` and not a fault of the far
cost's rule, so it was not mended apart. With `c` mended, 1950's `z` is 8.0,
`F` 0.28, the town share 0.564 and births 15.5, and 2050 ends 2.5 per cent above
off where it ended 10.7 per cent above.

**People at landfall, mean of islands 1 to 8, millions:**

| | 1800 | 1850 | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|---|---|
| off | 0.056 | 0.218 | 0.555 | 1.064 | 1.569 | 1.801 |
| on, before | 0.055 | 0.214 | 0.546 | 1.074 | 1.558 | 1.778 |
| on, after | 0.056 | 0.216 | 0.544 | 1.008 | 1.440 | 1.643 |

At landfall the transition's levers stood where they stood with the rule off
(1950: `z` 9.3 against 9.9, the town share 0.584 against 0.594, births 14.1 a
thousand against 13.7, deaths 11.0 against 10.9), and the 9 per cent fewer
people in 2050 is the colony's history moved: island to island the rule moves
2050 from 27 per cent fewer (island 5, as it did before this piece) to 12 per
cent more (islands 4 and 6), and the median island ends 8 per cent below off.
Why the colonies come out lower more often than not after this piece was not
chased.

## What worries me

- **After 1900 `c` close in still rises with the wage, and the motor has
  little road.** With the journey at the motor's speed and weighed by its price
  it is 0.11 at 5 path units in 1900 and 0.25 to 0.27 from 1960 to 1990 (0.5
  to 0.7 before), and 0.4 to 0.5 at 10 units. The motor is had only on made
  roads and turnpikes, and the core's roads are where traffic wore them: at 5
  units a ninth of a journey's walk is on one. A lane to every farm, which the
  twentieth century had, is not in the roads; whether the motor should run on
  tracks too is a question for the roads, not for this rule. A journey's time
  is at the wage, which buys about twice the grain in 2000 that it did in 1900,
  so the journeys' part of `c` doubles over the century.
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
- **The journey follows the carting's path**, the cheapest for a load, not for
  a traveller: a journey that the motor would take round by the turnpike is
  walked over the fields the cart's path crosses, and one that the cart's path
  sends by train goes by train at the freight's cost of the ride. So the motor's
  part is if anything understated. A second search of paths for the journeys
  would cost as much as the year's paths again.
- **The motor spreads as the lorry**: `s` is the lorries' share of the town's
  hauling. Cars came to households later than lorries to hauliers (about half
  of the households of England had a car by 1970, from memory and not looked
  up), so the journey is hastened a little early.
- **The hiring factor is fixed at last month's wage** where machines hold part of
  a land sector's work, so a month whose wage moves far is a little off.
