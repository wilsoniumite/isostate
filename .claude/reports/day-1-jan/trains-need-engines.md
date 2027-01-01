# Nothing goes by rail or sea without an engine or a ship, and a fire

Hand-in of the builder and of the second reader of `piece/trains-need-engines`, merged on the night of 1 January, as they wrote it. `world::FORM` 85.

## The builder

### Done

- SEEN FIRST. Share of tonne-kilometres by rail carried by yards with no engine, on planet 5, luck 1, in the program of this morning. At 60 by 80 km: 26 in 100 for a country begun in 1825, all of it in 1835, 15 in 1870 and 62 in 1920. At 120 by 160 km rail was almost clean in all three years I ran (1820, 1870, 1920), but all traffic by sea in 1870 (16,500 t km a day) went without a ship, and on planet 7 in 1835 89 in 100 of it did. My 60 by 80 km country of 1820 had no railway with any of four kinds of luck, so I did not reproduce the 'all' of 1820.
- ROADS HAD IT TOO. On planet 7 in 1920 most yards counted 0 to 60 in 100 of the vehicles for their roads, because they reckoned with lorries they had not bought and not with the carts that stood there.
- GOES WITH WHAT STANDS THERE (trade/fares.rs, carrier.rs). The fare and the choice go by vehicles in the yard, cheapest to run first, and the cart takes what there is no lorry for yet. A new kind is wanted for everything only if it costs less with its price than the old one does without; until somebody makes it, he replaces what wears out with what is for sale. This also mends the line in open/trade.md on buses that stopped the coaches.
- THE ONE THING THAT TELLS A CART FROM AN ENGINE (cost/lent.rs). A neighbour lends a vehicle that has cost no more for years than a labourer earns in a year. That gives carts, pack horses and one day motor cars, and no engine, ship, barge or lorry. There is no list of names.
- ONE PLACE FOR WHO DRIVES (trade/drives.rs), the same for trains, barges, ships and lorries, loads and travellers. Without an engine of its own a town uses the nearest yard on the same net with room. That yard burns the coal, wears the engine, hires the crew and is paid its part of the freight each week. 'The boats of another town' is gone as a separate path.
- WHERE NOBODY DRIVES nothing goes, and the ways on the board lead where somebody does. Before that last step planet 7 of 1920 sent loads round by road beside railways with empty trains, because a sea without ships was the cheapest way on paper. A second way by roads alone stands beside each way that needs an engine, for loads that find no room.
- THE CIRCLE. What would have gone for less with a train or ship, or stayed at home for want of room, is written down for the yard that could have carried it, and it buys for that as well.
- THE FIRST ENGINE (building/engines.rs). The company orders whole engines when the work on the line begins, keeps the coin for them apart, and sells them to the carriers of its home town from opening day. In iso-run ways --trial railway (planet 5, 60 by 80 km) ten engines were bought on the day the work began in February 1751, the line opened on 30 May 1753, and carriers bought their first engines about eight weeks later. In that trial engines are for sale to everybody, so it shows the timing and not that an engine works gets founded.
- A LATER FIRST DAY. Yards get whole engines and ships for the loads of that day, and companies of old lines have theirs in the shed.
- SUMS ON RAILWAYS. They already counted crew, coal and the engine; it was the real traffic that was free. Mended: where no fuel could be had at any price the sum still guessed one and lines were laid. Now no such line is laid, and the engines stand on the bill.

### Not done

- THE COMPANY AS THE ONE THAT RUNS THE TRAINS is proposed and not built. I think it is the truer whole: toll and fare would be one purse, and a line would stand or fall by its own trains. It needs a yard, fuel, crews, fares, inns and seats in building, which is most of trade/carrier.rs. I would do it by letting a Carrier belong to a company instead of a town, so the code stays one: my guess is a piece of its own about as large as this one, with a change of what is kept. drives.rs is already the one place that would name it.
- The late country of the long game was not tried. It knows no steam locomotive, and the change does not fit a program of 0.17.0 without much rewriting. Only ships and barges could have been seen there.
- No country begun in 1750 was lived up to its first railway, so how long a lived country without an engine works waits for its first engine is not known.
- Countries begun in 1835 were not weighed over six kinds of luck; I stopped those runs for want of time.
- The player's sketch of a railway does not show the cost of its first engines (in OPEN.md).
- No pictures were taken: nothing was changed in what is drawn.

