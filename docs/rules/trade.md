# Trade between towns: merchants who keep their routes

`trade.routes`, off in the game's rules (its `game()` is off too). The code is
`crates/isostate-core/src/trade.rs` and the trade in `econ::step_month`; the tests are
`crates/isostate-core/tests/trade_routes.rs`. Built on 16 December 2026 to mend a fault the sweep's watcher
counts ([faults.md](faults.md), "Prices apart by more than carriage"), with no number of its own.

There is a separate trial of [a month's trade at home](#a-months-trade-at-home),
`trade.local_first`, off too.

## What was wrong

Each month the trade sends from a cheaper town to a dearer one a share of the cheaper town's stock: the gap
left once the carriage is paid, as a share of the dearer price (at most half of it counted), times `trade_k`
(0.6); and a town sends no more than `trade_cap` (three tenths) of its stock in all. The share is reckoned
afresh each month from that month's gap. So a trade that is to go on month after month needs a gap that goes
on: the gap is what moves the goods. In history a gap above the carriage draws goods until it is gone, and
where the cheaper town has too little to send it draws orders on its makers.

The watcher counts a pair of towns and a good as apart in a year when the trade carried something, the
cheaper town had stock at every month's end, and the prices stood more than 1.1 times the carriage apart. On
the game's eight gate areas to 2050 that was 2.25 million pair-good-years on the settled island and 1.93
million from landfall, some 900 to 1,000 a run-year, on every traded good. A probe that reckons each month's
trade as the core does (`examples/zz_market_apart.rs`, areas 7 and 11, settled) split them in two halves
of about equal size, each with its own cause:

| what held the trade | gap over the carriage, median (p90) | gap as a share of the dearer price | the cheaper town's stock, months of its sales |
|---|---|---|---|
| the brake alone (`trade_k`) | 2.0 to 2.4 (4 to 6) | 0.05 to 0.07 | 1.4 to 2.6 |
| the cap on the stock (`trade_cap`) | 4.3 to 7.1 (10 to 55) | 0.14 to 0.32 | 0.9 to 1.1 |

1. **The brake.** In steady state the flow on a route is `trade_k` times the gap's share of the dearer
   price times the stock, so the gap stays at the flow over `0.6 x stock` of the dearer price however small
   the carriage. Each town's anchor learns from its own stock and its own flow, and nothing ties two towns'
   anchors together but this gap. This is the median spell, about twice the carriage.
2. **The cap.** Where a town is cheaper than many, its routes together want more than three tenths of its
   stock; its stock is thin (under a month of its sales, where the merchants aim at two) and its stock term
   reads short, and still its price does not rise to close the gap, because the flow term sets its own
   buyers' asking against its whole make, and reads the make carried away as a glut: with half the make
   carried out, -1/3, or -2.7 per cent a month against the stock term's +1.6. Its makers never hear the
   dearer towns. This is the tail: rails at 2,821 times the carriage, lumber at 8,262 for 116 years.

The second half has a switch already, `prices.exports_ask` ([prices.md](prices.md), "What is carried out is
asked"), which counts all that was carried out among the asking; it is held off until carriage is paid in
hands, because with carriage in coins it costs the towns. This rule does not lean on it.

## What the switch does

Off, nothing here is read and the state's routes are empty. On:

- **A route remembers.** A route is a sender, a receiver and a good. What it sent last month, as a share of
  the sender's stock, is kept, and each month it adds what the old rule would send on the month's gap
  (`trade_k` times the gap's share of the dearer price, at most half counted); where the prices are closer
  than the carriage it takes off as much in the same reckoning. The share stays between nothing and
  `trade_cap`. The month's want on the route is the old rule's share and the route's together, and the cap
  on the stock is laid on it as before. So a flow that pays goes on and grows until the gap is down to the
  carriage, and a route stops only when it no longer pays: in the language of control, the old rule was a
  proportional term alone and this adds the integral, which leaves no lasting error.
- **The merchants' orders.** Where the routes out of a town want more than the cap lets its stock send, the
  part of the month's want that the gaps asked for (the old rule's share; not the routes' memory) and the cap
  turned away is counted, in that town's flow term, among what was asked of its market. Its price rises, its
  makers make more, and its stock can send more. This is not `exports_ask`: it counts what was wanted, paid,
  and could not be had, not what was carried.

No random number is drawn and no number is new: `trade_k` and `trade_cap` are the trade's own. A route's
share lives in `State::trade_routes`, a number for each pair of towns and good, empty while off; a saved game
is played again from its start, so nothing is saved.

**Tried and dropped.** The first build counted all of a town's want past the cap as orders, the routes'
memory too. A route standing at a gap already down to the carriage then asked for more every month, every
exporter's market read short for ever, and nominal prices ran away: 6,000 times main's on the settled island
by 2000, and two of sixteen runs failed their money check in the 2040s on money grown huge. The gaps' own
part alone asks for nothing once the gap is closed.

## What a sweep showed

The gate's eight areas, both starts, to 2050, six families, with the watcher and the written checks,
against the same sweep with the rule off (16 December 2026, main at daa2a136 with this branch's switches
off):

```bash
isostate-core sweep --seeds gate --rules game --families 6 --start settled,landfall --end-year 2050 \
    --standing --faults --quiet --set trade.routes=true --out DIR --compare MAIN_DIR
```

No run failed. The prices apart (fault-years, the eight runs of each start; a spell's worst year over the
carriage):

| | settled: fault-years | spell's worst, median / p90 / most | landfall: fault-years | spell's worst |
|---|---|---|---|---|
| off | 2,251,210 | 2.23 / 13.8 / 2,267 | 1,929,377 | 2.33 / 16.7 / 9,300 |
| `trade.routes` | 849,684 (-62 per cent) | 1.62 / 5.2 / 642 | 921,071 (-52) | 1.57 / 4.8 / 386 |
| with `prices.flow_stock` too | 811,080 (-64) | 1.63 / 5.2 / 680 | 829,675 (-57) | 1.57 / 5.0 / 366 |

By decade, a run's mean: on the settled island 2,500 to 16,000 off against 1,600 to 4,700 on, the gap
widening after 1900 as railways and lorries cut the carriage while the old rule's gap stays a share of the
price.

**What remains, and why.** The rest is the cap: a town cheaper than several towns at once still sends no more
than three tenths of its stock a month, and its makers take months to years (hiring, then entry) to answer
the orders; a route's integral overshoots by a month or two each time a gap closes; and the watcher reads the
year's mean prices, which swing month to month around a gap at the carriage. The goods most often apart are
still wool, timber, rails, lumber, iron and clay, the heavy or the widely made.

**What moved** (the median area, a half-century's mean, against off; settled, then landfall):

- more made and more people: iron +25 to +67 per cent, coal +23 to +111, machinery +28 to +100, grain +1 to
  +55; people +1 to +19 per cent on the settled island and +0 to +44 from landfall. The towns trade what each
  makes cheapest.
- the wage: the cheaper towns' prices rise to the dearer less the carriage, and their wages with them:
  nominal wage 1.1 to 1.9 times, the cost of living 1.0 to 1.7 times on the settled island (1.4 to 3.4 from
  landfall 1800-1950), the real wage +2 to +47 per cent.
- the merchants: their gap on what they carry, part of their income, goes to the makers' hands: work's
  share of income in 1900 +6.8 per cent (settled), +9.5 (landfall). Their purses below nought, counted by
  the watcher, rise from 8,247 to 13,134 town-years on the settled island and 8,789 to 18,246 from landfall:
  a thinner spread, and a route that sends for a month or two after its gap has closed, at a loss.
- the checks: the written check 13 to 19 of 29 met on the settled island and 14 to 16 of 25 from landfall;
  the colony's check 14 to 12 of 24, the two crossings both **years with hunger** at landfall (0 to 2.1 a run
  in 1770-1900 and 0 to 0.8 after 1900): a colony's grain now goes where it fetches most, the old story of
  food carried out of a hungry district by merchants, which this rule makes possible and nothing yet
  checks. The standing twelve against off: settled 8 of 12 inside (people in 1850 +8.7 and 1900 +13.7 per
  cent and work's share in 1900 moved, all areas the same way; the chained real wage of 1850 +22.8 outside),
  landfall 5 of 12.

No band was aimed at and no number tuned.

## What worries me

- **Hunger.** Before it goes into the game, the colony's years of hunger want a look: whether a town short
  of grain still sends it away because its merchants' routes remember a gap that a bad harvest has reversed
  (a route only shrinks as fast as `trade_k` lets it, 0.3 of its share a month at most).
- **The merchants' debt** was already the watcher's commonest money fault; this rule adds to it. The
  integral's overshoot could be damped by shrinking a route faster than it grows; not tried, as it would be a
  number chosen to move a count.
- **The cap's half is answered by orders, not by a rule of what is carried.** Should carriage be paid in
  hands and `prices.exports_ask` come on, the two together want measuring. On area 7's island from 1760,
  two years (`tests/trade_routes.rs`'s case): 254 pairs apart off, 182 with the routes and their orders;
  in an exploration with the first build's orders, 168 with the routes and 187 with `exports_ask` beside
  them, so the two do not simply add.

## A month's trade at home

The separate experiment `trade.local_first` is off in the game. It
asks whether a merchant already sending goods to a well stocked town
could fill another town's shortage out of those shipments. Goods the
merchants do not store keep their ordinary trade.

### How a market lost its farms

On landfall 17 with six families, in the 500,000-place Matter trial
with the horse reaper, Wyrford farmed 48,487 units of grain in December
1865 and 1,504 in January. Of the December crop, 47,044 had come from
fields reassigned to Redgate at the review. Recomputing the same paths
with the previous year's canal links instead left Wyrford all but 0.18
of its crop. The stores [moved with the people](shelves.md), but the
people remaining in Wyrford needed a new supply.

By June 1866 Redgate had 139,964 units after sales and production. A
unit brought from there cost 0.00743 delivered and sold for 0.01861 in
Wyrford. The gap exceeded half the selling price there and at all 17
other destinations. Each therefore wanted three tenths of Redgate's
stock. Between them they got three tenths, 2,333 each. Wyrford sold out,
made 2,007, sent 602 away again and brought in 5,642 from all sources.
July opened with 7,046 against requests of 19,209. Households asked for
14,999 and got 5,502 for 7,840 people.

### The experiment

With `--set trade.local_first=true`, first work out the ordinary
shipments. A town is short if it would close with less than its own
buyers asked for this month. This forecasts the next month's local
demand. A destination can give up only the deliveries above that line.
Divide that surplus among its suppliers in proportion to their deliveries.

Each seller offers its movable shipments to short towns in proportion
to its unfilled orders from them. Each buyer accepts at most its
shortfall, sharing that across suppliers. If some offers come back,
repeat with the remaining orders and shipments. Each refusal removes
at least one short town. If a seller is still short itself, it keeps
only what it needs out of the remaining movable shipments.

A seller never ships more than planned or forwards an arrival that
month. No route exceeds its original order. If no market is short the
shipments are unchanged. The price gaps, freight and optional
`trade.routes` memory and orders are calculated as before. The revised
quantities govern the actual stocks, payments, carting, and exports
under `prices.exports_ask`. No new number or persistent state is needed.

### Checks and costs

On landfall 17 the off run reproduced all 22,764 town-months in the
original food trace from 1770 to 1900. Switching on at January 1866
in that same history took Wyrford's months below 0.82 of need from 19
to none over three years. January imports rose from 2,216 to 14,783 and
stock closed at the 24,686 asked. Dalwell, Redgate and Brindelf shipped
the same amounts in total as before that January. No other town fell
below the line in those three years. At Stratstead from January 1851
the same test took 12 months to 8. In February even the cheapest inward
route cost more than the local price.

A first version reserved a month on every trade and then filled stores.
On this reaper trial it took December 1900's trade in money from 55,254
to 19,974. The narrower experiment above left 56,170. In the game's
usual world on the same landfall, neither arm had a hungry older town in
1770–75. Trade for all of 1775 rose from 11,982 to 13,445.

There is a serious risk. With the narrower switch on from the start,
months below 0.82 in towns past their first two years fell from 46 to
10 on that one reaper island, but the worst month fell from 0.320 of
need to 0.015. Keeping enough to repeat this month's requests cannot
guarantee the next month's food, and a short town whose price is still
low may have no route willing to sell to it.

### Following the same islands

Take the eight areas of the landing check, each with six families.
Run each start with the game's rules, then repeat with just
`--set trade.local_first=true`. These are years in which a town
more than two years old fell below 0.82 of need in at least one
month. Count each island at most once in a year. Sum over the
eight islands of a start. The arrow shows the move from ordinary
trade to the experiment.

| Island | Settled 1770–1900 | Landfall 1770–1900 | Settled 1901–2050 | Landfall 1901–2050 |
|---|---:|---:|---:|---:|
| Game | 0 → 0 | 0 → 1 | 1 → 3 | 0 → 0 |
| Thirty-good Matter | 8 → 8 | 14 → 12 | 22 → 24 | 12 → 26 |
| Sickle | 12 → 14 | 14 → 9 | — | — |
| Horse reaper | 11 → 16 | 21 → 10 | — | — |

The [two harvest trials](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/worlds/matter.md) end in 1900.
On landfall 17 with the reaper the count fell from ten to three.
The other four years saved across the eight landfalls came on
3 and 39. Yet settled 11 alone went from two to six. After
1900 on the thirty-good island all fourteen extra landfall
years came on 4 and 39, five and nine respectively.

The same thirty-good landfalls saw the mean grain price fall
from 17.39 hours of work to 9.11 in 2031–50. Each year's
price is reckoned at that year's mean wage and each area
counts equally. A lower island price can go together with
more years when a town runs out. Keep the experiment off.
