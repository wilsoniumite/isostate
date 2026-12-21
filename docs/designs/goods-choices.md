# Every number a person chose in the goods

The game's goods are written by one command, `cargo run -p isostate-matter -- compile` (`crates/isostate-matter/src/export.rs`), from matter, the game's tree (`data/content.toml`, `data/tasks.toml`) and two files of choices: the compile's hand file, `crates/isostate-matter/data/hand.toml`, for the tree's 30 goods, and the export's, `crates/isostate-matter/data/choices.toml`, for everything else. Each choice there says why. This page lists them so they can be counted and, one by one, replaced by a cause. [RULES.md](../RULES.md) points here. Written 18 December 2026 (honest-goods).

What is **not** chosen: each good's recipe (matter's first row that makes it, folded down to the world's goods), its hours and their classes, its heat, the ground it digs, its mass, its plant bill (the goods of matter's bills for every row the works runs; their hours of erection are counted and left out, below), and its price (the cards' cost recursion at the game's wage). Which goods are markets follows a rule: every good upstream of a picked one that two works or more buy ([goods.md](goods.md), "What a good is").

## The compile's hand file (`hand.toml`)

| Number | Value | What it does |
|---|---|---|
| `margin` | 0.03 | a base price is its cost over one less this (the core's target margin) |
| `wage` | 2.5 a hand-month | the wage every price is reckoned at |
| `hurdle`, `wear` | 0.12, 0.04 a year | the charge on plant in a price |
| `standing_timber_t_ha` | 118.57 | a full cell of woods |
| `works_capacity` | 500,000 | places for works |
| `fold_depth` | 24 | how deep the compile folds |
| `per_unit` | machinery 21.8, gas 3.88, electricity 927.7 | matter's units in one of the game's, where it has no mass |
| `delivered_h_t` | timber 85.26 | timber's price at the road, hours a tonne (Clark) |
| `[good.*]`, `[method.*]`, `[sector.*]` | 30 goods, 51 methods, 7 sectors | which of matter's goods and rows stands for each of the tree's |
| `[measured.*]` | 7 sectors | the game's own 1750, measured (not chosen, but taken by hand from an old run, with six great families the game never had); the farm's, pasture's and meadow's L/lam no longer set their A (the rows' own hands a square do), their f and mult still do |
| `count` of the clay methods | brickworks, continuous kiln, potbank, cement works: haematite and quartz as clay; pottery works: haematite | brick earth is dug with its sand and its oxide of iron in it (from memory: a sandy clay with some five per cent of it); matter's brick is clay, quartz and haematite, which the compile had folded to the iron mine and the quarry ("The wage", below) |

Plant trials (`data/plant_trials/`, named by `choices.toml`'s `[base]`): each file's materials and its year's output are estimates with sources in their comments. Mended on 18 December 2026 because the export refused them, each by putting back as goods the parts its estimate had left out: `clay_shaft.toml` and `renewed_shaft.toml` (the bloomery: bellows of 20 kg of lumber and a shelter of 300 kg of timber), `hand_breaking.toml` (the limestone breakers: a lean-to, riddles and a barrow, 300 kg of timber and 20 kg of lumber), `dry_stack.toml` (the charcoal furnace: a water wheel and great bellows of 6 t of lumber and a casting house of 10 t of timber), and the new `glass_cone.toml` (the glasshouse: a brick cone of 390 t over 50 t of firebrick, 200 t of glass a year). The trades' files (`data/trades/`) choose each good's mass a load, its decay and its colour.

**Plant.** The core's plant is goods, and its one good of building work is masonry: a unit of it is about 48 kg of stone and lime laid. Hours of erection taken as building work therefore became stone (200 hours of putting up a bloomery's hearth and bellows came to 9.5 t of stone a load of monthly capacity), were counted twice where a trial's materials were also bought, and tied every works to the lime kiln, so that a colony with no lime could put up nothing (tried and given up on 18 December 2026). So no bill's hours of erection are in the plant: each card's comment in `data/matter/content.toml` says how many were left out. What a works costs to put up is short by those hours until the core can buy work as plant (a want for the core).

## The export's choices (`choices.toml`)

| Part | What is chosen |
|---|---|
| `[base]` | which trades, plant trials and fixed bills the compile takes (the foundry trial's), and that grain is cereal alone |
| `[opening]` | the 36 compiled goods' opening stocks: measured on the foundry world on 16 December, kept by hand because no command in git measures them again |
| `[load]` `kg` 18.1 | a load of a material weighs a grain load; a thing's load is as many as weigh that, at least one |
| `[load]` `fold_depth` 28 | how deep the export folds |
| `[load]` `massless_hours` 1.0 | a load of a good with no mass is what an hour of work bought in its first decade |
| `[load]` `decay` 0.004, `food_decay` 0.04 | the share of a stock lost a month |
| `[load]` `stock_months` 2 | a works whose own row matter has no plant bill for, a trade of the hand, holds two months of its inputs as plant (the core's merchants' `price_target_months`); matter's generic plant charge is not taken |
| `[load]` `tool_months` 1 | every works holds its hands' tools, worth a month of their wages, beside its bills (an estimate: a journeyman's chest or a weaver's loom) |
| `[load]` `shop_hands` 2, `factory_hands` 16 | a works' usual size where no source names its least works, in hands at its A0: a shop of the hand (no plant bill, worked by hand) of 2, else the least factory of 16, from Atack, Bateman and Margo (2008), pp. 185-187 ("The least works in hands", below). Until 21 December 2026 `least_k0` 2, `most_k0` 3,200 and `usual_value` 450 hours' worth |
| `[[pick]]` | the finished goods: about 140 keys by the need each serves (wares, clothing, shelter, implements, comfort, table) and the two machines works and carters buy |
| `[skip]` | goods never made markets: land, the soil's nutrients, explosives, nuclear fuel, medicines |
| `[[land]]` | hay grows on a meadow, competing with grazing |
| `[field]` | the field each of matter's 62 deposits and 7 other sites lies in (ore, coal, water, sea, land, wood) |
| `[label]` | 46 labels where matter's own name reads badly |
| `[need]` `quote` | a load's worth to a household, its price over the need's quote: shelter 0.06, implements 0.8, comfort 3.3, wares 1.3, clothing 1.8 |
| `[need]` `ration_mcal` 49.232 | the Mcal of a ration of the staple |
| `[food]` | Mcal in a load of meat 45.25, milk 11.765, preserved meat 48 |
| `uses` (no table) | an unknown works of matter's is found, after history's year, while the region makes the good of its group's practice (machinery, electricity, cloth, iron or tools): named, never counted. Until 19 December 2026 `[discover]`: 8,000 loads of machinery or 15,000 of its practice, times one more than its parents |
| `[refuse]` | the checks' slack: mass 2 per cent; a return in 1750 between -50 and 300 per cent a year (200 until bricks were made of brick earth: the glasshouse then returned 279, of which 263 points are the core's three per cent margin on glass worth seven times its plant a month) |
| `[[group]]` | the Markets screen's groups |
| `[[task_use]]` | the steam hoist's and the lorry's place in the tasks' table (2bfe20f6's numbers), and the ideas their works wait on |
| `[[idea]]` | the ideas each of the tree's 48 ideas in the game and medicine's three waits on, read from history, each with its source: the central station on the dynamo, the lamp and the high-pressure engine (Pearl Street, 1882); the alkali works on sulphuric acid, matter's lead chamber (Leblanc, 1791); the germ theory on the gasworks and the tree's soda glass works; antibiotics on the germ theory and the central station; modern medicine on antibiotics and the vacuum tube works; and so on. Thirteen name the goods of their practice instead or as well (`uses`: coal and iron for the coke furnace, crucible steel and the engine works, coal for the potteries, cloth for the mule and the mill, tools for edge tools, grain and tools for husbandry, grain for farm machinery, iron for Bessemer, bricks for the continuous kiln, coal and stone for the canal, timber for managed woodland). The export writes them as parents and goods, refuses a count, a good the game lacks, a parent that is no idea of the game or one known in 1750, and an idea that waits on nothing (the medicine piece's `[[medicine]]`, 19 December 2026, widened the same day; the schedule, the same evening) |
| `[hand]` | what a person has to make a thing with at home (docs/designs/supply.md, piece 2): a hearth to 1,200 C, matter's own bloomery's heat under bellows; the hearth's crafts among matter's keys (the bellows, refining by fire, the cupel, mercury, the home's own hearths), every other key being a machine's, an engine's or a works' process; and the work of a wheel, a windmill or a horse done at matter's row for a person's work. A row asking no more is a hand's way, written to `data/matter/by_hand.toml` with its tools and no plant bill or least size (19 December 2026) |
| `[history]` (written, no choice) | the export writes every idea's history's year from `data/abroad_history.toml`, else matter's row, else the tree's `target` (designs/schedule.md). Science's lag, `[lag]`, 27.69 years from parent to child, went with it |

## In matter's own code

`WHEAT_YEAR_H_T`, 330 hours a tonne (`crates/isostate-matter/src/living.rs`): the farm's year beyond the field's work for wheat by plough and sickle. Sized first on Clark's 250 bushels of wheat-equivalent a male farm worker in 1850 (245, 441 hours a tonne in all); since 19 December 2026 on 1750, at 1.21 times 1850's hours a tonne: Allen's output a day of farm work, 1.81 in 1850 against 1.50 in 1750 (Allen 2005, Table 15, read). The sources read put that rise between 1.10 (Clark 2002, Table 5) and about 1.65 (Apostolides and others 2008, as quoted); taking Allen's, because matter counts hours, is a choice. A method with machines carries it in the proportion its own hours a tonne stand to the sickle's (`year_h_t`): 66 hours a tonne by reaper and thresher, 11 by tractor and combine, since those machines took over the flail's and the cart's work. The fault it keeps: the figure averages the farm's livestock work too, which the pasture's rows count again.

A land sector whose row takes farmland (farm, pasture, meadow) has its A set at the row's own hands a square (`compile::hands_a_square`: the square's hectares over the farmland a unit takes with its folds, times the row's hours), with the field and multiplier of `[measured.*]`; the other land sectors keep the measured L/lam. Before 19 December the farm's A was set at the empty start's 10.7 hands a square, where the row's own is 84.

## What follows by rule

A works known in 1750 that nothing known in 1750 buys from (no works, no household need, no buyer outside) waits for its first buyer's idea: cobalt, whose only buyers here are hard metals and batteries, is not smelted in 1750. Gold and silver wait too, because the goods give them no eighteenth-century use (coin, plate, jewellery): a want of the picks. It is found with that buyer, and so it is not also among the buyer's parents: copper drawn into wire, old know-how, is made for sale once the telegraph buys it, and the telegraph does not wait for it. Until 19 December 2026 it did, and nine such rings (copper wire and the telegraph, limestone and lime concrete, nickel and the automatic machine, gold and the integrated circuit among them) waited on themselves: 71 ideas were never found, in them or behind them: the dynamo, the central station, glass, concrete and the motor car. The export now refuses any ring of parents (`export::no_wait_in_a_ring`).

## What the checks refuse

The export stops, naming the good, on: a good with no maker or no buyer; a card whose output weighs more than its inputs, the air and water it takes and the ore it digs; a recipe that lost an input on the way; a raw good with no ground, or ground whose field `[field]` does not name; and, for a works known in 1750, a return on its plant outside the band, or a loss where the works prices its good (a dearer method known beside it, the finery beside the bloomery, opens no works then and earns nothing).

## The metals (18 December 2026, after the review)

Landfall made 70 of 100 goods by 1800, short of the whole-game test's three quarters, because no lead, tin, zinc, antimony or refined iron was smelted, nor any bronze, brass, pewter, tableware, iron wire or hand press made of them. Their cards carried matter's bills of today's plant: a colliery's two brick-walled shafts of 300 m with steel ropes and winding machinery, a stamp mill of the Homestake's with concrete mortar blocks, and the copper works of 1775 for every kilogram of each roasting and smelting row. Concrete (Portland cement) is not known until the 1830s, so no works with a stamp in its chain could be put up at all, and the quartz of lime brickwork came through a stamp too.

Mended in matter (`crates/isostate-matter/data/plant.toml`, `src/plant_bills.rs`):

- **The mine of 1750**, `underground mines:shaft and whim`: two shafts of 60 m timbered in sets, a horse whim and shears, hemp ropes and iron-bound kibbles, a lift of bored pump trees; a thousand tons of ore a year. It fits rows no deeper than 100 m (`deepest_m`, a new refinement: a whim's reach). Every line is an estimate and says so; no source on the eighteenth century's mines was opened.
- **The stamps of 1750**, `crushing:timber stamps`: an oak lifter shod with an iron head, its share of the frame and the coffer; three quarters of a ton a head a day. Estimated likewise.
- **Which bill a works takes** (`plant_bills::bill_at`, used by the export): of the bills that fit its row, those whose every good has a maker in the card's own decade, the most narrowly refined, and of those the cheapest at matter's prices then. A cause, not a date: a mine of 1750 is timbered because concrete and wire rope are not made, or cost more. Matter's own plant pass still takes `bill_for`, the first that fits.
- **The copper works by its charge**: its bill is now divided by the 4,732 tons of ore it smelted, not the 473 of copper, so that a chain of roasting, smelting and refining takes the works about once for the ore it smelts; lead's three rows had taken some thirty times the furnaces a lead smelter had. The alkali works' copy of it, which had taken a tenth for the same reason, now takes it whole.

After: landfall 91 of 102 by 1800 on planet 7, every metal above made; the settled start 94 of 111 by 1775. Still unmade at landfall: gas, electricity, electricals, oil, fertiliser (main leaves them unmade too), calcium carbonate, aluminium, porcelain, a furnace lining of 1,400 C, twenty- and forty-storey floors.

## The other ways (21 December 2026, ores-and-metals)

The export wrote one card a good, matter's first row, so a metal history won from five ores came from one, and a region without that one ground never made it: 116 of 246 goods were never made in earnest on planets 1 and 7 (the late-industry report of that day). Now `choices.toml`'s `[[way]]` writes further methods for a good the export already makes (`make_<good>_<name>`): matter's row for the good, with the goods named in `fold` made by the rows named there in place of the cheapest. The ores a way takes are dug by mines of their own, as every ore is. Its year is the first of matter's decades whose know-how allows its rows, or history's year from its source (`year`) if that is later; a way of a good whose first card waits for its first buyer waits with it. Each way's source is written above its method.

What the kept planets' regions hold (`globe_areas -- 1-8 --grounds`): the volcanogenic massive sulphide ("copper and zinc"), bauxite and salt are on all eight; the platinum reef on none; cryolite on 2, 3 and 4; lead and zinc on 1, 2 and 5; tin lodes on 1 to 4 and 8, tin placers on 1 to 4; gold placers on 1 and 3 to 6; gas on 1 to 4 and 8; fluorspar on 1 to 5. The ways:

| Way | Ground | Year | Source |
|---|---|---|---|
| Lead from the massive sulphide's galena | copper and zinc | 1750 | Wikipedia, "Volcanogenic massive sulfide ore deposit" |
| Zinc from its blende, floated, roasted and distilled | copper and zinc | 1910 (flotation) | the same, and "Zinc smelting" |
| Gold from its free gold, and gold washed from placers | copper and zinc; gold placer | with the first gold card (its first buyer) | the same; the placer picked by hand |
| Platinum washed from the gold placers | gold placer | with the first platinum card | Wikipedia, "Platinum" |
| Tin streamed from placers | tin placer | 1750 | Wikipedia, "Cassiterite" |
| Aluminium by sodium (Deville) | bauxite, salt | 1940 (matter's sodium cell and argon) | Wikipedia, "Deville process" |
| Aluminium in the cell on cryolite made from fluorspar | bauxite, fluorspar, oil | 1870 | Wikipedia, "Hall-Heroult process", "Cryolite" |
| Sulphur from natural gas (Claus) | gas | 1883 | Wikipedia, "Claus process" |
| The game's oil (heavy oil) distilled from crude, beside oil from coal | oil | 1860 (matter's still) | Wikipedia, "Oil refinery": Kier's at Pittsburgh 1853, Ploiesti 1856-57 |
| The game's gas (methane) from a gas field, beside gas from coal | gas | 1860 (matter's gas plant) | from memory: Fredonia 1821, Pittsburgh's piped gas of the 1880s |

A way may make one of the tree's goods (21 December 2026, survey-deep): `oil` stands for matter's heavy oil and `gas` for its methane, so the way names matter's good (`cpd:C16H34`, `cpd:CH4`) and the export writes `make_oil_crude` and `make_gas_natural` beside the tree's oil from coal and gasworks. Until then the tree's oil came from coal alone ("On this island it comes from coal", hand.toml, written for the island, which had no oil in its ground), and an oil field's crude had no buyer before the aluminium works. The same day lamp oil (matter's kerosene, `cpd:C12H26`, labelled "Lamp oil") became a household's ware beside tallow and beeswax, the light a house bought: matter's refinery row, its other cuts split off by value. The kerosene lamp of Lukasiewicz, Lemberg, 1853 (Wikipedia, "Kerosene lamp", read 21 December 2026). Matter's still is cheap in hours (0.25 a load of lamp oil, 0.19 of oil), its crude dug at the oil field mine's 0.07 hours a load: no source on an 1860s still's hours was opened. The export's check of a works' return in 1750 now prices heat at the cheapest fuel some sector or works known in 1750 makes: with the refinery written, oil's price by the cards' recursion fell below coal's heat, and the check read the brickworks and the glasshouse as burning it in 1750.

Picked by hand: the zinc and sodium ways take their low heat from coal, as the first cards do, where matter's cheapest heat of their decade is natural gas; the sodium of the molten salt's cell stands for Deville's chemical sodium. Not done: sulphuric acid from pyrite (making the massive sulphide's pyrite a valuable mineral, with a reaction burning it, moved sulphuric acid's first decade from 1860 to 1910 and the acids behind it later still, untraced), lead and zinc from the lead-and-zinc-in-limestone ore (the same ground as the sediment-hosted ore, so it reaches no new region), and copper from the massive sulphide (every kept region has a copper ground).

## The usual size (18 December 2026)

A works' usual size (K0) was matter's least works for its own row, where its bill gave one, and was held under `most_value`, 2,250 hours of output a month at the game's price: a cap. Its reason was that matter's least works were "today's". Traced, they were not: `plant` divided the bill's least works, a year's output, by a month's, so that every least works was twelve times its source's. Mended, and the cap taken out. Taken out alone, with no other change, landfall made 72 of 103 goods and the settled start 84 of 108: the least works that remain too large are estimates (one furnace of the copper works taken for a tin smelter; a brick moulder's yard copied for a pottery). So the rule now: the usual size is the least works a source names at work in its time; where the least is estimated or copied from another kind's bill, nobody saw that works, and the card takes the usual rule, as many loads as are worth `usual_value` (450) hours at the game's own price. That rule had read matter's price of the first decade, which for a floor of a house was a twentieth of the game's. No number was added; `usual_value`, `least_k0` and `most_k0` stand as before (above), and the cap is gone.

## The wage (18 December 2026)

Landfall's real wage in 1800 was 0.42, 0.07 and 0.04 of 1750's on planets 1 to 3. Main falls too, on the same planets 0.30, 0.25 and 0.15, so the fall is not this branch's alone. Traced on planet 3, the harbour town, month by month (a probe kept out of git): the real wage is the wage over a price index of 1750's basket, of which shops and trades (`services`) are 27 per cent and stone 16. Services' price over the wage rose from 2.3 to 88 by 1800 (main: 7.6 to 180) while their works' plant wore away: 352 loads of capacity in 1751, 50 in 1790, with 3,000 on order and never delivered. Their plant is bricks. The brickworks stood at a tenth of their capacity from 1778, because they bought iron ore, which the iron works took: matter's brick is clay, quartz and a twentieth of haematite, and the compile had folded the haematite to the iron mine and the quartz to the quarry. Brick earth is dug with both in it. Mended in the goods: the brickworks, the continuous kiln, the potbanks and the cement works count them as clay (hand.toml, `count`), and bricks cost 44 per cent less, no longer carrying the hand-sorting of sand and the dressing of iron ore.

After, landfall's real wage in 1800 is 0.50, 0.84 and 0.38. What is left lies outside the goods, in first-money's files, named and not touched: plant ordered is delivered behind the month's other buyers and at the pace's share (`econ.rs`, `capacity_orders`), so that while bricks are short a works' plant wears out faster than its orders arrive and the nominal wage halves in the colony's first twenty years on every planet; and on planet 3 every hand loom of the harbour town closed within two years about 1768 (`firms.rs`), cloth then cost 38 times the wage, and the looms came back slowly for want of tools (the smithy's tools at 85 times the wage).

## Crops (18 December 2026, piece 5)

What each crop asks of a year is FAO's EcoCrop, row by row, with its EcoPort code (`crates/isostate-matter/data/crop_climate.toml`, read from the OpenCLIM project's copy of the database): its season's warmth, its year's rain, its killing frost and its varieties' seasons. Not chosen. The crop stands for the mean of its quickest and slowest seasons, as DIVA-GIS reads it. What is chosen:

| Number | Value | Why |
|---|---|---|
| the season's warmth | the run's mean temperature against EcoCrop's range, where DIVA-GIS judges each month and takes the worst | EcoCrop's temperatures are the growing season's mean, and a cool April is made up by a warm July: month by month, England's wheat would fit poorly, where it gave 20.8 bushels an acre in 1768-71 (Clark 2002, table 9, after Turner and others 2001). Until the second round of 18 December the run was the quickest variety's alone, so maize and millet ripened in any two warm months and England grew maize |
| which cereal a square sows | the one that brings most, its fit times its price a bushel against wheat's | a farmer sows what pays: Clark's English prices of 1750 to 1769, shillings a bushel (Clark 2004, the Global Price and Income History Group's file of it): wheat 4.46, rye 3.07, barley 2.33, oats 1.68, so rye 0.688, barley 0.523 and oats 0.377 of wheat. England sold no maize, rice, sorghum or millet: theirs is taken as wheat's. Each yields as many bushels as wheat where its year fits as well, which undervalues barley and oats, whose bushels were lighter and more an acre |
| `NIGHT_BELOW_MEAN_C` | 5 °C | the planet gives a month's mean only: a month's nights for the killing frost, half a usual day's swing of 10 °C |
| each cereal's grain | wheat's, where its year fits it as well | matter's grain is wheat's; no source opened gave maize's, rice's or the millets' yields before 1900 beside wheat's |
| hemp's row | EcoCrop's *Cannabis sativa* ssp. *indica* (4127) | the database has no other hemp; fibre hemp is the same species |
| cotton's yield | matter's row at 0.2 t of lint a hectare | about the American South's of the 1870s, from memory and unchecked |
| flax's and hemp's yields | matter's rows at 0.6 and 1 t of fibre a hectare | from memory and unchecked |
| the fibres' A | the farm's measured 1750 (`[measured.farm]`) | their fields share the farm's soil, slope and silt |

Until this piece, corn was one crop read against England's year (Lieth and Box's growth from the water used, ripening from 600 to 1,100 degree-days), and cotton and hemp were made by works with no land at all; flax was folded into the cloth it made.

## Fish (18 December 2026, piece 5)

Matter's row "catch fish from boats off a shore or a bank" (`living.rs`): fresh whole fish, three quarters water, a fifth protein, a twentieth fat. A load is worth 12.67 Mcal at the table (0.7 Mcal a kilogram of whole fish). The fishery's A is the iron mine's measured 1750, as every mine's is.

| Number | Value | Why |
|---|---|---|
| hours a kilogram landed | 0.2 | a Dutch herring buss of 18 to 30 men was reckoned at 100 lasts of herring, a last about 1,000 kg, for a summer of three voyages over four months (Tobias Gentleman, 1614, in Wikipedia's "Herring buss", read 18 December 2026): 24 men, 4 months of 208 hours, 100 t. A reckoning made to raise money, not a buss's books |
| the sea's stock, `SEA_T_KM2` | 48 t a km² | the North Sea's catch in 1995, 3.5 million tonnes of fish and shellfish over 570,000 km² (Wikipedia, "North Sea"), 6.1 t a km² a year, taken as the most the sea yields, a quarter of r times the stock unfished: 4 × 6.14 / 0.51 |
| the stock's growth, `REGROW` | 0.51 a year | FishBase's prior r for the Atlantic cod, 0.51 (95% from 0.34 to 0.76, from 66 stock assessments; fishbase.se, read 18 December 2026), for every water's fish |
| the reach, the lakes' and rivers' stock, the least stock | 10 km, 30 t a km², 0.02 | estimates, none read from a source ([rules/fish.md](../rules/fish.md)) |

Until the second round of 18 December the hours were 0.3, the sea's stock 20 t a km² and r 0.5, all from memory.

## The least works in hands (21 December 2026, least-sizes)

The usual rule (450 hours' worth of a row's output a month) held the least works of 204 of the 255 rows under one hand at their least size: a Bessemer works, a gasworks, a motor-car works and a chip works each of a tenth of a hand, the machining rows (clamped at 2 loads) of 570 to 890. A least works is a number of people before it is a number of loads, so where no source names the plant the export now counts it in hands, at the skill it is found with (`compile::Sizes`), and K0 = hands × A0 / (1.8 × labour a unit).

- **A shop of the hand, 2 hands**, where matter has no plant bill for the row and a person can work it with hand tools and a hearth (`hand_way`): "the entrepreneur and perhaps an assistant or two" of Sokoloff's artisan shop, and the plough shop where two men made a plough in 118 hours (J. Atack, F. Bateman and R. A. Margo, "Steam power, establishment size, and labor productivity growth in nineteenth century American manufacturing", *Explorations in Economic History* 45 (2008), pp. 185, 187; read 21 December 2026).
- **The least factory, 16 hands**, for every other row: the same paper's line, after Sokoloff, between a factory and a shop, "16 or more employees" (p. 186). It is a floor, the least factory, not a typical one: an 1880 cotton mill held 228 hands on average and a woolen mill 43.5 (U.S. Census Office, *Report on Manufactures, Part III*, 1895, pp. 3-4 and 50, read through a reader on 21 December 2026).

Where a source does name the plant it stands: the row's trial plant (`data/plant_trials`, unless its output is from memory, as the glass cone's is), or its bill's least where the source is opened and nothing in it is estimated. An estimated least was tried and refused: Percy's copper-works furnace, taken for a platinum works, made a least works of 231,000 hands. The game's own rows (the compile's) take K0 the same way since this day; until then they kept today's, so the textile mill's least was a sixteenth of its own bill's (Montgomery's Shetucket factory, 1,650 spindles: now about 43 hands at a skill of one, beside the census's 43.5 for a woolen mill of 1880).

## Where it stands (18 December 2026, after the metals, the usual size and the wage)

The whole-game test on planet 7: landfall 91 of 102 goods by 1800, the settled start 94 of 111 by 1775 (before these mends 70 of 100 and 92 of 110; main 152 of 185 and 159 of 197). The golden hashes move, as they must with new content: refreshed at the end, after merging origin/main, with `ISOSTATE_GOLDEN_WRITE`.

`isostate-core report --seeds 1-3 --start both --end-year 1900`, planets 1, 2 and 3, before these mends and after:

| | before | after |
|---|---|---|
| settled, people 1800 | 219,401; 228,728; 228,532 | 218,949; 225,535; 227,964 |
| settled, people 1900 | 362,438; 311,692; 261,053 | 384,930; 304,937; 292,853 |
| settled, real wage 1800 | 0.47; 0.43; 0.36 | 0.41; 1.09; 0.43 |
| settled, real wage 1900 | 5.35; 3.10; 4.42 | 3.94; 3.40; 4.41 |
| settled, wage in grain 1750 / 1900 (history 8 to 10 / 40 to 55) | 11.8, 10.2, 13.1 / 194, 161, 234 | 11.6, 9.8, 13.0 / 187, 163, 227 |
| settled, food's share 1750 / 1900 (history 50 to 70 / 35 to 60 per cent) | 19, 22, 17 / 3.8, 4.4, 3.4 | 19, 22, 17 / 4.2, 4.6, 3.8 |
| settled, hands on the land 1750 / 1900 (history 40 to 50 / 8 to 15 per cent) | 25, 25, 25 / 27, 35, 29 | 25, 26, 24 / 28, 37, 31 |
| landfall, people 1800 | 66,839; 68,760; 71,122 | 72,358; 86,464; 53,798 |
| landfall, people 1900 | 853,914; 1,354,604; 1,101,235 | 705,633; 1,325,867; 702,906 |
| landfall, real wage 1800 | 0.42; 0.07; 0.04 | 0.50; 0.84; 0.38 |
| landfall, real wage 1900 | 2.47; 0.26; 0.58 | 1.37; 0.85; 1.53 |
| landfall, wage in grain 1750 / 1900 | 22.2, 20.1, 27.5 / 117, 34, 53 | 22.4, 18.7, 27.2 / 139, 64, 87 |
| landfall, food's share 1750 / 1900 | 15, 16, 13 / 10.1, 14.4, 10.4 | 14, 15, 12 / 7.3, 11.0, 9.5 |
| landfall, hands on the land 1750 / 1900 | 18, 21, 20 / 26, 34, 25 | 17, 21, 20 / 33, 25, 23 |
| goods made 1750, settled / landfall | 79, 74, 81 / 65, 65, 64 | 82, 72, 81 / 61, 59, 62 |

Every history played to 1900 with the money check held. The settled start grows 2.2 to 2.9 times to 1900 (history 5 to 5.6) and still falls a little after 1850 on two planets of three; the colony's real wage still falls in its first decades ("The wage"); the three rulers are where they were, food's share of the budget a third of history's in 1750 and a tenth in 1900.
