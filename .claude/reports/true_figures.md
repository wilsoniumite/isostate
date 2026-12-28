# true figures

## What the builder said

**commits**

- 28da09694: the alias "unmet" for "short" is taken out, because one name stood for two figures; the test a_name_is_one_figure guards it.
- 085cff208: a chart has one kind of point over its whole span (yearly values where some of the span is only known by years) on the pages, cards, maps, timeline and chronicle.
- 145b68b13: bread in the larder is added up over all people and divided once by what they need.
- ae6542d22: rent that a law shares out is paid as Why::Dividend and no longer as Relief; the government tells its true reasons for borrowing and for ending works.
- a49dc07e4: a month is told at what was paid in it and not at the price of its last market day (price, output, wage, rents).
- af6ebc40f: what users go without and what dealers would have carried off are two figures (unmet and dealers_short).
- a81367caf: the cost that is shown gives each by-product its share; CostLine::cost, by which people decide, is unchanged.
- baa8c5153: the price level of a year is linked to the year before by what was paid in both years, and rooms count by the rent of running leases.
- 24b988899: works in use counts plants that stand ready, and each row of small shops once; closed ones have a figure of their own, plants_shut.
- c220760e8: beside the bank rates stands how many banks are open, how many lend, how many make venture loans, and how much was newly lent.
- f2877478f: front figures for the four goals of a century, first on the page of figures and in the record.
- 2b8cd022b: an engine idea counts as used only where such an engine turns something.
- 6ed2d121f: the government is a thing that can be pointed at (Thing::State), and a borrower with eight loans is one line on a bank's card.
- 97cfd999e: one scale for all news (record/scale.rs), one item for what goes on, small sales and failures added up by month and town (record/heaps.rs), and yearly news of hunger deaths, people who left, idle works and dying trades.
- 4ba315397: the kept years of a game are spread evenly over all of it.
- 7c2b4d7d5: savings behind shut doors are a figure (savings_shut), and a price that ran says whether users or dealers lacked the good.
- 656052850: how large a queue at a bank is among its kind has an upper end.
- be3de4236 and 6b7b409e5: the page of failures names each failed firm, and its dates stand in a column.
- 49ce698eb: a dear price weighs in the news by the square of what it takes from a living.
- ba62ad013: the sentence on how many a farming person fed in England follows the source in comparison/numbers/world.csv (about 2.7 in 1759).
- 09d3f81ca: the yearly toll says hunger and want, which is what the figure counts.
- 3bff32685: main's line of counts (vitals.csv) takes ideas_used from the record, so there is one sum for it.
- 036953a16: closed works are told of only where there are some.
- 25efd21d4, fb4487ade, 2136ee69d: merges of main; 25efd21d4 also changes treaties 134 and 104 where they stand, adds two treaties by name at the end of TREATIES.md, takes three answered lines out of open/ and puts four new ones into OPEN.md.
- 2df734d24: a gap in the list of OPEN.md is closed. This is the head of piece/true-figures.

**done**

