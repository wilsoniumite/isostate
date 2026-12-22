# The making of planets, old and new

*Read, not run. The new maker has never been compiled, so what I say of its planets comes from its code and from sums on paper. The old figures were measured. Most stand in the old design page `globe.md`, kept under the tag v0.6.0.*

**My view.** Keep the new maker. It has the same ideas, it does away with the old one's worst nuisance, and it tries a road to level and steep ground that the old game never took. But two things it does by default went wrong when the old game ran them (warnings 1 and 2 below). Lift the old game's measuring stick and its warnings, and leave its code as a spare.

## What makes the old planets good

**The grid.** A cube blown up into a ball and cut into cells. Plates move on 393,216 cells of 2 km. Rivers and ice then work on cells of 2 km, 1 km and at last 460 m, 7.3 million of them.

**Plates and rivers in every age.** Seven plates, ten ages of 50 million years. Thick crust floats high, and a gathered land is pushed apart again; without that push most planets ended as one continent. Rivers wear the land in each age, so old low ranges stand beside young high ones.

**Ragged coasts have six causes, one on top of the other:**
1. The first continent has a bent outline, and plates split along ragged lines.
2. The ground carries a lasting unevenness of some 350 m, and broad swells of 500 m stand still while the crust slides over them. A coast is a level line drawn on uneven ground.
3. The sea falls 120 m in four cold spells and comes back into the valleys.
4. Ice digs troughs that become fjords, 38 to 131 on a planet.
5. Waves eat soft rock into bays and leave hard rock as capes.
6. Rivers build deltas.

The new maker has all six. Only the second is weaker: the unevenness is given once, and ages of wear may smooth it away.

**The view helps.** Heights are drawn four times too tall, with pale shelves round the land. Drawn true, the planet is a smooth ball.

One trap: the planets you praised on 21 December are not the old crate's defaults. The game laid six settings over them (`globeland.rs`, line 165).

## Level and steep ground: what was tried

The old notes say "five designs" and never list them, so the count is mine. Means of planets 1 to 8:

| | Land under 200 m | Middle height | Land over 2 km | Level ground in the best 40 km square |
|---|---|---|---|---|
| Before | 24% | 513 m | 6.0% | 32% |
| 1. Volcano chains given the Earth's amount of new crust | 28% | 423 m | 2.9% | 47% |
| 2. The same, and all noise off | 34% | 325 m | 1.6% | 72% |
| 3. Rivers build deltas and fill drowned valleys | 25% | 463 m | 5.4% | 33% |
| 4. Deltas in all the older ages too | 25% | 478 m | 5.8% | 35% |
| 1 and 3 together, **the game's land since 14 December** | 29% | 401 m | 2.7% | 65% |
| 5. That, and continents crumpled at their edges (second try) | 24% | 490 m | 6.3% | 52% |
| The Earth, without its ice sheets | 30% | 376 m | 5.9% | 1% (Pennines) to 100% (Kantō) |

What gave plains took the mountains, and what brought the mountains back took the plains. The old code shows a likely reason: in the long ages it gave all rock one hardness, a little more under thick belts (`plates.rs`, line 1503). The new maker starts from the opposite thought. Granite wears ten times more slowly than shale, rivers stop cutting at a gentle slope, and they spread mud across their whole plain. None of the five tried that. So far it has been tested on one small flat patch.

## Five warnings from the old game

1. **Rock laid from its own history stripped the continents bare.** The old maker tried what the new one does by default: take off the layers that rivers take, lay down what they lay. Gneiss, the bare ancient rock, came to 39% of the land, where the Earth has about 20% with its granite. Land near coal fell from 5.2% to 2.2%. It was switched off. Rivers that stop at a gentle slope may save it this time. **Count gneiss and coal on the very first planet.**
2. **Volcano chains get four times the Earth's crust.** By my sum the new rule adds 3.2 cubic kilometres for each square kilometre of sea floor that sinks. The old game began at 4. Going to the Earth's 0.8 did most of the work for its lowlands.
3. **The last wear does not let the land rise again.** Worn land floats up, like a boat being unloaded. The new maker does this in the ages, and leaves it out of the last six million years on the fine net.
4. **A small tear makes a cliff.** Where a continent opens by one point of the net, the new ground starts with 22 km of crust beside 35. By my sum that is a slot nearly 2 km deep. The old rule thinned the crust gently from its neighbour.
5. **The sky is worked out on all 3.6 million points.** The old one used 98,000 and took about a second. I expect the new sky to eat a good part of the promised minute. Working it out on the coarse net and laying it over is a small change.

## Where the new one is better

- **Cutting a region.** The old cells lay askew to the game's squares, so water was dammed, slots up to 415 m deep were cut through spurs, and plateaus came out striped. It took three rounds to mend. The new land takes the planet's own points and halves the distances between them, so every river stays a river.
- **Ice in every cold age**, worked out on the fine net at the end. The old ice carved only in the last four million years.
- **Swamps, salt seas and reefs** come from what the place was like and are kept for each age. So "go back, and a swamp lies there" can pass.
- **The region it offers.** The old search asked for jungle, desert and temperate ground, and never for cold. That is why every region was warm. The new one asks for snow and palms together.
- **Going back to an age** and running on from there.

## What I would take

| What | Why | Work |
|---|---|---|
| The rulers, with the Earth's figures beside them | They say in a minute whether a planet is too steep or too flat. To look at now, to tune by much later | hours |
| The water check | Plain rules: all water ends somewhere, no river climbs, a lake has one way out. A good smoke test | hours |
| Pictures while the rivers work | You asked for this on 21 December. The new maker shows some 120 pictures of the ages, then about five in the last 60% of the work | hours |
| Plates that glide between pictures | The old film turns each plate from one picture to the next. The new timeline has ten stills | a day |
| A least amount of land | The old game found no place to play on most planets with 3 to 6% land. The new knob goes down to 8%, even on the smallest ball | hours |
| The swing between summer and winter inland | By my sums a new Yakutsk has 24 below in January. The old one had 33, the real one 38 | hours |

## Could the old maker stand behind the new door?

Yes. The door asks for points, neighbours, heights, water, rock and ore, and does not care who made them. I would copy the old crate in, read its heights at the new net's points, and let the **new** rivers run over them for a short while, because reading heights at other points breaks small valleys. New water, soil and ore finish it. The old record of each age has to be translated so that ore can be found from it. Going back to an age would not work. My guess is some days of work.

I would not do it yet, since it brings back 13,000 lines and two of everything. It is insurance: if the new planets still look worse after the first round of mending, build it, and the game has your old planets while the new maker catches up.

## Time and memory

The old README says "about a minute". Measured, it was 130 to 155 seconds on a machine with 48 threads at quiet hours, and 700 on a busy one. Memory reached 2.3 GB. The new maker also promises a minute, and nobody has timed it.

## What I would show you

First one new planet at the coarse setting, and three counts: gneiss at the surface, land near coal, land under 200 m.

Then eight old and eight new planets, shuffled and without names, and you say which you would play on. For each the same six pictures, by one painter in one light: the flat map, the globe, the region it offers, 60 km of its most ragged coast, 60 km where a range meets a plain, and its spread of heights as a curve with the Earth's behind it.

Three things to mind. The new picture command draws heights true today, so its globe will look like a billiard ball until it draws them four times too tall. The old planets need the game's six settings. And the old program should run from a copy, not in its own folder.
