# How goods grow from elements: the old game beside the new

I read the code of both. I ran neither game. Where I set numbers side by side, I did the sums apart from both, from their tables and formulas, and I say so.

## In short

The old game built the whole of page 6 literally. It wrote out 2,243 things and 21,553 ways of making them by rule, then folded them down to some 250 goods. The new one turns this round. It begins with 379 goods and 1,009 recipes written by hand. Chemistry adds the ways that were overlooked, and properties decide what walls, beams, boilers and wires are made of.

I think the new way is better for the game. The old folding gave goods nobody would have chosen, and at one time made lead out of coal alone. But it has a price: hand recipes do not notice a changed world, and all of the new numbers are from memory.

**So lift the old game's evidence, and leave its machinery.** The evidence is its measured tables, its sourced rates of work and its list of real things to check against.

## Mend these before the first run

These are faults in the new draft that the old game helped me see.

1. **The facts cannot load yet.** Eleven chemicals are left out on purpose, and 218 entries name one of them. The loader refuses everything if one name leads nowhere (`crates/facts/src/load.rs`, line 98). `BUILDERS.md` asks for the opposite: never stop for a missing good.
2. **Mines lift their coal by hand.** A shaft's lift is counted as carrying, at 8.5 hours for a tonne raised 100 metres. Coal from 100 metres comes to 17 hours a tonne before machines help, and from 650 metres to about 72. History's whole pit took 4 to 9. The winding engine may take over only 28 in 100 of the work. A giant modern blast furnace has the same trouble: a quarter of an hour of work written down, and 22 hours of lifting added. The old game bought lifting as *power*, so a horse, a wheel or an engine did it, whichever was cheapest. Take that rule.
3. **A common element is counted twice.** If copper is ten times as common, `matter` makes its ores ten times richer, and then `planet` makes them richer again, and more, and thicker. The richest part then falls outside every digging recipe. Only changed worlds are touched.
4. **Weighing does not catch a missing metal.** The new check asks whether more comes out than went in, by total weight. The old game had that check too, and still made lead from coal. I counted the metal itself in every recipe that makes one. Most agree. The clearest misses:

| Recipe | Metal that comes out | Metal its ore holds |
|---|---|---|
| `cobalt.laterite` | 1 t cobalt | 0.04 t |
| `manganese.mirror_iron` | about 0.8 t manganese | 0.3 t |
| `lead.blast` | 4 kg antimony | 1.2 kg |
| `platinum.refined` | 10 kg gold | none |
| `indium.from_tin` | 1 kg indium | none |

Some of these are a trace missing from the ore and not a wrong recipe. The check is an afternoon's work and should stay in the program.

## Lift these

**Measured tables, to check our own against.** The old game holds small copies of open data: heats of forming from the American standards office, properties of elements and minerals from Wikidata, and the size and richness of real ore bodies from the US Geological Survey. I set the new tables beside them:

| New table | Beside | Agrees |
|---|---|---|
| Heats of forming | the open copy | 157 of 160 within 5 in 100 |
| Weight of minerals | the open copy | 74 of 82 within 5 in 100 |
| Elements: weight, melting, boiling, density, share of the crust | the old game's own table | 411 of 459 closely |

Nearly all the elements that differ do so in their share of the crust, where the two games mean different things (the whole crust, or its upper part). So the new tables are good, though not one of their entries is marked as read. With these files a few hundred numbers could honestly be marked *read*. The ores agree well too: ordinary porphyry copper is 0.55 in 100 in the new facts, and 0.54 in the survey.

**Rates of hand work read from old books.** These carry far, because they stand under every mine, cutting and yard.

| Work | New, from memory | Old, from a source |
|---|---|---|
| Wheeling a tonne one kilometre by barrow | 5 hours | 12.8 (Rankine, 1862) |
| Boring a metre of well | 15 hours at any date | 309 by spring pole (1808), 2.9 by cable tool (1880) |
| Burning a tonne of charcoal | 32 hours | 55 |
| A tonne of bar iron from a small home furnace | 1,860 hours | 15,200 (a furnace rebuilt in 1969) |

The last is a modern trial and surely too slow, but eight times is a wide gap.

