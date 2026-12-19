# The reckoning: what a thing costs to make here

Written on 18 December 2026 by Claude, as a second answer to Stella's question of that day (quoted in [hours.md](hours.md)), after her blog, both papers, the labour repository and the game were read again. She said: "yeah, write them up and send them to the managing session". The other page of that answer is [opening.md](opening.md). Piece 1 is built, and its rules are [rules/reckoning.md](../rules/reckoning.md); the rest is not. This page takes "One reckoning" out of [works.md](works.md), where it was the last piece of its line, and makes it a piece of its own, built first. Since 19 December piece 2 is taken up by [supply.md](supply.md), where a plan reads the price it leaves, and the rate in piece 3 is given ([given.md](given.md)).

## Today

Each month everybody acts on last month's market price.

- Households spend by it, the land reckons what a unit of its work earns by it, and a works runs and is founded by it. A founder's return is this month's margin.
- A price moves toward where it should be by a step of at most 12% a month, between a floor and a ceiling. The price people expect is last month's, smoothed (`expect_rate`).
- Only a town's wage is found within the month.

No part of the game works out what its ground, its methods and its people imply. Three places make part of the sum, and none steers anything:

- the gauges, once a year for the whole region, read by nothing ([rules/gauges.md](../rules/gauges.md));
- matter, when the goods are compiled, at its own prices;
- the prices branch, as what one maker would ask for one step.

What that does, as far as it was looked at:

- **Four truthful rules were built on 18 December, and only one could be landed, in part.** Each passed its bench.
  - With prices that ration, the island dies.
  - With crops and land by its rent, hungry months rise from about 20 to 500 a start.
  - One budget landed with one round of clearing. With its later rounds, a colony's money wage doubles and no working of ore pays ([rules/wants.md](../rules/wants.md), "One round, not several").
  - Who knows how waits for an economy that works iron.

  [market.md](market.md) names the shape they share: "a curve read at one point and used far from it, or households and makers choosing again next month at a price the market has already left."
- **A history is chaotic.** Two games that differ by one part in a million million are a third apart by 1900 ([works.md](works.md), "Measured"). Claude's reading: nothing says where a town's prices and plant belong, so nothing pulls them back.
- **A fault cannot be told from a fact.** When a run looks wrong, it is traced month by month to learn whether the world implies it (a farm hand who feeds ten) or the travel made it (a brickworks that could not buy its ore).

## The idea

**Every good has a cost of making it here, and people know roughly what it is.** A merchant of 1750 knew what a brick cost to make. The reckoning is that knowledge, worked out once a year for every town and every good. It takes the cheaper of two:

- **made here** by the cheapest way the town knows: its inputs at their own reckoned cost, its hours at the town's wage, its ground at the rent, its plant at the rate and its wear, with a machine in place of a hand wherever the machine is cheaper ([rules/tasks.md](../rules/tasks.md));
- **brought** from the town where it is cheapest, with the carriage.

So every price comes apart into four parts: **hours, ground, waiting and carriage.** This is the sum of Stella's paper, *Pinning the Wage to Scarcity and Technology*, which calls it the cost recursion: every price resolves into the hours and the things nobody can make along its whole chain, with interest on the plant.

Call the result the **reckoned price**. The **market price** is what the thing sells for this month. The two part when a stock is short, a plant is too small or news is late. The gap is the signal. A gap above rations today's stock and calls a builder. A gap below closes a works.

It is not foresight. It uses this year's methods, wage, rent and rate, and knows nothing of next year's inventions.

## Who reads it

- **Merchants.** A kept sack is worth the reckoned price and the season's carrying, not this month's asking ([market.md](market.md), "Keep it").
- **The land** sows and hires for a year's ask at the reckoned price (market.md, piece 5; [goods.md](goods.md), "Crops, parked").
- **Households** plan their year (hours, saving) at reckoned prices, and buy the month at market prices.
- **A founder, and a works at its review.** The reckoned price holds the rate on the plant. So a new works pays where the market price stands above it, and a works should close where it stays below.
- **Machines for tasks.** Their cost a unit is this sum already, with 12% where the rate will be.
- **Make or buy, and one roof** (works.md, W5 and W6), as written there.
- **The gauges** read it, town by town, where today they reckon their own for the region.
- **The player.** The goods screen shows what a thing costs to make here, in its four parts, beside what it sells for. The map shows the gap. That is most of an answer to "why is that there?"

## The resting state

Given the wage, the rents and the rate, every reckoned price follows. So little is left to find:

- **A wage for each town,** from both sides: what the machine that ties with a hand costs, and what it takes for a household to sell the hour ([hours.md](hours.md)).
- **A rent for each ground:** what is left when its produce is sold at reckoned prices.
- **The rate:** where what households would hold as wealth equals the plant, the ground and the coin there is to hold ([rate.md](rate.md)).