- Price level. Cause: a plain mean of twelve monthly prices was linked to coin over amounts of the year before, which drifts upward, and rooms counted at what a newcomer is asked. Change: yearly links on what was paid in both years, and rooms at running leases. Seen: in one small country the level of 1763 is 140 instead of 1,019. In the long game, reckoned again in Python for goods only, 1780 to 1853 is 0.42 times instead of the recorded 2.08 times; a direct comparison without any chain gives 0.45.
- Value of a month. Cause: the last market day was used, also where only a crumb was sold. Change: the average paid in the month. Seen in June 1854 of the long game: fruit 3.36 instead of 15.70 pounds a tonne, output 135 instead of 194 million pounds a year.
- Works in use. Cause: closed works were counted as able to work, and a row of small shops was multiplied by its number twice. Seen in June 1854: 9.9 in 100 instead of 7.6, with 25.8 in 100 of the capacity closed and now told apart.
- Lacks. Cause: dealers' orders were counted as want. Seen in June 1854: the share of wanted wheat that was missing is 0.08 instead of 0.37; of 16,366 tonnes of salt asked for in vain users lacked 1,671 and dealers 14,695.
- Cost shown. Cause: by-products were taken off at their full price, so the main product looked nearly free. Seen in June 1854: wheat 9.33 instead of 2.99 pounds a tonne, beside a price of about 72. Milk stays at 1.57. The sums by which people decide are left alone and still use the old cost.
- News. Cause: each teller weighed his news against others of its kind, and a queue at a bank had no upper end. Change: everything is held against all people or all coin of the country. Seen when the long game's news was weighed again in Python: bank queues are 28 of 137 items that slide in from 1820 to 1854, where they had been all 89, and the bank failures of 1769, 1792 and 1851 (26.2, 19.7 and 18.2 million pounds) come first in their years. Of 2.46 million happenings 1.50 million small ones become 0.19 million lines.
- Yearly news that nobody told before: lives lost to hunger and want, people who left, works that stand idle, trades that died. Seen on the News page of planet 7: "Hunger took 236 lives in 1761, 6.2% of all deaths", where the old page showed only first buildings and one tax.
- Bank rates. The Money page says how many of the open banks lend and make venture loans, how much was newly lent, and what shut banks still owe. Seen in June 1854 of the long game: 6 banks open, 3 lend, none makes venture loans, and 15.6 million pounds of savings lie behind shut doors.
- Kept years. Cause: ten late years filled the room, so ninety years were thrown out. Change: an even spread. The test a_century_stays_in_sight passes; no real game of a century was lived with it.
- Charts. Cause: months for the last ten years and years before them stood in one line. Seen on the page of figures of planet 7 from 1751 to 1762: hunger is one even line of yearly points, where the old one had single months up to 1,750 people.
- Small mends. The larder of June 1854 reads 21.7 weeks instead of 435,422. The shared rent is an income of its own beside relief, seen in a run under Stella's land law (1.40 pounds a head as dividend and 0.02 as relief in 1750). The page of failures covers twelve months, the largest first, with small ones added up. The government's reasons, the eight lines called Region on a bank's card and the high-pressure engine without an engine are mended in code; the last two were not seen on a page.
- Front figures. The page of figures begins with the first year and today side by side for land under farming, ideas in use, building as a share of output, people living off the land, people fed by each farming person, and people working in works.

**not done**

- Deposits still count what banks keep with one another (27 of 59 million pounds at the end of 1843), and the capital of banks counts their stakes in each other. The board does not say whose savings they are; it is written in OPEN.md.
- Even with by-products sharing, corn costs about a fifth to an eighth of its price, because the sum for a hectare has no seed, no fallow and no way to the field. Founders reckon with it, so a mend changes histories and does not belong into this piece; it is written in OPEN.md.
- The long game was not lived again from 1750 with the new record. Only fifteen days from June 1854 were, on the program she played with my commits on top.
- A gap in prices is still explained by carriage where waiting and risk are most of it, and the bar Self-employment is still mostly farming. Both are in OPEN.md.

**measured**

- Same history, final proof: tools/alike.sh iso-base.exe iso-proof3.exe. Old is main at b80a4d6c5; new is my branch at 6b7b409e5 with a patch, never committed, that leaves the new fields out of the kept bytes and keeps the old larder sum. Eight countries (planets 7 and 5 with lucks 1 and 2 for one year, 7/60x80 from 1900 and from 1990 for one year, 5/60x80 luck 1 for 8 years, 7/40x60 luck 2 for 14 years): all the same to the bit, "Not one history has changed". Of 254 figures 24 are told otherwise and all of those are meant; 13 are new.
- Same history, earlier: manager/alike.sh on main b5ba88199 against an earlier proof build gave SAME for six countries, and planet 7 with --cut 90,110 for five years (1750 to 1754, luck 1) had the same fingerprint every year.
- Under Stella's law of rent to all: planet 7, --cut 90,110, luck 1, 1750 to 1753, the old program against my build without the patch: 22 figures (people, births, deaths, hungry, coin, works, taxes and others) are the same in all four years. No fingerprints were compared there.
- Late country: run --game "The hot lands of Planet 1 4" --take-up last.world --days 15, the program she played against the same with my commits: people 2,844,435, hungry 39,345, hands in works 31,230, coin 40.5 million, deposits 25.3 million and investment 5.15 million pounds are the same in both; the figures in 'done' differ as told.
- Price level of planet 7, 7/40x60, luck 2 (vitals.csv, first month is 100): old 167, 1,208, 1,085, 1,019 and new 113, 145, 148, 140 for 1750, 1755, 1760, 1763.
- Smoke tests: check --all with RAYON_NUM_THREADS=2 on the final program: all 52 passed in 577 s. On an earlier build all 53 of that time passed.
- cargo test --release -p record -p game: 7 passed, before the last merge of main.
- Time: thread seconds a day are within 9 in 100 of the old program in all eight countries, five a little higher and two lower by more than 5 in 100. The computer was full, so this only says that nothing large was added.
- Pictures were taken with iso-run view and read for planet 7, --cut 90,110: money, failures, news, figures, government, goods and an earlier day in 1754. The old program's pictures were read for figures, news and failures only.

