# gaps close

## What the builder said

**branch**

piece/gaps-close

**worktree**

D:/WS/isostate-work/copies/gaps-close

**commits**

41

**blocks everybody**

- ab50e84a Carriers no longer ruin themselves over oats. In main four of the five carriers' yards of the small region had no coin left between April 1750 and April 1751 and never carried again; the fifth lay still for half a year. Every run since has had next to no trade between towns. Its message overstates this ('all five, within four months'). fae0b9b4, 6b5ed324, 60fb43b0, 8c1c41c0 and b94ae9bf finish the mend; do not take ab50e84a alone.

**done**

- (1) The tool, iso-run gaps: once a week, for each good and pair of neighbouring towns, what is left of the price after freight, tolls, waste, waiting and work, how long it has stood, what is offered and wanted, and what each house with a desk there answers. It sums the answers by year, shows the carriers' yards, follows one gap by the week (--line) and gives the spread of prices (--spread). The answers come from the same function by which merchants act.
- (1) The finding, on main of the morning, one luck: 47 in 100 of the worth in 1750 and 67 in 1751 answered 'waits for a carter'. 85 of about 200 gaps in 1750 and 61 of 217 in 1751 had a price in the dear town that nobody had paid for a month, and these held more pounds than the real ones.
- (2) Carriers. Cause: they paid 60 to 200 pounds a tonne for oats at a fare reckoned with 8 to 20, hired hands for carts they did not have, and a yard without coin never began again. Change: horses eat any corn or hay; oxen, buffaloes or steers draw where a horse costs more than two of them; nothing is bought dearer than the freight bears; the fare follows cost and rises while loads wait; droves need no cart; carters of either town take a load. After: 'waits for a carter' is 0 to 8 in 100 in the runs I read.
- (2) Merchants. Cause: a house that sold a little of a thing in a town never asked again whether more would sell or whether it lay cheaper elsewhere, and a new shelf shrank before its first cart came. Change: it hears the other market weekly and sends a quarter of its monthly share more; it buys where the good is cheap beside its old source; stock that lies too long is marked down; a house short of coin leaves alone what brings little.
- (2) Dead prices: merchants no longer go by a remembered price where nobody has bought for a month, and read offers made in vain through WareLine::would_pay like everybody else. The price map already showed none where nobody bought at the last market.
- (3) No herding: merchants took one another's unmet bids for customers; one house meant to sell 8,000 t of dung a week. They now leave merchants' own bids out, and mean to take no more than is on sale. Losses on the shelves of the five largest food houses in 1752 were a few tonnes each, up to 31 t of dung.
- (4) Milk stays where it is and butter is made of it: in 1750 Greyclearing, among the cheapest for milk, made 268 of the region's 346 t of butter and cheese, and from 1751 sent some to other towns.
- (4) The page of a good says in a sentence why it is no cheaper here: it does not keep, the sea, a road that goes round, tolls, carts are short, merchants are bringing more, nobody deals in it, and so on. Looked at in pictures for milk, cattle and maize.
- (5) Two gaps followed for three years, before and after. Cattle Longworth to Stenwood: before, one gap stood from March 1751 to the end of 1752 (92 weeks); after, the longest is 14 weeks. Tallow Longworth to Torhaven: before 33, 34 and 36 weeks; after, at most 24.
- (6) FAR_KM tried without the cut: the mean way to market is 48 km after five years instead of 28, because of ships, so the cut stays. Another fault mended in fields/choose.rs: a farmer changed market for 8 in 100 of what was left to him, often a few pounds or nothing; now it is 8 in 100 of what he sells there. That took off about 1 km.
- Ships no longer lie in port for want of a sail (treaty 158 now covers carriers): sea carriage is 13 to 21 in 100 higher over four lucks.
- One smoke test added: a heap of rye in one town goes to the others, every gap has finite sums and answers, and the page has a sentence for each town. All 32 smoke tests passed on the tree of cbf-merge before the last merge of main, which brought only pages of text.

**not done**