Solve those few and the region's resting state is known: what is made where, by how many hands, and what a wage buys, with today's knowledge and people. They are the four lines of the paper's model (ledger, wage, clearing, claims), a town at a time.

Three uses:

- **The opening.** A game begins in the resting state of 1750, with the people the land feeds ([opening.md](opening.md)).
- **What if.** After an edit the screen can show where the region is heading before it gets there.
- **A ruler for every run.** A run far from its resting state has a fault in its travel. A resting state that is itself odd has a fault in the world.

With works of a least size, and towns that could stand in more than one place, there may be more than one resting state. Take the one nearest last year's.

## What goes

Each with the piece that makes it pointless:

- the price people expect as last month's, smoothed (`expect_rate`), and the smoothings beside it (piece 2);
- the gauges' own chain (piece 1);
- `pop0`, the six towns and the opening works named in code (piece 3, with [opening.md](opening.md));
- the warm-up (piece 3).

The price step, its floor and ceiling go with prices that ration. The 12% goes with the rate.

## Pieces

Each ends in something to look at.

| | Piece | Done when |
|---|---|---|
| 1 | **The reckoning watches.** At each year's end, for every town and good, at the year's wage, rents and 12%: the reckoned price, its four parts, and the way or the town it comes from. It moves nothing. It is on the goods screen and gives the map two measures, the reckoned price and the gap. The report prints the widest gaps. | A run with it on is the same run to the byte. Every good with a maker has a reckoned price in every town that can reach one. The four parts add up to it. The gauges read it. |
| 2 | **Plans read it.** What a kept sack is worth, the land's year, a new works' return, the machines' cost. Prices that ration and the crops come back from their branches on it. The works' plans read the price's path (built, 19 December 2026). | `expect_rate` is deleted. market.md's benches pass in the game. Two games a nudge apart are read at 1900 and the distance is written down, whatever it is. |
| 3 | **The resting state.** The wage from both sides, the rents and the rate. Built on the bench of hours 1 and 2 and of R1, R2 and R5. | The opening of opening.md. A what-if shows where it is heading. |
| 4 | **Make or buy** is W6 of works.md, reading this. | As works.md says. |

Piece 1 is built (18 December 2026). It is a new module that reads the state and writes records, with a row on the goods screen and two measures for the map, so it meets nobody's files in the month. Piece 2 goes with the land's season and R1. Piece 3 goes with saving and hours.

**Piece 2, tried on 19 December and not landed.** The report now prints what every plan reckons it earns, and at what prices (`plans.rs`). On main, a new works' plan reckons 250% to 1,050% a year at the median, and up to 800,000%; growth 25% to 450%. These are true readings of market prices that stand forty times above cost for decades; the plant they buy is near its cost. The trial read the reckoned price instead, for what a plan sells and buys and for the machines. It played far worse: by 1900 the real wage was near nothing, half the goods were unmade and no rail was laid, on all six histories. Claude's reading, traced: at the reckoned price the town's cheapest way earns about the rate and every other way less, so a gap never calls a builder (iron at Oakwick sold at 56 against a reckoned 0.29 in 1850, and no furnace came). And where a good has no reckoned price (a way whose input has none drops out), the plan still read the market, so what little was built went there. The reckoned price is where a price ends, not what a builder plans on. The plan should earn the gap while it lasts and the rate after; how long a gap lasts is measured next, on main, with what holds builders back. `expect_rate` stays: the land's hiring reads it until the land's season.

**Why gaps last, measured on main (19 December, a throwaway trial; planets 1 to 3, both starts, to 1900).** A spell is the years a town's market price of a good stands above twice its reckoned price. On main a spell lasts 10 years at the median and 53 at the ninth tenth; a spell that is ever wider than tenfold lasts 36. Three things that hold builders back were each loosened in turn: the year's room (`works::year_budget`) taken away, the owners' whole purse offered instead of a quarter (`firms::town_pool`), and no carting to market in a plan. None shortens the spells: medians of 9 to 10 years and 33 to 37 for the wide ones. Taking away the year's room builds more and lives better (real wage 1.85 to 2.17 at the mean of the six, goods made 136 to 153, rail 1,555 to 2,294 km with the pool too), but with fewer people (625,000 to 483,000), as the parked R1 found. The widest gaps say why: tool steel stood at 350 to 400 times its cost in ten towns of planet 1's settled history for 19 to 112 years, while one to three works of it stood in each town, **idle** (use 0.00 to 0.06), their steel delivered in full, the owners' pool a thousand times the plant's cost, and about 300 months of sales on the shelf. Nobody bought it, and the price did not fall. So the longest gaps are not held by builders: they are held by the price rule, which lets a price stand far above cost over a full shelf (`prices::mark` and its anchor, [rules/prices.md](../rules/prices.md)). Traced to the line and mended the same day: the glut brake turned the works away, nothing arrived, and the month's imbalance read every ask sold off the full shelf as a full shortage, which carried the anchor to the ceiling ([rules/prices.md](../rules/prices.md), piece 8). With the brake's refusal no longer read as a shortage, spells last 4 years at the median and 42 at the ninth tenth (devlog, 19 December 2026). History's ruler: a new good's price falls toward its cost within a decade or two; fine cotton yarn fell to about a tenth of its 1780s price by the 1830s (Ellison 1886, from memory).