**goals**

Nothing in the four goals themselves changed, because no history changed. What changed is that they can be read, on the page of figures and in the record. Land taken in: 35.4 in 100 of the dry land is farmed in June 1854 of the long game, and in the small country of planet 7 it goes from 35 to 38 in 100 between 1750 and 1762. Technologies used: 41 of 69 known ideas are used in June 1854, and 4 of 7 in the small country in 1762 (3 of 5 in 1750). Works built and invested in: 9.9 in 100 of what ready works could do is done in June 1854, 25.8 in 100 of the capacity is closed, and in the small country building rises from 3.1 to 4.1 in 100 of output. People drawn out of the fields: 69.9 in 100 live off the land in June 1854, each of them feeds 1.43 people, 8.0 in 100 live in towns and 2.3 in 100 of those at work are in works. In the small country it goes the wrong way: from 39 to 49 in 100 living off the land between 1750 and 1762. Every price level, output and works-in-use figure quoted from earlier runs is on the old measure and must not be held against new ones.

**same history**

True

**changes what is kept**

True

**weak**

- A plain alike.sh of main against this branch will say that the bytes differ, because new fields are kept. The proof rests on my patch, which is in D:/WS/isostate-work/scratch/true-figures/py/proof.py; whoever doubts it should read that file. It hides exactly the new fields, the new reason Dividend, the filing of families' room rent, and the larder sum.
- After the proof build came the last merge of main, one line in vitals.rs, a sentence about closed works and OPEN.md. They are covered by the smoke tests and not by a second likeness test.
- How hard a thing is beside hunger (0.2 for idle works, 0.6 for people who leave, 0.3 for savings behind a shut door and so on) and the table for laws, ideas and roads in record/scale.rs are my judgement and have no source.
- A dear price now weighs by the square of what it takes. I chose that after prices of hides and tallow filled the News page of a small country; the reasoning is in the code, but it is a choice.
- The long game's price level and news were reckoned again in Python from its tables, without rooms for the price level and without price runs for the news. The program itself has not told that century.
- The months within a year still stand on the amounts of the year before, so the price level inside a running year is less sure than at its end.
- Where hardly anything was sold in a month the price shown is partly the slow remembered one.
- Small sales and failures are added up when the month is over, so anybody who later looks for a single small one in the record will not find it.
- The first commits were each compiled one by one before I changed a commit message and left out one commit of documents by a rebase; I did not compile each of them again afterwards.
- All runs with pictures are of small young countries of 125,000 to 200,000 people.

**elsewhere**

- crates/cost/src/acres.rs:36-75: the cost of a hectare has no seed, no fallow and no way to the field, so corn, milk and meat look far too cheap to make. It is used for decisions.
- crates/trade/src/gaps.rs:362-387 with words/en/trade.toml:39: carriage is said to take the rest of a gap in prices also where waiting and risk are most of it.
- facts/living/herds.toml:611-624 with crates/cost/src/hands.rs:84: steam threshing asks for power and for no engine.
- crates/record/src/list/country.rs (ready) and list/money.rs: M1 and deposits count savings behind shut doors and what banks keep with one another.
- crates/trade/src/ice.rs with crates/record/src/scale.rs:93: news of ice weighs at most 0.6 and a headline begins at 1, so the paper never has it unless a tenth of the country could be counted by it; the open line in open/screens.md still holds.
- Not a fault of code: main's counts (crates/game/src/vitals.rs) have off_the_land, each_feeds and in_towns, which are the same as my land_people_share, feeds and town_share. Whoever tidies up could let the counts read those from the record too.

**ready**

True

## What the second pair of eyes said

**commits**

- The builder's commits 28da09694 to 2df734d24 stand unchanged. Mine come after them on piece/true-figures.
- b3cac3ce9: news that goes on is recognised by what is said about whom (words, thing, name) and no longer by its kind. Dealers who give up count by heads and no longer by a sum of weights. Two tests.
- 039ca1c90: a headline of the paper's own stands only where it is true ('The bank of X breaks' stood over a bank that opened again). The coin that earned a thing its place is told as a weight and not as the sum.
- e3e0bda08: a chart of ten years keeps its months in January too. One test.
- 2cea56fa6: the parts of a shown cost add up to the whole cost of the run, also where the run does not pay.
- 0bf656ac2: ideas about current from a wire, and about engines that sit in the machine itself (tractor, chainsaw), are not judged by what turns the works of the town.
- 33f457a7f: a month is lived again only out of the year directly before it.
- 2eb4c1feb: a bank that opens again is on no list of failures.
- 2770bd35c: a sale of land and a new house count a tenth in the news, since nobody loses by them. A field without seed is no longer explained as 'x% of a usual harvest'.
- 86594afb6: rents count only where they are paid, and no longer as promised.
- 2c30ead62: merge of main at fae1f2084 (FORM 51), both lists kept in OPEN.md and TREATIES.md, two open points added. This is the head.

