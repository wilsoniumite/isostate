# look: money

## The story

The country began with 1.8 million pounds of coin for 651,000 people, and with silver far too cheap: a tonne cost 164 pounds to make in 1750, while the mint at Windheath paid 8,797 pounds for it, at a price that never changes. So everybody near a lode dug silver. The ore was argentite from some 230 beds, smelted at Hollowferry, Windspring, Whitebank, Edraspring, Windheath and others. Silver output rose from 25 tonnes in 1750 to 870 in 1756 and 845 in 1757, and most of it was carted to Windheath: silver was 65 in 100 of the worth of all goods sent between towns in 1755 and 62 in 1757. Coin went from 2.0 to 35.7 million pounds between 1750 and 1760. At first most of it went to families and their banks and lay there (92 in 100 of all money in 1760), so a pound was paid out twice a year where it had been five times; wages rose fivefold and output prices fivefold.

In 1758 some 2,340 dry holes were bored for roofing slate, for a demand that was not real. Miners' pay jumped from 0.07 to 1.58 pounds an hour in that year and has stood 12 to 40 times above a labourer's ever since. Ore from the best outcrops then cost twice what the mint gives for the silver in it, and silver output fell to 87 tonnes in 1760 and 30 in 1770, although 99 in 100 of the ore is still in the ground. Since then coin has stood still at about 40.5 million pounds.

Prices went on rising until about 1780, to some 12 to 14 times those of 1751, because the hoards came back into use. They lay flat until about 1815. Then they fell: output prices by 1.7 in 100 a year from 1815 to 1845 and by 3.2 from 1845 to 1853, because output grew by nine tenths over a fixed stock of coin and because coin went dead. By June 1854 houses of merchants that have been wound up hold 9.0 million pounds in their purses, and works that were never built hold 3.0 million more. The price level on her screen says prices rose 36-fold from 1751 to 1853; counted rightly it is about sixfold. Debts are written in pounds, so what is owed grew eightfold in goods between 1780 and 1853 while it grew three and a half times in pounds.