**The plan's price, a design.** A plant lasts about 25 years (4% wear). Over its life the good sells at the market's price at first and at the reckoned price after, as other works come. So a plan reads, for each output, the price on that path: the market price, faded to the reckoned price at a speed `s` a year, the time a gap takes to close in this region; and for its inputs the same path. Its return is the year's return over that path, discounted at the rate. Where the market stands at the reckoned price it is the rate, and where it stands far above, the plan earns the gap for the years it lasts and no more, so a 40-fold price no longer reads as 9,000% a year. The gap calls the builder, and the reckoning prices him. The speed is measured, not picked: the median spell of a gap, once the faults below are gone, read from the game's own past years, town by town or for the region. Until then no speed is honest. The hurdle is compared in the reckoning's own terms (the same use and the same wear), or the cheapest way's 13.6% against 12% decides alone. Every good a works can make needs a reckoned price: a way whose input has none borrows the input's market price for that pass instead of dropping out.

**Piece 2's first part, built on 19 December 2026: plans read the price's path.** In the design's order, each step measured alone on planets 1 to 3, both starts, to 1900 (means of the six; devlog, 19 December 2026):
1. **The year's room went, and came back the same day** (`works::year_budget`, `year_room`, `room_share`, `works_added`, `ByMonth::room`). With ideas on history's calendar merged, the settled islands without it held 0.53 to 0.86 of main's people in 2050 and fell behind in output a head from 1890, whichever other piece was switched back (devlog, "The year's room stays until W3"); it stays as the stand-in for plant that takes time to build until W3. Measured alone, before the merge: Alone: real wage 1.72 to 2.45, goods made 141 to 164, rail 1,662 to 2,461 km, hungry months 80 to 60, people 704,000 to 652,000. The fewer people are traced: planet 1's landing was richer by 1850 (a real wage of 2.44 against 0.50), schooled its children 7.6 years against 3.2, and had 2.5 children a woman against 4.6, which is births' rule reading the living. A landing digs its first iron ore later (1786 and 1789 against 1772 and 1767 on planets 2 and 3), and then ten to forty times as much by 1900.
2. **Every good a works can make has a reckoned price**: a way whose input has none borrows the input's market price for that pass (rules/reckoning.md). The town-goods a works could make with no reckoned price were 144 to 1,710 a history in 1800 to 1900 on main; none now. Alone it plays a little worse (real wage 1.57, rail 1,289 km, planet 2's landing laying none), most likely because a borrowed price carries the input's gap into the reckoned price and so into the ceilings (`longrun::ceiling_at`); after step 1 it moves little (2.45 to 2.35).
3. **The speed `s` is measured** from the game's own past: one over the median spell of the region's gaps over twofold, the open spells counted as lasting at least as long as they have (the product-limit), kept each year (`Reckoning::speed`). It reads 1 in 1750, when every spell is a year old, and 0.07 to 0.25 a year from 1800 to 1900: a gap lasts four to fourteen years at the median. History's ruler, opened: the price of fine yarn of 100 hanks to the pound was 38s in 1786, 19s in 1796, 7s 2d in 1806 and 5s 2d in 1812, its labour and capital over the cotton 34s, 15s 6d, 4s 2d and 2s 10d; of 40s yarn 14s in 1779 and 1s in 1812 (Ellison 1886, pp. 55 and 61). That margin fell at about 0.08 to 0.10 a year, tenfold in a generation, and it holds the inventions' falling cost as well as the gap: the game's gaps close one and a half to three times as fast, within the decade or two the ruler asks.
4. **Plans read the path** (`plans::path`, rules/works.md, "What a plan reads"). Over the plant's life at 4% wear, discounted at the rate, the market price faded to the reckoned at `s` is worth the reckoned price plus `(rate + wear) / (rate + wear + s)` of the gap: a plan earns 39% to 71% of a gap from 1800. The hurdle is the reckoning's terms: 13.6% for a site, 16% for a works' growth on its books. With 1 and 2 under it: real wage 2.35 to 1.89, people 724,000 to 743,000, goods made 162 to 159, rail 2,435 to 2,354 km. Against main: real wage 1.72 to 1.89, goods made 141 to 159, rail 1,662 to 2,354 km, hungry months 80 to 48, people 704,000 to 743,000.

