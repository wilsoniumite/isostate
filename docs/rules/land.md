# Land: a region of a made planet

The ground, water, climate and riches of the region a game is played on, cut from a small planet made from the island's number.

## How it works

**The planet** (crates/isostate-globe; `globeland/planet.rs`). `area` makes planet *n* for island *n* (`isostate_globe::make`, worn by `wear`), picks a region 240 by 168 km (`chosen`: as the game comes the area crossing the most climates, `flat::played`; or at the player's `lat`, `lon`, moved to the nearest place at least half land with some sea) and lays it flat on 84 by 120 cells of 2 km, nodes of 500 m. It is kept on disk (`cache_path`).

**The ground and water** (`globeland::build`). The planet's sea is sea only where it reaches the map's edge; a closed pocket becomes a lake that spills or stands lower by its water balance (`Mended::of`). The coast's floor is laid as a wave-built shelf (`shelf`, `lake_shelf`). Then `landwater::draw_water` traces every stream as a line, wobbles and meanders it (`meander`, Howard and Knutson 1984), marks flood plain and marsh (`wet_ground`) and cuts the ground to the water. `to_the_edge` carries rivers to the map's edge; `to_the_sea` brings each river mouth down to sea level.

**Cells** (`landcells::make_world_in`). Half a cell dry is land; enclosed water is a lake cell (water to the economy) or an inlet (land). Tideways carry a river's flow to the sea, making `estuary`, `navigable` and `coast` cells. Terrain, grass and woods are read from each cell's year (`globeland::season`, `trees_grow`, `terrain`), and each crop's field from how well the year fits it (below, "Crops from the climate"); the fish from the water by each shore and bank ([fish.md](fish.md)); stone and clay from the rock; the grounds the mines dig (coal, iron, copper, the salts and the rest of `data/deposits.toml`'s grounds) are laid by matter's crust from the planet as the region is handed over (`isostate_matter::crust::region`, kept in the region's file), each node read at sixteen points of the worn planet as the globe reads its own riches, within a working's reach (300 m, a well's 2,000 m); each ground is a field a square (`World::ores`) and is kept node by node for prospecting (`prospect::Deposits`). The outer ring is wild frontier: woods only. First towns: `pick_sites` (fertile country, water, coast, estuary heads, confluences, lake outlets, gaps).

### What a way reads of the height

`World::h` is height over `h_ref` and stops at 1. Ways, carts and canals read `landcells::way_heights`, which gives a cell above 1,500 m its metres over `h_ref`, so a climb onto a plateau costs.

### The island's settings

`island.rs`: `--island` takes the globe's knobs (`isostate_globe::KNOBS`), `lat`, `lon`, `true_rivers`, and riches (`coal`, `ore`, `stone`, `clay`, `woods`), `people`, `towns`.

### The land market (land.rs)

Land is rationed by its rent, as von Thünen's is. Once a year, at the sowing, each square goes to the sector that pays most for it, and each sector takes the land its planned make needs (`update_land_use`, `ration`).

1. **What a square gives** (`sector_terms`). A sector whose card names the hands a square of its row (`hands`, matter's `hands_a_square`: the units a square of 400 hectares gives a month at the farmland a unit of the row takes with its folds, times the row's hours a unit) works a square by those hands, and its runs there are `A f D^(1 - alpha)`, at the square's field and the town's husbandry, tools and machines. Its A is set at that density, so a field gives what the row's hectares give: the farm 69.6 hands a square, the meadow 34.3, the pasture 104, the flax 51.7, the hemp 58.4, the cotton 35.7. A card that names none (the port's) works a square by the hands that pay best at the year's prices, no more than its town has.
2. **What it can pay** (`Terms::rent`). A run's price at the town less its carting to market and its inputs, times the runs, less the bill for the work: `npr y - bill`.
3. **What is asked** (`asks`). Each town's market area feeds its own buyers: a sector asks for the runs its town's buyers asked for last month, whether or not they got it (`State::requests`). The shelves are not counted, for a harvest is laid up once a year. A sector that digs asks for no surface (its workings are given theirs, [mines.md](mines.md)).
4. **Who has which square** (`ration`, in each town's market area, `ration_towns`). Each sector's price a run is raised or lowered by `mu` until the squares where it pays most, `(npr + mu) y - bill`, give what is asked: the bids at those prices set where what is asked of the land equals its area. The squares a sector pays most for by the widest margin are its first; its last square is shared with the next bidder; what no sector pays more for than the wild's bid (`land_fixed_cost` × the town's wage) stays wild. A square that gives a sector under a hundredth of what its best square in the market gives is no field of its (`POOREST`), or a sector asked for more than its land can give would raise its price without end. Two sectors on a line of squares from a town give von Thünen's rings, the one dearer to cart nearest the town (`two_sectors_on_a_line_from_a_town_give_von_thunens_rings`). The rent a square pays and the map shows is what it earns at the year's prices, `npr y - bill` and never below nothing: `mu` says which squares a sector takes, and the market's prices, which move with what the fields bring in, pay for them.
5. **The sowing.** A field is sown for a year: the land changes its use once a year, whole, and its hands go with it. A square a sector kept keeps its hands, as many more or fewer as its share changed; a square new to it is worked by as many a square as its land in the town had.

Before anyone has asked for anything (the first allocation), each square goes to the sector that bids most for it. Clearing gives timber ([woods.md](woods.md)). Town ground pays at least what the plough would, the highest bid of the farm, the pasture and the wood on its square ([towns.md](towns.md)).

## Its numbers

| Name | Value | What it does | Source |
|---|---|---|---|
| region | 84 × 120 cells, nodes 500 m | the map | by hand |
| `WILD` | 1 cell | frontier ring | von Thünen |
| `REGION_LAND`, `REGION_SEA` | 0.5, 0.02 | a placed region's least land, sea | by hand |
| `river_flow`, `nav_flow`, `nav_slope` | 5, 12 m³/s, 0.0015 | river cell; boats | by hand |
| `stream_flow` | 0.3 m³/s | least stream drawn | by hand |
| `meander_steps`, `bend_radius`, `neck` | 260, 3, 2.5 widths | meanders | by hand |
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
| `land_fixed_cost` | 0.15 of a month's wage | the wild's bid: the margin of cultivation | by hand |
| a sector's `hands` | from its row's hectares | the hands a square, the density its A is set at | matter's rows (`hands_a_square`); the forest and the pits at the game's measured 1750 (hand.toml) |
| `ROUNDS` | 60 | the land market's rounds a year; it settles in a few | by hand |
| `POOREST` | 0.01 | the least a square gives a sector, against its market's best, to be its field | by hand |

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

- The region's size is World work in [ROADMAP.md](../ROADMAP.md): "regions half as long again" ([regions](../designs/regions.md)).
- Every cereal yields as much grain as wheat where its year fits it as well: no source opened gave maize's, rice's or the millets' yields before 1900 beside wheat's. Rice's far heavier work an acre is not counted.
- The potato, the crops of the table's other goods (sugar, tea, tobacco, the vine) and the orchards are not in the table.
- Rivers are drawn 2.5 times too wide, and the core's meanders are laid on the planet's courses; [water-ground.md](../designs/water-ground.md).
- A town's land feeds its own buyers: the market does not plan for what another town will buy of it, and the merchants carry what is over.
- What is asked is one month's asking, December's: a good asked for by the season would be planned short or long.
- The forest's density is the game's own measured 1750, not a row's: matter's "cut wood" counts the hectares felled, not those grown.
- The tests' land is cut at today's cell size; when regions grow, it keeps its own size and needs no cutting again unless the cell does.
