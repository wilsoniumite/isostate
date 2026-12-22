# What 1.0 needs drawn

Written 22 December 2026, read from `main` of that day (fce0873ad). A list, ranked, with nothing built by it.

**In short.** The game's houses follow the year to 2050. Almost nothing else does: the works, the pits, the farms, the trains, the carts, the boats and the bridges of 1850 stand unchanged in 2050. So the first need is the same things in their later forms, before any new kind of thing. The second is to stop drawing what is false: an oil field is drawn today as an iron mine.

Two rules from [ART.md](../ART.md) decide what is on the list. Everything drawn is made by a generator (a function that builds a shape from a few numbers), not a model file. And only what the simulation knows is drawn; the rest is in the last section.

Stella asked for this on 22 December 2026; her words are in the [backlog](../BACKLOG.md), under Notes.

## What is drawn today

### By the generators (`crates/isostate-gen/src`)

| What | Years it covers | What picks its form |
|---|---|---|
| Cottage, townhouse, terrace, villa, farmhouse (`houses/`) | styles to about 1900 | the plot, the year built, storeys from density, hills or lowland |
| 29 later building forms (`forms/`): semis, bungalows, estates, flats, court blocks, slabs, towers, offices, sheds, a car park | 1895 to 2050 (the bank from 1840) | the year, storeys from the land's value, the lot, and what the town knows (`forms::choose`) |
| Works, 20 kinds (`works/`) | each at its method's own time. The latest kinds are the power station, electrical works and chemical plant | the method; size from capacity; the year founded; working, cold or derelict |
| Every other works (`works/plain.rs`) | brick, slate and a chimney in all years | the method's inputs, heat, hands and plant |
| A works on its plot (`works/site.rs`) | grows in stages | capacity by year, railway or water beside it |
| Pit (`works/pit.rs`): coal, ironstone, stone, clay | one look in all years | the kind. Its size is by lot, not by its output |
| Farmstead (`farm.rs`) | one look in all years | corn or grass, hills or lowland |
| Church, market cross, market hall, lighthouse, station (`town/`) | one look each in all years | the church has a big form and a spire |
| University campus (`town/campus.rs`) | from its founding | year founded, students |
| Quay, dock, terminal (`town/quay.rs`) | three forms | the port's level |
| Road bridge, ford, ferry, bridge over water (`bridge.rs`) | one look in all years, no iron and no concrete | main road or lane, width of the water |
| Winding house, banking engine's shed, buffer stop (`rail.rs`) | one look each | how steep the line is |
| Trees, wild plants, wild animals, fences | all years | the climate and the ground. The richest part of the catalogue |

### By the viewer itself (`crates/isostate-viewer/src`)

| What | Years it covers | What picks its form |
|---|---|---|
| Cart (`carts.rs`) | one covered cart, 1750 to 2050 | none; it runs on main roads |
| Train (`stock.rs`, `trains.rs`) | one American engine of 1868, with coal wagons, vans and carriages | its make-up is by lot, not by its load |
| Boat (`boats.rs`) | one small sailing boat, 1750 to 2050 | harbour towns; a fishing landing has one for each four hands, up to four |
| Railway (`rails.rs`): bed, banks, viaducts, girder bridges, tunnel mouths, sidings | one look in all years | the line's height over the ground, hills or lowland |
| Roads, canals, locks, aqueducts (`network.rs`) | dust, gravel, then flat tarmac colour | the road's level, trunk road, bypass |
| Fields and hedges, woods, streets, parks | by year | the land's use, owners, enclosure |

A works with fewer than 20 hands draws no building, which is right: they are shops and are counted in the town.

## What the simulation knows and the picture does not show

A year here is history's year for the idea. In play it may come later.

