# Honest goods: from matter to the game, and everything raw from a place

## Today

The 300 goods came from three places: 30 from matter's own compile, 6 from a trial beside it, and 264 from an export made in one evening whose scripts were never in git. For the 264 the recipe is matter's: inputs, hours, heat. Weights, opening prices, plant, sizes, usefulness and know-how are formulas and guesses. A census of all 300 (17 December 2026) found:

- 21 raw goods come from nothing. A copper ore works has no inputs and needs no ground.
- Lead, tin, antimony and indium are made from coal and coke, because the fold lost their ore. Cotton, flax and hemp need no land.
- 71 goods weigh more than what goes into them, and 234 of the 264 weigh exactly the same a load.
- 176 of 391 ideas are known in 1750, a typewriter among them. The rest wait for a round number, such as 15,000 loads of iron times how deep in the tree they sit.
- Plant costs next to nothing, because its building hours were left out of the export, so in 1800 a brickworks expected 120,511% a year.
- 68 goods have one buyer and are steps inside a works: ore, broken ore, concentrate.
- 32 factory machines are bought by households.

**And a living is too cheap from the first month.** One hand on the land feeds ten people in 1750. In England then it was four or five. A month's wage buys 19 rations of grain against 8 to 10, and food takes 12% of a household's budget, where it took well over half. So people open at ten times a bare living. On the settled start they stand at 25 times by 1840, 60 by 1860 and 142 by 1900, are schooled for eight years by 1860 and have 2.2 children a woman, which is why that start empties: 278,000 people in 1865, 63,000 in 2050. The births rule does what it says.

Two things make them rich. The opening is the farm's (`[[sector]] farm` in `data/matter/content.toml`: alpha 0.4644, A 280.2), whose hours came from matter. The climb comes after the first railway of 1842: in forty years a machine falls to a twenty-fourth of its price and grain to a quarter, while the boosts that machines and tools give a farm are numbers picked by hand (`machines.rs`). The second part was seen and not traced. `isostate-core report` prints all of these figures.

## What a good is

**A good is something that changes hands and can leave the yard.** Steps in between belong to the works that does them ([works.md](works.md)). That gives about 250 today, and the number follows from matter.

## To build, in order

1. **One command.** `cargo run -p isostate-matter -- compile` writes everything in `data/matter/`. The export's scripts were in no branch; they lie beside the stock-take on Stella's machine (`goods-export`). Their work moves into the crate, and every choice made by hand goes into one file with its reason. A test fails when the files differ from what the command writes.
2. **Names** from matter's own keys. Today they are row numbers (`m1698`) that move whenever matter changes, and the core names three of them.
3. **The compile refuses what is false:** a good with no maker or no buyer; anything that weighs more than its inputs; a raw good with no ground under it; a return in the opening year outside a wide band. Real weights, plant bills and prices from matter, at the wage the game pays.
4. **Ores from the planet.** Built 18 December 2026: matter's crust lays every type under each 500 m node of the region as it is handed over (`crust::region`, at the sixteen points a node reads the globe's riches, each the worn planet's own 500 m cell), the core keeps a field for each ground and the nodes for prospecting, every ore is a good dug by a mine on its ground, and the report says what was made without its ore dug ([rules/mines.md](../rules/mines.md)). Matter's `crust.rs` lays 63 kinds of deposit from the planet's own history, held to Earth's shares over planets 1 to 8 ([matter-crust.md](matter-crust.md)). It needs the whole planet, so it runs while the planet is at hand and its answer is kept with the region. It works on 2 km squares today, and the mines want 500 m nodes. The core's two fields, coal and ore, become a list of kinds, each with its depth and richness for every node. Every ore is dug by a mine on its deposit. Kept regions are made once again.
5. **Crops from the climate.** Built 18 December 2026 ([husbandry.md](husbandry.md), "Crops by climate"): each crop has the months, warmth and water it needs from FAO's EcoCrop, grows on land where its year fits, and the grain is the best of eight cereals on each square. Cotton, flax and hemp are land sectors of their own. Fish come from the sea, the lakes and the rivers, from a stock the catch draws down.
6. **Who knows how.** Matter gives each idea its parents and the materials and heat it needs. What triggers a find is work done near it: the chance each year follows the years of work put into the steps that use the same materials and heat, counted the same way for every idea. One number for all ideas replaces 113 thresholds. What is known in 1750 is what matter's dates say was known.
7. **Machines go to those who use them,** freight to the carters, and a household's liking for a good comes from what it does: calories, warmth, hours of light, kilometres.
8. **Several goods from one run:** a herd gives milk, meat and hides; a coke oven gives coke, gas and tar; lead ore gives silver. `joint.rs` is built and tried, and is switched on here.

Pieces 1 to 3 are one line of work. Piece 4 can be built beside them, and then 5. Piece 6 needs 2.

## Done when

A run of both starts has no steel without iron ore from a mine, no town making copper without copper in reach, no typewriter in 1800, and a page lists every number in the content that a person chose.

Rulers to read, never to steer by: the order in which ideas come, the share of hands in farming, what a month's wage buys in grain, food's share of the budget, tonnes of coal and iron a head.

Older pages it leans on: [matter.md](matter.md), [matter-compile.md](matter-compile.md), [matter-crust.md](matter-crust.md), [prospecting.md](prospecting.md), [core-interfaces.md](core-interfaces.md).
