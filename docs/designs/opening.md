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

- **People are rich from the first month.** A hand's make on the farm falls with the hands only as their power -0.26 (land's share), so on empty land one hand feeds ten, where in England one fed four or five ([goods.md](goods.md)). Workers open at about six bare livings (the backlog, 18 December). They are schooled early and have few children: 5.5 a woman in 1750 and 1.9 in 1900. The settled start has 405,000 people in 1900 and 110,000 in 2049.
- **Claude's reading, from the farm's own exponent and not played:** the yield is high because the land is empty. Until the land is peopled, no ruler of 1750 can be read, and the farm's yield should not be changed to meet one. Played since: see "Piece 1, measured" below. The exponent 0.26 is the land's share (`econ.rs`: output is `A f lam (L/lam)^(1-alpha)`), so a hand's make falls only as hands to the power -0.26, and eight times the hands feed about half as many each, not a fifth.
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

## Piece 1, measured

Played on 18 December 2026 by the living-1750 builder: today's settled start on planets 1 to 3, as it is and with 915,000 people in 1750, 44 a square kilometre on the region's 20,784 km² of land, England's density (5.92 million in 1751, Wrigley and others 1997, p. 614, read in a search's quotation; England's 130,000 km² remembered). Nothing else changed: `examples/living.rs --people 915000`, a trial that is not landed. Each figure is the mean of the three planets.

