# Land: a region of a made planet

The ground, water, climate and riches of the region a game is played on, cut from a small planet made from the island's number.

## How it works

**The planet** (crates/isostate-globe; `globeland/planet.rs`). `area` makes planet *n* for island *n* (`isostate_globe::make`, worn by `wear`), picks a region 336 by 240 km (`chosen`: as the game comes the area crossing the most climates, `flat::played`; or at the player's `lat`, `lon`, moved to the nearest place at least half land with some sea) and lays it flat on 120 by 168 cells of 2 km, nodes of 500 m (84 by 120 until 20 December 2026: "The region's size", below). It is kept on disk (`cache_path`).

**The ground and water** (`globeland::build`). The planet's sea is sea only where it reaches the map's edge; a closed pocket becomes a lake that spills or stands lower by its water balance (`Mended::of`). The coast's floor is laid as a wave-built shelf (`shelf`, `lake_shelf`). Then `landwater::draw_water` traces every stream as a line on the course the planet's water wore, smooths it and opens out any bend tighter than `bend_radius` (`meander`), marks flood plain and marsh (`wet_ground`) and cuts the ground to the water. `to_the_edge` carries rivers to the map's edge; `to_the_sea` brings each river mouth down to sea level.

**Cells** (`landcells::make_world_in`). Half a cell dry is land; enclosed water is a lake cell (water to the economy) or an inlet (land). Tideways carry a river's flow to the sea, making `estuary`, `navigable` and `coast` cells. Terrain, grass and woods are read from each cell's year (`globeland::season`, `trees_grow`, `terrain`), and each crop's field from how well the year fits it (below, "Crops from the climate"); the fish from the water by each shore and bank ([fish.md](fish.md)); stone and clay from the rock; the grounds the mines dig (coal, iron, copper, the salts and the rest of `data/deposits.toml`'s grounds) are laid by matter's crust from the planet as the region is handed over (`isostate_matter::crust::region`, kept in the region's file), each node read at sixteen points of the worn planet as the globe reads its own riches, within a working's reach (300 m, a well's 2,000 m); each ground is a field a square (`World::ores`) and is kept node by node for prospecting (`prospect::Deposits`). The outer ring is wild frontier: woods only. First towns: `pick_sites` (fertile country, water, coast, estuary heads, confluences, lake outlets, gaps).

