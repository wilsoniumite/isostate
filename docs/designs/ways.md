# The ways: roads, streets and highways, from who builds them and why

A design. Built: the goods' half of part 3, the state's trunk roads and bypasses of part 4, part 5 (streets inside towns), and the lorry of part 6. What is left is under part 8.

Stella asked on 19 November 2026: "I think roads will need some work? Like, not every city has ringroads, and they aren't perfect rings. A while ago, we talked about how roads crossing meandering rivers 4 times in a row doesn't make much sense, nobody would build that many bridges. I feel like the roads system will need some work. What governs roads in the countryside, a city, a highway, grids, terrain, year they were built, policy, that sort of thing? How can we make the most honest, natural, emergent road system?" On 23 November, shown the first city of 2050, she found it "a bit too chaotic".

Where this page answers her: the countryside in parts 2 and 4; a city in 5; a highway in 4 and 6; grids in 2 and 5; terrain in 2; the year built in 4 and 5; policy in 4 and 7; ring roads and bridges in 2 and 4.

## 1. What is so today

**Roads worn by traffic.** A square (2 km of the region) has a road level of 0 to 3: none, a track, a made road, a turnpike. Each year `sim::update_roads` lays the year's carting on the cheapest paths (each district's goods to its market, `transport::tree_traffic`; the trade between towns, `transport::pair_traffic`), and a square's level is the number of thresholds its weight passes (`params.road_thresholds`). A level falls by one after six quiet years, but from 1901 a made road or turnpike is kept (`lorry.keep`); only a track fades. From 1901 a road is worn by what went over it by road, not by the trains that pass its squares (`haulage::wear`). The cost graph prices a land square by its road level (`transport::ROAD_MULT`).

**Works with a builder.** A railway and a canal are works: promoters, subscribers, a cost bought month by month and a year opened (`ways.rs`, `railways.rs`, `canals.rs`; [rules/railways.md](../rules/railways.md), [rules/canals.md](../rules/canals.md)). Crossing water is a work: a ford or a ferry costs carting time, and a parish builds a bridge where the fords' charge on last year's traffic pays for it; a bridge stands for good ([rules/crossings.md](../rules/crossings.md)). The parish roads and turnpike trusts with tolls are in the code as a prototype, off (`roads.rs`, `roads.enabled`).

**What the picture draws.** A made road or a turnpike between two neighbouring squares is a ribbon between their meeting places (the viewer's `network.rs`), round the meanders its line cuts; a track only as a town's lane or a farm's. A bridge, a ford or a ferry stands where the simulation has one.

Several walks along paths here stop after 100,000 steps, and courses are kept in 16 bits (`courses.rs`): both break quietly past today's region. [regions.md](regions.md) has them.

## 2. The principle

**Traffic makes ways; every costly thing is a work with a builder, a payer, a cost and a year, built when it pays the body that builds it under the rules of its era, and never moved after; land decides shape.**

1. **Who builds decides what counts.** Each builder counts only the traffic that is its own gain: a parish its own district's carting to its own market, a turnpike trust whatever passes its gates, the county the fords' cost to all, an owner the price his building land fetches, the state everybody's time. That is why England's main roads were bad before the trusts, why the trusts' roads are today's main roads, and why a bypass is the state's. So the traffic the simulation counts must say whose it is (part 3).
2. **What was paid for is never unmade by quiet.** Only a worn track fades. A closed way is closed by a decision, never by the passing years.
3. **Bettered in place before moved.** A new line is built only where bettering the old one costs more, and what makes it cost more is what stands beside it: a high street's frontage at its land value. That is the whole of a bypass, and a ring road is only bypass arcs that happen to join. An inner ring through a town's middle is a statute's work, so it comes only by the hand.
4. **Land decides shape in three ways:** the slope, the water (one bank, one bridge, a ford where a bridge does not pay), and what stands on the ground (land is bought at its value, so a new way goes round the dear middle).

It rules out perfect rings, a grid laid over an old town, a bridge at every crossing, a road that moves, a road that vanishes because a railway opened, a highway with no traffic or payer, and any street drawn where the record does not say ground was built. A grid appears only where one owner or a statute laid ground out at one time, or where the fields were straight.

## 3. What a way carries

**Built: the goods** (`traffic.rs`, [rules/traffic.md](../rules/traffic.md), on). Right after `update_roads` the same trees are walked again and the weight is added up on the links between squares, by the way each step went: cart, boat, rail or sea. A link is a square's way to one of four neighbours (`traffic::SLOTS`), the same slots the viewer's `network::road_segments` and the crossings' table use. It counts by link because a square's weight cannot say which way through it a load went. The record keeps `way_goods` and `way_mode` a year. The viewer shows ribbons as wide as what a link carried and "Trades most with" on a town's card (the viewer's `traffic::trade_lines`, which [screens.md](screens.md) moves into the goods screen).