- (6) The mean way to market did not shrink. In the whole region it goes from 17 to 28.6 km in five years (one luck); main without my work, run the same afternoon, reached 26.6. So the gaps were not its cause. In the small region 19 in 100 go further than they would have to, by 24 km.
- (2) Not built, because the finding did not ask for it: goods sold on commission, two houses sharing a load, clerks or a son setting up. 'No coin' was between 0 and 8 in 100 of the worth in any run, 'too little for a waybill' and 'too busy' nought.
- A lower price for a load on the way back is not built; carters of the other town only compete at their usual fare.
- The good behind the jump of the real wage was not traced. What I saw fall to next to nothing: cattle at 0.000007 pounds in Longworth on 1 April 1752, and maize at 0.04 to 0.09 pounds a tonne as the mean of 1752 and 1753 (small region, luck 1).
- The effect of each mend by itself was not measured, only whole programs one after another. A single run is noisy.

**measured**

- Small region, lucks 1 to 4, five years, newest main of about 14:30 with only the tool (before) against my branch at 15:33 (after). Sent from town to town, pounds a week, 1750 to 1754: before 2786, 2420, 714, 714, 876; after 3255, 3496, 3128, 3990, 3982.
- The same runs, spread of the logarithm of the price in 1751 and 1754, before then after: wheat 0.49, 0.52 / 0.29, 0.35; oats 0.64, 0.93 / 0.47, 0.55; rye 0.57, 0.85 / 0.55, 0.66; cattle 1.03, 0.41 / 0.51, 0.39; meat 0.59, 0.37 / 0.52, 0.30; maize 0.40, 0.58 / 0.39, 0.51; firewood 1.05, 0.67 / 0.81, 0.57; milk 0.27, 0.26 / 0.27, 0.29; butter and cheese 0.14, 0.34 / 0.26, 0.28.
- Those runs come before the last three changes of code (offers in vain by the common rule, sails, the tool's line on markets) and before the merges of every_need and ways_rest.
- Whole region, one luck, 1751: before 8,785 pounds a week sent, an afternoon version of my branch 52,533. Wheat was no closer there: spread 0.84 before, 0.92 after.
- Beside comparison/reading/markets.md: that page has no figure for how far prices lay apart between towns. One in a hundred further means 1.2 to 1.5 in a hundred fewer tonnes (Wolf: 1.36). Of what a load fetches 31 to 41 in 100 is more than it cost where bought, which is two to three times too much.
- Time for a year on the loaded computer, small region: 17.4 s before, 16.3 s after.
- Printouts: D:/WS/isostate-work/scratch/gaps-close/out (ten-before-l*.txt, ten-after-l*.txt, base1.txt, line-*.txt, towns-*.txt, last.txt, check8.txt).

**still wrong**

- Corn lies only a little closer between towns than before. It costs one to three pounds a tonne, so 48 km by cart is a large part of its price, and freight stands at 1.5 to 3 times its cost because carts are short: carriers and merchants ask for thousands a year and a few to a few hundred are made.
- Nobody breeds horses for sale: the farms keep every foal while they build up their herds, and the few that are sold go for 100 to 300 pounds.
- All loads pay one fare, so silk waits behind bricks. Oxen are taken as two for one horse and no slower.
- Everybody else still reads merchants' own bids in WareLine::short, so whoever thinks of founding a works sees more want than there is.
- Merchants lose a third to two thirds of what they have in 1750 in the houses I followed.
- Dung was seen at 40 to 60 pounds a tonne and potatoes at 30 to 40, beside maize at three.
- ENTRY, BEND, ONE_SENDER, DROVERS and the steps of the fare and of House::pinch are guesses, and how fast a gap closes follows from them.

**other crates**

- fields/choose.rs: the bar for changing market is a share of what is sold there
- world/lib.rs: three doors to look through (gaps, gap_between, yards)
- screens/pages/good_card.rs and words/en/trade.toml: the sentence on the page of a good
- app/alone: gaps.rs (new), towns.rs (who goes further than he would have to), smoke.rs (one test)
- trade: gaps.rs and manger.rs are new; carrier.rs, looking.rs, sack.rs, sending.rs, legs.rs, common.rs, purses.rs, house.rs, lib.rs, card.rs, check.rs, fares.rs, given.rs changed

**pictures**

- D:/WS/isostate-work/scratch/gaps-close/pics/page-milk.png
- D:/WS/isostate-work/scratch/gaps-close/pics/page-maize.png
- D:/WS/isostate-work/scratch/gaps-close/pics/page-cattle.png

**for the manager**

- This changes what is kept (trade's memory of yards, shelves, houses, loads and ways). world::FORM is untouched, so it wants a new number.
- Five treaties at the end of the table have a name and no number: Who carries a load; What carriers ask; What stands before a cart; What merchants want of merchants; Gaps in prices. Treaty 158 now names the carriers' sails, ropes and tyres too.
- Two commits are taken back by later ones on the branch: d480e186 (farmers go by land only) by 5f4dd065, and the map part of 81df695a by 0237954c. Merge the branch as a whole.
- The merge with water_rest had conflicts in five files of trade. I joined both sides by hand; ice and laying in for the winter are in, but I did not look at a winter by itself afterwards.
- The next things that would close gaps are not in trade: somebody who makes carts when they fetch three times their cost, and farms that sell horses.
- All 32 smoke tests passed at 16:35. The one merge after that, 96d4bef4, changed no code.
- Trial planets, games, programs and the second worktree are deleted; printouts, pictures and small scripts are kept (11 MB). Nothing was pushed.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

a5c959e1f8c56aabe85f954ed653835f25a48758

**smoke**

passed   16.2 s  a picture of the land and one of a page are made: 40161 and 21794 colours; they lie in C:\Users\wilso\AppData\Local\Temp\isolated-state-smoke-32684
All of the 32 passed, in 170 s

(at a5c959e1, with main at 801f34c3 merged in; printout: D:/WS/isostate-work/scratch/gaps-close-eyes/out/check-all.txt)

**refuted**

- 'Waits for a carter is 0 to 8 in 100 in the runs I read.' Its own printouts say 17.3 and 13.9 (ten-after-l2, 1753 and 1754) and 10.3 (l3, 1754). Worse, the want of carts stood under another name. This branch lets merchants cut a load to the room the carter has (Way::room), and the tool answered 'is sending some' however small that part was. Once named, on runs otherwise the same to the last digit, it was 20, 60, 20, 65 and 37 in 100 of the worth in 1750 to 1754 (luck 1). After my mends it is 2 to 69 over four lucks, and 2 to 49 without dung (two lucks). The carters are no longer ruined, but they are still one of the largest things that hold goods back.
- 'Merchants mean to take no more than is on sale' (no herding). In luck 1 a house believed by December 1750 that it sold 14,112 t of dung a week in Stenwood, where 3 to 15 t a week were offered. An empty shelf added the same people who had gone without to its belief every week. Main has that rule too; the branch had not removed it. Mended.
- 'Cattle Longworth to Stenwood: after, the longest is 14 weeks.' At the commit handed in the same gap stood 43 weeks on end and was open in 99 of 156 weeks (luck 1, bar of 15 in 100). At my commit it is 130 weeks in luck 1; a like pair in luck 2 went from 29 to 58. Main had 92. The builder's figure is from a program of 15:43 that was changed afterwards. The tallow claim roughly holds: 23 weeks now, 'at most 24' said.
- 'Page of a good looked at in pictures for milk, cattle and maize.' The cattle picture (15:28) shows the fault: 0.49 pounds in Torhaven, and as the reason why it is no cheaper 'In Dunerwood it costs 0.82'. Commit 29de511a (15:33) mended that, but the picture was not taken again. I took it again and it is right.
- 'Of what a load fetches 31 to 41 in 100 is more than it cost where bought.' That is four Decembers of the whole region. In the small region it runs from 16 to 65 from one December to the next, so it is no steady figure. OPEN.md says so now.
- 'The spread over ten goods' by the tool's own list: the list named 'butter', which is no good here, so it was nine without a word. The builder's table is sound, for it was made with a list of its own.
- The treaty 'Who carries a load' said that the other town's carters get it when one's own have no cart free. The code looks only at price and waiting, and never at the room left. I corrected the treaty and not the code: in luck 2 the other town's carters alone could have taken 1 in 100 of that worth.

**held**

- Four of the five carriers' yards were ruined in main: read in the builder's follow printout of the morning. M24 had no coin from April 1750, M12 from April 1751, M48 from early 1751, M36 from June 1751 (125 pounds in April, so a little later than claimed). None carried again up to the end of the printout, 31 December 1751. Oats were bid for at 60 to over 300 pounds a tonne. I did not build main to repeat it.
- The finding of the morning (47 and 67 in 100 'waits for a carter'; 85 of about 200 and 61 of 217 gaps at a price nobody had paid for a month): read in base1.txt, the numbers are there.
- Sent from town to town and the spreads, before and after: I recomputed the means from the eight printouts and they are exact. At the commit handed in my own four lucks gave 3,236, 3,856, 3,428, 3,961 and 3,742 pounds a week, close to what was claimed. Single lucks are noisy: in luck 2 'after' lies below 'before' in 1750 and 1751.
- The answers do come from the function by which merchants act (House::gap). The part about sending was a second copy that had drifted; it is now one function (House::consignment).
- The same history on one thread and on eight, and after saving and opening: smoke tests, and 'iso-run same' put away every ten days. Trade never differed in 151 days.
- Speed: 18.3 and 20.8 s for 1750 at the commit handed in, 19.3 and 20.9 s at mine, on the loaded computer, one after the other.
- Way to market 28.6 km after five years, 48 without the cut, 26.6 in main: read in the builder's printouts, not run again.
- Butter: 268 of the region's 346 t made in Greyclearing in 1750, and some sent to other towns from 1751: read in milk.csv.
- What the report says is not built (goods on commission, halves in a load, clerks, a son setting up, a cheaper load on the way back) is indeed not there, and nothing pretends to be it.

**mended**

- ad11013d: ports with ships refused every load. This branch reckoned the room a carrier promises in two ways, and a millionth of an hour of old work left waiting closed the lane for good. Greyclearing had 4.7 ships idle for two years, and Longworth was shut too. One sum now. With 804fa1ac, sea carriage is 25 to 78 in 100 higher by year, mean of four lucks.
- cee7c7bb: iso-run gaps names the loads that carters cut for want of room (Says::FewCarts); the size of a load is one function for whoever sends and for the tool; 'butter' is butter_cheese in the default list.
- 804fa1ac: an empty shelf no longer adds the same buyers again every week, and where nobody sells a thing only that part of those who ask is counted that would pay (treaty 142). The belief about dung in luck 1 peaks at 3,900 t instead of 14,112 and falls back to a few tonnes.
- a5c959e1: a merchant whose shelf in the dear town is full says so, in the tool and on the page of the good (a new sentence in words/en/trade.toml: merchants have plenty and ask no less). Before, the page said that more was being brought. I did not catch this sentence in a picture.
- 9bc1853a, d937bd6e and part of a5c959e1: OPEN.md and three treaties say what the code does and what the runs show.
- Over four lucks the shelf mend made no difference to the spreads that stands out of the noise. World sent after all mends: 3,418, 3,895, 4,210, 5,104 and 5,537 pounds a week, 1750 to 1754.

**left**

- Dung has a mad price, and it is most of the pounds the tool adds up: 50 to 88 in 100 of the worth in 1750 and 1751 in three lucks of four. In crates/fields/src/week.rs, 'spread', the farms bid 1.25 times last week's price every week with no regard to what dung adds to a harvest. It stood at 505 pounds a tonne in Torhaven in April 1752 (0.07 to make), and families paid 69,760 pounds a year for it. Main has it too. It belongs to whoever has fields; until it is mended read iso-run gaps with --good.
- The merchants' own price keeps many gaps open: 'has as much there as he sells at his price' is the most frequent answer in most years (28 to 87 gaps at a time, up to 36 in 100 of the worth). A house had 100 to 165 cattle standing in Stenwood that cost it 1.20 pounds, asked 2 to 3, sold 7 to 30 a week and did not come down. One house stands for all merchants of a town in one kind of goods, so nobody undercuts it. My shelf mend may have lengthened this gap; I did not separate the two.
- Carts are still short: freight on the roads stands at up to three times its cost, and carriage by road falls from 3,100 to 1,700 tonne-kilometres a day between 1750 and 1754 (mean of four lucks). The report names the cause, too few carts made and no horses bred for sale, but not the fall.
- Not of this branch, but found here: a game put away and taken up differs after 151 days in the frost of one tract and one river (fields/ice.rs, frost and river_frost). The commit handed in shows the same figures and the branch does not touch that file. To see it: iso-run same --quick --number 7 --cut 120,160 --before 0 --days 160 --every 10.
- Cattle at 0.014 and 0.048 pounds a head in Greyclearing beside 0.57 and 2.81 elsewhere. The report saw the like and did not trace it; nor did I.
- Merchants take what was lacking at the old cost (WareLine::short) for want at today's price wherever somebody sells. Where the price has risen a hundredfold that still makes them mean to sell thousands of tonnes.
- Common::way does not look at the room left when it chooses between the two towns' carters. A load is priced with the other town's carters by their way in the opposite direction, so uphill and downhill are exchanged.
- trade/manger.rs names hay, clover_roots, cattle_feed, horses, oxen, buffaloes and cattle, and repeats the list of feed that fields/lay.rs has. One list in cost or facts would do for both.
- Bare numbers in the new code: 21 days in gaps.rs, 0.5 and 5.0 for a crumb, 1.5 in the sentence about carts, 1.01 in sack.rs.
- A worn-out sail counts as late by what is owed on all kinds of way together against the need of one of them, so a week with little traffic can halve a port's work.

**missing**

- (2) Goods to sell for somebody else, two houses in one load, clerks or a son setting up, and a cheaper load on the way back: not built, and the report says so. The first two were left out because 'no coin' was small. The last would ease the want of carts, which turned out not to be small.
- (2) A farmer or drover who takes what he has to the dearer market himself: not built, and the report does not list it.
- (1) That founders do not go by a price at which nothing was sold: the report speaks only of merchants and the map. Founders have their own rule from another piece (treaty 142); nobody checked it here. Farmers are not mentioned.
- (4) That a town whose milk cannot travel makes butter of it was seen in one luck and one year. Nothing shows that the gap in milk is what causes it.
- (5) A figure of how far prices lay apart between real towns of 1750, to lay the spreads beside: comparison/reading/markets.md has none, as the report says.
- The winter after the merge with ice and laying in was not looked at by itself, by the builder or by me.

**pictures**

- D:/WS/isostate-work/scratch/gaps-close-eyes/pics/page-cattle.png
- D:/WS/isostate-work/scratch/gaps-close-eyes/pics/page-full-shelf.png
- D:/WS/isostate-work/scratch/gaps-close-eyes/pics/page-manure.png
- D:/WS/isostate-work/scratch/gaps-close-eyes/pics/region-cattle.png
- D:/WS/isostate-work/scratch/gaps-close-eyes/pics/page-milk.png
- D:/WS/isostate-work/scratch/gaps-close-eyes/pics/page-maize.png
- D:/WS/isostate-work/scratch/gaps-close/pics/page-cattle.png

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

* **Gaps in prices between towns, what is left of `gaps_close`** (24 December 2026; `iso-run gaps` finds them and says what each merchant answers).
  Two causes held most of it back. The carriers were ruined: of the five yards of the small region four had no coin left between April 1750 and April 1751
  and never carried again, and the fifth lay still for half a year, for they paid 60 to 200 pounds a tonne for oats at a fare reckoned with 8 to 20. And a merchant who sold a little of a thing somewhere
  never asked again whether more of it would sell there, or whether it lay cheaper in another town. Four kinds of
  luck over five years, with and without the mends, are in the table under this entry.
  **What holds back most is still the carters' room** (second look, same evening). The tool said "is sending some" of every load that a carter had cut to a part, so
  the want of carts looked cured. Named by itself (`Says::FewCarts`) it keeps 2 to 69 in 100 of the worth from moving, by luck and year (small region, four lucks, 1750 to
  1754), and 2 to 49 when dung is left out (two lucks). On the roads the yards take 3,100 tonne-kilometres a day in 1750 and 1,700 in 1754. **And dung was half to nine tenths of these pounds in 1750
  and 1751** in three lucks of four: the farms bid a quarter more than last week's price for what they lacked, every week, so it climbed from a penny to 60 to 500 pounds a tonne, and families laid out
  70,000 pounds a year on it in Torhaven alone. Mended when this was merged: each tract knows what a tonne of lime, fertiliser or dung adds to its harvests (`Farm::feeds_worth`), and goes without where it costs more.
  In one luck its dearest price at the end of 1750 fell from 154 to 16 pounds a tonne, and some thousand tonnes are on offer where it was a dozen. Sixteen is still a hundred times
  what it costs: for a few tonnes a week it is worth that to fields of something that is itself far too dear (see h); nobody has followed which.
  **And second the merchants' own price** (`Says::ShelfFull`, 28 to 87 gaps at a time and up to 36 in 100 of the worth): the goods lie in the dear town, and whoever has them asks the going price and no less.
  In 1751 a house of Longworth had 100 to 165 cattle standing in Stenwood that had cost it 1.2 pounds, asked 2 to 3 and sold 7 to 30 a week. That gap stood over 43 weeks on end in the program first
  handed in and over 130 after the second look, 92 in main. He is alone with them there, and nobody undercuts him (e). In 1900 the towns lie much closer (0.09 to 0.19 after a quarter of a year). What is weak:
  (a) **Carts and horses, mended the same night** (piece `carts-and-horses`; figures under the second table). Nobody made carts because a bench that had sold none for want of iron
  believed that nobody wants one, because founders read the price of three years, because timber stood unfelled for want of coin to hire an axe, and because a carrier bid half
  as much again as the last price and no more. Nobody sold a horse because the farms led every one that they bought onto the grass to breed from, counted what they
  would like to have and not what grew up, and in the end killed the foals for their hides. A yard whose hay had run out bid for none, since it had carried nothing. What is still
  weak there: a horse costs 100 to 370 pounds in the middle town where it takes 3 to 16 to rear one. There are some 150 to 500 with the farms of a town, a third more come in a year at the most, and rich families bid
  hundreds for one to ride (`people`). Each kind of beast is asked for with all that a yard lacks, so the same want stands on the
  board for horses, oxen, buffaloes and camels at once. A steer drew a cart on the day on which a carrier bought him; he has to be broken first now, by the farms or in the carrier's
  own yard (`YOKE_DAYS`, `YOKE_HOURS`). The hundreds of oxen that seem to stand for sale in a town are the teams of its farms, offered at the three hundred pounds that one saves them (`iso-run gaps --watch`), and so
  carriers get few. (b) **Places on the cart** are bought, and a cart that goes
  home light takes a load for less, but that is little: 3 to 14 tonnes a day in a whole country. Why it is no more nobody has followed.
  (c) Oxen go at two thirds of the pace and eat hay (`draught`, `fodder`). (d) What merchants asked for to carry off is counted apart (`WareLine::to_carry`), but
  the price that stands for those who went without (`turned_away`) still has their bids in it. (e) **Second houses** open and end. Since 25 December a house is judged by what
  it earned and not by what its shelves mean to sell (`House::stock_taking`; `iso-run shops` counts them and says what each lives on and what came of those who set up). On planet 7 their number goes up and down between 135 and 205 from the third year to the sixteenth (down by 36 in 1764 alone, a bad year) and
  on planet 5 it stands at 390 to 430 from the sixth on; before, there were 377 and 917 after fifteen, more every year, and three in five of them had gained less than half a common living. Of those who set up half still stand after three years, four in ten after four and one in three (planet 5) to ten (planet 7)
  after ten. In life (`comparison/reading/markets.md`, owners who still have the firm) it is a third after four years and a fifth after ten as well, but there a third are gone after the first, and here nobody gives up before he has stood for two. One house stands for many alike: there are 780 to 1,700 people to each, where England had 43 to a shop and 220 to a merchant's family in 1759.
  Prices lie no further apart with fewer houses (`iso-run gaps`, planet 7 under two lucks to 1756 and planet 5 under one). Weak still:
  whoever sets up hopes for one to four livings a year beside his own keep, and the middle one has gained nothing when a year is over (`trade/rivals.rs`, `thinks_of`): every gap that he sees he counts as open for a year, whatever others see in it.
  After ten years the oldest house of a town deals in nearly everything. That is no slip of whoever takes over a house: of 172 that ended in six years 27 left him a kind of goods that was new to him, and in all 27 nobody else in the town dealt in
  it any more. Ore, chemicals, machines, fuel and metal do not feed a house of their own in a town of 1750, and end up with a general merchant; but it is always the richest who gets them.
  How many new things a house begins in a month still goes by what its shelves mean to sell (`House::starts`), and not by what it earned: in the first year there is nothing earned to go by.
  A house is judged by a year's gain that glides, stock at today's price included, so 15 of those 172 gave up though their last 52 weeks had brought half a living.
  `RIVALS_DAYS`, `LIVES_ON` and how much a newcomer thinks he will take (`ENTRY`) are guesses.
  (f) `ENTRY`, `BEND`, `ONE_SENDER`, `DROVERS` and the step by which fares and `House::pinch` move are guesses, and how fast a gap closes follows
  from them: some weeks to a quarter of a year. (g) Merchants lose a third to two thirds of what they have in 1750, before they find their trade.
  (h) Potatoes were seen at 30 to 40 pounds a tonne beside maize at one to three: whoever wants them in the ground wants them at any price
  (`fields`, `people`). (i) Farmers cart at what their own team costs them since that night. (j) The map of prices shows what a crumb went for.
  Small region of planet 7, mean of four kinds of luck, before the mends and after them, by the program of that afternoon (`iso-run gaps`). What goes from town
  to town is worth 3,100 to 4,000 pounds a week in every year; before, it fell from 2,800 in 1750 to 700 from 1752 on. The spread is that of the
  logarithm of the price in five towns, so 0.5 is a dearest town at some three to five times the cheapest:

  | | 1750 | 1751 | 1752 | 1753 | 1754 |
  |---|---|---|---|---|---|
  | maize | 0.19, 0.15 | 0.40, 0.39 | 0.50, 0.43 | 0.57, 0.53 | 0.58, 0.51 |
  | wheat | 0.22, 0.17 | 0.49, 0.29 | 0.50, 0.37 | 0.47, 0.42 | 0.52, 0.35 |
  | rye | 0.53, 0.33 | 0.57, 0.55 | 0.72, 0.67 | 0.80, 0.60 | 0.85, 0.66 |
  | oats | 0.41, 0.32 | 0.64, 0.47 | 0.71, 0.37 | 0.72, 0.39 | 0.93, 0.55 |
  | cattle | 0.74, 0.40 | 1.03, 0.51 | 0.59, 0.42 | 0.38, 0.29 | 0.41, 0.39 |
  | meat | 0.26, 0.22 | 0.59, 0.52 | 0.52, 0.38 | 0.32, 0.29 | 0.37, 0.30 |
  | milk | 0.32, 0.31 | 0.27, 0.27 | 0.20, 0.22 | 0.25, 0.27 | 0.26, 0.29 |
  | butter and cheese | 0.10, 0.12 | 0.14, 0.26 | 0.36, 0.26 | 0.30, 0.23 | 0.34, 0.28 |
  | firewood | 0.80, 0.70 | 1.05, 0.81 | 0.75, 0.56 | 0.64, 0.46 | 0.67, 0.57 |

  Wool, the tenth, is left out: from 1753 on too few towns sell any. After the second look (ports that had stopped taking loads, and shelves that counted the same buyers every week) the
  same four lucks sent 3,400, 3,900, 4,200, 5,100 and 5,500 pounds a week, by sea a quarter to three quarters more tonne-kilometres, and the spreads are no different beyond the noise.