**Pasture in the picture** (21 December 2026). A square's pasture looks as worked as it is. `world::fenced_share` takes the hands on its land for each km² of its arable and pasture, the figure a click gives. At `RANGE_HANDS` (2) or fewer all its pasture is **open range**: grass with no fences, no hedgerow trees and few farmsteads (`RANGE_FARMS`, 0.15 of the usual). From `FENCED_HANDS` (10) all of it is fenced and stocked. Between them the parcels are fenced one by one, each at its own share, so none flickers. All three numbers are picked by hand, from pictures; nothing in the core reads them. Where the fields themselves reach is still the view's own reckoning (`world::settled`: a fifth of a town's people as hands, ten to a cell, the nearest cells first), not the record's hands.

**What the living things read** (Lexi's, from `contrib/lexperimental`: the viewer's catalogue of living things reads them, never a rule of the game, and no checksum moves for them; a save keeps them since layout 26). Each cell carries the planet's rock at its surface (`Area::lith`, `Area::cell_lith`, as `Landform::lith`), its months reckoned at its dry ground's mean height (`Months::station_m`), the land's history on a coarse grid of its own (`Area::history`, `Area::node`, `isostate_globe::lineage::History`), and what its waters do in a season (`Waters`): a river's stage month by month and the floods it lays over its floodplain, the spring tides' range up the tideways, a hardpan under level dry ground, and the shade of slopes facing the pole. Lexi's notes have them at length (docs/backlog/from-lexperimental.md, the seventy-ninth round). A row of the catalogue grows where the cell's months suit it and where its lineage reached over the planet's history, and nowhere else: every plant, flower and animal says how cold, how hot and how dry a climate it lives in, each at the real extreme of its range (a reed's driest the Nile at Cairo, which its river waters), since on a planet no part of the Earth keeps a row out.

### What a way reads of the height

`World::h` is height over `h_ref` and stops at 1. Ways, carts and canals read `landcells::way_heights`, which gives a cell above 1,500 m its metres over `h_ref`, so a climb onto a plateau costs.

### The region's size

Twice the area it was since 20 December 2026: 120 cells across by 168 down, 336 km north to south by 240 east to west (`flat::AREA_W`, `AREA_H`; the core's `globeland::GLOBE_W`, `GLOBE_H`), where it was 84 by 120. Asked for by Stella on 20 December: "I think increasing the region size to increase the chance we'll get deposits in of all the different materials, I think needs to come really early." The planet stays as it is made: no ore is put where it has none.

Measured on planets 1 to 8, at the old size, at twice its area and at four times (`examples/globe_areas.rs --grounds`; the area search picks its place afresh at each size, so a larger region is not the smaller one grown):

| | 84 by 120 | 120 by 168 | 168 by 240 |
|---|---|---|---|
| the crust's 49 grounds held, mean (least) | 29.4 (18), 60% | 34.4 (23), 70% | 39.2 (32), 80% |
| goods the region can make, of 244, mean (least) | 158 (123), 65% | 169 (133), 69% | 189 (159), 77% |
| regions lacking a key ground (iron, coal, copper, salt, fireclay, limestone) | 2 of 8 (copper) | none | none |
| the slowest year to 1900, settled | 5.7 s | 12.5 s | 25.8 s |
| the slowest year to 1900, landfall | 4.4 s | 10.6 s | 14.5 s |
| the median year, settled | 2.4 s | 7.6 s | 13.7 s |

(Processor seconds, all sixteen histories played at once on a machine shared with other builds, so each is longer than on a quiet machine: main's slowest is about 3 s alone. Peak memory of the sixteen: 10, 16 and 28 GB.)

The three limits [regions.md](../designs/regions.md) feared past the old size hold at twice the area: courses keep 1/256 of a square in 16 bits, to 256 squares, and the region is 168 long; the crossings tell 255 lakes apart, and the regions of planets 1 to 8 hold 5 to 53 (`examples/globe_areas.rs --grounds`); the walks along a path tree stop at 100,000 steps, and the longest path is a few thousand nodes.

The game's own start, half settled, on planets 1 to 3 to 1900, played beside main at once: its slowest year 12.2 s and its median year 3.5 s, where the whole island settled on the larger region takes 12.6 s and 4.1 s and main's settled island 5.5 s and 1.8 s.

Twice the area is taken. It holds every key ground on all eight planets where the old size lacked copper on two, and ten more points of the crust's grounds. Four times holds ten points more again, but its settled year is twice the larger again (the slowest 25.8 s) and its sixteen histories took 28 GB. The settled start's people, towns and room for towns go with the area (`globeland::AREA_OVER_OLD`: 270,000 people in twelve towns, room for 96), so a settled region is as thickly peopled as it was; the half-settled start, the game's own ([landfall.md](landfall.md)), has about the old numbers on the half it settles.

**What grows with the area in a year.** A settled region of twice the area has twice the people, towns and works, and the settled year costs about three times as much (the median year 3.2 times main's). Not profiled; the likely cause is the work that goes town by town over every square, which grows as the towns times the squares, four times: each town's distance to every square (`st.dist`, `transport::distances`) and the market areas read from them (`transport::catchments`), the journeys (`far::journey_paths`), and the land market's bids on every square for every land sector (`land::sector_bids`). Filed in BACKLOG.md.

### The island's settings

`island.rs`: `--island` takes the globe's knobs (`isostate_globe::KNOBS`), `lat`, `lon`, and riches (`coal`, `ore`, `stone`, `clay`, `woods`), `people`, `towns`, and `density`, the half start's old country's people a km² of its open land (9.1 to 45.4, England's of 1751 as it comes; [landfall.md](landfall.md), "Half settled"). On the half start `people` is the rule before 21 December 2026, the kept towns' share of `pop0`, which a game saved then reads back as; it and `density` are not given together.

### The land market (land.rs)

Each year `sector_bids` prices the monthly rent each land sector could pay on each cell; `update_land_use` shares a cell by bid^(1/`land_theta`) against the wild's bid (`land_fixed_cost` × the town's wage) and moves the shares `land_adjust` of the way there. Clearing gives timber ([woods.md](woods.md)). Town ground: [towns.md](towns.md).

## Its numbers

| Name | Value | What it does | Source |
|---|---|---|---|
| region | 120 × 168 cells (336 × 240 km), nodes 500 m | the map; 84 × 120 until 20 December 2026 | by hand: twice the area, measured on planets 1 to 8 for the grounds it holds and the year's time ("The region's size") |
| `AREA_OVER_OLD` | 2 | the settled start's people, towns and room for towns over the old map's (135,000, 6, 48) | the area's own ratio |
| `WILD` | 1 cell | frontier ring | von Thünen |
| `REGION_LAND`, `REGION_SEA` | 0.5, 0.02 | a placed region's least land, sea | by hand |
| `river_flow`, `nav_flow`, `nav_slope` | 5, 12 m³/s, 0.0015 | river cell; boats | by hand |
| `stream_flow` | 0.3 m³/s | least stream drawn | by hand |
| `bend_radius` | 3 widths | the tightest bend | by hand |
| `wander`, `meander_steps`, `neck` | 0; 260, 2.5 widths | the core's meanders (Howard and Knutson 1984), laid only in games saved before 19 December 2026 | by hand |
| `river_width` | 11 √Q m | 2.5 × hydraulic geometry, to be seen | by hand |
| `h_ref` | 1,500 m | 1 in `h` | by hand |
| `MOUNTAIN_RELIEF_M`, `MOUNTAIN_SLOPE` | 260 m, 0.2 | mountains; also warmest month < 10 °C | by hand |
| `HILL_SLOPE` | 0.05 | hills; where carting costs 1.7× | haulage on 1750 roads |
| the crops' needs | each crop's warmth, rain, killing frost and season | crop fields | FAO's EcoCrop, row by row (`crates/isostate-matter/data/crop_climate.toml`) |
| `NIGHT_BELOW_MEAN_C` | 5 °C | a month's nights, for the killing frost | by hand: half a usual day's swing |
| `trees_grow` | 9 to 11 °C; wetness 0.2 to 0.65 | tree line, aridity | Thornthwaite |
| `CORN_BEST` | 1 | no year better than England's | by hand |
| `COAL_SCALE`, `IRON_SCALE` | 2, 4; cut 0.18, 0.15 | grade to field: coal's for coal, iron's for every other ground (the only ore measured against the island) | by hand |
| shelf | A 0.10 sand, 0.063 silt; 10 m closure | coast floor | Dean's profile |
| `SITES_APART` | 17 cells | first towns apart | by hand |
| `land_theta`, `land_adjust`, `land_fixed_cost` | 3, 0.2, 0.15 | land market | by hand |

## Crops from the climate

Goods.md, piece 5. Each crop of `crates/isostate-matter/data/crop_climate.toml` has what it asks of a year, read row by row from FAO's EcoCrop: the mean warmth of its growing season (none at or below TMIN, the best from TOPMN to TOPMX, none at or above TMAX), the year's rain the same way, the killing temperature where the database gives one, and the lengths of its quickest and slowest varieties' seasons (GMIN, GMAX). `isostate_matter::crop_climate::Crop::fit` reads a place's twelve months against it as DIVA-GIS's EcoCrop does: for each month a run of the mean of GMIN and GMAX could start in, the run's warmth is its mean month's (EcoCrop's temperatures are the season's mean; DIVA-GIS takes the worst month), a run with a month whose nights (the mean less 5 °C) fall below the killing temperature fits nothing, and the crop fits as the lesser of the best run's warmth and the year's rain. A square's flood plain (its river's share) is watered to the crop's best where the year is too dry. The crop's field on a square is its fit times what every crop asks of the ground: level, neither sodden nor marsh, on a kindly soil or the plain's silt (`landcells::make_world_in`, `World::crops`).

The farm's grain is the cereal that brings most (wheat, barley, oats, rye, maize, rice, sorghum, pearl millet), its fit times its price a bushel against wheat's (Clark's English prices of 1750 to 1769; `Crop::value`), read against England's own year for wheat (`globeland::grain_climate`), so that a square with England's year keeps England's corn land, held at `CORN_BEST`. Cotton, flax and hemp are each a land sector of their own on their crop's field, bidding for the ground beside the grain, the grazing and the hay (`land::sector_bids`); none is written to grow anywhere, so cotton in a hot region and wheat in a cool one come from the fits. A sector whose field is a crop tills (`Content::tilled`): the weather, husbandry and the farm's machines are its. A region where no square's year fits a crop does not make it (`mines::makeable`, `prices::priced`), and the Deposits view names it under Missing.

## What must stay true

- **`globeland/planet.rs` calls nothing else of the core** (`tests/planet_key.rs`): the file name's key (`maker.rs`) hashes the globe crate, that file, its number crates and the compiler. A change elsewhere would change planets under an old name.
- A planet read back equals the one just made, to the bit (`a_planet_just_made_is_the_planet_read_back`). Raise `FORMAT` when the file's layout changes.
- Planet and land maths go through `isostate_globe::m`, never the system's.
- `down` has no loops: a cell's stream is never larger than its downstream cell's.
- Water that goes no further on the map drains to itself; its river ends `RiverEnd::Land`.
- A river's course never cuts a lake's shore below its level (a second lip).
- Falls are read over a step's true length (`Grid::step_m`).
- The wild ring stays empty through a game (`a_small_globe_lines_up_keeps_its_frontier_wild_and_runs`).
- The thresholds are tuned to 500 m nodes.
- There is one land: no switch chooses another (`land.enabled` and `land.globe.enabled` went with the island maker on 17 December 2026, and an old file that names them reads as if it did not). `GlobeParams::default()` is the planet before the lowland, so old parameters read back; `game()` turns `arcshore` on.
- **The tests' land**: `params::test_land()` lays a piece of planet 7's region frozen in `tests/data/test_land.bin` (48 by 56 cells, cut by `examples/test_land.rs`, the planet's own region format deflated), and `globeland::build` makes the world on it as on any planet's. `tests/test_land.rs` holds the world built on it to the bit. Rule tests hold numbers from its history; every mend of the globe moves a planet's, and none moves this.

## What is wrong with it

- The region's size is World work in [ROADMAP.md](../ROADMAP.md) ("regions half as long again", [regions](../designs/regions.md)): twice the area since 20 December 2026, not yet four times: the year's work that goes town by town over every square stands in the way ("The region's size").
- The area search places a larger region afresh, so a planet's region at twice the area is not its old region grown: planet 6's holds 28 grounds where its old one held 30.
- Every cereal yields as much grain as wheat where its year fits it as well: no source opened gave maize's, rice's or the millets' yields before 1900 beside wheat's. Rice's far heavier work an acre is not counted.
- The potato, the crops of the table's other goods (sugar, tea, tobacco, the vine) and the orchards are not in the table.
- The crops share the ground by the logit above, so a crop's land does not follow what is asked of it: any crop with a bid holds some ground, and the farms' bushels an acre stand far under history's. What a square gives, and to whom, is the land's season: [supply.md](../designs/supply.md), piece 4.
- Rivers are drawn 2.5 times too wide; [water-ground.md](../designs/water-ground.md). The core's meander code stays only for games saved before 19 December 2026, which keep their bends, and goes once their saves no longer open.
- The land market's logit width and speed are picked by hand: ROADMAP "Prices that ration".
- A bid takes the carriage to market off what a load fetches (`sector_bids`), and from 1900 the carriage rides on the cost of living (`longrun::freight`), not on the hands a cart takes. Where made goods carry the cost of living up and the wage down, grain, heavy for its price, loses its squares to pasture: on planet 1 at England's density grain's carriage goes from a fifth or a third of what it fetches in 1925 to two thirds to 1.4 times in 1965, and the farm squares from 726 to 180 (grain-short, 21 December 2026; the devlog). The cure is carting.md's carriage in hands, not a change here.
- The tests' land is cut at today's cell size; when regions grow, it keeps its own size and needs no cutting again unless the cell does.