| | Today (135,000) | England's density (915,000) | History |
|---|---|---|---|
| Living (the hands' budget a head over the bare floors), 1750 | 6.4 | 4.1 | about 1 to 2.5 a head (Humphries and Weisdorf 2016, Table A1: an unskilled man's year bought 2.3 respectable baskets in 1750-60, for a family of 3.25 adults; read) |
| The same, 1800 | 9.1 | 4.7 | |
| The same, 1850 | 13.1 | 7.6 | |
| What a month's wage buys in grain, 1750 | 11.6 rations | 6.2 | 8 to 10 (the report's band, remembered) |
| Hands on the land (farm, pasture, woods), 1750 | 27.5% | 41.0% | 43% of adult men in 1761, 47% in 1701 (the Cambridge Group's occupations project, read) |
| Hands on the farms alone, 1750 | 13.2% | 22.4% | |
| The same, 1850 | 5.5% | 12.7% | |
| Food's share of the hands' budget, 1750 | 17.8% | 32.6% | |
| The same, 1790 | 10.0% | 21.5% | a half to seven tenths (Davies and Eden; remembered) |
| The same, 1900 | 3.0% | 3.7% | a third to three fifths (remembered) |
| What a farm hand makes a month, 1750 | 19.5 rations | 10.5 | |
| Hands a farm square, 1750 | 12.6 (31.7 ha a hand) | 95.8 (4.2 ha) | matter's own wheat row: 106 |
| Bushels an acre, 1750 | 2.0 | 8.1 | 20.8 (Clark, as the crops piece read it) |
| Workers a head, 1750 | 0.49 | 0.49 | one earner to 3.25 adults' baskets, helped by his wife and children (Humphries and Weisdorf 2016; read) |
| Children a woman, 1900 | 2.6 | 3.7 | 3.3 to 3.7 (remembered) |
| Years at school, 1900 | 7.6 | 5.4 | |
| People, 1900, against 1750 | 2.6 times | 4.0 times | a little over 5 times (remembered) |
| Real wage, 1900, against 1750 | 3.4 | 1.1 | 2.3 to 2.6 (remembered) |
| Hungry months, three histories to 1900 | 133 | 284 | |
| Slowest year, six played at once | 1.9 to 2.2 s | 2.5 to 3.1 s | |

What it says:
- **The farm's share and the births come right with the people.** At England's density the land takes 41% of the hands against history's 43%, a farm hand makes about half what he makes today, and a woman of 1900 has 3.7 children where today's start gives 2.6. Schooling falls from 7.6 years to 5.4. Nothing in the farm's numbers was changed to get there.
- **The living halves, and no more.** 6.4 bare livings a head become 4.1. Two factors stay as they were, and they are not the farm's: every one of 0.49 workers a head earns a full wage at the same rate, where a labourer's wife and children earned a part of his (`who_works`: 0.70 of those aged 15 to 64, from the censuses of 1891 to 1911; [hours.md](hours.md) makes it an outcome), and the hands spend about 1.4 times their wages, because what the owners leave of the works' dividends, all the merchants', and the new money by head are theirs (`econ.rs`, the month's incomes). At 0.3 workers a head and a budget equal to the wage, England's density would give about 1.6 to 1.8.
- **The farm's numbers are two faults that nearly cancel.** The farm's A was fitted where today's empty start puts its hands (`[measured.farm]` in matter's `hand.toml`, 10.7 hands a unit of land). At the row's own 106 hands a square, which England's density reaches, the row's 1.5 t a hectare would come only with an A nearly twice as large. And the row's 441 hours a tonne are Clark's output a farm worker of 1850 in wheat's worth, where 1750's was well below it (labour on the land was nearly three times as productive in 1850 as in 1700: Allen 1994, as Crafts and Harley 2002 quote it; read there). Mending one without the other would move the living by a factor of about two either way. They should be mended together, with the land rationed by its rent ([goods.md](goods.md), "Crops").
- **The resting state needs the other two first.** Under today's rules births equal deaths where the living is about 1.3 bare livings (`people.y_still`). At England's density it is 4.1. With full wages for 0.49 workers a head and dividends by head, a resting start would need many times England's people on the land. Piece 2 should wait for hours (piece 2 of hours.md, or at least the earnings of wives and children) and for the hands' income to be their own.

**Since: who earns** (18 December 2026, [DEVLOG.md](../DEVLOG.md)). With a hand a man's year and the hands living on their pay, England's density gives 3.1 bare livings a head in 1750 (5.3 at today's start), 0.40 hands a head, and the hands' income 1.03 times their pay. The rest above history's 2.5 is the wage: a man's month buys 6.9 rations of grain, about 7.4 bare floors, where the sources give about 5 to 6, which is the farm's two faults above. Births still equal deaths at a living of about 1.3, so a resting start would still hold more than England's people, though fewer than before.

**Since: the farm** (19 December 2026, [DEVLOG.md](../DEVLOG.md)). Both faults are mended together: the farm's A stands at the row's own 84 hands a square, and the row's hours a tonne are 1750's, 1.21 times 1850's (Allen 2005, Table 15, output a day; Clark 2002 gives 1.10 and Allen 1994's near threefold rise from 1700 is replaced by his own later tables). They did not cancel: at England's density a farm hand makes 15.4 rations a month where he made 11.0, a man's month buys 9.0 rations of grain where it bought 6.9 (history about 8, from Allen's wage of 11 d a day and Clark's wheat), and yields come to 10.7 bushels a farm acre where they were 7.5. The living rises from 3.1 to 4.0. It is not the farm's: the bare floors cost 0.93 rations of grain a head a month, and with 0.40 hands a head the living is the wage in grain times 0.43, so history's own wage would read 3.6. What is left is the floors, picked by hand and cheap beside Allen's bare-bones basket, and a people's hands a head against a family's. Children a woman of 1900 come to 3.4, inside history's band, and people grow 4.0 times to 1900.

**Since: the floors** (19 December 2026, [DEVLOG.md](../DEVLOG.md)). Built: Allen's reading of the living, beside the per-head one, in the report and `examples/living.rs` (`basket.rs`; [engel.md](../rules/engel.md), "Two readings of the living"). Allen's bare-bones basket, priced item by item at the game's 1750 prices at England's density, costs 2.5 rations of grain a man a month, and a labourer's year buys 1.14 family baskets (0.99 to 1.23 by planet), inside 1 to 2.5. The like reading of history is higher: 1.9 for a farm labourer at London's prices, about 4 for London's labourers (Allen and others 2011, read); on Allen's respectable basket the game gives 0.40 where Humphries and Weisdorf give 2.3. The floors were not the cause and were left as they are: they cost 1.27 rations of grain a head a month, more than Allen's family basket a head at London's prices (three baskets and 5% over four heads, about 0.85), and their fuel, light, soap, cloth and room cost what the basket's do. What makes the basket dear is meat and butter: 0.98 rations of its 2.5, where London's prices make them 0.18, because meat sells at 16 loads of grain a load and milk at 4 (the backlog, Mend first). The per-head living, 4.0, stays the rules' measure: it is income a head over a bare living a head, which is what `school_line` reads (its line in baskets of about 400 dollars of 1990 a head), and Britain's income a head in 1750, about 1,400 to 1,700 of those dollars (Maddison; remembered), is 3.5 to 4.3 of them. Where schooling runs ahead is later: Britain's 1850 and 1900, about 5.8 and 11 of those baskets (remembered), against the game's 7.2 and 16 at England's density and 13.6 and 41 at today's start. The floors do not do that; the living a head grows too fast after 1750. What piece 2 waits for is not changed by this: births still equal deaths near a living of 1.3 a head.

**Since: the living's growth** (19 December 2026, [DEVLOG.md](../DEVLOG.md)). The living a head grew too fast for two lifts picked by hand. Improved husbandry's free 0.6 on farms and pastures made most of the rise to 1850: without it a farm hand at England's density grows 1.19 times as much in 1850 as in 1750, inside history's 1.10 to 1.25 (Clark 2002; Allen 2005), where with it he grew 1.8 times. The sources read on [husbandry.md](husbandry.md) give the rotation no corn an acre and no grass, so the lift is gone. Farm machinery's 0.8 a unit of quality is now 0.485, read at the ceiling the machines' quality already takes from the hours an acre of wheat. Planets 1 to 3, settled, means:

| | England's density, before / now | today's start, before / now | history |
|---|---|---|---|
| Living a head, 1750 / 1800 / 1850 / 1900 | 4.00 / 5.53 / 7.19 / 16.1 → 4.00 / 4.04 / 5.25 / 10.7 | 6.80 / 8.42 / 13.6 / 40.5 → 6.80 / 6.85 / 9.32 / 25.9 | 4.0 / 5.0 / 6.4 / 11.2 (Maddison 2023's ratios on 1750's 4.0; read) |
| Allen's ratio, 1750 / 1850 / 1900 | 1.14 / 2.86 / 10.2 → 1.14 / 2.42 / 6.93 | 2.11 / 7.81 / 22.5 → 2.11 / 6.33 / 15.4 | |
| Wage in grain, 1750 / 1850 / 1900 | 9.0 / 18.2 / 79.9 → 9.0 / 13.3 / 40.8 | 15.8 / 48.8 / 166 → 15.8 / 32.5 / 87.3 | about 8; 1.4 to 1.64 times to 1850 (Clark 2005, 2007; read) |
| School years and children, 1900 | 5.5, 3.47 → 4.4, 3.89 | 7.3, 2.72 → 6.5, 2.98 | England about 3.5 children |
| People 1900; hungry months 1750-1900 | 3.76 million, 194 → 2.61 million, 420 | 359,000, 69 → 380,000, 123 | |

The opening now grows at about history's pace to 1900 at England's density, a little under it before 1850, and hungrier, because the island buys no grain. Meat and milk stay dear for a reason outside the farm: their works wait on tools for their plant, and tools on an empty loop of smithies, bloomeries and saw pits (the devlog; the backlog, Mend first). Piece 2 is not changed by this: births still equal deaths near a living of 1.3 a head.

**Since: the old country as full as England (21 December 2026)** ([DEVLOG.md](../DEVLOG.md)). The half start had opened its old country at about 9 people a km² of its land (8.2 to 10.2 by planet), a fifth of England's. It now opens at England's: 5.92 million in 1751 (Wrigley and others 1997, p. 614) on England's 130,310 km² of land (ONS Standard Area Measurements, December 2023), 45.4 a km² of the old country's open land, `start.density`, a setting of the island ([rules/landfall.md](../rules/landfall.md), "Half settled"). `pop0` no longer decides the half start's people. Measured before it was built, with the old country at 44 a km² (`examples/living.rs --density`), the half start on planets 1, 2, 3 and 7 to 1900, means:

| | Today's (8.9 a km²) | Half (22) | England's (44) | History |
|---|---|---|---|---|
| People 1750 / 1900 | 183,000 / 713,000 | 462,000 / 1.90 m | 923,000 / 3.63 m | 5.0 to 5.6 times |
| Towns 1750 / 1900; the largest in 1750 | 8.5 / 36; 31,500 | 8.8 / 37.5; 76,000 | 8.8 / 35; 155,000 | |
| Living a head, 1750 / 1800 / 1850 / 1900 | 6.2 / 7.1 / 11.1 / 25.5 | 5.4 / 5.4 / 8.2 / 18.5 | 4.7 / 4.3 / 6.6 / 14.6 | 4.0 / 5.0 / 6.4 / 11.2 |
| Allen's ratio, 1750 | 1.85 | 1.42 | 1.14 | 1.9 to 4.0 |
| Food's share of the hands' budget, 1750 / 1900 | 16% / 4% | 20% / 6% | 24% / 7% | 50 to 70% / 35 to 60% |
| Wage in grain, 1750 / 1900 | 14.9 / 93 | 12.0 / 70 | 9.8 / 55 | 8 to 10 / 40 to 55 |
| Hands on the land, 1750 / 1900 | 45% / 30% | 46% / 34% | 50% / 35% | 40 to 50% / 8 to 15% |
| Bushels an acre of farm, 1750 | 2.6 | 5.4 | 9.4 | 20.8 |
| Births and deaths a thousand, 1750 | 41 / 19 | 41 / 21 | 40 / 22 | about 34 / 27 (remembered) |
| Children a woman, 1850 / 1900 | 3.8 / 3.1 | 4.0 / 3.3 | 4.2 / 3.5 | 4.6 to 5.0 / 3.3 to 3.7 |
| Linked real wage, 1900 over 1750 | 10.0 | 7.1 | 5.8 | 2.3 to 2.6 on a fixed basket |
| Hungry months, four histories to 1900 | 314 | 337 | 288 | |
| Planet 1 alone: the median year, the slowest | 1.25 s, 2.36 s | | 1.95 s, 3.84 s | |

What it says:
- **The opening's figures come into history's band with the people.** The wage in grain, the hands on the land, the living a head and children a woman of 1900 do. The wage in grain differs by planet, 8.9 and 9.2 on planets 1 and 3 and 11.6 and 12.8 on planets 2 and 7, whose land is richer.
- **The first ten years rest in the wage and climb in people.** At England's density the living a head and the wage in grain hold level (planet 1: 3.86 then 3.79, and 8.9 then 9.0) while the people grow about 1% a year, births 37 and deaths 25 a thousand. England grew too.
- **Piece 2 cannot be read as births equal to deaths.** Under today's births rule they are equal at a living of 1.3 a head (`people.y_still`). The dense start sits at 3.9 to 4.7 and the living a head falls with the density only as its power -0.17 (the wage in grain as -0.27 to -0.31, the land's share), so a resting start would want thousands of times England's people. The rule's still point and England's living of 1750 are not one place; the opening is given as England's density, and what is wrong in it is mended where it starts (the backlog: food's share and Allen's ratio, births that fall too early, bushels an acre).
- **After 1900 it starves on three planets of five.** Played to 2050 (planets 1, 2, 3, 7 and 8), planets 1, 3 and 8 starve from about 1940 to 1955, planet 1 down to 120,000 people by 2040, its farms' land gone to pasture; at a fifth of England's density none of the three does. The opening is truer and the land market is not yet one that keeps a full country fed (the backlog, Mend first).
- **Not the density that gives England's wage in grain.** Fitted on the three densities, that wants 56 and 59 a km² on planets 1 and 3 and 141 and 184 on planets 2 and 7, past what was played, and it would make history's ruler a setting fitted to each planet.