### Measured

- AFTER, last program, iso-run gaps, planet 5, luck 1, mean of the first 60 days at 120 by 160 km: 1870 24,600 t km a day by rail and 6,200 by sea; 1920 18,200 by rail (both kinds) and 11,600 by sea; none of it without a vehicle. Coal burnt and engine wear were seen booked in iso-run follow on earlier builds of this branch.
- In the countries of 60 by 80 km steam railways are no longer laid in 1835 and 1870, because no coal is for sale there at any price; 1920 has 3,500 t km a day on electric rails.
- WEIGHED with tools/weigh.py, lucks 1 to 6, two years, 120 by 160 km, trains-20 (commit 30d052b75, the last that changes a rule) against merge-1 at 9a328da19. Difference counts as more than luck from t = 2.6.
- Planet 5 from 1920: hungry 79 before and 58 now (t -1.4); hands in works 22,168 and 22,238; works at work 2,771 and 2,751; ideas somebody works by 124 and 122 (t -2.3).
- Planet 7 from 1920: hungry 3,432 and 4,766 (t +0.5, single lucks from -7,040 to +10,973). Worse by more than luck: works at work 2,217 to 2,154, hands in works 16,598 to 15,410, hands at steam, engine and wire 13,960 to 12,602, wild land 14.7 to 15.6 in 100.
- Planet 5 from 1870: hungry 19,252 and 22,983 of some 575,000 (t +1.7; worse with four lucks, as good as equal with two). People in towns 12.0 to 11.7 in 100, more than luck. Prices there rise several times over within two years in both programs, so this country is a poor witness.
- Planet 7 from 1870 could not be weighed: the program of this morning stops in February 1870 with every luck, and so did mine. merge-1 has since had a mend for coin that cannot be counted; I did not try that country again.
- FROM 1750, six years, an earlier build of this branch (trains-14) against this morning's merge-1, lucks 1 to 6: planet 5 hungry 268 and 337 (t +1.7), invested 5.8 to 5.5 in 100 (more than luck); planet 7 hungry 165 and 67 (t -2.4). Not repeated with the last program.
- SPEED: thread seconds a day 0.600 and 0.588 (planet 5, 1920), 0.367 and 0.362 (planet 7, 1920), 0.496 and 0.468 (planet 5, 1870).
- SMOKE TESTS: all 63 passed on the last rule change (RAYON_NUM_THREADS=1, 545 s). The printouts and yearly counts are in D:/WS/isostate-work/scratch/trains-need-engines; my programs, planets and proof folders are deleted.

### Goals

"Land taken in: no difference beyond luck in hectares ploughed in the three final weighings. Technologies used: nothing goes by rail or between towns by sea without a vehicle any more, and railways of 1870 and 1920 still carry. But fewer lorries are bought, because a sound cart now counts: one country of 1920 made 56 a week instead of 105, and ideas in use went from 124 to 122 on planet 5. Works: unchanged on planet 5 within luck; on planet 7 from 1920 3 in 100 fewer are at work, with 7 in 100 fewer hands. I read this as demand that was not real (whole fleets of lorries wanted beside carts that counted as nothing) and freight that is no longer free, but I have seen the cause only in one country and have not proven it. People out of the fields: unchanged from 1920; 0.3 in 100 fewer live in towns from 1870."

### Weak

