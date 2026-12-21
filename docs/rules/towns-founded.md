# Towns founded, and districts that change market

A market is founded where carting to the old one costs a district too much, and whenever cells come to trade through another town their people, money and prices go with them. Code: `peopling.rs`.

## How it works

**Founding** (`peopling::found_towns`, from `sim.rs` once a year after the year's roads, traffic and waterways are known, before the paths are worked out again). At most one town a year.

1. `candidates`: each cell's bill is its year's tonnage times its path cost to its market. Summed over the 7 by 7 cells round each, the six heaviest spots at least 5 cells apart are taken. Each is moved to the best cell within two: its bill, plus 0.3 on a river, 0.3 on the coast, less 0.2 a step of terrain. A site must be land below mountains, reach a market, have under half its cell held by works, and stand more than `found_spacing` cells from every town.
2. For each, the district is every cell nearer to it than to its market. Its saving is freight times each cell's tonnage times the path it saves. Its wages are a year of its hands at their town's wage. Its people are each giving town's people in proportion to the hands it loses.
3. In order of saving, a site passes if the saving is at least `found_saving` of the wages, the district holds `found_cells` cells and `found_people` people (fewer on free land: `frontier::founding_needs`), no town gives more than `donor_max` of its people, and no giving town has given, or been founded, in the last `donor_rest` years.
4. A site that passes is tried for real: the node is switched on, `land::update_transport` works out the catchments, and `district_of` counts the district again. The test is asked again, and the old catchments are put back. Each try is a full set of paths, so at most two are tried a year.
5. `open_town` takes the next free slot and a name from its own random stream (`rng::people_stream`). It copies its donor's prices, expected prices, fill, anchors (`prices::found_town`), wage, knowledge, tools, imports and `ybar`. It has no people yet.
6. The founding is kept (`st.pp_foundings`) with what the district is known for (`district_kind`): the trade of each sector's card (coal, iron, stone in the game) or works, where it holds a tenth of the district's hands and more than 1.25 times its island share, else farm. The news calls it a colliery, mining, quarry, works, harbour or market town.

**Districts change market** (`peopling::move_with_cells`, every year after `land::update_transport`). A town's people are spread over its cells as its hands at work are. For each cell that now trades through another town:

- that share of its people goes, with household and landlords' cash, last month's income (they spend out of it), carters, the merchants' cash, stock and measure of sales ([prices.md](prices.md)), and the kitchens' food (`Meals::move_with_cells`). Their rows go whole; a new town's first people are drawn as movers are (`ages::move_with_cells`);
- a town always keeps its own cell: it gives at most 95 per cent of its people;
- the wage starts as the mean of old hands' and newcomers' by head; a new town takes the newcomers';
- `prices_go_with_trade` sets each price and expected price to a mean weighted by a month's trade: the market's own at its turnover; for the district's produce, its old price less the carting saved; for what the newcomers bought, their old market's price plus carting and handling. It is held within `longrun`'s floor and ceiling, and the anchor follows (`prices::anchor_follows`).

`st.pp_moved` keeps each town's share that came or went, which the chronicle reads as a town redrawn.

**The news** says whose the people are. A founding's item says that nobody moves and the district's people are counted in the new town's market area. When a district goes from one standing town to another (`peopling::district_news`, from what `move_with_cells` returns), an item of its own, "Elmdelf takes a district from Melness" under Town and country, says how many squares and people, that nobody moves, and what part of the giver's market area went. It is told where the people are at least the chronicle's `REDRAWN_SHARE` (a tenth) of the giver's and a thousandth of the region's, the floor the sailings' news has; one item for each pair of towns.

## Its numbers

All picked by hand. `found_saving` decides how many towns there are.

| name | value | what it does |
|---|---|---|
| `found_saving` | 0.08 | carting saved a year over the district's wages |
| `found_cells`, `found_people` | 40, 3,000 | the least district |
| `found_spacing` | 8 | cells from any town |
| `donor_max` | 0.2 | most of its people a town gives |
| `donor_rest` | 8 | years a giver, or a new town, is left alone |
| spots, apart, tries | 6, 5 cells, 2 | the sites looked at; tried for real a year |
| river, coast, terrain | +0.3, +0.3, −0.2 | a site's ground |
| kept | 0.95 | most of a town's people that go in a year |
| `T_max` | 48 | towns ever |
| district's news | a tenth of the giver's, a thousandth of the region's | the least district change told (the chronicle's `REDRAWN_SHARE` and the sailings' floor) |

## What must stay true

- Prices, the wage and last month's income must go with the people. A pit that hardly paid at its old market was offered a buyer's price at the pit mouth, wanted ten times its hands, and the wage went to a hundred times the island's. A new town without last month's income bought no bread in its first month.
- The real district is counted before a town stands, so no town begins on a handful of cells: a town of four cells and 363 people once ran its wage from 0.02 to 500 and broke the money check (`tests/people.rs`).
- Every move is a transfer between towns. No money is made or lost (`tests/people.rs`, sixty years twice, the same to the bit).
- `found_towns` must run after the year's roads and put back `catch` and `dcatch`; `st.pp_dcatch_was` must be taken before the paths change, or the carting saved reads nothing.
- `st.pp_found_next` orders a town at a cell whatever its district, for tests and scenarios. Nothing in a run sets it.

## What is wrong with it

- The test counts the producers' saving and not the island's: coal sold on still pays the leg from the new market, so a town of exporters gains least.
- Prices are set by rule once a year, and lean on `econ::step_month`'s carting and handling staying as they are.
- Markets side by side are unstable: every cell goes to the nearer by a hair, so a railway can move a district, and a town's people jump.
- Nothing founds a town on a railway; a station would need a cause of its own.

**Towns by cause, then regions half as long again** replaces the rule.