**Not built.** A district's own carting and the trade between towns kept apart by link, for the builders that read only one of them. People's journeys: each square of town ground sending its working people to its market place along its town's tree of paths, split by how they go once there are trams and cars. A road's width and wear by its traffic.

## 4. Who builds a way, and when

Each builder raises money once, holds its ways, may charge for passing them, and keeps them. It builds where its gain on last year's traffic pays its hurdle on the cost: stone, hands at the town's wage, and the land taken at its value. The eras are history's, a ruler: the rules should come to find them from their causes.

| the way | era | who pays | what it reads to decide it pays | what it leaves for good |
|---|---|---|---|---|
| the worn track | always | nobody | weight passing | a line, which fades after quiet years |
| the parish's made road | 1750 to 1888 | the district's rate, and its men's days | its own district's carting saved | the made road on the track's line |
| the turnpike trust | 1750 to the 1880s | lenders, paid out of tolls | tolls on all that passes, against 5 per cent | the main road, its toll houses |
| the county's bridge (built) | always | the parish rate | fords' and ferries' charge on all traffic | the bridge |
| the town's board that paves | 1800 to 1974 | a rate on house rent | the streets' traffic and the town's rent | paving, kerbs, lamps; a street's width |
| the owner who lays out an estate (built) | 1760 on | the landowner or builder, from 1919 the council too | the town's bid for the square against the plough (`ground.fill`) | the estate's streets, in its era's pattern |
| the tramway | 1880s to 1950s | a company or the town | journeys a day along its main streets | rails in existing streets |
| the state's trunk road (built) | 1909 on | the treasury | everybody's time on the trade between towns, by motor | the old main road widened, surfaced, bridged |
| the bypass (built) | 1920s on | the treasury | through traffic's delay in a town, against widening the high street at its frontage's value | an arc round the town's edge of its year |
| the motorway | 1958 on | the treasury | through traffic between the largest towns | a new line over cheap ground |
| the car park | 1950s on | the town, or the works or shop | cars arriving at a square, against its land value | a surface lot on cheap ground, a deck on dear |

**After 1900 the builder of main roads is the state** (`highways.rs`, [rules/highways.md](../rules/highways.md)). Its roads are the only ones that read through traffic by motor, so a few lines between the large towns become main roads again and the rest stay what they were. Without them nearly every square round a large town ends with a turnpike, and a main road is everywhere and therefore nowhere. Each year from `TRUNK_FROM` it prices bettering the cheapest way between every two large towns, on courses of its own (`courses::price_trunk`) with every ford bridged, and builds what saves `HURDLE` a year on its cost within the year's budget (`WORKS_SHARE` of last year's pay). A trunk road is a mark on the road's squares and a cost a square (`trunk_mult`), not a fourth level. Through a third town the old road is the high street, and a bypass is a sum: the state prices widening the high street against a way round outside every town's ground, and builds the cheaper where the time saved pays. The town later grows past it, and a later bypass lies further out. The works are the towns' stone and men, paid by the treasury out of a rate on pay, never borrowed.

A lesson that cost a day: a charge on every load through a town's ground, tried for the bypass, sent the freight back to the railway. The bypass's sum prices the cure and lays no charge on a town's streets.

## 5. Streets inside towns

**Built** in the viewer alone: `scatter/towns/kept/estates.rs`, where the rule is set out step by step, `kept.rs`'s `ways` and `lay_out`, and `kept/lots.rs`. It reads only the record, so the same record always draws the same town. `ISOSTATE_STREETS=old` draws towns as before the rule, for pictures side by side.

**Where a street comes from.** Every street drawn belongs to one of four sources:

1. **The roads through, older than the town:** the ways between squares. They are the high streets.
2. **The lanes and field boundaries of the closes the town was built over.** On ground built by 1900 the lanes stand for these: three either side of a way and cross streets between, each lane giving way where another way is nearer.
3. **Streets laid out by one owner at one time:** a square filled whole (`ground.fill`) is one owner's estate in the year it was first filled.
4. **Streets cut through later at great cost:** a bypass, an inner road by statute. Nothing cuts yet.