| From | It knows | What the picture shows |
|---|---|---|
| 1750 | Workings with hands, output, heap and year opened (`mines::Working`) | a pit of chance size |
| 1750 | Workings that closed, kept in the record for their spoil heaps | nothing |
| 1750 | Gold and tin placers (metal washed from river gravel), salt pans | an iron mine with a headframe |
| 1750 | Potbanks, glasshouses, lime kilns, paper mills, brewhouses | a plain brick works |
| 1750 | Flax, hemp, cotton and hay ground, each its own land | fields much alike |
| 1760s to 1770s | Pit hoists by generation (`hoist`), docks (1778) | the pit unchanged; docks drawn |
| 1800s | Steam sawmill, machine paper, gasworks (1813), cement (1825) | a plain brick works |
| 1830s to 1840s | Homes of care (1836), department stores (`emporium`, 1846) | a home of care as an office; a store as a plain works |
| 1860s | Crude oil and natural gas fields; refining | an iron mine; a plain works |
| 1870s | Aluminium, tank glass, electrical works, power station | aluminium and glass plain; the other two drawn |
| 1880s | Lorry (1886), tractor (1889), coal cutter (1887) by town (`use_rungs`) | carts; no machines on farms |
| 1890s | Electric drive in works, steel frame | works still with chimneys and boiler houses |
| 1900s to 1930s | Nitrogen works; cars made and bought; moving assembly line (1913); trunk roads | brick works; no car on any road |
| 1940s to 1950s | Plastics, synthetic rubber, combine harvesters, containers (1956), automatic machines | brick works; farms of 1750 |
| 1960s to 1970s | Container terminals (1966), chips, robots | the terminal is drawn; its ship is a sailing boat |
| 1980s to 2050 | Processors, computers, solar panels, batteries, heat pumps, electric cars (2010), lights-out factories (2002) | brick works with chimneys |

## What the pictures look like

I opened about twenty pictures: planets 1, 7 and 12, from 1750 to 2050, thin and dense settlement, near and far, with Stella's notes of 21 December beside them. Some came from builds a day or two old.

- **1750 and 1850 are good.** Fields, farmsteads, hedges, rows and church read at once. A colliery with 49 hands is a dark speck smaller than a farm, though.
- **1900 is good close to,** as the houses are. The works are what repeats: yard after yard of red brick sheds on brown ground. A paper mill, a glassworks and a gasworks cannot be told apart.
- **1950 is out of its time.** The countryside is 1850's to the last barn: same farmsteads, carts and steam train. Only the houses in the towns have moved.
- **2050 is the weakest.** On planet 7 with 3 million people, glass towers stand at the harbour, and round them hundreds of works in brown brick yards, sand-coloured roads and black track. There is not one car, lorry or modern shed that the eye finds. On a thin planet, 2050 can be taken for 1850.
- **From far off,** towns are pink and grey speckle at every date. Nothing tall or pale marks industry: no gasholder, kiln, tank, silo, cooling tower or crane.
- **Tunnels.** In the 1903 viaduct picture a square stone portal stands free on an open mountainside. The cause is below.
- **Locks, roads and the frontier,** from Stella's notes, are in hand on the branch `look-21dec`: larger locks, roads drawn by their traffic, open range without hedges. They are not repeated here, except bridges, which she says "might need some sizing too" (21 December).

### Two faults that are not a lack of models

1. **Wells drawn as mines.** Thirty land trades in the content carry `class = "ironmine"`: 29 mines, wells, washings and pans, and the fishery. The viewer sets the fishery apart. So an oil field, a gas field, a brine well, a salt pan and a gold placer all get a headframe. The trade's own name is in the record, so the viewer can mend this today.
2. **Tunnel mouths.** The core tunnels only where the line is about 37 m or more down, so a real mouth is at the end of a deep cutting. The viewer draws cuttings on the surface (`rails.rs`, `stand_on`), as its ground is made of squares 250 m wide and a cutting is 9 to 120 m. The portal then stands at the surface, on the slope. A better portal will stand in the same wrong place until the ground is cut.

## The list