## miner-wage-frozen: The pay of a miner jumped to 30 to 40 times a labourer's in 1758 and never came down in 96 years, although thousands of miners have no such work; this is what ended silver mining and with it the growth of coin.
(fault, severity 5, cause read_in_code; known: new. OPEN.md:560 only says that hewing is paid as a labourer's hour, which does not hold for the outcrop and shaft recipes.)

**Evidence.** Price of an hour of a miner, whole region (ware 'hours of miner', SILVER_miner.py, SILVER_miner2.py): 0.07 pounds in 1757, 1.58 in 1758, 1.39 in 1760, 1.44 in 1780, 1.26 in 1810, 1.45 in 1850, 1.34 in 1853. A labourer: 0.029, 0.040, 0.046, 0.124, 0.093, 0.045, 0.041. June 1854 (SILVER_cells.py): 60 of 76 towns remember a price, 1.66 pounds in the middle; 33,134 hours were offered in the month and 226 sold. 151 groups with 3,909 at work have the trade, and an hour really brings them about 0.01 pounds (SILVER_miners4.py). Only 18 jobs as miner run, all at building sites (SILVER_jobs.py). The sum for argentite in each town is that remembered wage times 6,968 hours plus the labourer's wage times 10,025, right to within about 1 in 100 in most towns checked and at most 10 in 100 off (Crosshaven 5,158 against 5,160 pounds, Torkraal 4,326 against 4,327; SILVER_argcost.py). Ore for a tonne of silver from rich outcrops at the wages of the day: 1,458 pounds in 1757, 20,989 in 1758, 20,770 in 1780, 17,940 in 1853, where the mint pays 8,797. With a miner at one and a half labourers it would be 1,100, 1,496, 4,675 and 1,531 (SILVER_alt.py). Silver made: 845 t in 1757, 605 in 1758, 302 in 1759, 87 in 1760, 30 in 1770. It is not that the ore gave out: 8,655 of 878,000 tonnes were dug, and 95 in 100 of the rich part is left in the beds that were worked (SILVER_beds3.py).

**Cause.** crates/people/src/working.rs:193-216 (`least`): whoever offers hours asks what the trade 'is said to pay', less a discount that depends on his own idle weeks. That memory is the mean of the last three years, and as the comment there says it stands still when nothing is sold. The discount is taken from the same memory every week and never adds up, and who has other work gives way hardly at all (working.rs:92). So an ask of 1.66 becomes 1.3 to 1.5 and stays there; no mine can pay it, nothing is sold, and the memory never changes. Everybody who plans a mine takes the same figure through cost::wage (crates/cost/src/lib.rs:170). The jump itself falls in the two years with waves of dry holes for slate, 1754 (0.04 to 0.29) and 1758. That these holes made it is an inference from the same years and from 7.6 miner's hours a metre; I did not live those years again. I suspect the same wage is one reason why no coal was dug: a tonne from a shaft needs 2.45 miner's hours, some 3.3 pounds, beside 0.2 pounds of other labour.

**In main.** The same: people/src/working.rs is identical in main 0.17.1 and in piece/as-many-as-eat (diff).

**Next.** A wage at which nobody has been hired is no wage. What a trade is said to pay should fade towards what those who have it really earn in an hour (GroupLine.hour), or an ask should start from the last ask and not from the last sale. Look at every trade that is seldom hired (fitter, doctor, teacher), and let a founder ask what a man would come for, not what the last borehole paid.

## dead-merchants-hold-the-coin: Merchant houses that were wound up hold 9.0 million pounds, 22 in 100 of all coin, because the winding up empties the very purses from which their debts are to be paid.
(fault, severity 5, cause proven; known: new. .claude/reports/nothing_stuck.md:25 believes this is settled; SPEED.md:297 knows the dead rows but not why purses stay open.)

**Evidence.** June 1854 (SILVER_dead.py, SILVER_dead4.py): merchants have 17.3 million pounds in their purses. 3,226 living houses have 7.2 million of it, 0.6 weeks of their outlay in the middle one. 39,339 houses that are gone have 8,976,868 pounds, 8.19 million of it untouched for a year. They owe 10,326,271 pounds for goods had on trust and could pay 8,951,946 of it today, but 10,169,505 of that debt is drawn on purses with less than a pound in them. Owed so: 1.0 million to works, 0.73 to farms, 0.27 to firms, 8.25 to other merchants, most of them gone too. House 584 ended on 12 February 1765 with 61,058 pounds of debt and still has 62,763 in its home purse. House 25655 ended in July 1834 and has 77,092. Another 3.9 million of theirs lies at banks. Untouched coin of merchants: 0.04 million in 1770, 0.21 in 1800, 0.87 in 1810, 2.65 in 1830, 5.05 in 1845, 8.55 in 1853. It costs speed as well: 435,594 of the 1.38 million open purses and 895,613 of the 2.67 million running promises belong to these houses, and none of them can be struck off.

**Cause.** crates/trade/src/purses.rs:324-345 (`clear`): first all coin of the other desks is paid into the home purse, then each debt is ended. crates/books/src/act.rs (`end`, `settle`, the arm for Trust) pays a debt only from its own `from_purse`, the desk that was emptied a moment ago. What is over is reckoned less the debts, so the owners get nothing either. crates/trade/src/founding.rs:497-534 (`after_end`) does the same every thirty days and does not close a house that has coin and debts, so `forget_ended` (crates/trade/src/lib.rs:343) never drops it. crates/world/src/purses.rs:41-54 lets coin of the dead fall to the council but leaves merchants out, 'they see to that themselves'.

**In main.** The same: trade/src/purses.rs, trade/src/founding.rs, books/src/act.rs and world/src/purses.rs are identical in main; the two in trade are identical in the branch too.

**Next.** Pay each debt from wherever the house has coin: before a debt is ended, move what it asks into its purse, or let `end` draw on all purses of the owner. Then pay the owners and close. Lenders to one dead house are often dead houses too, so several rounds must be able to finish. I expect fewer unpaid bills of works and farms, less of a fall in prices after 1810, and a third fewer promises to walk through each day.

## silver-fifty-times-too-cheap: On the first day a tonne of silver costs a fiftieth of what the mint pays for it, so every country with a silver lode must first go through a flood of coin.
(number, severity 5, cause read_in_code; known: OPEN.md:17: prices rise tenfold in twenty-five years on planet 5, 'silver that floods the country is what is suspected, and nobody has weighed it'. This weighs it for one country: from 1750 to 1760 money grew by 28.9 in 100 a year, its turns fell by 11.7, real output grew by 0.7 and output prices by 16.5.)

**Evidence.** Silver cost 164 pounds a tonne in 1750, 181 in 1751 and 295 in 1753 (measure cost); the mint pays 8,797. In hours of common work a tonne held 14,000 to 22,000 in 1750 to 1753 (hours_in). At the labourer's 0.0054 pounds an hour of the first evening the mint price is worth 1.6 million hours. From memory: the mines of Potosi around 1600 had some 15,000 to 25,000 workers for about 200 tonnes a year, that is some 250,000 hours a tonne before mercury, mills and carriage. The recipe argentite.outcrop at 0 to 10 m takes 17,000 hours a tonne in rich ore. Coin rose 18-fold from 1750 to 1760, wages from 0.0101 to 0.0458 pounds an hour by 1760 and 0.124 by 1780. For comparison, from memory: the silver of America raised prices in Europe about fourfold in 150 years.

**Cause.** Three things together. (1) The mint takes any amount at one price (crates/state/src/treasury.rs:317-341, given.rs:155), which is right for a metal currency. (2) The hours to dig rich ore at the surface are few and such ore still lies open in hundreds of beds, as if nobody had dug there before 1750: argentite has no old workings in the facts (`old` is null). (3) The prices of the first day are planned without asking whether silver would pay at the mint. The ore setting of 4.7 gives more beds and so more speed, but no fewer hours a tonne, so I expect the same on usual planets, only slower.

**In main.** The same: state/src/treasury.rs is identical in main and in the branch.

**Next.** Begin where a metal currency is at rest: the easy silver of an old country was dug centuries ago, so take the rich shallow ore out of settled land before the first day and look up what a tonne of silver cost in hours in the 18th century. Then check on the first evening that the last mine at work just pays at the mint. Mend this before or together with the miners' wage: with that wage mended alone the flood would go on much longer.

## price-level-drifts: The price level on the screen is more than five times too high by 1853: it says prices rose 36-fold from 1751, and by the same prices and purchases they rose about sixfold.
(display, severity 4, cause proven; known: new. OPEN.md:1009 only says that it jumps from month to month.)

**Evidence.** From 1751 = 100, for 1780 / 1800 / 1815 / 1830 / 1853. The game: 1,732 / 2,524 / 4,012 / 5,096 / 3,594. What families bought in each year against the year before, both years at what was really paid (the same Fisher link): 1,243 / 875 / 1,052 / 1,158 / 636. Output prices (deflator): 1,446 / 1,370 / 1,353 / 1,108 / 623. The good in the middle of all goods rose about 7-fold by 1853, the mean wage 8.4-fold. The game is too high by 1.05 times in 1760, 1.4 in 1780, 2.9 in 1800, 3.8 in 1815, 5.0 in 1835, 5.65 in 1853. I worked the program's rule out again on the 84 months of 1847 to 1853 and got its own figures each year (ratio 1.000), and it drifts there by about 1 in 100 a year. In 1847 to 1853 the plain mean of a year's monthly prices, weighed by purchases, lay 3 to 10 in 100 above what was really paid, since people buy most when a thing is cheap (SILVER_level.py, SILVER_index.py).

**Cause.** crates/record/src/linked.rs:72-90 (`fill`): each month's prices are held against the mean of the year before, which is coin paid over amount bought and so leans to the cheap months; then the plain mean of the twelve monthly levels becomes the level of the year, and next year stands on it. That small upward step comes back every year. The head of the file says the middle of two lists does not run away; it does when the two sides are averaged in different ways. The deflator takes twelve months together and does not drift. Prices reckoned in 'pounds of the first year' (crates/record/src/steady.rs:37) divide by this level.

**In main.** The same: record/src/linked.rs and fold.rs are identical in main, linked.rs in the branch too.

**Next.** Link year to year with coin and amounts of all twelve months on both sides, as the deflator does, and let the months only show the way between two year ends. Every earlier judgment made by `price_level` over decades should be read again, also the one at OPEN.md:17.

## holes-for-demand-that-is-not-there: In 1758 landowners bored 2,338 dry holes for roofing slate because one town seemed to want 54 million tonnes of it a year.
(fault, severity 4, cause read_in_code; known: new; the idea of a stampede is only in the comment at the head of search.rs.)

**Evidence.** Happenings HoleDry (SILVER_holes.py): 686 in 1754, all for slate; 23 in 1755; 1 in 1757; 2,342 in 1758, 2,338 of them for slate, in 32 towns, from April to December and mostly 70 m deep; 485 in 1759; 1,210 in 1773, 1,209 of them for magnetite; 1,107 in 1814; 1,602 in 1818; 18,090 up to 1854. Slate wanted in vain: 26,000 t in 1757, 54.5 million in 1758 (54.4 million at Hollowferry, 68 tonnes for each person of the region), 16,900 in 1759; sold in 1758: 1,240 t. The first wave of 1758 came before Stella's first idea was taught (18 July). Such figures are common: the worth of all that is wanted in vain, at the price of the day, was above the whole yearly output in 87 of 104 years (chalcocite 7.1 billion tonnes in 1773, cinnabar 8.3 billion in 1850, native sulphur 108 million in 1844; SILVER_unmet.py).

**Cause.** crates/knowing/src/search.rs (`wanted`): what is needed is twelve times `lacking_here()` of the board, with no look at whether anybody could pay for it. In `consider` the holes already going down for the same ore lower the hope only by the sum of their small chances, so a hundred holes at one in a hundred do no more than halve it: nothing stops the stampede that the head of the file speaks of. Who bids for millions of tonnes I did not find; I suspect a buyer who names an amount for a price near nought.

**In main.** The same: knowing/src/search.rs is identical in main and in the branch.

**Next.** What is lacking should be counted in coin that somebody has, at the price it would really cost to bring it (`lacking_at` in board/src/pages.rs:518 can do it). Find the bid for 54 million tonnes and cure it at the bidder. And whoever bores should count the holes of the others by what their finds would bring together to one market, not by the sum of small chances.

## works-that-rise-for-ever: Seventy-two works whose building was given up are still 'being founded', some since the 1750s, with 3.0 million pounds of their shareholders' coin in the purse.
(fault, severity 4, cause proven; known: new as far as I found. HANDOVER and OPEN.md speak of sites that wait, not of works without any.)

**Evidence.** June 1854 (SILVER_rising.py, SILVER_rising2.py, SILVER_rising3.py): of 1,330 works in state Rising, 72 have a last building project that was given up; they hold 3,003,550 pounds. Haycliffe (works 12199, clean cast iron, Whitebank) was founded in December 1776, its builders gave up on 27 July 1778 because nobody would lend, and 78 years after its founding it has 673,838 pounds, no site, no hands and 66,045 more at banks. Fairland (works 4470, cast iron, Eelhurst) has waited since 1757, given up in May 1759, with 145,314. The ten fullest purses of works hold 59 in 100 of all untouched coin of works. As long as their banks stood much of it was lent on (in 1843 Haycliffe had 477,508 at banks and 3,620 in the purse); after the bank failures of 1853 it lies in the purse.

**Cause.** crates/works/src/hear.rs:483-507 (`given_up`): a works that never opened is folded up only if nothing else is `coming`. 56 of the 72 still have one second plant in that list which never got a project (`project: null` since the day of founding), and 3 have two; so the list is never empty and nobody asks again. In the other 13 the list is empty and they stand all the same; why, I do not know.

**In main.** The same: works/src/hear.rs and works/src/ending.rs are identical in main and in the branch.

**Next.** When the builders of a works that has never opened give up, everything that was to come after goes with it, and the shareholders have back what is there. Once a year, ask every works that has neither a project nor a plant whether its owners still mean it.

## metal-money-behaves: Apart from the faults, money here behaves as metal money should: coin follows the profit of the mines, hoards slow it down, and prices then follow the coin.
(works_well, severity 4, cause read_in_code; known: ROADMAP.md, G15 asked for these figures; they made this sum possible.)

**Evidence.** Growth a year in 100 (SILVER_mv.py), money / how often it goes round against output / real output / output prices. 1750 to 1760: 28.9 / -11.7 / 0.7 / 16.5. 1760 to 1780: 0.6 / 6.0 / 1.0 / 5.7. 1780 to 1815: 0.8 / -0.2 / 0.7 / -0.2. 1815 to 1845: 0.4 / -0.5 / 1.7 / -1.7. 1845 to 1853: -1.1 / -1.9 / 0.3 / -3.2. A pound was paid out 5.1 times in 1750, 2.0 in 1760, 5.3 in 1780, 6.0 in 1820, 4.3 in 1853. Prices rose for twenty years after the coin had stopped because the hoards went back to work. All coin can be accounted for: 1.82 million at first and 38.70 added is 40.52, and purses less notes come to 40.49 (SILVER_misc.py). From memory: prices in England fell by 1 to 2 in 100 a year between 1815 and 1850, also with output growing faster than metal. Who has it: families and their banks 92 in 100 of all money in 1760 and 38 in 1853; merchants 4 and 32; works 2 and 19.

**Cause.** One price at the mint for ever (state/src/treasury.rs), coin that is never made or lost elsewhere (books), notes tied to tills, and savings that go to banks.

**In main.** The same files as above.

**Next.** Keep it. Once the silver, the miners' wage and the dead purses are mended, use this sum of four figures as the yardstick for money in long runs.

## rates-follow-believed-inflation: Bank rates look steady because lenders ask some 10 to 12 in 100 above the inflation they believe in, and that belief faded slowly from 8 in 100 to minus 2.
(works_well, severity 3, cause read_in_code; known: The rule is in the treaties and in nothing_stuck.md; the figures over a century are new.)

**Evidence.** Loan rate in 100 / believed change of prices (dearer) / rate less belief: 1760 16.0 / 8.0 / 8.0; 1770 17.8 / 7.8 / 10.0; 1780 18.4 / 5.9 / 12.5; 1800 13.9 / 1.2 / 12.6; 1820 13.0 / 0.2 / 12.8; 1840 11.0 / -1.2 / 12.1; 1853 9.3 / -2.1 / 11.4. The belief limps behind: in 1760 output prices had risen by 16.5 in 100 a year over ten years and people believed 8.0. So who borrowed before 1760 paid next to nothing in goods. After 1815 debtors carried more: debts of all but banks were 10.0 million pounds in 1780 and 34.7 in 1853, 3.5 times as much, but 8 times as much in goods, and from 7 to 30 in 100 of a year's output (SILVER_mv.py).

**Cause.** crates/people/src/living.rs:51 with LOOKS_BACK of 15 years (crates/people/src/given.rs:207, marked as a guess) makes the one belief for the whole region; cost::in_coin (crates/cost/src/lib.rs:768) adds it to what lenders ask. The index behind it is one of its own, by logarithms, and does not drift like the price level on the screen.

**In main.** The same: people/src/living.rs is identical in main; the branch changes only something else in that file.

**Next.** Leave the rule. Once silver is right the belief will hardly move. A second look should ask why anybody who builds is asked for 10 to 12 in 100 in goods where consols gave about 3 (from memory).

## food-and-beasts-run-away: Measured in wages, food became about four times dearer in the century and horses beyond all reason, while tools, books and shoes became cheaper or stayed the same.
(fault, severity 4, cause unknown; known: OPEN.md:27-40 (a horse at a mad price, camels, salt); that it still happened in 0.17.0 is new.)

**Evidence.** Hours of a labourer for one measure, 1751 / 1780 / 1853 (December for 1853; SILVER_mad.py): bread 666 / 1,244 / 2,463 a tonne; rye 362 / 993 / 2,098; meat 783 / 1,951 / 3,237; firewood 10 / 31 / 60; a family's room 13 / 12 / 127; clothes 147 / 222 / 233; shoes 28 / 29 / 32; tools 4,634 / 3,214 / 1,894; books 364,651 / 41,035 / 22,029. A horse cost 7.9 pounds in 1751, 846 in 1770, 56,200 in 1780, 170,000 in 1790 and 71,400 in 1853, beside a cost to rear of 40 to 140, and some 65 foals a year were counted in 1853 where there had been 7,100 in 1751. Camels 13,200 pounds, wool 1,080 pounds a tonne against a cost of 60. An ox, which does the same work, cost 47 pounds.

**Cause.** For food I suspect the side of land and hunger. For horses it is not money: the stock nearly died out between 1751 and 1775 while a handful of buyers went on bidding. The mend of mad_prices was already in the version she played, so at least one of its causes is left, or there is a seventh. I did not go down to single farms.

**In main.** Not looked at in the code. Main 0.17.1 has a mend of the echo between merchants, which this game lacked, and that may matter for wool and camels.

**Next.** Follow the horses of one town from 1751 to 1775: who sold or killed the mares, and what bid 846 pounds in 1770 while an ox cost 39. A price a thousand times the cost should call out breeders within a few years; find out why nobody answers it.

## years-1846-to-1853-are-decembers: In the tables made for this review the 'years' 1846 to 1853 are the month of December alone, so several figures in the first look are not those of the year.
(fault, severity 3, cause proven; known: new)

**Evidence.** For 1853, table against all twelve months together (SILVER_december.py): hungry 114,374 and 78,071; loan rate none and 0.093; output a head at steady prices 5.90 and 6.41; output 116 and 131 million pounds; wage 0.110 and 0.088 pounds an hour; price level 8,752 and 7,436; losses of banks 5.0 and 6.2 million pounds a year. Figures taken on the last day of a year (coin, debts, deposits, deaths of the year) are right, and so are all years up to 1845.

**Cause.** crates/app/src/alone/opened.rs (`figures`) asks the record for 31 December, and `page_of` (crates/record/src/ask.rs:46) gives the page of the month wherever months are still kept. The game's own lines over the years are not touched by it.

**In main.** The command is only in the copy hot-lands, not in main; page_of is the same in main.

**Next.** Let `opened` read the pages of years for years. Until then `from SILVER_lib import *` gives R, W, T and TW, which put the twelve months together again; every side that quotes 1846 to 1853 should be checked with it.

## coin-cannot-be-melted: Silver as a metal is worth up to twice its weight in coin for a century, and nobody can melt a coin.
(missing, severity 2, cause read_in_code; known: new)

**Evidence.** Silver at Windheath, where the mint pays 8,797 pounds a tonne: 15,744 in 1800, 16,800 in 1810, 16,672 in 1820, 9,472 in 1840 (SILVER_mint.py). From 1800 on the mint gets next to nothing (486 pounds in 1800, less than a penny in 1810). In all the crates no act turns coin into silver; `BookAct::Coin` only adds. From memory: whenever bullion rose above the mint price in England, coin went into the melting pot or abroad, which held the price within a few in 100.

**Cause.** The way from coin back to silver is not there.

**In main.** The same: books/src/act.rs and state/src/treasury.rs are identical in main.

**Next.** Let silversmiths melt coin where the metal is worth more. It moves little coin (some 10 to 30 tonnes a year against 4,500 in circulation), but it ends an impossible price. Only after the silver and the miners' wage are mended.

- SHE SAID: The first years are the economy adjusting itself, since it does not begin near an equilibrium. -> right: For money it is the largest thing that happened. Silver cost a fiftieth of its price at the mint on the first day, so coin had to grow until wages caught up. Prices were still rising until about 1780, so the settling took thirty years, not a few.
- SHE SAID: A lot of silver is shipped around as coin is put into circulation. -> right: In 1755 silver was 3.5 of 5.4 million pounds of all goods sent between towns, in 1757 6.0 of 9.6 million, and 4.8 million of that went to Windheath, where the mint stands. By 1765 it was down to 0.17 million. What she saw was metal on its way to the mint, not coin.
- SHE SAID: After 50 to 100 years the game settled and was fairly stable. -> partly: Coin was still from 1760 and prices lay flat from about 1780 to 1815. After that output prices fell for decades, by 1.7 in 100 a year until 1845 and by 3.2 after, debts weighed more and more, and a growing part of all coin went dead: 2 in 100 in 1810 and 21 in 100 in 1853 in the purses of merchants alone.
- SHE SAID: The bank rates were quite stable and reasonable, or converging. -> right: The loan rate went from 18.4 in 100 in 1780 to 13.9 in 1800, 12.2 in 1830 and 9.3 in 1853, the savings rate from nothing to 7.7 in 1835 and back to 4.5. Most of that is people slowly ceasing to believe in rising prices. In goods, a loan cost 10 to 13 in 100 all the time, which is dear.
- SHE SAID: Trade was happening. -> partly: It was, but bills are not settled well. Houses that no longer exist owe 10.3 million pounds and hold 9.0 million that would pay most of it, 1.0 million of it owed to works and 0.7 to farms.
## Oddities
- The coin of the whole region in the record (money_base) jumps by up to a million pounds from month to month and stood at 41.4 million in 1810 and 39.5 in 1820, though coin hardly changed. I suspect that it takes the notes of today from a count of purses made once a week (crates/record/src/list/country.rs:62).
- The books say that 82,000 pounds less coin had been added by June 1854 than by the end of 1843 (38.70 against 38.78 million): some act takes coin out of the world. Not followed up.
- From 1750 to 1754 the mint could buy only with what lay in the government's chest, 5,000 to 12,000 pounds in the first three years, so silver sold at Windheath for 1,700 to 3,000 pounds a tonne in 1750 to 1752 instead of 8,797. In life whoever brought silver got his own coins back, and no chest was needed.
- The council of Stenforce does not stand (stands = false) and has 508,000 pounds, 467,000 of them untouched for a year; that of Oldwaters has 480,000.
- 142 purses of carriers hold 1.1 million pounds, 0.7 of them untouched for a year; one of Ebonybay has 186,320, the fullest purse of any merchant or carrier.
- Silver was mined in 164 works that opened an argentite lode; Windspring made most after 1770, 5 to 15 tonnes a year.
- The mean larder of 1853 comes to 6,260 weeks when its twelve months are added up: one month holds a mad value.
- Prices of the first year already lay well above those of the first evening: by the middle good 1.4 times in 1750 and 1.6 times in 1751; meat 3.8 times, fruit 9.5 times, clothes 1.9 times in 1750.
- Fluorite sold at 0.0004 pounds in 1751 and 3,270 times that in 1845; cinnabar at two millionths of a pound a tonne. Goods sold a few times a year have no price worth the name, and they still guide founders.
- 18,090 dry holes in 104 years, against 3,226 merchant houses and 76 towns alive at the end.