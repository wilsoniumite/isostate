# Every number a person chose in the goods

The game's goods are written by one command, `cargo run -p isostate-matter -- compile` (`crates/isostate-matter/src/export.rs`), from matter, the game's tree (`data/content.toml`, `data/tasks.toml`) and two files of choices: the compile's hand file, `crates/isostate-matter/data/hand.toml`, for the tree's 30 goods, and the export's, `crates/isostate-matter/data/choices.toml`, for everything else. Each choice there says why. This page lists them so they can be counted and, one by one, replaced by a cause. [RULES.md](../RULES.md) points here. Written 18 December 2026 (honest-goods).

What is **not** chosen: each good's recipe (matter's first row that makes it, folded down to the world's goods), its hours and their classes, its heat, the ground it digs, its mass, its plant bill and the hours to build it, and its price (the cards' cost recursion at the game's wage). Which goods are markets follows a rule: every good upstream of a picked one that two works or more buy ([goods.md](goods.md), "What a good is").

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

Plant trials (`data/plant_trials/`, named by `choices.toml`'s `[base]`): each file's materials, its year's output and, where given, its hours of erection are estimates with sources in their comments. Mended on 18 December 2026 because the export refused them: `clay_shaft.toml` (the bloomery: 200 hours for the plinth, bellows, tools and a shelter), `hand_breaking.toml` (the limestone breakers: 40 hours for a yard and riddles), and the new `glass_cone.toml` (the glasshouse: a brick cone of 390 t over 50 t of firebrick, 200 t of glass a year). Without a figure for its erection a trial's materials are put in place at the building trade's own rate. The trades' files (`data/trades/`) choose each good's mass a load, its decay and its colour.

## The export's choices (`choices.toml`)

| Part | What is chosen |
|---|---|
| `[base]` | which trades, plant trials and fixed bills the compile takes (the foundry trial's), and that grain is cereal alone |
| `[opening]` | the 36 compiled goods' opening stocks: measured on the foundry world on 16 December, kept by hand because no command in git measures them again |
| `[load]` `kg` 18.1 | a load of a material weighs a grain load; a thing's load is as many as weigh that, at least one |
| `[load]` `fold_depth` 28 | how deep the export folds |
| `[load]` `massless_hours` 1.0 | a load of a good with no mass is what an hour of work bought in its first decade |
| `[load]` `decay` 0.004, `food_decay` 0.04 | the share of a stock lost a month |
| `[load]` `stock_months` 2 | a works matter has no plant bill for holds two months of its inputs as plant, beside matter's generic charge as building work (the core's merchants' `price_target_months`) |
| `[load]` `least_k0` 2, `most_k0` 3,200, `usual_value` 450 | a works' usual size where matter's bill gives no least works |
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

`WHEAT_YEAR_H_T`, 245 hours a tonne (`crates/isostate-matter/src/living.rs`): the farm's year beyond the field's work for wheat by plough and sickle, sized on Clark's 250 bushels of wheat-equivalent a male farm worker in 1850. With it a hand on the land feeds about four people in 1750, where it fed ten.

## What the checks refuse

The export stops, naming the good, on: a good with no maker or no buyer; a card whose output weighs more than its inputs, the air and water it takes and the ore it digs; a recipe that lost an input on the way; a raw good with no ground, or ground whose field `[field]` does not name; and, for a works known in 1750, a return on its plant outside the band, or a loss where the works prices its good (a dearer method known beside it, the finery beside the bloomery, opens no works then and earns nothing).
