# look: merchants

## The story

1750 to 1755: the region begins with 298 merchant houses in 28 towns, one house to each kind of goods in a town, and each good had exactly one seller there; by the end of 1750 662 stood, and 1,167 in 1760. In 1755 and 1757 silver was two thirds of all that merchants bought (0.2 in 100 in 1750, 66 in 1755, 67 in 1757, 11 in 1760, 3 in 1763) and as much of all that went from town to town by worth. 1760 to 1785: as prices rose, half of the houses vanished again (512 to 611 stood between 1775 and 1780), and the value sent from town to town went from 14 to some 20 in 100 of output. In the same years the horses died out: 36,000 to 42,000 stood in the 1750s, 3,100 in 1780, 154 in 1820, and one cost 9 pounds in 1750, 56,000 in 1780 and 169,000 in 1800; since then men pull most loads by handcart. 1785 to 1850: the number of houses climbed from 655 to some 3,300, always with about a third of them new and a third gone in every year, and a house lived 3.4 years in the mean. Freight stayed near one hour of labour for a tonne-kilometre by the cheapest carrier for the whole century, which is about what life knew, but bulk goods never came: no coal was dug, 0.16 tonnes a head went from town to town in 1850, and a canal would have carried some 8,000 tonnes a year, so none was dug. Towns grew more unlike in what they make (index 0.18 in 1750, 0.29 from 1810 to 1840), but the median town sells away only 15 in 100 of what it makes, and prices of corn lay as far apart in 1853 as in 1760. Of all that is sent about 40 in 100 by worth went both ways between the same two towns within a year, from 1785 to 1845. From about 1800 something else began to grow in the books: houses that had given up could not pay their bills, though the coin for them lay in their purse at home. What the record calls coin lying still with merchants was 0.2 million pounds in 1800, 1.8 in 1820, 4.0 in 1840 and 8.6 in 1853, a fifth of all coin. On the last day 39,339 dead houses hold 9.0 million pounds of coin and 3.9 million in banks, owe 10.3 million on trust, and take part in a third of all running promises; 3,226 living houses hold 7.2 million of coin. Coin outside such idle purses fell from 40.5 million in 1795 to 31.7 million in 1850, and prices fell from 1815 on. In the last months the living merchants still leave gaps open between towns that are worth as much each week (0.81 million pounds) as all that they send (0.84 million), above all because half of them believe that they are short of coin.

## dead_houses_keep_their_coin: A merchant house that gives up can never pay its bills, because the bills are drawn on the purses of its desks in other towns and all its coin has been brought home first; 9.0 of 41.5 million pounds of coin lie dead that way on the last day.
(fault, severity 5, cause proven; known: In part. banks/src/on_trust.rs:29 says 'Dead houses owed one another for thirty years, and the living counted such claims as worth', and mends it only for houses of towns that were given up. trade/src/lib.rs, forget_ended, expects ended houses to be struck off. Neither OPEN.md nor SPEED.md names the purse, the 9 million pounds or the 39,000 houses.)

**Evidence.** State 'last' (16 June 1854), trade_04.py, trade_05.py, trade_06.py, trade_26.py. 39,339 houses in the list have given up and their books are still open; they hold 8,976,868 pounds of coin (8,961,732 of it in the purse at home) beside 7,229,949 with the 3,226 living houses, and another 3,876,089 pounds in 364,666 savings books. They owe 10.33 million pounds on trust in 461,511 bills: 459,348 of those bills are drawn on a purse away from home, 2,163 on the one at home. 28,089 of them have debts, 16,031 could pay everything at once, and 8.95 million pounds could be paid today. The story of one: house 25655, set up in Lianalinn in September 1825 by a carrier, had desks in 49 towns, gave up on 28 July 1834, and for twenty years has had 77,092.33 pounds in its home purse and owes exactly 77,092.33 pounds in 491 bills, each asked for 80 times in vain. By year, the record's still_merchants: 0.04 million in 1770, 0.21 in 1800, 1.79 in 1820, 3.99 in 1840, 6.80 in 1850, 8.55 in 1853, which is 21 in 100 of all coin. In January 1843 the dead held 4.1 million. Second way: summing the coin of today's dead by the year in which they gave up gives 2.0 million for before 1800 and 7.1 for before 1840. The creditors who wait are works (1.00 million pounds), 1,686 living merchants (0.92), farms (0.73), firms (0.27) and other dead merchants (7.34).