**done**

- Rents in the price level. Cause: the builder counted what leases promise. In the cool country (planet 5 at 48,-20, 60 by 80 km, luck 2) families promised 720,526 pounds in the famine year 1754. They paid 106,208, part payments and houses bought among it. Rooms were 43 in 100 of the basket, and the level stood at 1.85 times that of 1750, between 1.17 and 1.15 in the years beside it. Now a lease counts once it has fallen due, and its rent if none of it is owing. The level reads 1.11, 1.14 and 1.19 for 1753 to 1755, with rooms 5 in 100. It was the same kind of fault the task named, smaller and in another place.
- Dealers in the news. Cause: a month's line about many dealers names no coin, so it fell back on the sum of their weights. Weighed over the long game's news, 13,835 such lines would have been headlines, and 3,356 of them large enough to slide in. The builder's Python had left these lines out. Counted by heads, none is a headline.
- News that goes on. Cause: it was recognised by its kind and its town. In the long game this hid 187 tolls of hunger behind the hunger's own beginning, seven governments that began behind one that had ended, and poor harvests behind good ones. Now 390 items slide in over the long game instead of 394, and headlines go from 6,672 to 8,099.
- Trifles in a small country. Planet 7, 60 by 80 km, luck 3, 1750 to 1761: 1,424 headlines, of which 389 were land sales and 292 were rows of new houses. It is 790 headlines now, with 47 land sales.
- Lived-again months. Since kept years now stand some eleven years apart, resting on a month of last year would have lived up to ten years again, which takes hours in a grown country. The first picture of that month stands instead.
- Ten years in January. A span that ends with a December begins one evening before its first month, so every January the ten-year chart changed to yearly points. A test holds it.
- Engines. In 1990 (planet 7, 60 by 80 km, luck 3) in one town of four 22,292 of 22,793 homes had current, and its page would have said that nobody uses power stations. That is put right.
- Shown cost. Where a run brought less than it cost, the main product bore all that was left while each by-product bore its part, so together they came to more than the run. I found this by reading, not in a picture.
- Pages read as pictures with my program: news, everything, banks, failures, figures, ten years, government, and, under the law of rent to all, taxes, wheat and news. The land dividend stands by itself there (66,575 pounds a year in June 1752).

**not done**

- What the builder left open stays open: banks' balances with one another in deposits, the cost of a hectare without seed, fallow and ways, the explanation of price gaps, and the self-employment bar. All four are in OPEN.md.
- The long century was not lived again with the new record. For it I only weighed its kept news again in Python.
- I did not run the late country of June 1854 again with my commits. The builder's figures for it (rent paid 0.958 pounds a room, level, wheat 9.33 pounds a tonne) were taken before my changes to rents and shown costs.
- The limit on living a month again was not seen at work, because no small game is large enough to lose years. It rests on reading and on the smoke test for the usual case.

**measured**

