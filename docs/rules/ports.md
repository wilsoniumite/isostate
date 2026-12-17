# Ports

A town's harbour trust builds a quay, later a dock or a terminal, where the carting it saves pays for it; every other shore is a landing.

## How it works

The code is `ports.rs`; the berths are `data/ports.toml`, each row with its source.

1. **Every shore cell has a berth**: landing, quay, dock or terminal (`PortState::berth`). The mouth of a navigable tideway is a quay by nature (`ensure`): ships lie afloat in its shelter.
2. **What a berth charges** (`ports::charges`, from `land::update_transport` right after the graph is built). Each edge between a land cell and the water costs its berth's charge in the year, both ways: `charge_pence` (handling with dues, plus the ship's time at the berth) times `transport::penny_a_ton`. Between rows the figures are read straight across (`row`). Only the ends are charged; the sea's step stays the coasting rate ([modes.md](modes.md)).
3. **The year's traffic** (`ports::yearly`, from `sim::yearly`). `shore_traffic` counts the weight at each shore edge on the walk `sim::update_roads` makes.
4. **The screen.** Each shore cell that moved anything, in a town with no harbour works under way, is scored for each better berth buildable that year: its own weight times the charge saved, over the berth's cost (hand-months at the town's wage, `cost_of`).
5. **The full sum.** The best `priced` cells of each town are reckoned as a line is (`saving`, with `ways::improve`): on the year's graph with the railway put back on the ground (`flatten_train`), the carting saved between every cell and its market and on the trade between every pair of towns, times `freight`. A berth passes where the saving is at least `crossings.hurdle` of its cost a year.
6. **The first recorded year**: each priced cell's best berth that passes stands, inherited and paid for by nobody. On the landing start the colony's harbour keeps a quay.
7. **Later years**: the trust puts the best berth by saving over cost in hand, if its cost is within twenty years of the rate (`budget / hurdle`, the budget `crossings.rate` of the landlords' cash, or a quarter of that of the households' where landlords have none). It is a road works (`ways::ROAD`, serving `QUAY`) that buys stone at `wages` on the shilling.
8. **Each month** (`ports::month`): a works short of cash calls a tenth of the landlords' cash (a fortieth of the households'); once its stone is bought the berth stands, its year is kept and the news says "Granness builds a quay" (kind `port`).
9. **Seen**: `ports_out` for the header and each live year; `town_berth` for the town's card ("quay, 1834"). The viewer draws each berth at its waterline (`isostate-viewer/src/scatter/towns.rs`, `isostate-gen`'s `town::quay`).

## Its numbers

| name | value | what it does | from |
|---|---|---|---|
| `priced` | 3 | shore cells of a town reckoned in full a year | by hand |
| `wages` | 2 | wages on each shilling of stone | the bridges' figure, by hand |
| `crossings.hurdle` | 0.05 | saving a year over cost a berth must show; twenty years of borrowing | by hand ([crossings.md](crossings.md)) |
| `crossings.rate` | 0.02 | a year's rate, of the landlords' cash | by hand |
| calls | 0.1, 0.025 | a month's call on landlords', households' cash | by hand |

The berths, in the cost graph's units a ton at each end (a penny of 1830 a ton is 0.0322, a step of turnpike 0.3):

| berth | from | hand-months | months | 1800 | 1850 | 1900 | 1950 | 2000 |
|---|---|---|---|---|---|---|---|---|
| landing | | | | 1.036 | 1.036 | 1.036 | 1.036 | 1.036 |
| quay | always | 6,060 | 36 | 0.885 | 0.885 | 0.583 | 0.373 | 0.373 |
| dock | 1778 | 39,140 | 36 | 0.830 | 0.676 | 0.348 | 0.27 | 0.254 |
| terminal | 1966 | 38,460 | 24 | | | | | 0.053 |

The landing's 24.1d is the Tyne's keels of 1829 and a harbour's 22.9d is Alvarez-Palau, Bogart, Satchell and Shaw-Taylor, "Transport and urban growth in the First Industrial Revolution" (2024), table 1, both read directly. Hull's first dock (1775 to 1778, £64,588) and Levinson's figures for the box were read through summaries. A quay's cost, the wage, a ship's day, the days in port and the shares of hand-hours as cranes came are from memory, and each row says so.

### The voyage table

The sea's part of a voyage between two quays is 4 to 10 per cent of its cost to 60 km before 1900, 15 to 21 after, and 22 to 40 per cent to 150 km. That is why only the ends are charged, each by its own berth, and the searches keep one sea layer. Before 1850 a quay saves 0.15 a ton at each end against a landing, about a kilometre of turnpike, so it pays only where its own cell is busy.

## What must stay true

- Only shore edges move, each to its berth's charge (`tests/ports.rs`).
- A berth is never built or inherited where its saving does not pay.
- Money balances to the penny while the trusts build: every flow is between purses `econ::money_total` counts.
- Every row of `data/ports.toml` names where it comes from, as read, summary or memory.
- Each better berth charges less than the one before whenever it can be built.
- The trusts reckon on the railway put back on the ground. They do not see the station ([haulage.md](haulage.md)).
- The bridges' rate alone could never pay for a quay: a busy town's year of it was a tenth of one. The trust borrows on its dues, as Hull's dock company did, up to the years the hurdle gives a work to pay for itself.

## What is wrong with it

- Most of the table is from memory or summaries. The shape is safe, the levels are not, and the hurdle sees the levels. The file's head names the sources not yet opened.
- Twenty years of the rate is picked by hand.
- The landing's ship stays the same to 2050 and the sea's ton-mile does not fall with steam; both favour the landing. A dock's time is reckoned at its own large ship even for a voyage from a landing.
- A town builds one berth at a time and its trust's money is the parishes' rate: **W3 and W4** (savings and one rate of interest).