**Cause.** crates/trade/src/purses.rs, clear(): first Pay from every desk to the purse at home, then End for each bill. crates/books/src/act.rs:582 end() and :687 settle() pay a bill of trust only out of deal.from_purse, which has just been emptied. crates/trade/src/founding.rs, after_end(): asks again every thirty days with the same clear(), and closes the books only if there is no coin or no debt left ('had && in_debt'), so never. A dead house that waits for another dead house has a claim, and books/act.rs close() refuses whoever has claims, so they hold one another open. When a bank looks into the late bill (banks/src/fail.rs, judge) it finds that the debtor has more than he owes and gives him 91 days more, again and again.

**In main.** The same. crates/trade/src/purses.rs and founding.rs and all of crates/books/src are identical in main 0.17.1 and in piece/as-many-as-eat (diff); on_trust.rs and fail.rs are identical in main.

**Next.** A debt is owed by a house and not by one of its purses: whoever winds up should pay each bill out of wherever his coin lies (draw the bills on the purse at home when the desks are emptied, or let the books pay a bill of an ended owner out of any of his purses). Claims between two ended houses should be set off or given up for lost after some years. Then watch still_merchants, the number of open purses and the creditors' losses.

## each_house_counts_the_whole_market: Every merchant reckons all that is offered in a town as something he alone will buy, so together they believe that they lay out 11.6 million pounds a week where they really buy for 0.4 million, think themselves short of coin, and leave gaps open.
(fault, severity 5, cause read_in_code; known: OPEN.md:143 says that the brake on a merchant's purse (House::pinch) 'goes by the mean of what he wished to lay out' and that a house which keeps its coin for what brings most brings no corn. That each counts the whole offer, and how large it is, is new. That it would close these gaps has not been tried.)

**Evidence.** trade_24.py, trade_25.py, trade_27.py. Sum of Desk.outlay over living houses: 11.63 million pounds a week in June 1854 and 21.2 million a week in January 1843; what merchants really bought by the record (bought_by_merchants) is 0.40 million a week in 1853 and about 0.5 around 1843. That is 29 and some 40 times too much. A good that is sold in a town has 20 sellers in the mean (median 7), where it had one on the first evening. Because of it 63 in 100 houses, with 72 in 100 of the outlay, stand under a 'pinch' above 0.2; the median is 0.46, so the middle house leaves alone what does not bring 46 in 100 beyond its margin, though all living houses together have the coin of 18 weeks of real purchases. iso-run gaps on last.world, 15 days (trade/gaps_last.txt): 5,890 gaps between neighbouring towns, worth 814,403 pounds a week, stay open beside 835,405 pounds a week that are sent and 2,033,534 sold. Of that worth 28.7 in 100 is held by 'bids for it and gets none' and 9.0 by 'has no coin and nobody trusts him'. In January 1752 (gaps_1752.txt) those two were 16.3 and 5.2 in 100.

**Cause.** crates/trade/src/sack.rs:384: finds = coin.min(line.offered / WEEKS_IN_MONTH * price). Every house takes the whole offer of the town and nobody divides it by those who also bid. sack.rs:393 adds it to desk.meant, purses.rs:38 makes the outlay of it, purses.rs reckons needs = outlay * weeks and lets the pinch grow with the logarithm of needs over coin, and sack.rs (lists.retain_mut) drops every purchase whose gain is below the pinch. The same needs decide whether anything is paid to the owners: 69 in 100 houses have less at home than they believe they need there. The rule was right while one house stood for each kind of goods in a town, before second houses came (trade/src/rivals.rs).

**In main.** The line is the same in main 0.17.1 (sack.rs:384) and in piece/as-many-as-eat.

**Next.** Let a house reckon with what it really got in the last weeks, or with its part of the offer among all who bid there (the board counts the shelves already), and then look again at the pinch, at what is paid to owners and at iso-run gaps.

## bankruptcies_of_the_dead: At least nine in ten of the merchant bankruptcies that the game tells are of houses that gave up long ago.
(fault, severity 3, cause read_in_code; known: new)

**Evidence.** happenings.json, trade_08.py, trade_10.py. 218,920 times it was told that a merchant went bankrupt and that somebody else took over the business, 16,280 times in 1852 alone, when 3,100 houses stood. Of the 6,342 such lines of the last 365 days I matched 4,228 by town and day with the last failure that each house remembers: 3,867 only with a dead house, 200 only with a living one, 161 with both. 24,822 dead houses remember a failure that came after their own end.

**Cause.** crates/trade/src/founding.rs, failed(): never asks whether the house is gone. It writes down a new owner, sets trust.since and tells the news. crates/banks/src/fail.rs, judge(), brings the same dead debtors up again since they stay in the books.

**In main.** founding.rs and fail.rs are identical in main 0.17.1; founding.rs also in the branch.

**Next.** It should end by itself when ended houses are really wound up. Until then nobody can take over a house that has given up. Do not read the number of failed merchants off the news before that.

## books_full_of_dead_merchants: A third of all running promises and of all open purses and stores belong to merchant houses that no longer exist, and they are looked at day by day.
(speed, severity 4, cause suspected; known: SPEED.md:297 asks to let what is over leave the lists, with purses among them; the reason why merchants do not leave is new.)

**Evidence.** trade_26.py, state 'last': 435,594 of 1,379,604 open purses, 435,594 of 1,369,626 open stores, 364,666 of 525,827 savings books and 895,613 of 2,674,776 running promises have a dead merchant in them; 461,511 of 689,981 bills on trust are owed by one. The list of houses has 42,565 rows for 3,226 living ones. In the stopwatch of the last days (stopwatch-last.log, 1.6 seconds a day) banks take 151 and 157 milliseconds a day, trade 237 and 169, and keeping the books of a year 1.3 seconds. I did not measure how much of that the dead cost.

**Cause.** Follows from dead_houses_keep_their_coin. books/src/due.rs asks for each of their bills every thirty days, trade/src/lib.rs mind_houses goes through all rows every day, founding.rs after_end() walks all purses, stores and bills of each of them once a month, and banks/src/on_trust.rs late() goes through all their names.

**In main.** The same code in main and in the branch, see the first finding.

**Next.** Mend the winding up, then measure the same days again with the stopwatch before anything else is made faster in books and banks.

## coin_dies_prices_fall: The coin that falls asleep with dead merchants has taken a fifth of the money away since 1800, and that is probably one cause of the falling prices after 1815.
(open_question, severity 4, cause suspected; known: new; OPEN.md:17 only asks why prices rise in the first 25 years)

**Evidence.** trade_26.py: money_base stands at 40 to 41 million pounds from 1785 to 1853. Without coin that lies stuck it is 40.5 million in 1795, 38.3 in 1815, 35.3 in 1830, 33.2 in 1845 and 31.7 in 1850. The deflator goes from 1,655 (1795) and 1,511 (1815) to 846 (1850), and the measure 'dearer' from +0.7 in 100 a year in 1815 to -1.9 in 1850. In the last ten years dead houses took up some 0.35 to 0.5 million pounds a year, about one in a hundred of all coin.

**Cause.** The coin comes from the first finding. That less coin in the hands of the living means lower prices and dearer debts is ordinary reckoning. How much of the fall it explains is not tested: people doubled in the same time, and banks lost 5 million pounds in 1853.

**In main.** The same.

**Next.** Live the years from 1820.world (being made in the folder again) with houses that are truly wound up, beside the same years without, and compare prices, loans and bank losses.

## horses_gone_men_pull: The horses of the country died out between 1755 and 1790, one costs some 90,000 pounds, and four in five tonne-kilometres by road are pulled by men with handcarts.
(fault, severity 4, cause unknown; known: OPEN.md:27 and .claude/reports/mad_prices.md, line 61: horses still get fewer over decades, and nobody knows why. That they die out and cost 90,000 pounds after the mend of 0.16.2 is new.)

**Evidence.** trade_21.py, trade_19.py. Horses in store at the end: 41,953 (1752), 28,622 (1760), 9,486 (1770), 3,101 (1780), 369 (1800), 154 (1820), 233 (1853). Born: 7,099 in 1751, 363 in 1760, 63 in 1770, 20 in 1780, 63 in 1853. Price: 9 pounds in 1750, 846 in 1770, 56,158 in 1780, 168,958 in 1800, 92,059 in 1853, which is 84,000 days of common labour; an ox costs 49. In the yards of all 76 carriers stand 26,287 carts, 2,767 oxen and hardly any horse. Of 85,083 tonne-kilometres a day on roads 70,960 go by handcart; carriers hire about 31,000 labourers. iso-run gaps names horses as what is lacking for the stone roads of many yards. Horses and camels at such prices make up 27 in 100 of the worth of all that is sent between towns in 1850, so totals of trade in pounds mislead.

**Cause.** Not followed into the farms, which are another side. Births stop within ten years while thousands are still driven from town to town each year (15,000 to 27,000 a year in the 1750s, of a stock of some 40,000). The handcart keeps freight from running away (carrier.rs, by_hand), so nothing breaks, but a yard goes over to handcarts altogether for a kind of way.

**In main.** Main changes carrier.rs only for engines that burn coal (diff, lines 822 to 868). Nothing I saw there touches the breeding of horses.

**Next.** Follow the mares from 1751 to 1775 in the farms' part: why so few foals are reared while the price is a hundred times the cost of rearing one.

## runaway_fare_by_water: A carrier whose ships are too few raises his fare by water without end: Orchidford asks 9,068 pounds for a tonne-kilometre by sea, eleven million times its cost.
(fault, severity 2, cause read_in_code; known: OPEN.md:320 has a yard that kept loads for fourteen years; looking.rs has a guard for a freight 'without end'. The multiplier itself is new.)

**Evidence.** State 'last' and gaps_last.txt line 51: Orchidford, sea lane, 11,332,161 times the cost, loads wait 91 days, he wants 173,782 hours of hands a day, has 4,832 hired and 4,054 pounds of coin. trade_23.py: Cuthstrand 2,978 times (38,414 times in 1843), Oxbury 39, Tawnykopje 17. In January 1843 13 of 74 yards asked more than three times their cost on some water, in 1854 11 of 76.

**Cause.** crates/trade/src/carrier.rs:413: w.dear is multiplied every week by up to 1 + step while loads wait longer than a week, and only a handcart sets a limit (by_hand, carrier.rs:480), which is infinite for everything that is no road. Merchants send with the carrier at the other end, so his loads still come and his fare never meets anybody who stays away.

**In main.** The line is the same in main 0.17.1 (carrier.rs:413).

**Next.** Let what the carrier at the other end asks for the same way be the limit by water, as the handcart is by road. And ask why a port with such freight finds nobody who puts coin into ships.

## to_and_fro: Goods go round: two fifths of what is sent between towns by worth goes both ways within a year, and freight is two to three times what the towns' own surpluses would need.
(fault, severity 3, cause read_in_code; known: OPEN.md:20 (no_echo) and OPEN.md:111 (two desks of one house sent the same maize to and fro). Size over a hundred years is new.)

**Evidence.** trade_14.py, trade_12.py. Part of the sent value that goes both ways between the same two towns in one year: 24 in 100 in 1750, 32 in 1755, 42 in 1785, 48 in 1800, 41 in 1845, 23 in 1850. Oxen 48, buffaloes 49, camels 42, horses 38, cattle 41, rice 41, millet 23, clothes 10, lamp oil 11 in 100 (mean of 1845 to 1853). All that left towns was 2.4 to 2.6 times what the towns sent away on balance from 1770 to 1840, and 1.8 in 1850, without horses and camels. The echo cannot be counted as such in 0.17.0 (iso-run echo of the new program refuses her save, 'kept by version 0.17.0'). What is sure: more than twice as much is sold as is made for 1.1 million pounds a year in 1755, 5.1 in 1780, 6.9 in 1830 and 5.4 in 1850, that is about a fifth of what merchants buy and 3 to 5 in 100 of all that is sold. 28 to 30 in 100 of the value sent goes to a town where the good is cheaper over the year.

**Cause.** Merchants went by what the last merchant paid and counted sales to each other as custom (sack.rs of 0.17.0). Beside that each house sees only its nearest 4 and 3 larger towns, so goods pass through several hands on a long way. Some of it is seasons and is right.

**In main.** Main 0.17.1 mends the echo: sack.rs now takes off what was passed to other merchants and caps the worth at what users pay (mouths.rs). Not measured on this land.

**Next.** Live ten years of this region with main and count again with trade_14.py; if the beasts still go to and fro, their price is the next thing to look at.

## shops_for_two_years: A third of all merchants are new each year and a third give up, for a hundred years, because nobody asks whether the last ones could live by it and nobody may give up before two years have passed.
(fault, severity 3, cause read_in_code; known: OPEN.md:695 (Second houses open and end), with the figures of life: a third gone after one year, a third still there after four, a fifth after ten. New: that it never settles in a hundred years.)

**Evidence.** trade_08.py, trade_18.py, trade_20.py, trade_02.py. 51,192 houses were founded after the first evening (39,223 by clerks, 10,235 by carriers, 1,450 by drovers, 284 out of older houses) and 48,264 ended: 40,944 because they earned too little to feed a family, 4,742 without partners, 2,562 with their town, 16 for want of everything. Mean life 3.4 years from 1760 to 1853. Of the houses still in the list 99 in 100 stand after one year, 97 after two, 42 after three, 22 after four, 16 after five, 5 after ten. New houses for each standing one: 0.21 in 1760, 0.30 in 1795, 0.33 in 1850, 0.38 in 1853. Median yearly gain of a dead house at its end -176 pounds, of a living one 0, where a common living is about 330.

**Cause.** crates/trade/src/rivals.rs, thinks_of(): the founder adds up the gaps in prices of the day and never looks at what became of the shops before his. Carriers who set up do not even ask what partners want. founding.rs, stock_taking(), with TRIED_YEARS = 2 and LIVES_ON = 0.5 (given.rs): nobody is asked before two years, then six in ten fall within a year. The gaps they see stay open partly because of the pinch (second finding), which draws founders into gaps that a merchant with coin would close.

**In main.** rivals.rs and founding.rs are identical in main 0.17.1 and in the branch.

**Next.** What became of the shops of a kind in a town in the last years is known there and should be in the founder's sum, as it is for works. And whoever sees after half a year that he only loses should be free to stop.

## markets_do_not_grow_together: Prices of the same good lie as far apart between towns in 1853 as in 1760, and firewood, flour and bread lie further apart than in 1752.
(missing, severity 4, cause suspected; known: OPEN.md:666 on gaps in prices, measured over the first years of small regions. That they never close in a century is new.)

**Evidence.** Spread of the logarithm of the price over towns, trade_17.py: wheat 0.46 (1750), 0.49 (1780), 0.44 (1840), 0.54 (1853); maize 0.37, 0.43, 0.44, 0.63; lamp oil 0.33, 0.58, 0.86, 0.81; clothes 0.12, 0.21, 0.11, 0.25. iso-run gaps: bread 0.17 in January 1752 and 0.25 in July 1854, flour 0.18 and 0.31, firewood 0.27 and 0.73. Carrying a tonne 100 kilometres costs 18 to 25 in 100 of the price of wheat for most of the century, so neighbours some 45 km apart should differ by a tenth or so. In England of 1750 the prices of wheat differed between counties by about a tenth to 0.15 (from memory). Only 13 to 17 in 100 of the millet, maize and wheat made leaves a town on balance in 1853.

**Cause.** What iso-run gaps names in June 1854: 29 in 100 of the worth of gaps 'bids and gets none', 23 'is sending some', 9 'thinks it would not pay when it comes', 9 'no coin', 8 'has as much there as he sells at his price'. The first and the fourth lead to the second finding. The rest I did not follow.

**In main.** looking.rs and gaps.rs of main carry the no_echo change; the pinch is the same.

**Next.** Mend the counting of the offer first, then run iso-run gaps again on 1780.world and last.world.

## no_canal_no_bulk: No canal was dug because there is nothing heavy to carry, and that decision is right by the sums.
(works_well, severity 3, cause proven; known: OPEN.md:611 (a canal is thought of only with 2,000 tonnes a day) and OPEN.md:800 (the best canal of 1790 on planet 7 pays 9,900 a year for 355,000). New for this region.)

**Evidence.** iso-run ways --years 0 --net on last.world (trade/ways_last.txt): canals were weighed 2,439 times from 76 towns and ended in 'brings too little', 9 in 'under way'. The best one, Eelhurst to Windheath, 61 km, would carry 8,262 tonnes a year, brings a tonne from 17.24 to 1.92 pounds, and is worth 183,600 pounds a year for 6.09 million, three in a hundred. The canals of England that paid carried ten times that and more (from memory). Sent between towns: 0.20 tonnes a head in 1750, 0.10 in 1800, 0.16 in 1850. The heaviest goods between towns are lamp oil, vegetable oil, copper ore, manure and timber. No kind of coal was dug to more than 50 tonnes a year in any year, and cast iron came to 2,464 tonnes in 1853, less than a kilogram a head, though coal and ore were set four to five times richer than usual. A railway is unknown in 22 towns and 'brings too little' in the others.

**Cause.** building/src/promote.rs does an honest sum. What is missing lies outside carriage: no coal trade and no iron works that need one.

**In main.** promote.rs was not compared line by line.

**Next.** Nothing on canals. Ask why nobody digs coal in a hot land with much of it, and what would want it.

## freight_is_true: Freight, sea lanes and the roads that are laid behave as in life.
(works_well, severity 3, cause proven; known: facts/ways.toml, head; OPEN.md:736 on freight beside its cost)

**Evidence.** trade_15.py: the cheapest carrier by road asks 0.8 to 1.5 hours of labour for a tonne-kilometre in every year from 1750 to 1850, and to all other towns in the mean 2 to 3. facts/ways.toml quotes 7.5 pence a ton-mile by wagon for 1830 with 2.4 pence an hour, which is about 1.9 hours a tonne-kilometre. By boat it is 0.02 to 0.18 hours, some thirtieth part of the road, as there. Made roads grow from nought to 1,520 km (17 km for each 1,000 square kilometres) beside 13,300 km of paths and earth roads; councils and companies lay them where some thousand tonnes pass, and toll companies exist. The sea carries two thirds as much as the roads, though few towns lie at it.

**Cause.** fares.rs reckons every kilometre from crew, feed and wear at the prices of the place, and the handcart is a limit by road.

**In main.** fares.rs is identical in main 0.17.1 (diff lists no change there).

**Next.** Keep it.

## trust_among_the_living_works: Between people who are alive, goods on trust work well: nine in a hundred pounds are late.
(works_well, severity 3, cause proven; known: OPEN.md:417 on what is weak with trust)

**Evidence.** trade_27.py, state 'last': 4.47 million pounds in 212,935 bills between the living, 0.42 million late (9.4 in 100; 9.2 in 1843). Late by who owes: farms 0, families 3, works 5, merchants 17 in 100. The largest debtor owes 42,787 pounds to 107 others, so no single failure would take the country along. The first look's 9.7 million that merchants owe one another are 7.3 million between dead houses, 0.9 owed by the dead to the living, 0.1 by the living to the dead, and 1.37 million in 61,385 bills between living ones.

**Cause.** Sellers let new buyers have less, remember who paid, and bills run three to six months (books/src/trust.rs, cost/src/trust.rs). About 90 in 100 of the living merchants' late bills are drawn on a desk away from home too, but only 30,000 pounds of them could be paid out of the purse at home, for coin is sent to the desks each week.

**In main.** crates/books is identical.

**Next.** Keep it. Do not judge it by sums over all merchants before the dead are cleared away. The record's on_trust (4.7 million in 1853) counts the living only and can be trusted.

## towns_grow_unlike: Towns do come to make different things, slowly and by themselves, though most of what they make stays at home.
(works_well, severity 2, cause suspected; known: OPEN.md:860 on what towns are known for)

**Evidence.** trade_28.py, without horses and camels: an index of how unlike towns are in what they make (0 all alike, 1 wholly unlike) goes from 0.18 in 1750 to 0.23 in 1760, 0.27 in 1780, 0.29 in 1810 to 1840 and 0.44 in 1850, a jump that I did not follow. Brought in on balance beside what is used: 3 in 100 in 1750, 8 in 1800, 11 to 14 in 1830 and 1840, 24 in 1850. Orchidford sells away 34 in 100 of what it makes: jewellery, millet, vegetable oil, clocks; East Teakclearing 35: vegetable oil, phosphorite, lamp oil; Edraspring 18, and lives on clothes and oil from elsewhere. The median town sells away 15 in 100.

**Cause.** Second houses look for what lies cheap at home and dear in the next town (looking.rs), and works stand where their stuff is.

**In main.** not looked at

**Next.** Look at what happened between 1845 and 1850, once the prices of camels and horses are sane.

## few_rich_houses: A few merchants are very rich and the middle one is a poor shopkeeper, as it should be, but coin stays with those who have it.
(works_well, severity 2, cause read_in_code; known: OPEN.md:699 says that the richest always get what does not feed a house of its own)

**Evidence.** trade_11.py, trade_24.py: 3,226 houses are worth 24.2 million pounds, the first 50 hold half of it and the first 100 63 in 100. The richest tenth holds 5.7 of 7.2 million pounds of coin and stands under no pinch at all, the poorest tenth has 891 pounds and a pinch of 1.7. The richest, worth 737,505 pounds, sits at Eelwaters with desks in 77 towns and deals in everything. Of the 298 houses of the first evening 29 are still there after 104 years, with 4,133 pounds in the middle. Deals in food are the living of 704 houses, clothing of 747. There are 881 people to each house; England had about 220 to a merchant's family in 1759 (OPEN.md:695).

**Cause.** Houses that find their trade grow, buy up the goods and custom of those that give up (wind_up takes the best-off as heir), and are never divided at a death.

**In main.** founding.rs is identical

**Next.** Leave it. Rich houses could be asked for coin for works; OPEN.md:412 (h) says that nobody asks them.

- SHE SAID: There is a lot of shipping of silver around as coinage is put into circulation in the first years. -> right: In 1755 silver was 66 in 100 of all that merchants bought and 65 in 100 of the worth of all that was sent between towns, in 1757 67 and 62, in 1760 11, in 1770 under 2. In 1750 to 1752 there was none of it to speak of, so it is the years 1754 to 1760, while coin grew from 2 to 36 million pounds.
- SHE SAID: Trade was happening. -> right: The worth of what went from town to town was 15 in 100 of output in 1750, 14 in 1770, 25 in 1800, 31 in 1830 and 43 in 1850, between 260 pairs of towns at first and 1,216 at last. But a quarter of that worth in 1850 is horses and camels at mad prices, and about two fifths of it went both ways between the same towns.
- SHE SAID: It settled after 50 to 100 years and was fairly stable. -> partly: Freight, the way trade is spread and the part of goods on trust that is late did settle from about 1785 on. Two things on this side never did: the coin that lies dead with merchants who gave up grew every year, from 0.2 million pounds in 1800 to 8.6 in 1853, and the houses went on changing by a third each year.
- SHE SAID: Each year took many seconds. -> right: Part of it may come from this side: a third of all purses, stores and running promises belong to merchants who are no more. How many seconds that costs is not measured.
## Oddities
- The figure of 51,640 merchant houses is the number of merchant ids: 51,490 houses and 151 carriers, of whom 3,226 and 76 live. Of the 472,169 open purses of merchants 435,594 belong to the dead, and the living have 36,433, about 11 each (trade_02.py, trade_04.py).
- A desk never closes: 4,462 of the living houses' 36,433 desks stand in towns that were given up, and at 8,858 desks the outlay has faded to 3e-45, which the processor handles as a very slow kind of number.
- The 26,287 carts in the carriers' yards have almost no beast to draw them (2,767 oxen), and a cart went for 1.0 pound in 1853 where it cost 98 in 1780.
- A camel cost 87,285 pounds in 1800 and 10,487 in 1853. 230 were born in 1850, and 2,481 were sent from town to town in that year.
- A buffalo changes hands five to ten times for each that is born (5,936 sold and 1,069 born in 1850); lamp oil was sold 2.7 times over in 1830.
- The carrier of Eelhurst, a town of 6,211 people, has 3 pounds in his purse; loads on his stone road wait 2,200 days.
- The carrier of Ebonybay holds 186,320 pounds, more than any other three yards together.
- Fairclearing has 481 people in its streets and 66 merchant houses, one of them worth 529,698 pounds.
- Salt lies further apart in price than any food: spread of the logarithm 2.3 in 1853, tenfold between towns.
- 6 sailing ships and hardly any barge (0.2) were built in 1853, while the sea carried 25 million tonne-kilometres.
- Printing presses, lathes, reapers and natural rubber were bought by merchants for 4 to 30 times what users bought from 1840 on, as OPEN.md:20 says of planet 7.
- My script trade_25.py says that all buying shelves together count the offer 75 times over; that includes shelves that would not bid, so 29 times (outlay beside purchases) is the figure to use.