**The rule.** Squares built by 1900 are left alone in every year. Every spot of a later square belongs to its nearest way and is laid in that way's frame, so a street runs on unbroken into the next square beside the same way, and two estates of different years meet in a seam. A filled square is laid in its year's pattern (`estates::Pattern`): by-law terraces to 1918, the garden suburb to 1944, the estate with a loop to 1969, culs-de-sac after; and on ground worth three times its town's of 1900 (`lots::BLOCK_VALUE`) perimeter blocks. From `estates::WALLS` a street's frontage plots join into a street wall; below it houses stand apart, since the garden suburb was built on cheap ground at a town's edge. No street crosses a park close, a works' yard, a churchyard, the railway or the water. Plots front every new street and are built the year the square filled, in that year's forms, then rebuilt only by `lots.rs`'s rule. A square taken after 1900 and not filled keeps its lanes: the town on cheap ground spreading in ribbons.

**Surfaces and heights** (`estates::surface`, `lots.rs`). After 1900 a street is made up by its age and rank (earth, setts, macadam, then tarmac with footways), and the roads through are drawn again inside a town as main streets. A main street's frontage builds as if its ground were dearer (`lots::MAIN_STREET`); elsewhere outside the middle no higher than `lots::MIDDLE_STOREYS` (`forms::choose_within`); and a rebuilt plot takes the rest of its front up with it. So towers go to the main streets and the middle.

**Not built.** Streets along the field boundaries on ground taken after 1900 and not filled, so that a town grown on old enclosures has crooked streets and one on straight late fields nearly square ones. Sparse estates, where plots along an estate's streets stay empty. A works on dear ground that gives its yard to the estate ([works.md](works.md), W8).

**What must stay true.** Nothing on a square built by 1900 changes. A street once laid is never moved. The same record drawn cold at a year and after an earlier year gives the same streets (the test `an_estate_has_streets_of_its_own_and_keeps_them`). An estate's pattern reads its land value in the year it filled, never a later one: land grows dear after it is built on.

## 6. The motor age

**The lorry, built** (`lorry.rs`, [rules/tasks.md](../rules/tasks.md#the-lorry); the machine is `tasks.lorry`). It takes the carters' hauling as the tractor took the ploughman's: where it carts an hour of carting costs less, and the cost graph's land squares are cheaper by that, in full on a made road and a quarter on a track (`lorry::SURFACE`). That makes roads matter again and takes the railway's short hauls.

**Not built.** The car, a household's good bought as incomes rise, which lengthens a town's reach and builds the suburb on cheap ground at low density. Parking: cars arriving at a square times the hours they stay, against its land value. The motorway. Lorries, cars and trams drawn moving in proportion to what the record says they carry.

## 7. The hand

Handles on who builds, each an edit at the year's turn: which builders may build, in the region or one town; a trust's toll; a town's by-law for its next estates; a bypass built or forbidden, with the state's sum shown; a way built between two towns by two clicks, or a link closed; an inner ring, only by hand, at the value of what it cuts through. These belong with the road's "Edit physics".

## 8. What is left

The road's "The look of the later centuries: canals you can see, highways" draws what part 4 builds: a trunk road wider and surfaced, a bypass's arc, and a road's width and wear by the traffic record. After it, in order: people's journeys (part 3); the car, parking and the motorway (part 6); the builders of 1750 to 1900, the prototype's parish and trust switched on with the toll paid by the load; the hand (part 7).

`TRUNK_FROM`, `lorry::KEEP_FROM` and the estates' eras are dates. `lorry.from_motor` (off) already starts kept roads and trunk roads from the motor vehicle's find; the rest go with the road's "No dates left in the rules".

## 9. Open questions, with this page's answers

- **Streets from field boundaries on squares built by 1900?** No. Part 5 changes only ground taken after 1900.
- **Should bridges cost more?** Yes, with the parish and trust: a span beyond 20 m dearer than in proportion, more reason to keep to one bank.
- **Lakes and tideways** are neither priced nor bridged, and the picture crosses them on causeways. A bridge at a tideway's head, or a ferry's charge, should enter the crossings' table. Until then the causeways are a named fault.
- **Inner ring roads by themselves?** No: the region has no planner. The hand can build one.
- **Is a square too coarse for estates?** A square holds about 120 houses at the view's scale, so an estate a square is a large one. Smaller estates would need the record to say which part of a square filled when.