- Hunger is beyond luck in none of the three final sets, but 1870 on planet 5 leans worse (+3,700, t 1.7). I cannot say that nobody is hungrier there, only that six kinds of luck do not show it for certain. A second reader should begin here.
- Six builds of this branch were weighed in turn as I found faults, several on the same lucks, so the last figures are not wholly independent of my choices. New lucks would be a fairer test.
- Small ports depend on ships nobody builds: yards ask for tenths of a ship, and no shipyard is founded for that. On planet 7, from 1835 and from 1920, no ship stood in any yard and the sea trade stopped, while 7,600 and 22,900 t km a day would have gone that way. Loads go by rail and road instead. I did not look for towns that have only the sea.
- When coal runs out, loads already taken on still go for a few weeks while the yard slows down, so a little freight can move with only a part of its coal booked.
- An engine is still bought and worn by the hundredth, like every good; only the first ones are whole.
- The first engines stand on the company's bill though it sells them later, and the fare has their wear in it as well. So a railway looks a little dearer than it is, by one engine of some 500 to 2,000 pounds beside a line of 75,000.
- Whether two towns are on the same rails is judged by where their loads come on to them, and goes out of date for up to two months.
- Least sure places in the code: Carrier::fleet and ought (carrier.rs), Common::rates_of and hopes (legs.rs), and the hand-over of parts of a load to another yard (take_on).

### Elsewhere

- crates/works/src/road.rs, look_up and hire: works on the coast send loads to their own market by sea with a farmer's horse, no ship and no coal; 800 t km a day in 1870 and 2,400 in 1920 on planet 5. On rails hardly any. In OPEN.md.
- crates/trade/src/carrier.rs, fill_yard: ships and engines are asked for by the hundredth, and no yard is founded for a tenth of a ship. In OPEN.md.
- crates/building/src/hand.rs, Sketch::cost: leaves out the first engines. In OPEN.md.
- crates/books/src/due.rs:268: the program of this morning stops with 'min > max' on planet 7 from 1870 within two months, after prices run away; perhaps mended by 62b65e660, not tried.
- Countries begun in 1870 on planet 5: the price level rises several times over in the second year and up to a third of the people go hungry with luck 2, in both programs. Cause not looked for.
- Wages of rare trades run mad for a few hours: a train driver in Crossgarth (planet 5, 1870) made the crew's part of a kilometre cost 9 pounds in one fortnight instead of 0.004. Hiring in carrier.rs and cost/hiring.rs; seen once.
- railway_wagon: none made and 140 to 250 a week asked for in vain on planet 5 in 1920, in both programs; trains go on without them, as what only wears is owed.

## The second reader

### Done

- A NEIGHBOUR LENT LOCOMOTIVES. Cause: cost::lent held a vehicle's price against a labourer's yearly wage. In the country of 1870 on planet 5 (luck 2), where wages ran ahead of prices, a locomotive counted as lent in 6 of 10 towns after half a year and in 9 or 10 of 10 after nine months. A barge costs only about two yearly wages and was lent in up to 9 of 10 towns with luck 11. iso-run gaps could not see it, because it asks the same question. Counted by what really stood in the yards over 400 days, the builder's program moved 2,858 t km by rail and 296 by canal from yards with no engine or barge at all. Change: the rule now goes by the facts (no fuel burnt, and crew times hours under 16 a day), which gives pack horse and cart in every year. After: none without a vehicle in the same country.
- TRAINS WITHOUT COAL. Cause: a yard learned of its empty coal shed a week late and by a third at a time. Share of fuel-burning rail t km in the weekly accounts for which no fuel lay in the yard: planet 5 from 1870, luck 2, 400 days, 4.9 in 100 before and 0.1 after; planet 7 from 1920, luck 11, 150 days, 33.9 before and 13.8 after. Change: a yard promises only what it has fuel for, counted for each engine.
- LAND BEYOND THE SEA. Cause: where only the sea led to a town and nobody had a ship, there was no way at all, so no merchant thought of sending anything and nobody missed a ship. That is the circle the task warned of. Change: the way is there with no room, and what would have gone is a wish for a ship. On the world two_shores, lucks 11 to 14, people on the empty shore at the end of 1753, all four added: 6,342 in the old program, 5,451 in the builder's, 7,129 after. The cause is read in the code; four kinds of luck do not prove the figure.
- TRAVELLERS OF OTHER TOWNS. The yard that lent seats hired no crew and bought no coal for them. The amount is small: some 150 to 170 passenger km in 120 days in two countries.
- DOUBLE SEARCH of ways removed, and a loop in founding.rs that did its work through 'let _ = row' written plainly.
- Treaty 'Who drives' and the comments in lent.rs, drives.rs and engines.rs brought in line with the code.

