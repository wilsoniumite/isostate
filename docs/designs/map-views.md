# Map views: layers, the graph, time

![A stack: the price of grain, reach as contours, market areas, grain's routes, towns sized by output; the price as the town's page offers it to the map; the graph on the timeline](img/map-views-stack.jpg)

Stella, 18 December 2026, in a talk: "I think I've realized the map view for me, the maps and the graphs and information like that is key to the sandbox really, and I think you could do things like layer map views on top of each other or really want to do more complex stuff." Her whole note is in the backlog. This page is my reading of it, and it replaces section 3 of [screens.md](screens.md). The pictures are sketches drawn over the game's own: the figures on them are made up.

## Today

![The map today, January 1795: the price of grain, one view of ten, and the region one colour](img/map-views-today.jpg)

- **One view at a time.** The column is ten round buttons (`overlay.rs`, `Overlay::ALL`). Prices with traffic, or rent with reach, cannot be seen together. Traffic is a view of its own, so no wash lies under its ribbons.
- **A good is stepped to.** Back and Next walk 300 goods one by one. The goods list sets the good too, but the map does not say so until the legend is read. (Since 20 December the column names its good on a button over its three questions, which opens the good's card over the goods list, with the list's search, index and chain one step back; the column's search finds a good by its name, G and Shift and G step, and Back and Next stay for the kinds of ground: "The column made easier", below.)
- **Totals painted over areas.** Output paints a town's whole output over its ground, so a large thin area looks important.
- **No graph.** A square's figure is one row in the panel. To see how it moved you scrub the years and remember.
- **Little time.** Five views have a Trend of 5, 10 or 30 years. Nothing counts change since a year you choose, plays the years on the map, or sets two years side by side.
- **The wash flattens the diorama.** It takes 88% of the ground's own colour (`STRENGTH`), so the region turns one beige.
- **Much that is kept has no view:** workers on the land, what each town knows, the books' 22 columns for each town and good, incomes by town, the harvest, the firms' capacities, land value.
- **A view is code.** Each is a branch in about ten `match`es (chip, word, spec, sample, ticks, wash, said). A new one touches all of them.

## The design

### A view is a stack

Seven kinds of layer, drawn in this order from the bottom. Each row of the column holds one, or none.

| Row | Draws | Examples |
|---|---|---|
| Base | the diorama; faded; or paper, the ground's relief with water and ways and no houses or trees | |
| Colour | one quantity of squares or market areas, washed over the ground | rent, price of grain, workers on the land |
| Contours | a second quantity as lines at the legend's round figures, labelled | reach, price of coal |
| Borders | lines round areas | market areas, owners, town ground |
| Flows | widths along the ways, or arcs between towns; marks can move along either | traffic, routes of a good, trade, migration |
| Symbols | discs at towns, squares at firms and mines, sized by a quantity | people, output, shortage |
| Labels | names, with a figure under each town's | price of grain at each town |

Flows take two rows, Flows along the ways and Arcs between towns. Symbols take two, towns and firms. The rest take one.

The base holds no data. Soil and deposits are quantities and go in Colour; owners are areas and go in Borders.

**Rules for drawing.**

- **A total is a symbol.** Colour shows a rate, a share, a price, or an amount per km² or per head. A total sent to Colour asks which.
- **One colour.** Two washes over each other cannot be read, so the second quantity is drawn as lines.
- **The wash keeps the light.** It tints the ground, never the houses and trees, and the ground's light and shade stay under it, so hills still read. Faded pales the scenery. Paper hides it.
- **Inks.** Sequential: five stops, as today's sepia, slate, madder, mulberry, ochre, indigo and the deposits' own. Diverging: Prussian blue and brick red about a pale middle, for change and for surplus and shortage. Categories: the market areas' six soft tints. None is the fields' green. Flows are dark ink, or the good's own colour from the kit. Contours are a thin dark ink with their figures. Symbols are white with an ink edge. The ramps move to the viewer's `assets/look.toml` by name.
- **Every legend says** the measure, the year or the span, the unit, the ends with round figures, the scale (even or by ratio) and the range (this year, 30 years, the whole game). A diverging legend names its middle.

### Measures

Every quantity the map, the graph or a panel shows is a row of one table, `measure.rs` in the viewer. A row gives the term from the glossary, what it is of (square, market area, town, way, pair of towns, firm or mine), its unit, whether it is a total, its scale, whether it takes a good, a kind of ground or a technology, and a reader that gives a year's figures from what the game holds. Today's ten views become ten rows, and a new view is one more row.

Any number on a panel that a measure gives, for a town or a square, shows a small map mark when the pointer rests on it. A click on the mark puts it in Colour, or in Contours with Shift. A number of the whole region sends itself to the graph instead.

A stack can be kept under a name. The column opens on a short list ready made, today's ten views and the new ones below, then the player's own.

### One state

The panel's trail (Region › Bramham › coal) is what everything follows: a place (the region, a town, a market area, or an area drawn on the map), a good, the year on the clock, and the year a change is counted since. A row that takes a good shows the trail's unless a pin on the row holds another. Choosing a good anywhere sets it: the goods screen, a link, the row's search.

### On the map

- **Resting** the pointer on a square shows a tag beside it with the Colour and Contours figures there: "Coal £0.41 · Reach 12 km".
- **A click** on a town or a square sets the trail's place, as today.
- **Shift and a drag** draws an area. It becomes the place until cleared, and the graph counts it.

### The graph lives on the timeline

The timeline grows upward into a strip of graph, about 120 pixels tall, whenever a row is on. It shares the timeline's years, so the knob is one line through both, and the since mark and a span to play sit on the same strip.

It draws the Colour measure, and the Contours measure on a scale of its own at the right:

- at the square or town under the pointer, after it rests a quarter of a second;
- at the trail's place, held;
- at up to four pinned places, each a line and a numbered mark on the map;
- for the whole region, faintly, so every place is read against it.

An area's figure is the sum for a total, and for a rate the mean weighted by ground or by people. The tooltip says which. The timeline spans the years played and a quarter more, so a game in 1840 fills it. Its right end is labelled with the year it stands for, which grows as the game goes on, and a press past the present still runs on.

Why there and not a card beside the map: the column is the stack and its legends, a graph of 300 years wants width, and one axis of time wants one knob.

### Time

- **Scrubbing** moves every layer at once. Layers are a texture and a few meshes, made off the main thread. The year's scenery comes when the knob stops, as today.
- **Playing.** A drag on the strip chooses a span, and ▶ plays its years at 2, 5 or 10 a second, round and round. While it plays the base turns to paper, so no houses of one year stand under figures of another. Stop, and the year's scenery comes.
- **Change since.** Shift and a click on the timeline sets since. Any Colour can show its change since then, in its own unit or in per cent a year, on the diverging inks. Ground new or gone in the span is saffron and charcoal, as the Trend's is now. Three chips, 5, 10 and 30 years back, keep today's Trend and move with the clock.
- **Months.** Prices and wages show the last month over in a game being played, as today.

### Comparing

![Rent in 1765 and 1795 on either side of the swipe, and the years between chosen to play](img/map-views-compare.jpg)

- **The swipe.** A line across the map. On one side the stack is drawn in a second year, or a second stack; on the other, as at the knob. The ground's shader reads two textures and where the line is; flows and symbols are cut at it. One scenery, the knob's, or paper.
- **Years side by side.** A sheet in the wide slot: the Colour seen flat from above at six or twelve years, on one scale, each named by its year. A click goes to that year. They are the wash's own pictures, with no scenery.
- **What if** (the road, part 3) shows here: two histories on either side of the swipe, and two lines on the graph.

## Views for 1.0

"Kept" means the game holds it every year already. Each reads its year from the save as the map does now.

| View | Rows | Reads | Kept |
|---|---|---|---|
| Soil, grazing | Colour | the ground's fields `fertility`, `pasture` | yes |
| Deposits, and what is left | Colour, outlined where unknown | the ground's fields; the workings' `left` each year; the 63 kinds when Ores from the planet lands | yes |
| Standing timber | Colour | `cover` each year | yes |
| Land use | Colour, by category | the record's `use`, `mix_a`, `mix_b`, `mix_s` | yes |
| Workers on the land | Colour | the record's `hands` | yes |
| Rent | Colour | the record's `rent`, `rent_scale` | yes |
| Reach | Colour or Contours | the record's `dist` | yes |
| Market areas | Borders | the record's `catch` | yes |
| Owners | Borders | the record's `owner_log`, the squares whose great family changed | yes |
| Residents, town growth | Colour | the record's `res`, `built` | yes |
| Land value, how densely built | Colour | the record's `value`, `dens`, after 1900 | yes |
| People | Symbols | the record's `town_pop` | yes |
| Wage, real wage | Colour by area | the record's `town_wage`; the books' household purchases and prices for the index | yes |
| Incomes per head | Colour by area | the books' town table (`TOWN_FIELDS`): wages, profits, rents | yes |
| Technology | Colour by area, for one technology | the record's `town_know` | yes |
| Harvest | Colour by area, against its mean | the record's `town_harvest` | yes |
| Price | Colour by area; Labels | the books' `price`, `price_low`, `price_high` | yes |
| Output | Symbols; Colour per km² | the books' `made`; the workings' `out`; the land's share by class and soil, as today | yes |
| Use, by kind | Symbols; Colour per head | the books' eight uses | yes |
| Surplus and shortage | Colour, diverging; Symbols | the books: sent less received; asked less bought | yes |
| Stock | Symbols | the books' `stock` | yes |
| Trade | Flows, arcs from seller to buyer | the books' trade by partner (`traffic::pairs`) | yes |
| Routes of a good | Flows along the ways, moving marks | the books' flows laid on the paths the goods took, the record's `route_log` | yes |
| Traffic | Flows along the ways | the record's `way_goods`, `way_mode` | yes |
| Firms and mines | Symbols, by goods group, sized by capacity or output | `firm_k`; the workings' `out`; the books by method | yes |
| Migration | Flows, arcs; settlers from the sea | the record's `moves`: the largest of `State::migration_flow`, all who moved, the year's settlers | yes |

Hunger is shortage of grain, with grain's trade. The post and who taught whom are after 1.0.

## What must be kept, and its cost

A sum on paper for a save in 1900: 150 years, about 10,000 squares of 2 km. The piece that adds each measures it.

| What | How | 1900 |
|---|---|---|
| The paths goods took | each year, the path between each pair of towns that traded, and each town's tree to its market area, as the core's walk laid them (`transport::pair_traffic`, `tree_traffic`, the haulage's jumps followed link by link); a year keeps only the paths that changed | about 1 MB; on planet 7, 0.19 MB (piece 7, the steps of each town's tree that carried anything) |
| Migration | each year's flows between towns above a floor, and the settlers by harbour | under 0.1 MB; on planet 7, 0.04 MB (piece 8: sixty pairs a year) |
| Owners | each year, the squares whose owner changed | under 0.1 MB; nothing where no great family holds land, as in every game begun today |

About 1 MB in all; on planet 7, 0.23 MB. The save must lose 29 MB to come under 100, and that is the books' and the record's work ([saves.md](saves.md)). One thing here helps it: once the map and the panels read prices from the books, the record's `town_price`, a float for every town's place, good and year, can go. Both are the year's mean of the monthly prices. The books' leaves out the months a town had none, and carries the year's low and high beside it.

A good's traffic on every link is not kept. A byte a link, good and year is 12 MB a year, and kept sparse it is still about half a megabyte. The paths and the books give the same for about a seventieth of the cost, and a test holds them to it: on every link that carries trade alone, the trade of all goods laid on the paths is the record's `way_goods`, within the byte's step. The districts' part is laid by the Output view's spread, exact for pits and mines and shared by class and soil for farms. If that proves too rough, a byte a square for each land good adds about 1.5 MB.

## Pieces, in order

Each lands alone, and the game is whole after each.

1. **Measures.** The table, today's ten views as its rows, the `Overlay` enum and its matches gone. The column lists the stacks ready made and a row's search (the kit's search field). The good follows the trail. *Done when* every view of today paints the same picture as before in a script's shots at 1811 and 1900, and Workers on the land arrives as one new row.
2. **Stacks.** The column's rows; the base's three looks; Contours, from the grid by marching squares and labelled; Borders; Symbols for towns; Labels; Traffic as Flows. Stacks kept by name. *Done when* the price of grain, reach as contours, market areas, traffic and towns sized by people show at once at 1900, and frames stay as quick as the plain map's (`frames.rs`).
3. **The graph on the timeline.** The strip, resting, pins, the region's line, drawn areas, the tag at the pointer, the timeline's span. *Done when* resting on a town draws its 150 years within a frame, an area's output equals the books' sum over its towns, and two pins give two lines and two marks.
4. **Time.** Since, change on the diverging inks with the Trend folded in, and a span played on paper. *Done when* 1750 to 1900 plays at 10 years a second with no frame over budget, and stopping brings the year's scenery.
5. **Every number to the map.** The views of the list that are kept already, per km² and per head, and the map mark on the panels' numbers. *Done when* every per-town and per-square number on a town's, a good's and a square's page has the mark and sends, and `town_price` has left the record with its saving measured.
6. **Trade and firms.** Arcs tapered from seller to buyer; firms and mines as symbols. *Done when* coal's arcs in 1850 add up to each town's sent and received in the books.
7. **Routes of a good.** The core keeps the paths in the record and the save; the viewer lays the good's flows on them, with moving marks. *Done when* the test above passes at 1800 and 1900, and the 1900 save grows by under 1.5 MB.
8. **Migration and owners.** Kept, then drawn as arcs and borders. *Done when* the settlers' arcs from the harbour in a landfall game's first ten years add up to the settlers the game counted.
9. **Compare.** The swipe and the years side by side. *Done when* rent in 1800 swiped against 1900 keeps the frame budget, and a sheet of twelve years opens in under a second.

## After 1.0

- Two maps side by side, each with its own camera and scenery.
- The post, and how old each town's news is, once [market.md](market.md) gives news a carrier.
- Who taught whom, once "Who knows how" lands ([goods.md](goods.md)).
- A measure the player writes: one over another, rent over wage, kept with the stacks.
- Every view by month.
- One colour for two quantities, on a square key.

The slice stays in [screens.md](screens.md), section 4.

## Left, once all nine were built

From 7 to 9: the great families' land shows in no game begun today, which has no great families; the sheet lays its twelve years on a scale of their own, not the legend's; the swipe compares the Colour row and the Towns row's discs, and the flows stay the clock's year's on both sides (the legend says so); the district goods' routes are laid by the Output view's spread, so a crop's paths from its fields are as rough as that spread; migration in a late year is a bundle of long straight arcs (being mended on `window-small`). From 1 to 3: the graph draws the Contours measure on no scale of its own yet; Market areas, Town growth, Residents, Deposits and Traffic are read by the graph from each year whole (`graph::reading`), market areas and town ground as land in km², and Trade, Routes, Migration and Works and pits say on the strip why they have no line; contours through figures that step at squares' edges run straight along them.

## The column made easier, 20 December 2026

Stella played on 20 December and found the map views "really hard to use". Read as a new player, the column was a list of twenty-two names, and once a view was on, seven rows of check boxes most of which said "none", three bases and four rows of chips; the good was stepped Back and Next through three hundred. My changes, in `overlay.rs` (`legend_card`, `GOOD_ASKS`, `GROUPS`):

- **Three questions of the good first.** Who makes it (a new stack: output by market area, the towns as discs sized by what they made, the figure under each name), Where it goes (the trade's arcs over the price) and What it costs (a new stack: the price, with the figure under each town's name). The good is the trail's, set by the goods list or the search.
- **Groups, and the rest folded.** The land (six views) and the people (five), then More views for the other eleven. A view of the folded part chosen unfolds them.
- **The key over the list.** A view chosen shows its name and the key of its main row above the list, so the next view is one click. The rows, the base and the legend's chips (range, scale, change, compare, unit) wait behind Layers; Done puts them away.
- **No Back and Next for a good.** They cannot reach three hundred goods. The good's name heads its three questions as a button that opens its card over the goods list (the goods window's, merged here): Made from and Goes into walk the chain with the map following, and the card's trail goes back to the list, its search, index and chain. The column's search finds a good by its name as it finds a view. G still steps on and Shift and G back. The kinds of ground keep Back and Next: there are 67 of them against 300 goods, and a step passes over those the region lacks.
- **The keys in the tooltips.** The head is Map, Cut and, with a view on, Plain map; M and C are told when the pointer rests on them.

Nothing of the stacks themselves changed, so every view of the list paints what it painted.

## A good's map, 21 December 2026

A playtester found the three questions of a good hard to read: Who makes it painted a town's whole market area one flat brown, the legends' figures had no unit, and Where it goes was the trade's arcs over the price, so it looked like What it costs. All three were paint on the land. Each question has its own form on a map, and the three now read as one picture: paint beneath, lines over it, discs on top (`stack::good_stack`, `overlay::GoodMarks`, `arcs::lay`, marks.rs).

- **Who makes it** is a white disc with an ink edge at each town that made the good, its area the town's output in the year. Nothing is painted on the land. Nearer than 40 squares (`NEAR`) the discs stand at the firms and pits instead, a town's output shared among its firms of the good by their capacity, and a pit's its own raising (`works_making`). A crop has no firms, and keeps its towns' discs.
- **Where it goes** is a line from each seller to each buyer, as wide as what went in the year where it leaves the seller and a fifth of that where it reaches the buyer, so its direction reads without an arrow. It runs along the way the core's paths took (the routes' trees, as the Routes view lays them), and straight where the record keeps no path. A ring at each town that used the good is as large in area as what the town's households, landlords, firms and farms bought (`Holds::used`, the books' seven columns of buyers). Discs and rings are on one scale, so a disc larger than its ring is a town that sends the good away.
- **What it costs** paints the price over each market area, as before, with the areas ruled round and the price under each town's name.

