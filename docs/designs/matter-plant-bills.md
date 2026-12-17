# Plant bills: what a works is built of, how long it stands, and its least size

This is the page for whoever builds W3 in [works.md](works.md), "Plant at its real size. Bills, least size and life from matter". It says what matter knows about plant, what reaches the game today, and what W3 has to add.

## What a bill is

A bill is one works as a source describes it: its goods (kilograms of stone, brick, iron, lead, timber and machinery), the hours to build and erect it, its life in years, the parts that last less than the whole (a winding rope, a stove's pipes, a mill's machinery), its make a year, and the least such works at work in its time.

`plant_bills::compute` divides the goods and hours by the make, so a `Bill` (`crates/isostate-matter/src/plant_bills.rs`) is for each unit of the row's own good made a year. A part that lasts less than the works is provided as many times as it wears out in the works' life: a rope of two years in a colliery of fifty is provided 25 times. Each part then wears at its own rate under one life.

The fields of `Bill`: `key`, `goods`, `build_hours`, `life_years`, `least` and `estimated`.

**Least size** (`least`) is the smallest such works the source shows at work, in units of the row's good a year. Below it a works cannot be built smaller. It only gets idle. This is the number works.md's three sizes rest on: a step whose least size needs under about twenty hands is counted, a larger one is named.

**Life** (`life_years`) is how long the works stands. Where a source gives a yearly rate of depreciation, the life is one over the rate. Matheson (1910) gives 5 per cent for blast furnaces (20 years), 3 per cent for factory buildings (33), 4 per cent for buildings of rough usage (25) and 7.5 per cent for machinery (13.3).

**Finding a row's bill.** `bill_for(m, d, pr, r)` takes a row's kind (`kinds.rs`) and, among that kind's bills, the most narrowly refined one that fits the row: by template, material made, class, a piece of the name, or a key needed. `key_for` gives the key, `good_of` finds a bill's good in a menu, and `unsourced` checks that every line carries a source or a reason.

## Nothing counted twice

A bill leaves out what its rows already take as goods: a furnace's refractory lining above 1000 C (`prod:furnace:<band>`), the engines, wheels and horses whose work the rows buy (blowing, winding, pumping, stamping, driving a mill), the carts and wagons that bring ore and coal, a well's boring, and the fitting hours of machinery, which are inside `prod:machinery:*` already ([matter-machines.md](matter-machines.md)). The winding drum, headgear and ropes stay on the colliery's bill, and the stamps' frame on theirs. The split between work bought by energy and a works' own plant rests on the decision of 11 December 2026, made by Claude in planning matter's route. Stella may overrule it.

## Where the numbers are

**`crates/isostate-matter/data/plant.toml`** holds 18 bills over 11 of matter's 51 kinds of process. Each number has its source and page, or says why it is estimated. The head gives the conversions (long ton, short ton, perch, densities from `data/materials.toml`) and how money for labour became hours. The sources, each with its full reference and address there:

- Frederick Overman, *The Manufacture of Iron* (1851): the charcoal blast furnace, coke ovens.
- William Truran, *The Iron Manufacture of Great Britain* (1863): the coke blast furnace and its hot-blast stoves, the puddling furnace and forge.
- John C. Trautwine, *The Civil Engineer's Pocket-Book* (1904): rates of laying and quarrying, a day's wage.
- Ewing Matheson, *The Depreciation of Factories, Mines and Industrial Undertakings* (1910): lives.
- Caleb Pamely, *The Colliery Manager's Handbook* (1904): the colliery.
- Edward Dobson, *A Rudimentary Treatise on the Manufacture of Bricks and Tiles* (1850): the brickworks.
- George Lunge, *Sulphuric Acid and Alkali*, vol. 1 (1879): the lead chamber.
- John Percy, *Metallurgy: Fuel; Fire-clays; Copper; Zinc; Brass* (1861): the copper works.
- James Montgomery, *The Cotton Manufacture of the United States* (1840): the cotton mill.
- Robert H. Richards, *A Text Book of Ore Dressing* (1909): the stamps.

Five bills are sourced: the charcoal blast furnace, the coke blast furnace with and without hot blast, the brickworks and the lead chamber. A bill counts as sourced only where its make is read and the line carrying most of its mass is read whole. The rest are estimated, six of them copied from the nearest sourced bill by a rule written at the foot of the file before it was applied (lime, the other ceramics, salt, alkali, the other heavy chemicals, steelmaking). Kinds with no bill (40 of 51) keep their stated plant hours.

**`crates/isostate-matter/data/plant_trials/`** holds eight trial bills for single methods of the game, in the hand file's `[[plant_bill]]` form (`compile::PlantBill`): `brick_clamp`, `clay_shaft`, `renewed_shaft`, `dry_stack`, `field_kiln`, `stone_mill`, `spinning`, `hand_breaking`. Each gives a make a year, materials in kilograms, an estimate and what it leaves out. A trial may also give `min_capacity` (the smallest first plant, in monthly units of the game's good), `renewal_kg_per_kg` (material used up a kilogram of product) and `hand_breaking_h_t`. The compile takes them with `--plant-bill FILE`, and `tests/compile.rs` reads them.