### Not done

- Planet 7 from 1870 was weighed with the program just before my last commit (06e80fcaa), not with the last one. I stopped the repeat for want of time.
- The fuel shares after my change were measured at 10bf37b6f, before the merges of main, and not repeated.
- Planet 5 from 1920 and the six years from 1750 were weighed before main's new first-day prices came in, against merge-1 at 9a328da19.
- The late country of the long game was not tried, as in the builder's report.
- I did not add a smoke test for a land that only a ship reaches; it would take longer than some seconds.
- The branch has no ready/ tag: nothing in it stands on main alone.

### Refuted

- 'None of it without a vehicle' did not hold in general: 2,858 t km by rail in 400 days from one yard with no engine (planet 5 from 1870, luck 2). The builder's measure could not show it.
- 'No engine, ship, barge or lorry is lent' did not hold: by price against wage locomotives and barges were lent in most towns of that country within a year.
- 'That yard burns the coal, hires the crew' was not true for travellers of other towns: nothing was hired or bought for them.
- 'When coal runs out a little freight can move with only a part of its coal booked' was too mild: 4.9 in 100 of fuel-burning rail t km in one country and 33.9 in another had none in the yard.
- 'The circle' was not broken where only a ship leads: nobody could miss one. The builder had said that he did not look at such towns.
- 'Planet 7 from 1870 stops' was true of his program and is over since main's new first-day prices. It has been weighed now.

### Held

- The three causes named in the task are mended at their place, and the old path for the boats of another town is gone. I read the whole change and found no second path beside drives.rs.
- No coin from nowhere that I could find: freight for another yard's part is paid from purse to purse once a week, and never more than the payer has. Goods are given only on a later first day.
- No slower: thread seconds a day are equal within luck in all weighings I looked at.
- Planet 5 from 1920 is no hungrier, also with lucks the builder did not use.
- The first engine: a trial railway opened and had loads behind engines in its first year. That engine works come to be founded for it is not shown, as the builder says.
- Sending a game away and taking it up again in a country of 1900 gives the same days (smoke test), and a town that ends leaves nothing behind (smoke test on the dead).
- Engines ordered by a company are counted also when they come from another town, and what a folded company has left goes to its owners. Both read in the code.
- Merging main undid nobody's work: the difference to main holds only files of this piece.

### Measured

- All weighings: tools/weigh.py, lucks 11 to 16 (the builder used 1 to 6), 120 by 160 km, two years unless said. More than luck is t from 2.6.
- Planet 5 from 1870, main against the last commit: hungry 62 before and 29 after (t -2.4); hands in works 22,930 and 21,959 (t -9.4, worse with all six lucks); works at work 2,501 and 2,505; people in towns 35.4 and 36.1 in 100.
- Planet 7 from 1920, main against the last commit: hungry 913 and 2,463 (t +1.9, worse with five of six lucks); deaths 17,655 and 18,198 (t +2.3); hectares ploughed 240,697 and 247,615 (t +3.1); hands in works 16,785 and 16,153 (t -2.2).
- Planet 7 from 1870, main against the program before my last commit: hungry 80 and 71; wild land 17.4 and 17.1 in 100 (t -5.3, better); hands in works 15,157 and 14,824 (t -1.8); invested 12.9 and 12.2 in 100 (t -2.1). This country stopped on its first day until main's mend, in the builder's program as well.
- Planet 5 from 1920, merge-1 against 3bd8c278b: hungry 82 and 87; hands in works 22,774 and 22,093 (t -1.4); deaths 24,786 and 24,146 (t -2.9, better).
- From 1750, six years, merge-1 against 3bd8c278b. Planet 7: hungry 93 and 114 (t +0.7), hands in works 5,820 and 6,233 (t +2.7). Planet 5: hungry 285 and 210 (t -0.7), hands in works 9,765 and 9,194 (t -2.9). The two planets point in opposite directions.
- The builder's own program on my lucks, planet 5 from 1870: hungry 637 and 867 (t +0.6).
- One year of 1990, planet 7, luck 11, merge-1 against 3bd8c278b: hungry 373 and 377, works 2,468 in both.
- Speed, thread seconds a day: 0.5086 and 0.4993 (planet 5 from 1870), 0.1729 and 0.1731 (planet 7 from 1750), both merge-1 against 3bd8c278b.
- Planet 7 from 1920, luck 15, iso-run gaps, 420 days, first printed period: main shows 108,465 t km a day by rail with 0 to 2 in 100 of the vehicles for it; this branch shows 2,583, all behind engines. Tonnes sent between towns in that month: 44,581 and 35,379 (branch before my last commit).
- iso-run ways --trial railway, planet 5, 60 by 80 km, on the build of 411fbba74: the line opened on 5 April 1752; at the end of that year the carriers of Lowford moved 9,536 t km a day on it with all the vehicles it takes.