**What the plans reckon now.** A works' growth, its books re-read on the path, reckons 57% in the 1740s and 8% to 18% a year from the 1830s, where main's reckons 70% to 150%: history's band (Allen 2009, p. 4 and Fig. 3, read: Britain's gross return on capital near 10% in the late 1700s, 15% early in the 1800s, over 20% by mid-century, on Feinstein's capital stock; Harley's cotton firms 9% to 13% net, Hudson's woollen firms 12% to 16% on business capital in the 1850s, both as Allen gives them). The works' profit over their plant, all of them, falls from 50% to 26% by 1900 (main: 60% to 100%). A new works' plan, proposed, still reckons 190% to 450% at the median. Two causes, both read from the plans: the median proposal sells at 2.4 to 5.6 times the reckoned price on its path, because gaps over twofold still last five years at the median and 48 at the ninth tenth; and a unit's plant is 0.15 of a year's sales at the reckoned price, so a gap of one times the cost is a return of several hundred per cent. History's capital stood at a year or more of output, and half of a firm's capital was stock and credit, which no plan here counts. The second is W3 of works.md (plant at its real size) and the works' own stocks; the path cannot honestly read the first away.

**Not yet:** `expect_rate` stays, read by the land's hiring (`econ::step_month`, `pe = st.pexp`), the land's machines (`machines::end_month`), a new town's expected prices (`prices::found_town`) and the moving districts (`peopling`). Deleting it takes the land's season (market.md, piece 5) reading the path as the works do, the land's machines reading it too, and the two peopling rules dropping `pexp`. The land's season is the place to do all four. Games a nudge apart (1e-12, 2e-12 and 3e-12 on the issue, and none) at 1900, four draws: a history's people vary by 9.9% (standard deviation over mean, the six histories' average) where main's vary by 6.8%, its real wage by 9.0% where main's by 13.1%; the mean of the six by 7.3% in people where main's by 3.6%. A single pair had read 13% against 1%, the luck of the pair. A works' growth is paid from its own earnings (works.md, "The review"). With the room back, against main 67522bff, one draw and one nudge: settled people in 2050 1.06 to 1.15 of main's, the settled real wage lower (planet 2's 2.22 to 2.27 in 1900 against 2.82 to 2.84), which moves toward history, main's settled wage rising about 3.7-fold to 1900 where England's rose 2.3- to 2.6-fold. Prices that ration and the crops have not come back on it.

**What must go first,** in this order: (1) the price rule that lets a price stand at hundreds of times its cost over a full shelf and idle works, since no plan can be honest about a price that never falls (done, 19 December 2026); (2) the year's room, which slows building where little is made and which R1 already found it could do without; (3) the reckoned price for every good. The pool and the carting to market are not what hold gaps open.

## Rulers

To read beside a run, never to steer by. Each source is to be opened before its number is written down.

- What common goods cost in hours of work in 1750 and 1850, beside the reckoned parts (Clark's and Allen's price series; from memory).
- How long a price stays off its cost after a short harvest. market.md's bench says seven months.
- The share of a price that is hours, ground and waiting along its whole chain. The labour repository's ledger measured it for the United States, 1997 to 2023.

## What it touches

- **Works:** "One reckoning" and W6 are this page. W3 reads the reckoned price of plant.
- **Prices that ration:** the maker's ask becomes the reckoned price, and "keep it" reads it.
- **The rate:** the rate is the one price the reckoning cannot find from costs, and rate.md finds it. Wealth is held as plant, ground or coin, so the rate, the price of ground and saving are one sum. Claude's view: R1, R2 and R5 are one piece.
- **Hours and incomes:** the wage from the household's side, and who is paid each of the four parts.
- **Goods:** the compile refuses a good whose return in the opening year is outside a wide band. The reckoning is the game's own, yearly form of that test.
- **The window:** the goods screen's row and the map's two measures ([screens.md](screens.md), [map-views.md](map-views.md)).

## Open

- **Once a year, or each month.** A year is enough for plans. Whether a month's wage should move the reckoned prices within the year is for piece 2's bench.
- **Shillings or hours on the screen.** The reckoning's parts are hours at bottom. With money growing 1.75% a year, prices rise 155-fold by 2050 and every graph has to undo it. Claude leans to showing what things cost in hours of common work, with coin kept in the purses. This goes with rate.md's "What a shilling is worth", and is Stella's to settle.