The column's three questions are boxes: any of them may be on with the others, and Layers still opens the rows. A good found by the column's search opens all three (`Answer::Whole`). Each form's key is under the good's name: the price's ramp, three line widths, three nested discs, each headed by its measure, its unit a year and the year shown.

**Sizes.** A disc's area is its figure, the year's greatest rounded up to 1, 2 or 5 times a power of ten drawn 24 pixels in radius (`DISC_MAX`), none under 3. A line's width is its figure, the year's largest flow rounded up drawn 12 pixels wide (`arcs::LINE_MAX`), none under 2; until today they were as wide as the square root, in squares of the map, so no legend could give their width. A line is turned to face the camera and laid as many pixels wide as its legend wherever it lies, near or far, and laid again when the camera has moved a fortieth of its distance. Its ink takes no haze, so a far line is as dark as a near one. Migration's arcs take the same widths. All four numbers are picked by hand, for the eye.

**Along the way or straight.** Both were drawn on planet 1 in 1900 for grain. Straight lines from seller to buyer were a tangle of some sixty crossing curves that buried the towns and their rings, and lines to towns beyond the region ran out over the sea. Along the ways, the same flows lie on the roads and railways they used: the network reads, the towns stay clear, and a road that carries many towns' grain shows darker. Lines along the way are kept. What they lose is the pair: where two flows share a road, the eye cannot follow either to its end, and the overlap darkens by the ink's sum, not by what passed (filed in the backlog).

**Wages over the year's spread.** Wages' colours were laid over thirty years' range, and under inflation the wage ran away from it so the land went one flat colour (an explorer's finding, 21 December). They are now laid over the year's own spread (`Range::Year` on the measure); 30 years and Whole run remain on the chips.

**Units.** A good's quantities are in tonnes where its unit has a mass ([units.md](units.md)), and in its own units where it has none (`measure::good_unit`). For the 122 products whose 18.1 kg is written in place of a mass, the tonnes are as made up as units.md says.
