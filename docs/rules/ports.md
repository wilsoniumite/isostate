# Ports as built: a quay, later a dock, where a town's trade pays for it

`ports.enabled`, off in the game's rules and on in the experimental rules
since 15 December 2026. The code is `crates/isostate-core/src/ports.rs`; the
numbers are `data/ports.toml`, each row with its source.

## Why

Stella, 11 December 2026, playing 0.4.1 under the experimental rules: "there
should be a little cost, plus a port that one could build to lower that
cost, so that ports get built and most trade flows through them." Until this
rule every active town's own cell on a coast or a lake's shore was a harbour
nobody built, at 22.9d a ton (0.74 in the cost graph's units), and every
other shore a landing at 24.1d (0.78): a harbour saved a load 1.2d a ton, and
no ship ever grew ([modes.md](modes.md), "Landings"). The answer she agreed
to (docs/BACKLOG.md, its foot): the port as a built work, as the long bridge
is since 1878; a town pays for a quay, later a dock, where the traffic pays
for it; a landing without one takes only small craft; every number read
from sources before a run, and nothing tuned so that ports win.

## What it does

- **Every shore cell has a berth**: a landing, a quay, a dock or a terminal.
  The edge between a cell and the water, either way, costs its berth's
  charge in the year (`ports::charges`, laid on the year's graph right after
  it is built). A shore with no work is a landing, a town's cell included:
  under the switch the harbour nobody built goes.
- **What a berth charges** is two parts, in pence of 1830 a ton: the handling
  with its dues, and the ship's time at the berth (waiting for tide and
  weather, and lying while it is worked) times what a day of the ship costs a
  ton of its burden. A later year's handling is 1830's times the share of
  1830's hand-hours a ton the year's gear still takes, since the graph's unit
  is a carter's work, which the lorry later cheapens by the labour it saves.
  Between two rows of the table the figures are read straight between them.
- **The tideway's mouth** (a navigable river's cells at the tide) is a quay by
  nature: ships lie afloat in its shelter, as the graph has always had it.
  It may build a dock. **A lake's shore** is charged as the sea's: its craft
  were small, which the landing's small ship fits. A navigable river running
  into its lake stays a river's step, and the bar between a lake and the sea
  stays two landings.
- **Who builds, and when.** Each year, after the year's traffic is measured,
  each shore cell that loaded or landed anything is screened by its own
  weight times what each better berth would save there, over that berth's
  cost; the best three cells of each town (`priced`) are reckoned in full as
  a line is (`ways::Net::sums`): on a copy of the graph with the berth laid,
  the carting saved between every cell and its market, and on the trade
  between every pair of towns, so that a quay that would draw its
  neighbours' landings is credited with that trade. Where the saving pays the
  parishes' `crossings.hurdle` (0.05) a year on the berth's cost, the town's
  harbour trust puts the best in hand. Its cost is the berth's hand-months at
  the town's wage, a road works (`ways::ROAD`, serving `QUAY`) whose stone is
  bought at the town's market, with two shillings of wages to the town's men
  on every shilling of stone (`wages`, the bridges' figure). When its stone is
  all bought the berth stands, the year is kept, and the news says "Granness
  builds a quay". A town builds one berth at a time.
- **The trust borrows on the rate.** The bridges' rate, two per cent of the
  landlords' cash a year, could never pay for a quay: on planet 7 the busiest
  town's year of it was 3,237 against a quay's 30,778. A harbour trust
  borrowed on its dues (Hull's dock company raised its money by shares and
  loans), so here a trust may owe up to twenty years of the rate, the years
  the parishes' test gives a work to pay for itself (one over `hurdle`). The
  money is drawn from the landlords' cash as the work buys its stone, by the
  bridges' monthly calls, and every flow is between purses
  `econ::money_total` counts.
- **1750 and landfall.** In the first recorded year each priced cell's best
  berth that passes the same test stands, built by earlier centuries and paid
  for by nobody, as the roads of 1750 come with their bridges. At landfall
  the harbour the colony landed at keeps its quay.
- **Seen.** The record's header and each live year carry `ports`, every berth
  that stands with the year it was built; the town's card says its berth
  ("quay, 1834", "quay, inherited", "landing", and "dock building" while one
  is); the viewer draws a stone pier with sheer legs at a quay, a longer one
  with a wall and two iron cranes at a dock, and a deck with a gantry at a
  terminal, at the waterline of its square on the side the water lies
  (`isostate-gen`'s `town::quay`). The Traffic view's lanes start where the
  core's ships load, which is now where the berths are.

Off, nothing is read: the graph, the state, the facts, the record and the
saves are as they were, and the game's golden hashes do not move.

## The berths (data/ports.toml)

In the cost graph's units a ton at each end (a penny of 1830 a ton is
0.0322; a step of turnpike 0.3):

| berth | built from | costs, hand-months | 1800 | 1850 | 1900 | 1950 | 2000 |
|---|---|---|---|---|---|---|---|
| landing | | | 1.036 | 1.036 | 1.036 | 1.036 | 1.036 |
| quay | always | 6,060 | 0.885 | 0.885 | 0.583 | 0.373 | 0.373 |
| dock | 1778 | 39,140 | 0.830 | 0.676 | 0.348 | 0.27 | 0.254 |
| terminal | 1966 | 38,460 | | | | | 0.053 |

The sources, each marked in the file as read directly, read through a
summary, or from memory:

- **Read directly** (for [modes.md](modes.md)): A's port fee of 22.9d a ton in
  1830 (Alvarez-Palau, Bogart, Satchell and Shaw-Taylor 2024); the Tyne's
  keels at 24.1d a ton, 1829 (House of Lords committee on the coal trade,
  1830); Farrant 1976 on Sussex's beach trade and its ships of 66 tons
  against 100 at the improved harbours in 1841.
- **Through a summary** (searches on 15 December 2026): Hull's first dock,
  1775 to 1778, £64,588 (the Hull History Centre); the Ideal-X loaded at 15.8
  cents a ton against $5.83 for break-bulk in 1956 (several pages on Levinson,
  *The Box*); John Bowes, the first screw collier of 1852, 630 to 650 tons
  unloaded at London in 18 hours, about ten times a brig's cost (Grace's
  Guide and Tyne Built Ships); the average ship registered in 1800, 113 tons.