## What matter does with a bill

Under `p.era.plant` (off by default), `plant.rs` makes a product `prod:plant:<key>` for each bill: the plant of a works able to make one unit of its good a year, worn for a year. Its one row takes the bill's goods and building hours over its life. A row with a bill then takes one unit of that product for each unit of its good, in place of its stated plant hours, and pays interest at `p.era.r` (0.06) on the bill's value as hours (`plant::charge`). The carry (`plant::Carry`) keeps the plant standing from decade to decade and adds only what growth needs. Where a decade's output is less than one least works, a factor above one makes each unit carry more plant, damped from decade to decade.

## What the compile writes today

For a method whose row has a bill (or a trial), the compile (`compile.rs`) writes `capital`: the bill's goods folded into the game's goods, for one unit of monthly capacity. And no more:

- **The hours are dropped.** The hours to build and erect, and the hours of working the bill's materials into the game's goods, are listed in a comment as left out, because the core's plant is goods. For the charcoal furnace the compile's own note (`data/worlds/matter/content.toml`) leaves out 9.4 hours a unit of monthly capacity. At the content's wage of 2.5 a hand-month that is about 0.11. The goods written for the same furnace in `data/matter/content.toml` are worth about 0.02. So the written plant is about a sixth of the bill.
- **Life and least size do not reach the core.** They go only into that comment and the compile's sidecar ("step 5 (a plant's life and least size)"). The core wears all plant at one rate, `depreciation` 0.04 a year, and asks a return of `hurdle` 0.12 (`params.rs`).
- **The least size is off.** `min_capacity` comes only from a trial, and the core uses it only under `works.whole_plant`, which the game's rules leave off (`WorksParams::game`).
- **Most methods have no bill from matter at all.** The 264 goods of the export got their plant from a formula outside git: at most six loads of tools, plus lumber or machinery and bricks ([goods.md](goods.md)).

### Why plant costs next to nothing

goods.md reports that in 1800 a brickworks returned 120,511% a year. The game's brickworks is not Dobson's yard. Its plant is the `brick_clamp` trial: 18 t of rough timber for a shelter, for 4,381 t of bricks a year, with the clamp itself built of the green bricks being fired. In `data/matter/content.toml` that is `capital = { timber = 0.0493 }` a unit of monthly capacity. At the opening prices (timber 0.0297, bricks 0.00606) the plant behind a works making one load of bricks a month is worth about a quarter of one load's price. Any margin at all is then a return of hundreds of per cent a year on the plant, and once prices move it runs into the thousands. This reckoning is Claude's, from the content's own numbers. The same causes hold more widely: plant written without its building hours, sourced bills only for a few kinds, a formula for the rest, and raw goods priced near nothing at the land.

## What W3 must add

1. **A bill for every step that has plant,** through the honest goods compile ([goods.md](goods.md), piece 3). The 40 kinds with none, and every method from the export, need one, read or copied by the file's rule and marked.
2. **Building hours as part of the plant.** Either the core's plant takes builders' hours as an input, or the compile writes them as a good (building work) that a works buys while it rises. Without this, plant stays a fraction of its real cost.
3. **Life by method.** The core's one `depreciation` gives way to each bill's life, and each part wears at its own.
4. **The least size in the content,** in units the core reads, and turned on in the game. It sets the line between shops that are counted and works that are named (W2), and the cost a unit of a step asked for below its least size (W6).
5. **Time to build.** A bill has no time to build today. W3's test is that a power station takes years. A field for months to build, with its source, is to be added to `data/plant.toml`, and the works paid for as it rises.
6. **One rate.** Matter charges interest at 0.06, the core asks 0.12. W4 sets one rate from savings and borrowing.

Done when, from works.md: no return over 100% lasts five years, and a power station takes years.

## Weak places to know

- Sources give a works' dimensions and make far more often than its weight or hours. A bill is a drawing worked into kilograms by matter's densities, and its hours are matter's own building rates (masonry 12 hours a tonne, metal 25, timber 30), marked estimated.
- The copper works' estimate (Percy counts 35 furnaces for 473 tons of copper but weighs none) carries almost all of the charge wherever it is used. It is the first bill to read against a source.
- Every sourced bill is of 1850 to 1880. A works of 1900 (a coke furnace with Cowper stoves, a steelworks, a contact-acid works) is missing.
- The dressing floor's unit is the ore it handles, not the concentrate it gives. A bill whose unit is a row's input does not fit `prod:plant:<key>` a unit of good.
- The bills are mostly stone and brick, with little iron. Building more works moves masonry more than iron.