### Goals

Land taken in: nothing worse beyond luck; planet 7 has more ploughed land from 1920 and less wild land from 1870, both beyond luck. Technologies used: trains now go only behind engines and mostly with fuel. They still carry in 1870, 1900 and 1920 where there is coal or current, and hardly at all where there is no fuel. Ideas in use are unchanged within luck. Works: as many at work as before, but on planet 5 from 1870 they have 4 in 100 fewer hands, beyond luck. I read that as the price of freight that is no longer free, and have not proven it. People out of the fields: no difference beyond luck in people in towns; on planet 7 from 1920 0.3 in 100 more live off the land.

### Weak

- Hunger on planet 7 from 1920 leans worse with my lucks (t +1.9) and with the builder's (3,432 to 4,766). 'Nobody hungrier' cannot be claimed there. With luck 15 the making of diesel, coal and crude oil collapses within a year in both programs; rails without fuel used to hide that. I looked closely at that one luck only.
- Where a yard has two kinds of engine the share of each is reckoned on the day of account and not when the load was taken on, so some loads still go without their fuel: 13.8 in 100 of fuel-burning rail t km in the worst country I found.
- Before the merge of main the countries of 1870 on planet 5 had wages and prices running away, and the lending fault was seen there. I did not look for it in the calmer countries of today; the new rule does not depend on money at all.
- A town that only a ship reaches still waits for its ship: with luck 11 on two_shores a run of 1,000 days showed no sea trade at its end, also after my change, while another command with the same luck showed it in the third year.
- The shed of an old company and the yards of the towns both get engines for the same loads on a later first day. I counted 2 locomotives in sheds beside 15 in yards (planet 5 from 1870, luck 11) and left it.

### Elsewhere

- crates/building/src/links.rs, better_it, and facts/ways.toml, electric_railway: see 'left', the first entry. In OPEN.md.
- crates/trade/src/carrier.rs, used_up: what does not keep is never taken from the yard, so electric trains and trams run whether or not current came. Older than this piece; the line in open/water-and-wires.md now says so for trains too.
- Planet 7 from 1920: crude oil, coal and diesel fall to a tenth or less within about a year in both programs. Cause not looked for.
- Still open from the builder's list and not checked again: crates/works/src/road.rs (works on the coast send goods to their market by sea with a farmer's horse); crates/building/src/hand.rs, Sketch::cost (leaves out the first engines).

### Left

- A railway that gets its wires is without trains from that day: no steam engine goes under wires by the facts, and no electric one stands on the bill. Companies planned such lines in 1902 and 1903 in a lived country of 1900 (57.7 and 19.2 km); I did not see one finished. Read in the code, in OPEN.md. It should be mended before long lives past 1900.
- Electric trains and trams run without current (open/water-and-wires.md).
- Ships and engines are asked for by the hundredth, so a small coast waits for years (in OPEN.md).
- Some fuel is still missing where a yard has two kinds of engine.
- Old companies' sheds hold engines for loads that the yards have been given engines for already.

### Missing

- The company as the one that runs the trains is proposed and not built, as the task allowed.
- Nobody has lived a country from 1750 to its first railway, so how long a lived country without an engine works waits for its first engine is not known.
- The 'all of it without an engine' of 1820 on 60 by 80 km was not reproduced by the builder, and I did not try again.
- The player's sketch of a railway does not show the cost of its first engines.
- No try in the late country of the long game.
