# What each way of carrying costs, read from history

The cost of a step by river, by canal and at sea, and of getting a load on and off the water, set beside the road wagon as they stood in 1830.

## How it works

1. `carting::carry` gives `transport::Carry::sourced()` (transport.rs) for every cost graph. It takes the wagon on a lowland turnpike (`TERRAIN_COST` 1 × `ROAD_MULT` 0.3 a 2 km step) as 7.5d a ton-mile, sets each way on water beside it by history's ratio, and each charge a ton at what a penny buys of the wagon's step (`transport::penny_a_ton`).
2. `transport::build_graph_carried` lays them: a step of navigable river (`river`), at sea or on a lake (`sea`), a town's harbour edge (`port`), any other edge between land and water (`beach`, a landing), and the bar between a lake and the sea (`bar`). A navigable river runs on through its lake at the river's rate; the mouth of a navigable tideway is a harbour.
3. `canals::float` and `canals::way` lay a link of canal (`canal`) and the wharf to board its boat (`wharf`); `haulage::station` charges the same wharf to board a train.
4. A berth's charge from data/ports.toml then replaces `port` and `beach` on its edge (`ports::charges`, [ports.md](ports.md)); the sea's step stays the coasting trade's.
5. **A journey keeps its time.** History's rates are money a ton, not speed. `far::journey_paths` weighs each journey step by river, sea or canal by the old cost over the new (`carting::port_carry`: the old `transport::CARRY` with `canals.cost` and `canals.wharf`).

## The table

| way or charge | the game | history, 1830 | source |
|---|---|---|---|
| turnpike, the wagon, a step | 0.3 | 7.5d a ton-mile | A, after Gerhold |
| river or canal, a step | 0.08 | 2d, tolls paid | A |
| coastal ship, a step | 0.0067 | 0.168d | A, after Bentley |
| railway, a step | 0.07 (`RAIL_COST`, not from here) | 0.24 of the wagon c.1845, 0.16 c.1865 | B, after Hawke |
| harbour, on or off a ship | 0.74 | 22.9d a ton at each port | A |
| wharf or station | 0.45 | 13.9d a ton | A |
| landing, by boat to a ship lying off | 0.78 | 24.1d a ton | Lords' minutes |
| bar, lake to sea | 1.55 | two landings | |

A's rates are what a shipper paid, tolls in, without taxes, insurance or time lost to the weather. The roads' own ladder (track, made road, open ground) is left as it was.

**Sources read directly.** A: Alvarez-Palau, Bogart, Satchell and Shaw-Taylor, "Transport and urban growth in the First Industrial Revolution", working paper, 9 September 2024, Table 1 and Online Appendix C, Table C1. B: Bogart, "The Transport Revolution in Industrializing Britain: A Survey", Cambridge Economic History of Modern Britain (web version, July 2013), Tables 2 and 3. The House of Lords' committee on the state of the coal trade, minutes of evidence, March 1830 (Journal of the House of Lords, vol. 62, pp. 1466-1492). J. H. Farrant, "The seaborne trade of Sussex, 1720-1845", Sussex Archaeological Collections 114 (1976), pp. 97-120. Other authors' figures are as A and B give them.

## Landings

A ship may load at any shore. The landing is the Tyne's keels from staith to colliers at anchor, custom house's charges in: one cargo of July 1829, £6 0s 8d for 47 London chaldrons at 25 cwt 2 qrs 4 lb (the witnesses' average of 83 cargoes), so 24.1d a ton. The minutes' other figures and A's harbour all lie within a factor of two, so the graph keeps one landing charge, a twentieth above a harbour's; A charges one port fee at 479 places, creeks and harbours alike. What a harbour gave was bigger ships, shelter and saved tides, which ports' berths add. Farrant shows the beach trade was real (Hastings landed a third of Rye's coal).

## Its numbers

| name | value | where it comes from |
|---|---|---|
| `ROAD_PENCE`, `WATER_PENCE`, `COAST_PENCE` | 7.5, 2.0, 0.168 | A |
| `PORT_PENCE`, `CHANGE_PENCE` | 22.9, 13.9 | A |
| `LANDING_PENCE` | 24.1 | Lords' minutes 1830 |
| `STEP_MILES` | 2 / 1.609344 | a step is 2 km |
| `RIVER_COST`, `SEA_COST`, `canals.cost` | 0.3, 0.22, 0.13 | by hand; read only as a journey's time and by `Graph::new` |
| `PORT_COST`, `BEACH_COST`, `canals.wharf` | 0.6, 4.0, 0.4 | by hand; read by nothing in the game |

## What must stay true

- `tests/modes.rs`: the ratios to the wagon are 1830's; sea < rail < canal < road; `carting::carry` is `Carry::sourced`; the landing is 24.1d, just above a harbour; the bar is two landings; the graph built with the old `CARRY` is the old graph edge for edge; a journey on water takes at least its path, one by ground exactly its path.
- **Freight is money, a journey is time.** Read the sea's freight as time and a 100 km voyage takes a third of one 2 km step on foot. Keep `port_carry` in the journeys until their times have names of their own.
- **The river is on the ground's graph**, not a layer: boarding a river boat pays no wharf. `traffic::step_mode` and the journeys find a river step by `Graph::river`, so the graph must carry the rate it was built with.
- **Cheap sea moves the whole island.** The sea's rate does nearly all of it: the coast's grain reaches harbours, living rises, settlers come faster at landfall, and fewer markets are founded where water is cheap. Canals along a shore went only once a ship could load at any landing.

## What is wrong with it

- **One year's prices for three centuries.** The railway's fall, the steam collier and the screw steamer are causes not built; no source after 1865 has been read.
- **A river boat pays no wharf**, and a canal's locks pay nothing (A's 1d a ton a lock). A river as a layer of its own mends the first.
- **Dead numbers**: the last two rows above. They go once a journey's time on water has a name of its own.
- **The coasting trade's share** of the ton-km after 1830 has no source to hold it against.

Nothing on [ROADMAP.md](../ROADMAP.md) replaces these numbers; "Water" and "canals you can see" (part 3) build on them.