How to read it. **Screen** is how much of the picture it takes, and **tells** is how much it says to the player: high, middling or low. **Job** is small (a day's piece for one worker or less), middling, or large (should be split). **Gen** means the generator is enough once it is called; **viewer** means the viewer must also place it or choose between forms; **ground** means the ground must change too.

### Wave 1, already begun

| Asset | Years | What draws it, and where it is held | Where it stands | Screen, tells | Job | Needs |
|---|---|---|---|---|---|---|
| **Factories by era** (`asset-factories`): north-light sheds, daylight factory, portal-frame shed, clean plant, robot hall | 1890 to 2050 | each stage's year and capacity, the method (`works/site.rs`); electric drive by town (`use_rungs`) | the works' own plots | high, high | large | gen, and `plain.rs` choosing by year |
| **Motors** (`asset-motors`): lorries by generation, vans, cars | 1886 to 2050 | `lorry_share` for the region, the lorry rung by town, trunk roads; car purchases by town in the books | in place of a share of the carts; cars in towns | middling, high | middling | viewer. Cars owned: see "should learn" |
| **Trains** (`asset-trains`): steam by era, diesel, electric; wagons by load | 1825 to 2050 | the line's opening year and level, `way_goods`, `route_log` | on the lines, as now | middling, high | large | viewer. What moves the train: see "should learn" |
| **Housing** (`asset-housing`): more styles, more climates, late century | 1900 to 2050 | year built, storeys, land value, `Know`, hills, climate | the lots, by `forms::choose` | high, middling | large | gen, and entries in `FORMS` |
| **Open pits** (`asset-openpit`): benches, haul road, shovel, digger, dump truck | 1750 to 2050 | a working's `heap`, `out`, `opened`, and its trade's name | at the working | low, high | middling | viewer; ground for a true hole |
| **Tunnel mouths** (`asset-portals`): portal with retaining walls and an approach | 1830 to 2050 | the course's height and the ground's, opening year | where a tunnel starts | low, middling | middling | viewer and ground |

### Wave 2, to start next

| Asset | Years | What draws it, and where it is held | Where it stands | Screen, tells | Job | Needs |
|---|---|---|---|---|---|---|
| **1. Wells, washings and pans**: oil derrick, then a field of nodding pumps; gas wellhead; brine pump and ponds; sulphur well; sluice and washed gravel; salt pans with a boiling house | placer and pans 1750 on; oil and gas 1860 on; brine 1990s | the trade's name in the record's header; `Working` for hands, output and age | at the working, several to a field | low, high | middling | viewer: `pit_kind` must read the trade, not its class. Mends a falsehood |
| **2. Mines by age and size, with their heaps**: horse gin, stone engine house, lattice steel headframe, concrete tower, washery; heaps that grow, and green over when left | 1750 to 2050 | `Working`: `hands`, `out`, `heap`, `opened`, `left`; the town's `hoist` rung | at the working, and at those left | middling in coalfields, high | middling | viewer |
| **3. Works with a shape of their own**: gasworks with its holder, refinery, cement works, glass cone, potbank, paper mill, brewery | 1750 to 2050 | the method (`make_oil_crude`, `gasworks`, `cement_works`, `glasshouse`, `sheet_glass`, `potbank`, `paper_mill`, `steam_brewery` and others) | the works' own plots | middling, high | large: split in two | gen: new kinds in `works/`. After `asset-factories`, whose sheds they share |
| **4. The farm by era**: horse team, reaper, thresher; tractor, combine; Dutch barn, silo, steel shed, milking parlour | 1750 to 2050 | the town's `tractor` and `combine` rungs; machines' share by land trade (`TasksYear::land_held`); crop or grass | farmsteads as now; machines in fields at sowing and harvest | high, high | large: buildings, then machines | gen gets a year; viewer places the machines |
| **5. Bridges by era and size**: timber, stone, cast iron, steel truss, concrete beam, long span | 1750 to 2050 | the bridge's year, its span, the road's level; the railway's opening year | crossings, as now | low, middling | middling | gen. After `look-21dec`, which touches the same file |
| **6. The ground cut at tunnels and pits**: a lowered patch with its own finer edge | all | the course's height against the ground's; a pit's `heap` | tunnel mouths, deep cuttings, open pits | low, middling | large | ground. Without it the portals and pits of wave 1 stand on top of the land |

### Wave 3

| Asset | Years | What draws it, and where it is held | Where it stands | Screen, tells | Job | Needs |
|---|---|---|---|---|---|---|
| **Vessels by era**: narrow boat and barge, coaster, fishing smack; container ship at a terminal | 1750 to 2050 | port level and year; canal links' goods; fishing landings' hands | canals, harbours, landings | middling at the coast, high | middling | viewer. Canals have no boats now. Steamers: last section |
| **Harbour fittings**: hand crane, steam crane, level-luffing crane, transit shed, container crane and stacks | 1750 to 2050 | port level, year built, goods over the quay | quays | middling, middling | middling | gen; the quay gets a year |
| **Station by size and age**, with goods yard and coal drops | 1830 to 2050 | the town's people and goods by rail, the line's opening year | the station's plot | middling, high | middling | gen; viewer gives more room |
| **Roads made up**: setts, kerbs, centre line, junctions, street trees and lamps | 1820 to 2050 | road level, trunk and bypass bits, the town's size | streets and trunk roads | high, middling | middling | viewer. Colour from far off is half of it |
| **Hospital and home of care; department store** | 1836, 1846 on | the methods `care_homes` and `emporium`, with their hands and year | the lots offices stand on now | low, high | small | gen; `lots.rs` tells them from offices |
| **Power station by era**: brick with many stacks, great halls with cooling towers, one tall stack | 1879 to 2050 | `coal_power_station`, capacity, founding year | the works' own plot | low, high from far off | small | gen |

### Wave 4

| Asset | Years | What draws it, and where it is held | Where it stands | Screen, tells | Job | Needs |
|---|---|---|---|---|---|---|
| **Work under way**: scaffold, tower crane, navvies' cutting, half-dug canal | 1750 to 2050 | lots built this year; `ProjectSnap` (`done`, 0 to 1); canal bit 32 | on lots and lines | low, high: change is felt | middling | gen and viewer |
| **Crops told apart**: flax in flower, cotton, hemp, hay in cocks and bales, stooks, stubble | 1750 to 2050 | the land shares of `farm`, `meadow`, `flax`, `hemp`, `cotton`; the month | fields | high, middling | middling | mostly the ground's paint |
| **Stock on the grass**: sheep, cattle | 1750 to 2050 | the share of `pasture`; ART.md allows it | pasture, near the camera | middling, middling | small | viewer: wild animals' placing used again |
| **Clean works**: chip plant, electronics hall, data-age offices | 1960 to 2050 | methods for chips, processors, computers | works' plots | middling, middling | middling | gen. Only if `asset-factories` leaves a gap |
| **Metal works of the late kinds**: electric steel, aluminium pot lines, wire and tube | 1870 to 2050 | methods of metals; the works' year | works' plots | middling, middling | middling | gen |
| **Woods at work**: felled coupe, log stack, saw pit, planted rows | 1750 to 2050 | `woods_cover`, forestry's share, the idea `managed_woodland` | woodland edges | middling, low | small | viewer |

### Wave 5

| Asset | Years | What draws it, and where it is held | Where it stands | Screen, tells | Job | Needs |
|---|---|---|---|---|---|---|
| **Frontier homestead**: log or sod house, first clearing | by colony, not year | how lately a square was settled, woods, distance to market | new farmland | middling at the frontier, middling | small | gen. After open range lands |
| **Canal furniture**: lock cottage, basin, warehouse, tunnel mouth | 1760 to 1900 | canal links, locks, wharves, year opened | canals | low, middling | small | after `look-21dec`'s locks |
| **Market hall and church by age and climate** | 1750 to 2050 | town size, year, climate | town centre | low, middling | small | gen |
| **Derelict and turned to use**: roofless shed, cleared site | 1850 to 2050 | works closed; derelict squares | where it closed | middling in old towns, high | small | gen has the state; more forms |
| **People near the camera**: walkers, reapers, a shift leaving | 1750 to 2050 | residents, hands, month | streets, fields, gates | low, low | middling | flavour for the closest zoom only |
| **Railway side**: signal box, goods shed, engine shed, crossing gates | 1830 to 2050 | the line's year and goods, level crossings | beside the line | low, low | small | gen |

## Would I have picked the same first six?

Four of them, yes: factories, motors, trains and housing are what makes 1950 and 2050 look like 1850, and factories matters most.

I would have changed two. **Wells** should have gone before open pits, as a missing digger is a lack and an oil field with a headframe is a falsehood. And **tunnel mouths** should have started from the ground, not from the model. Both are already begun and neither is wasted: the open pit's viewer change is the one wells need, and the portal's walls are the edge the cut ground will want.

**Start next: wells and washings, then mines with their heaps, both given to one worker.** They change the same few lines of the viewer as the open pits. The farm's buildings can start beside them at once, as they touch nothing else. Works with their own shapes should wait for the factories to land.

## What the simulation should learn so the drawing can be honest

Ranked by what it buys for what it costs. Each says the smallest thing that would do.

| | What | Smallest thing to write | Who writes it | Until then |
|---|---|---|---|---|
| 1 | **How a deposit is worked**: open pit, underground, placer, quarry, well, brine | one word on each land trade's card, say `worked = "well"`. Matter has it already as `method` in `data/deposits.toml`; `mine_of` in `isostate-matter/src/export.rs` reads it and drops it | the export; the header carries it to the viewer | a table of names in the viewer |
| 2 | **What moves a railway's trains**: steam, diesel, electric | a machine use, `locomotive`, in `data/matter/tasks.toml` beside `lorry`, with its generations and years. Each town's rung may then be recorded as the others are (`use_rungs`). For wires over a line, one bit more on the line, as trunk roads have | the core | the town's `diesel_lorry` and `electric_drive` as stand-ins, said plainly to be stand-ins |
| 3 | **How many cars a town holds** | one number for each town and year: last year's cars less those worn out, plus those its households bought. The buying is in the books; the wearing out needs a life in years | the core, or the record alone at first, since nothing need act on it | cars drawn by the buying, which is wrong in a slump |
| 4 | **What fuel a works burns** | one word for each works and year, or for each method and town | the core, where fuel is chosen; I have not traced how | coal for all from 1790, as `Process::fuel` has it |

**One field does two of the jobs.** I would not give wells, placers and brine a class of their own. `class` is also what the core reads: the shares of work machines may do name `ironmine` (`tasks.toml`), so a new class could move the economy. A separate word moves only the picture, and tells open pit from underground at the same stroke. That is why it is first, above the trains.

The locomotive is the one with a real choice in it. If it only records, it is small. If a diesel is to haul more cheaply than steam, as it did, it changes freight and the rulers must be read again. Record first.

## Would need the simulation to learn it first

Not to be modelled for 1.0 until something in the game causes it.

- **Pylons, substations, street wiring.** Power is made and sold, but no line carries it on the map.
- **Wind farms, solar fields, dams, nuclear stations.** The only power station is the coal one. A solar panel is a good, not a station.
- **Motorways, petrol stations.** Roads stop at trunk roads and bypasses.
- **Buses, trams, bicycles in the street, full car parks.** No journey by a person is known.
- **Steam and motor ships, trawlers.** Goods go by sea, but nothing says in what. The deep-sea fishery is not in the game.
- **Open-cast coal and iron.** The coal and iron the game digs are the underground kinds.
- **Schools, town halls, courts, barracks, prisons.** Teachers are hired and laws are passed, but no building is.
- **Airports, stadiums, cinemas, hotels.** Nothing asks for them.
- **Rich and poor streets, council estates.** The game does not know who lives in which house.
- **Solar roofs, heat pumps and aerials on houses.** Bought by a town's households, not by a house. A share of roofs by the town's buying would be honest once the number held is known, as with cars.
