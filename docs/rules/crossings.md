# Crossings: one bank, one bridge

Crossing water costs carting time; a bridge is built once, by the parish, where the time it saves pays for it, and then everyone uses it.

## How it works

The code is `crossings.rs`. It acts where `crossings.enabled` is on and the land is the new land, whose rivers it reads (`crossings::active`). The old island has no fine rivers, and there it does nothing.

### The table

Made once (`ensure`, `table`, `links_for`), on `State::xs`.

1. **Meeting places** (`meeting_places`, `meeting_place`): where each cell's roads meet. The viewer takes the same spots from the core. A cell a river runs through keeps its place on one bank (`find_banks`): the side holding `BANK_SHARE` of the cell, else the side the cell upstream took. So a valley's places keep to one bank.
2. **Links**: every two neighbouring land cells, joined straight between their meeting places. Where that line meets a river of `MIN_FLOW` or more (`cross_line`), the link crosses water, `WIDTH_PER_ROOT_FLOW` times the root of the flow wide.
3. **Round the meanders**: where the line cuts one river an even number of times, the way keeps to its bank and goes round; an odd number, it crosses once at the middle point. The extra length is the link's `detour`, at 1 a cell. Where two rivers' points interleave, every point is a crossing.

### Fords and ferries

A link with no bridge costs more to pass in the cost graph (`charges`, `charge_graph`): `ford_base` plus `ford` a metre of water, or `ferry` where the water is wider than `ford_width`. Nothing is added where both cells have a railway or both are navigable.

### Bridges

Each year after the roads have measured traffic (`yearly`, called from `sim.rs` after `update_roads`), the weight carted over each link is counted (`link_traffic`). A link with no bridge is priced at `bridge_stone` a metre of water, at the town's price of stone times 1 plus `wages`. Where the charge on last year's traffic times `longrun::freight` would pay `hurdle` a year on that, it goes on its parish's list, best first, as far as `rate` of the landlords' cash goes (a quarter of `rate` of the households' where the landlords are in debt). The parish is the town whose district holds the link's first cell, and it works one bridge works at a time.

The works is a road works (`ways::ROAD`, serving `BRIDGE`), its stone ordered over `months`. `month` calls on the parish when the works is short, and opens the bridges when the stone is bought. A bridge stands for good. Where it replaces a ferry, it is news. The menders are hands taken from the town (`take_menders`, `count_menders`).

In the first recorded year, a made road or turnpike over water whose traffic passes the parish test inherits its bridge.

The treasury's trunk roads bridge their own fords at the same `bridge_stone` ([highways.md](highways.md)).

### Lakes and tideways

Where the straight way crosses standing water (a 125 m square whose nearest node is under the sea or a lake), `still_water` searches the squares of the courses' box (`courses::PAD`): the shortest way round, and the way crossing least water. The link goes round where the way round's extra length is no more than `ferry` plus the ferry way's own extra length. Else it is ferried, never forded (`Crossing::river` = `STILL`). A bridge over any water is built only where the link's span is within `longest_span` of its year (`spannable`).

## Its numbers

| name | value | what it does | source |
|---|---|---|---|
| `ford` | 0.03 a metre | ford charge (a lowland cell is 1) | picked by hand |
| `ford_base` | 0 | fixed charge a ford | picked by hand |
| `ford_width` | 25 m | widest forded | picked by hand |
| `ferry` | 1.5 | ferry charge | picked by hand |
| `bridge_stone` | 8 stone a metre | a bridge's price | picked by hand |
| `wages` | 2 | wages a shilling of stone | picked by hand |
| `months` | 12 | months to build | picked by hand |
| `rate` | 0.02 | landlords' cash a year | picked by hand |
| `hurdle` | 0.05 | yearly saving over cost | picked by hand |
| `WIDTH_PER_ROOT_FLOW` | 4.4 | river width from flow | textbook hydraulic geometry |
| `MIN_FLOW` | 1 m3/s | smallest river crossed | the viewer's smallest |
| `BANK_SHARE` | 0.6 | share that fixes a bank | picked by hand |
| `MENDER_MAX_SHARE`, `MENDER_ADJUST` | 0.1, 0.25 | menders' cap and pace | picked by hand |
| `longest_span` | 373 m to 1792, 1,062 m to 1877, any after | longest bridge | Westminster Bridge (1750, 1,223 ft); West Boston Bridge (1793, 3,483 ft); first Tay Bridge (1878) |

## What must stay true

- The viewer reads the core's meeting places, so a road's line and its crossings agree to the bit.
- Money balances: the rate goes into the works' cash, the works pays the market and the town (`tests/crossings.rs`).
- On the old island nothing is kept (`tests/crossings.rs`).
- A way that crosses a river three times crosses it once where a ford costs (unit test).
- The banks and going round do most of the work; price alone moves little. Both are on whenever the rule is.
- A fixed charge a ford moved nothing, so `ford_base` is 0.
- Giving every road of 1750 its bridge baked the warm-up's zigzags into stone; only those that pass the parish test inherit one.

## What is wrong with it

- The table reads straight lines between meeting places; a course ([courses.md](courses.md)) runs between places of its own and may cross elsewhere. The houses, lanes, carts' check and level crossings also read the straight line.
- Small streams are still forded twice where going round is far.
- A bridge is cheap: the parish bridges nearly every busy ford.
- A bridge between two districts is paid by one.
- A ferry is drawn, never run. The viewer draws standing water by its own `network::water_span`, not `longest_span`.
- `longest_span` is a date; toll and subscription bridges are not modelled.

In [ROADMAP.md](../ROADMAP.md), "No dates left in the rules" takes the spans by year; the rest has no piece yet.