- **From memory**, said so on each row: a quay's £10,000 (piers of the later
  18th century); the labourer's day wage of 1s 6d in the 1770s; a ship's day
  of 2.7d a ton of burden at 66 tons in 1830, falling with size to the power
  -0.4 and doubled for steam; the days in port; the shares of hand-hours as
  cranes came; a terminal's cost and its handling of about $150 a box.
- **Named and not opened**: Armstrong and Bagwell on coastal shipping;
  Ville, *English Shipowning*; Skempton's register of civil engineers;
  Jackson, *The History and Archaeology of Ports*; Harley 1988 on freight
  rates. Reading these is the first mend this page wants.

## The voyage table

A ton's cost by sea, both ends and the sea between, in the graph's units,
written before any run (the turnpike of 1830 beside it):

| year | km | landing to landing | landing to quay | quay to quay | dock to dock | terminal to terminal | turnpike |
|---|---|---|---|---|---|---|---|
| 1800 | 20 / 60 / 150 | 2.14 / 2.27 / 2.58 | 1.99 / 2.12 / 2.43 | 1.84 / 1.97 / 2.27 | 1.73 / 1.86 / 2.16 | | 3.0 / 9.0 / 22.5 |
| 1850 | 20 / 60 / 150 | 2.14 / 2.27 / 2.58 | 1.99 / 2.12 / 2.43 | 1.84 / 1.97 / 2.27 | 1.42 / 1.55 / 1.86 | | |
| 1900 | 20 / 60 / 150 | 2.14 / 2.27 / 2.58 | 1.69 / 1.82 / 2.12 | 1.23 / 1.37 / 1.67 | 0.76 / 0.90 / 1.20 | | |
| 1950 | 20 / 60 / 150 | 2.14 / 2.27 / 2.58 | 1.48 / 1.61 / 1.91 | 0.81 / 0.95 / 1.25 | 0.60 / 0.74 / 1.04 | | |
| 2000 | 20 / 60 / 150 | 2.14 / 2.27 / 2.58 | 1.48 / 1.61 / 1.91 | 0.81 / 0.95 / 1.25 | 0.58 / 0.71 / 1.01 | 0.17 / 0.31 / 0.61 | |

What it said before any run: before 1850 a quay saves a load 0.15 a ton at
each end against a landing, half a step of turnpike (about a kilometre), so
a quay can draw a landing's trade only from next door, and pays only where
its own square is busy. By 1900 a dock saves 0.69 against a landing (4.6 km
of turnpike), and in 2000 a terminal 0.98 (6.5 km of turnpike, more by
lorry). Gathering by these causes is modest, and late.

**How a voyage's ship is priced.** The sea's part of a voyage between two
quays is 4 to 10 per cent to 60 km before 1900, and 15 to 21 per cent after;
to 150 km, 22 to 40 per cent. So only the ends are charged, each by its own
berth, and the sea stays one layer at the coasting trade's rate of 1830: the
searches are as they were. A ship's size enters through each berth's time
in port a ton. Two things this leaves out, both small on this region: a ship
takes the smaller of its two ends, so a dock's time is reckoned at its own
large ship even for a voyage from a landing (at most 0.21 a ton too little);
and the sea's ton-mile does not fall as ships grow, for want of a source
read.

## Measured

On 15 December 2026, the gate's eight areas from both starts to 2050 under
the experimental rules, without the switch and with it, 32 runs:

```bash
ISOSTATE_GLOBE_CACHE=<a folder of your own> isostate-core sweep --seeds gate --families 6 --experimental \
    --start settled,landfall --set ports.enabled=false,true --end-year 2050 --out <dir>
```

Every run finished and passed its monthly money check. The means of the
eight areas (least and greatest in brackets):

| | settled | landfall |
|---|---|---|
| quays built, to 2050 | 6.1 (2 to 14) | 20.4 (7 to 52) |
| quays inherited in the first year (beside the tideways' mouths, which nature made) | 0.4 | 0.5 |
| docks built | 0 | 0.5 (0 to 1) |
| terminals built | 0.4 (0 to 2) | 2.5 (0 to 4) |
| berths standing, 1800 / 1850 / 1900 / 1950 / 2050 (quays, with the natural ones) | 3.6 / 3.6 / 5.9 / 8.4 / 9.4 | 3.4 / 3.5 / 6.3 / 13.3 / 24.1 |
| shore cells loading or landing anything, 1750 / 1800 / 1850 / 1900 / 1950 / 2000 / 2050 | 263 / 255 / 209 / 187 / 203 / 197 / 197 | 276 / 269 / 215 / 181 / 224 / 220 / 220 |
| share of the sea's weight through the three busiest berths, 1750 / 1800 / 1850 / 1900 / 2000 / 2050 | 0.53 / 0.56 / 0.63 / 0.71 / 0.71 / 0.72 | 0.66 / 0.58 / 0.62 / 0.75 / 0.63 / 0.65 |
| the same through the busiest tenth | 0.86 / 0.87 / 0.86 / 0.95 / 0.92 / 0.94 | 0.91 / 0.87 / 0.88 / 0.95 / 0.88 / 0.89 |
| share through built berths, 1800 / 1850 / 1900 / 2000 / 2050 | 0.50 / 0.43 / 0.81 / 0.81 / 0.80 | 0.45 / 0.43 / 0.82 / 0.84 / 0.88 |
| the sea's share of freight (ton-km) in 1900, without / with | 0.222 / 0.220 | 0.275 / 0.282 |
| people in 1900, without / with | 454,000 / 449,000 | 720,000 / 709,000 |
| people in 2050, without / with | 492,000 / 491,000 | 1,623,000 / 1,596,000 |
| real wage against 1750, 1900, without / with | 3.97 / 4.09 | 1.24 / 1.25 |
| real wage against 1750, 2050, without / with | 7.87 / 8.39 | 1.11 / 1.29 |
| towns in 1900, without / with | 12.0 / 10.9 | 10.9 / 10.9 |
| processor time a run, s, without / with | 178 / 164 | 133 / 135 |

The 1750 column is the first recorded year, before any berth but those of
nature: every shore a landing. The processor time is each run's own thread,
24 runs at a time on a machine shared with other helpers' builds, so a
tenth either way is within its noise.

**History's rulers**, read before the run and never aimed at: Sussex's beach
trade moved into its harbours by 1830 (Farrant: "The Shoreham improvements
ensured the transfer of the bulk of Brighton's beach trade to the harbour
by 1830"), and in 1841 its beach ports' ships were of 66 tons against 100 at
the improved harbours. Here the built berths carry half the sea's weight by
1800 and 1850 and four fifths by 1900, so the move into harbours comes some
fifty years after Sussex's. The ships' sizes are the table's own (80 tons at
a landing, 150 at a quay to 1850), not an outcome.

**Do ports gather trade by these causes on this region?** Some, and late.
The shore cells used fall by about three tenths from 1750 to 1900, and the
built berths' share of the sea's weight rises from a half to four fifths,
almost all of it between 1850 and 1900, as cranes cut a quay's handling.
But the trade was already gathered by where the towns are: the three
busiest shore cells carried 0.53 to 0.66 of it in 1750, with no berth built,
and carry 0.71 to 0.75 in 1900. Docks are hardly ever built: on these
islands no town's sea trade is large enough for 39,140 hand-months, a dock
saves little over a quay before 1900, and from 1966 the terminal, which
costs about as much and saves far more, is built in its place. What the
sources say a port did, take larger ships whose ton-mile was cheaper, has
the most weight on voyages abroad, which come with step 5's door abroad.

## What worries me

- Most of the table is from memory or read through summaries. The shape
  (landings dear and unchanging, built berths cheaper as gear and ships
  grow) is safe; the levels are not, and the hurdle sees the levels.
- The trust's twenty years of the rate is a rule of mine, not a source's.
- Each town reckons three cells a year in full, and the saving of a pair of
  towns' trade is worked out for every pair: on an island of fifty towns
  that is a few thousand partial searches a year.
- The landing's ship of 66 tons stays the same to 2050, as small craft do;
  the sea's ton-mile does not fall with steam. Both favour the landing.