- Same history: tools/alike.sh iso-base.exe (main at b80a4d6c5) against my branch with the builder's proof patch, on 13 countries he did not use. First program, at 6f4cbb34d: 7:4, 5:5, 7n:3 for 3 years, 7s:2, 7/60x80 from 1900 luck 3 for 2 years, 7/60x80 from 1990 luck 2, 3/60x80:2 for 6 years, c/60x80:3 for 5 years. Last program, at 86594afb6: c/60x80:2 for 5 years, 7:6, 7/60x80 from 1900 luck 4, 7/60x80 from 1990 luck 5, 5/60x80:6 for 4 years. Where no years are named it was one year. All were the same to the last bit.
- The builder's proof patch (py/proof.py) read line by line: it hides only new fields, the new reason for the dividend, the filing of room rents and the larder sum. I searched the code, and no part that decides reads any of them.
- Law of rent to all: planet 7, 60 by 80 km, luck 3, 1750 to 1752, main against my branch at 2b72b782f. The bytes differ, because the reason of the payment is kept. Of 254 recorded figures 232 are the same in all 36 months, and the other 22 are measured otherwise on purpose. In the yearly counts only in_use, investment_share, price_level and the dearest good differ.
- Price level held against 1750 directly, without a chain, after eleven years: planet 7 luck 3 chain 1.30 and direct 1.42; planet 5 luck 4 chain 2.01 and direct 2.27. Cool country luck 2 after ten years: 1.48 and 1.78. These were taken before my change to rents. After it, in 1755: 1.42 and 1.48 (planet 7 luck 5), 1.63 and 1.73 (planet 5 luck 3), 1.19 and 1.28 (cool country luck 2).
- Rents counted against what was paid for rooms, 1750 to 1755, planet 7 luck 5 and planet 5 luck 3: paid lies between 5 in 100 under and 23 in 100 over, houses bought among it.
- Speed, both programs side by side in eight countries: thread seconds a day between 4.9 in 100 less and 2.9 in 100 more. Those figures leave out the recording. Recording a month, timed one program after the other over 1750 to 1752 (planet 5, 60 by 80 km, luck 5): 0.17 to 0.25 seconds for twelve months in main, 0.16 to 0.19 in the branch.
- What is kept of a year grows by 0.2 to 0.3 in 100 (cool country luck 2, 1750 to 1754).
- Smoke tests, check --all with RAYON_NUM_THREADS=2: all 53 passed in 584 s on the merged head 2c30ead62. All 52 passed in 555 s on my branch before the rents and the merge. cargo test --release -p record -p game: 9 passed.

**goals**

Nothing changed in the four goals themselves, because no history changed. They can be read now: the page of figures begins with land under farming, ideas in use, building as a share of output, people living off the land, people per farming person and people in works, each for the first year and today. In the builder's kept game of planet 7, for 1750 and January 1763: land under farming 35 and 37 in 100, ideas in use 3 of 5 and 4 of 7, building 3.1 and 4.8 in 100 of output, living off the land 39 and 49 in 100, people per farming person 2.58 and 2.03, people in works 1.5 and 3.7 in 100. So land, ideas, building and works move the right way there, and people go back to the fields. Price levels, output and works-in-use figures from earlier runs are on the old measure and must not be held against new ones.

**same history**

True

**changes what is kept**

True

**weak**

- A plain alike.sh of main against this branch will say that the bytes differ. The proof needs the patch in D:/WS/isostate-work/scratch/true-figures/py/proof.py. The likeness was not run again after the last merge of main; the smoke tests cover that.
- The chain of yearly price levels lies 4 to 17 in 100 under a direct comparison after five to eleven years, always on the low side. It no longer runs away, but a small downward drift is there.
- By its months a year's price level can lie up to a seventh over the same year once it is closed (158 and 137 in 1751, planet 7 luck 3). It is in OPEN.md.
- Families behind with the rent count as paying none, so the average rent falls somewhat in a famine. In a very small new country with some 190 rented rooms the counted rent was less than half of what was paid in 1751.
- How hard each kind of news is remains judgement: the builder's table and my tenth for sales and new houses, half and four tenths of a family for dealers.
- 'Everything' in the News of a small country is still long, some 65 to 75 items a year, mostly works that open and firms that are founded.
- An idea about steam still counts as unused in a town whose only steam engine sits in a trawler, because trawlers ask for no drive.
- With years spread evenly over a game that has lost some, a month of last year is mostly told from the record and the next kept year, and is no longer lived again. The task asked for the even spread.
- A ten-year chart that is averaged over twelve months begins up to a year late, because the months before the span are cut off first.
- I rewrote one of my own commit messages after I had seen that it claimed too much. The code of that commit is the same.

**elsewhere**

- crates/record/src/list/folk.rs (wage) and list/country.rs (hours_worked): the wage shown is weighed by everybody who calls himself of a trade, and hours worked count idle ones. By refute-living-player.md it was 0.107 pounds an hour beside 0.049 over the jobs there were at the end of 1843. Written into OPEN.md.
- crates/people/src/roofs.rs:495: a family that buys a house pays it under the same reason as the buying of rooms, so the chart of what families spend mixes houses bought with rents.
- crates/works/src/refit.rs, begin.rs: nothing wrong met there by me; the builder's own list of faults elsewhere (cost/acres.rs, trade/gaps.rs, herds.toml threshing_steam, trade/ice.rs) still holds.
- crates/record/src/papers.rs, earned: a works that opens is explained by the hands it has three months later, so a large founding can read '1.4 people at work there'.
- screens, page of the government: the page check calls the law answer 'None' (work kept for people) not a thing to say. It was there before.

**ready**

True
