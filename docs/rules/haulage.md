# Haulage

From 1901 a load pays a station to be put on a train and taken off, and a road is worn only by what goes over it by road.

## How it works

The code is `haulage.rs`, with the searches in `transport.rs`.

1. **The year** (`haulage::year`, from `sim::yearly`) is noted before the year's cost graph is made at its close.
2. **The graph** (`haulage::build_graph`, from `land::update_transport`). Before `handling_from` it is the plain graph, where a railed edge costs 0.07 a cell for everybody. From then on (`haulage::on`) `transport::build_graph_carried` makes the railway a layer of its own, as a canal is: a load is on the ground or on a train, and pays `haulage::station` to board and again to leave. A train runs between neighbouring cells with track at `RAIL_COST`; the ground between them costs what the ground costs. Every cell with track is a station.
3. **The trees** stay trees over cells. Where the cheapest way to a cell ends on a train, its predecessor is the cell where the train was boarded, and the search says so (`transport::Paths::by`, `BY_TRAIN`, kept per town in `State::hl`). `haulage::aboard` reads it.
4. **The walk** (`haulage::wear`, from `sim::update_roads`). `haulage::step` names each step of a tree: by train (`Rails`, along the cheapest way by track), by boat (`canals::Water`) or by the ground. The weight of a stretch by train is laid on every cell it passes, so `traffic`, on which the railway's fares are reckoned, still counts every way. From `wear_from` it also returns what wears each cell: what leaves it toward its market by road and, at a town's own cell, what arrives there by road; the trade between towns the same. Trains, boats and ships wear no road.
5. **The promoters** of lines, canals and berths reckon on the graph with the railway put back on the ground (`Graph::flatten_train`, `ways::Net`).

The station's charge is carting: it is in each load's carting bill and every delivered price, and takes carters' hands ([carting.md](carting.md)). Nobody collects it as a fare.

### The years

`handling_from` and `wear_from` are settings, each `haulage::FROM`, 1901, so that the years to 1900 stand as they were ([years.md](years.md)). Under carriage in hands (`carriage.in_hands`, off in the game) the charge is laid on a train's edges and `handling_from` is not read.

## Its numbers

| name | value | what it does | from |
|---|---|---|---|
| `handling_from` | 1901 | first year at whose close the graph has the station | a date |
| `wear_from` | 1901 | first year a road is worn by road traffic alone | a date |
| station | 0.45 | on to a train, and again off | history's charge between road and water, 13.9d a ton ([modes.md](modes.md)); the canal's wharf by the same rule |
| `RAIL_COST` | 0.07 | a cell by train | by hand ([modes.md](modes.md)) |

A load whose two ends are on the line pays 0.9 for the stations and 0.07 a cell between, so by rail beats a lowland turnpike (0.3 a cell) from about four cells, 8 km; further as the lorry cheapens the road ([tasks.md](tasks.md#the-lorry)).

## What must stay true

- Nothing acts before its year. No test now holds the years to 1900 against a run without the rule.
- `flatten_train` gives the plain graph edge for edge, so the promoters' sums are those of a graph with no station (`tests/haulage.rs`, with the searches on a made-up map).
- The station is the canal's wharf, history's change between road and water. The harbour's 0.6 was tried first: the station was then dearer than the wharf, and the canals took back the short hauls the railway gave up. With one charge for both a canal wins only where it is the cheaper way a cell.
- The trees' walk for wear and the traffic record's walk are one walk: what `haulage::wear` lays on the cells between a train's ends is what `src/traffic.rs` counts.
- In a town's tree a train's stretch is one step between cells that need not be neighbours. Any code that walks a tree must ask `haulage::step` or `canals::Water`, never assume neighbours.
- The station is in the yearly graph only; nothing monthly searches it.
- From 1901 the made roads and turnpikes are kept whatever their traffic (`lorry.keep`, [tasks.md](tasks.md#the-lorry)), so wear stops the trains making new turnpikes and unmakes none.
- `crossings::link_traffic` no longer counts a train's weight over a river among the fords' traffic: a parish bridges for its carts ([crossings.md](crossings.md)).

## What is wrong with it

- The turn of 1901 is a step: the charge comes in whole at a year's close, and the carters and the road's share jump. The station always cost something: **No dates left in the rules**.
- The promoters do not see the station, so a line promoted after 1901 is valued on short hauls it will not carry.
- Rivers have no wharf: a navigable river is a step of the ground layer with nothing to board, so after 1901 a short haul by river beats a station. It needs a layer for the rivers.
- Every cell with track is a goods yard. Real yards were fewer and at towns.
- The station is not cheapened by cranes, the fork lift or the box, while the lorry's cost falls.
- No rule closes a line, however little it carries.