**The thirty real things of page 6.** The list still exists, in the old version 0.6.0. It has the Golden Gate's cables, a locomotive's boiler, the Eiffel tower, a hemp rope, rails and wheat. The old formulas came within a factor of three on 28 of 30, and were usually about half of the real thing. I worked seven of them with the new formulas:

| Thing | Real | Old | New |
|---|---|---|---|
| Eiffel tower, iron | 7,300 t | about 440 t | about 3,200 t |
| Locomotive's boiler plate | 12.7 mm | 11.9 mm | 11.0 mm |
| Lancashire boiler's plate | 20 mm | 16.4 mm | 10.9 mm |
| Foot of a five-storey brick wall | 0.56 m | 0.22 m | 0.62 m |
| Foot of a sixteen-storey brick wall | 1.83 m | 2.4 m | 5.3 m |
| Hemp rope of 24 mm, breaks at | 45 kN | 24 kN | 38 kN |
| Copper in house wiring, a metre | 0.06 kg | 0.135 kg | 0.03 kg |

The new sums are better where the old failed worst, because they know a least thickness, joints and bracing. The tall wall is too thick because the formula forgets that floors hold a wall upright. No wall in the facts is that tall.

**A limit for timber.** In the new draft a timber tower has a price at any height, as it had in the old game at first. The old one mended it: a tall leg is spliced from several trunks, and a splice in the wind holds only so much. That ends oak near 150 metres. The tallest ever built stood in a gorge of about 73. The numbers and their sources are in one small file.

**Later, when tuning begins:** 26 lines of history that were read in sources (coal's hours a tonne, energy and metal a head), ten railway works with their cost, and bills for real works, such as a charcoal furnace of 1850 stone by stone.

## Keep the new way

- **Chemistry of the furnace.** The new one asks more and better questions: whether slag runs, whether the fuel's sulphur spoils the iron, how much ore a small furnace loses in its slag. The old one gave every operation the same half hour a tonne.
- **How the ring of costs is closed.** Both start from "nothing can be had" and let costs sink. The old game tried to pay a by-product at its own reckoned cost, and 25 elements became free. The new one uses what buyers pay, which avoids that.
- **No great optimiser.** The old game carried a solver that seeks the best plan for a whole region (a *linear programme*). It took seconds to minutes and often lost its way. Do not lift it.
- **Ore in the ground.** New beds have an outline, a dip, tonnes, and rich and poor parts that run out. The old game knew only how strong an ore was at each point.
- **Depth.** In its trials the old game listed how deep people could dig in each year. The new one lets depth cost more, which is a cause and not a date.

## What changed worlds taught the old game

It ran ten changed worlds in matter alone, with no people in them.

- **Half gravity** doubled every wall's height, halved water power, took most traffic off the canals and made copper 30 in 100 dearer, because ore settles more slowly when it is washed. **The new draft misses that last one**: its washing at the mine, and its pumping, do not ask for gravity.
- **A light strong metal, plentiful,** took rails, columns and bridges from 1860. What people ate did not change.
- **No oil** broke the run in 1950, because one need could be met in only one way. The new report lists every good with a single way to it (`one_way`), and that list is worth reading early.
- Wind, not weight, sizes a tall steel viaduct. For giant viaducts you want a light, stiff, cheap metal and thin air.

**A new metal is not yet just facts in the new game.** Three lists inside the code name the metals (`table.rs`, `beds.rs`, `pulls.rs`). In the old game a metal was one file, and that file would make a good first test.

## How long it takes

Old, as written down in December: 0.16 seconds to write out all ways, 0.0085 to price them, 0.4 to lay a planet's ores, about 16 for three hundred years of matter alone, and 7 to 164 for the step that made the game's files. New: nobody knows yet. It works everything out twice at each start. `iso-run matter` will tell, and should be the first thing run.

## For you to decide

Page 6 says matter holds two thousand things and twenty thousand ways. The new draft does not, and I would change the page and not the draft. What is lost is surprise in strange worlds. I would win that back by letting more recipes ask for a property instead of a named metal: 112 of 1,009 do today, and 183 of the 214 buildings and plants.

The old game has the eleven missing chemicals, in `data/matter/content.toml`, and under `crates/isostate-matter` in `src/industry.rs`, `src/chem.rs`, `src/soap.rs`, `src/templates.rs`, `src/living.rs`, `data/soap.toml` and `data/trades/hard_soap.toml`.