## On the start page: how full the old country is

Since 21 December 2026 the new game's card has a row **Old country** under Start, shown only on the half-settled start: the settled start fills the region and landfall has no old country, so their people are their own and the row is hidden there. Three chips, each a term and people a km² of the old country's open land in 1750: **Thin 9**, **Middling 23** and **Full 45** (a fifth, a half and all of England's 45.4 of 1751; the island's `density`, `start.density`). Its line says what the stop is and that the full one is slowest after 1900; its tooltip says what it is and what it costs.

The choice is the island's `density`: kept in the page's remembered choices (`island: density=9.08`), said on the command line the page begins (`--island density=9.08`) and so in the save's head and in a note's and a script's `print` line ("begun half settled, density=9.08, ..."). England's is the core's own and is said by nothing, as every setting as it comes. Which stop a new game opens on when nobody chooses is `OLD_COUNTRY_USUAL` in `start_page.rs`: the release decides it, and it is the full country as main has it.

## Speed

A full old country makes the first years cost what the colony's later years cost today. That is one to three seconds of processor time a year by the timings in [works.md](works.md). It is Claude's estimate, not measured. Shops are counted already, and the cost follows the records far more than the heads.

## Open

- **The setting on the start page.** Half is the default, with none and all kept as choices and for tests. Stella left it to Claude ("Up to you"). Say so if it should be otherwise.
- **A region with no sea, range or river to part it.** The poorer climate is the fallback. Whether that reads as a cause is to be seen on pictures.
- **When computing comes.** After piece 5, read when the ideas arrive. If the region still finds them late, the honest choices are a larger region or years past 2050 sooner than the road has them. A date is not one of the choices.
- **None settled** keeps the home country as it is today, made up. It goes when trade with a world outside the region comes, after 1.0.
