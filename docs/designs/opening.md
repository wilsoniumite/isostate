# The opening: a full old country beside new land

Written on 18 December 2026 by Claude, from Stella's idea of that evening and the readings beside it. She said: "yeah, write them up and send them to the managing session". The other page is [reckoning.md](reckoning.md). Nothing here is built.

## The idea, in Stella's words

> we should have um, 50% settled regions, especially if we're increasing the region size [...] Get a big set of cities that are already set up, and they can bounce some ideas, and they can represent England, and then the colony represents spreading, and then having both of them at the same time, like a start where it's 50% settled in the region and 50% new land, um, allows us to both test both cases at the same time, whilst also actually maybe giving a more realistic case for the colony. Because in real life, around 1750, there were no colonies that I guess were completely unsupported by outside world, right? [...] Up to you. I've no idea really.

The rest of this page is Claude's.

## Today

There are two starts, and each is a game of its own.

- **Settled:** 135,000 people and six towns, whatever the land (`pop0`, `n_towns`). On planet 7 that is about five people to a square kilometre, where England had about nine times as many ([regions.md](regions.md)). Woods cover 86% of the land.
- **Landfall:** 5,000 people at one harbour. The country they left is four numbers and a date: a living of 1.5 baskets that rises 1% a year from 1820, 400 ships, a rate of 0.015 ([rules/immigration.md](../rules/immigration.md)). Settlers come "with nothing but their hands". No goods and no ideas come with them.

What the empty land does. The figures are planet 7, both starts played to 2050 on 18 December's main:

- **People are rich from the first month.** A farm's output rises with its hands to the power 0.26, so on empty land one hand feeds ten, where in England one fed four or five ([goods.md](goods.md)). Workers open at about six bare livings (the backlog, 18 December). They are schooled early and have few children: 5.5 a woman in 1750 and 1.9 in 1900. The settled start has 405,000 people in 1900 and 110,000 in 2049.
- **Claude's reading, from the farm's own exponent and not played:** the yield is high because the land is empty. Nine times the hands on the same fields would each feed about a fifth as many. More land would be taken in first, so the fall would be less than that. Until the land is peopled, no ruler of 1750 can be read, and the farm's yield should not be changed to meet one.
- **The twentieth century never comes.** Of 238 methods, 115 on the settled start and 114 on the colony make nothing in 300 years. No dynamo, motor, motor car, lorry, telephone, radio, transistor, computer, office machine, moving line or robot is ever made. On the settled start no method starts after 1950. So the machines that would take tending, clerking and judging are never built. Who knows how found the cause: ideas come of work done near them, and a thin region does little near iron and none near machinery (goods.md, "Who knows how, parked").

| | 1750-99 | 1800-49 | 1850-99 | 1900-49 | 1950-99 | 2000-49 |
|---|---|---|---|---|---|---|
| Ideas found, settled | 19 | 46 | 18 | 8 | 0 | 3 |
| Ideas found, colony | 9 | 12 | 42 | 22 | 16 | 1 |
| Methods first run, settled | 77 | 28 | 14 | 4 | 0 | 0 |
| Methods first run, colony | 72 | 4 | 25 | 19 | 4 | 0 |

- **The opening is not a state the rules would rest in.** What a wage buys halves in the first 25 years on both starts.
- **The two starts tell opposite stories** of one planet, and every measure has to be played twice.

## The idea

**1. The people of 1750 are those the land feeds.** A game opens in the resting state of its own rules with what was known in 1750 ([reckoning.md](reckoning.md), piece 3):

- as many people as leave births equal to deaths;
- towns where a market pays (regions.md, "Towns by cause");
- works of the size their trade needs;
- woods cut back as far as the hearths and the ploughs have reached.

No number of people or of towns is written down.

**2. Part of the land is settled and part is new.** One setting: none, half or all. Half is the game. The settled part is the old country. The rest is as empty as landfall's land is today. The line between them follows what parts the land: the sea first, then a range of hills, then a great river, and failing those the poorer climate.

**3. The old country is on the map, so nothing about it is made up.**

- **People** leave it when a farm of their own in the new land gives more than the wage at home, less the passage ([hours.md](hours.md), piece 3; [rules/frontier.md](../rules/frontier.md)).
- **Goods** travel by the merchants' rule and the ports.
- **Ideas** spread by contact, as they do between any two towns.

The landing's home country goes, with its four numbers and its year.

## What ought to come out

Rulers for reading a run. None is a target.

- **Two wages.** In the old country a wage near the living at which births equal deaths. In the new land a higher one while land is free. The gap is about the cost of the passage, and it closes as the land is taken. Free land is what a hand can do other than hire out, so it holds the old country's wage up as well. Stella's paper names access to land as that other choice.
- **Trade for a cause.** Timber, corn and ores come from the new land, and made goods from the old.
- **Ideas found in the old country first,** and known in the new within years.
- **A fuller region finds more.** Who knows how, fitted again on a peopled land, says how much sooner.

## What goes

- `pop0`, `n_towns` and `start.people`;
- the opening works of 1750 named in code (`sim.rs`);
- the warm-up;
- the home country of `immigration`, once half is the game;
- two starts as two games. They become one setting.

## Pieces

| | Piece | Done when |
|---|---|---|
| 1 | **Measure first.** Play today's settled start with nine times the people, as a trial that is not landed. Read food's share of a budget, the hands on the land, and what a wage buys in grain. | The three figures are written down beside today's and history's, whatever they are |
| 2 | **The resting state of 1750,** with the reckoning's piece 3 and towns by cause. | What a wage buys in 1775 is within a tenth of 1750's on eight planets. No number of people or towns is in the code |
| 3 | **None, half or all,** and the line that parts the land. | The start page offers the three. A picture of each on two planets |
| 4 | **Settlers from the old country.** The frontier's rules are on in the new land. The home country is off when half is settled. | The new land's wage stands above the old country's while land is free, and the passage explains the gap |
| 5 | **Who knows how comes back** on the peopled land and is fitted again. | The table above, read again |

Piece 1 is an afternoon and can be done now. Pieces 2 to 4 wait for the reckoning's piece 3. They are not a quick change to today's six towns. Moving those to one side would change every history, and would test nothing, since that half is as empty as the rest.

## Speed

A full old country makes the first years cost what the colony's later years cost today. That is one to three seconds of processor time a year by the timings in [works.md](works.md). It is Claude's estimate, not measured. Shops are counted already, and the cost follows the records far more than the heads.

## Open

- **The setting on the start page.** Half is the default, with none and all kept as choices and for tests. Stella left it to Claude ("Up to you"). Say so if it should be otherwise.
- **A region with no sea, range or river to part it.** The poorer climate is the fallback. Whether that reads as a cause is to be seen on pictures.
- **When computing comes.** After piece 5, read when the ideas arrive. If the region still finds them late, the honest choices are a larger region or years past 2050 sooner than the road has them. A date is not one of the choices.
- **None settled** keeps the home country as it is today, made up. It goes when trade with a world outside the region comes, after 1.0.
