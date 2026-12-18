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
| `[measured.*]` | 7 sectors | the game's own 1750, measured (not chosen, but taken by hand from an old run) |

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
| `[load]` `least_k0` 2, `most_k0` 3,200, `usual_value` 450 | a works' usual size where matter's bill gives no least works |
| `[load]` `most_value` 2,250 | a works' usual size is never more loads than are worth 2,250 hours a month at the game's price, nor less than a tenth of a load: matter's least works are today's |
| `[[pick]]` | the finished goods: about 140 keys by the need each serves (wares, clothing, shelter, implements, comfort, table) and the two machines works and carters buy |
| `[skip]` | goods never made markets: land, the soil's nutrients, explosives, nuclear fuel, medicines |
| `[[land]]` | hay grows on a meadow, competing with grazing |
| `[field]` | the field each of matter's 62 deposits and 7 other sites lies in (ore, coal, water, sea, land, wood) |
| `[label]` | 46 labels where matter's own name reads badly |
| `[need]` `quote` | a load's worth to a household, its price over the need's quote: shelter 0.06, implements 0.8, comfort 3.3, wares 1.3, clothing 1.8 |
| `[need]` `ration_mcal` 49.232 | the Mcal of a ration of the staple |
| `[food]` | Mcal in a load of meat 45.25, milk 11.765, preserved meat 48 |
| `[discover]` | an unknown works is found after 8,000 loads of machinery or 15,000 of its practice, times one more than its parents |
| `[refuse]` | the checks' slack: mass 2 per cent; a return in 1750 between -50 and 200 per cent a year |
| `[[group]]` | the Markets screen's groups |
| `[[task_use]]` | the steam hoist's and the lorry's place in the tasks' table (2bfe20f6's numbers), and the ideas their works wait on |

## In matter's own code

`WHEAT_YEAR_H_T`, 245 hours a tonne (`crates/isostate-matter/src/living.rs`): the farm's year beyond the field's work for wheat by plough and sickle, sized on Clark's 250 bushels of wheat-equivalent a male farm worker in 1850. With it a hand on the land feeds about four people in 1750, where it fed ten. A method with machines carries it in the proportion its own hours a tonne stand to the sickle's (`year_h_t`): 49 hours a tonne by reaper and thresher, 8.2 by tractor and combine, since those machines took over the flail's and the cart's work. Two faults it keeps: the figure averages the farm's livestock work too, which the pasture's rows count again, and it is 1850's, not 1750's.

## What follows by rule

A works known in 1750 that nothing known in 1750 buys from (no works, no household need, no buyer outside) waits for its first buyer's idea: cobalt, whose only buyers here are hard metals and batteries, is not smelted in 1750. Gold and silver wait too, because the goods give them no eighteenth-century use (coin, plate, jewellery): a want of the picks.

## What the checks refuse

The export stops, naming the good, on: a good with no maker or no buyer; a card whose output weighs more than its inputs, the air and water it takes and the ore it digs; a recipe that lost an input on the way; a raw good with no ground, or ground whose field `[field]` does not name; and, for a works known in 1750, a return on its plant outside the band, or a loss where the works prices its good (a dearer method known beside it, the finery beside the bloomery, opens no works then and earns nothing).

## Where it stands (18 December 2026, after the review)

The whole-game test (a maker for three quarters of the goods begun): the settled start passes, 92 of 110 goods by 1775; landfall fails, 70 of 100 by 1800 (main: 159 of 197 and 152 of 185; this branch before the review, with plant as masonry: 50 of 111 and 31 of 111). Landfall's 30 unmade are six of the tree's goods main leaves unmade too (gas, electricity, electricals, oil, fertiliser, often pottery), the metals and what is made of them (lead, tin, zinc, antimony, refined iron and tungsten; bronze, brass, pewter, tableware, iron wire, the hand press), whose mines carry matter's bills of brickwork, concrete and steel, and a few more (coke, quicklime, porcelain, a furnace lining, four-storey floors, water mains). Matter's bills of mines are of today's mines: a want of matter, not of the export. The golden hashes move, as they must with new content.

`isostate-core report --seeds 1-3 --start both --end-year 1900`. Settled: 74 to 81 goods made in 1750 (main 133 to 135; before the review 57 to 73); people 135,000 in 1750, 219,000 to 229,000 in 1800, 295,000 to 316,000 in 1850 and 261,000 to 362,000 in 1900, falling after 1850 on one planet of three; a month's wage buys 10 to 13 loads of grain in 1750 (history 8 to 10), food takes 17 to 22 per cent of the budget (history 50 to 70) and a quarter of the hands are on the land (history 40 to 50). Landfall: 5,000 people become 67,000 to 71,000 in 1800 and 854,000 to 1,355,000 in 1900; in 1800 its real wage is 0.04 to 0.42 of 1750's and on two planets of three stays below 0.6 to 1900.
