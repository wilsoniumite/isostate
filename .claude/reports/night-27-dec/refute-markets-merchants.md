# refute: markets+merchants

## december-told-as-year: fact holds, cause proven, severity 4
I compared the laid-out value of each year with the months beside it. From 1846 on, month 0 equals December, and month 12 is never written. For 1853, hungry stands at 114,374 where the mean of twelve months is 78,071. The deflator stands at 696 against 729 and the loan rate at none against 0.093. The code does it: opened.rs asks for 31 December, and page_of in ask.rs looks among the months first. The merchants' side fell into this trap several times (see towns_grow_unlike, to_and_fro, markets_do_not_grow_together). It is a fault of the review tool and not of the game.

## price-level-runs-away: fact holds, cause likely, severity 4
A third way agrees with them. I took December prices of 29 staples in the middle town, without using coin or tonnes sold. From 1780 to 1852 they fall to 0.44 (weighed) or 0.60 (plain middle), while the record's level says 2.29.

They could not rebuild the record's sum; I can, to three digits in every year from 1847 to 1853. That shows two causes, and fruit is neither: leaving out fruit and vegetables changes nothing (0.653 against 0.668 over the seven years).

(1) Goods priced at the last market and chained year by year drift upward. From 1846 to 1853 the chain gives 0.859 and the same rule applied directly gives 0.786. By my estimate goods alone would show x1.8 for 1780 to 1853, where the deflator says 0.45.

(2) They missed the rent of rooms, which carries all the large jumps (see missed).

## last-market-price-counts-as-value: fact holds with corrections, cause proven, severity 3
Recomputed from the board: 183.8 against 128.7 million pounds on the last day, but only 150.4 against 137.2 in January 1843. So three tenths belongs to one June day, and about a tenth to a sixth is usual. money.rs reads line.price in `added`, and treaty 104 forbids that. The files are unchanged in main. Real output is divided by a deflator made from the same prices, so part of the error cancels there.

## supply-hardly-answers-price: fact holds, cause none given, severity 5
I tested it from the founders' side, with the 28,821 works of 40 finished goods founded from 1760 to 1845 in 158,863 cases of one good in one town in one year.

Works founded a year, by price over cost: 0.09 below half, 0.15 near cost, 0.25 at 1.2 to 2 times, 0.17 at 2 to 4 times, 0.10 above ten times. Within the same good and year the link is nil (r -0.02). More lack does not bring more founders either.

Founding follows how much is already sold. In markets of 10,000 to 100,000 pounds a year it is 0.23 to 0.27 at every margin. Of 6,231 cases with sales over 3,000 pounds, a price over twice cost and a tenth going without, 15 in 100 saw a founding within the year. The board's cost is rough, but it is what players see.

## idle-works-lack-customers: fact holds, cause likely, severity 4
Counted from what each works says of itself, 13,898 of 16,255 (rising and derelict ones included) run below a tenth. In 7 in 100 of those do more than a tenth of the town's own users go without, and in 5 in 100 is the price also above 1.2 times cost. The good lies there for 2.8 months of use, and the price is 1.47 times cost.

The code is nearly as they say. An idle maker is pulled only towards his own full cost (market_day.rs:196). Below that he falls only if his shelf is overfull, down to the running cost (`floor`). An idle mill's shelf never is overfull, as the comment there says itself.

## horses-died-out: fact holds with corrections, cause doubtful, severity 4
The figures are right: 13,596 heads, then 378 in 1843 and 506 in 1854. All 28 towns begin with rearing at 33 pounds, a mare worth 1.06 and all grown young sold.

But selling all the young cannot shrink a herd. In grow.rs the old are replaced first (births 0.425 a year, old ones 0.127) and only the rest is sold, so the herd would stand still. What farms sold fell by 14 to 38 in 100 a year from 1752 to 1760. That looks like the rule in ground.rs `herds()`, which cuts a kind that does not pay to at most 0.8 each time. So the farms gave the grass to other beasts, through the sum in choose.rs `beast`. I read this and did not follow a single tract.

Nor does selling 59 in 100 of the young explain the slow return: it would allow 12 in 100 a year, and the herd grew 2.6. Farms want only 4,509 horses in 1843. The 36,417 'made' in 1750 are mostly the teams handed out at the start.

## merchants-phantom-orders: fact holds, cause likely, severity 3
On the board of 1843: Upper Garham lacks 25.8 billion t of cassiterite at 0.000004 pounds, all of it to carry off or keep. Reedfell lacks 129 million t of limonite at 0.000001. Of the salt lacking in January 1843, 29,457 of 29,733 t are to be carried off. On the last day the largest are about a million tonnes, so the billions are rare peaks. The factor in sack.rs (`more`) has no upper limit. Prices near nought that turn a little coin into huge amounts explain it as well, and nobody followed one order.

## salt-long-swing: fact holds, cause likely, severity 3
Confirmed: price 83 in 1812 and 1.9 in 1842; made 6,888 t in 1821 with 1,159 used; 78,776 t in store in 1833. Salt was sold 18 to 42 times over for each tonne used between 1820 and 1830. Merchants bought two to three times what families did. Salt works founded by decade: 12 in the 1790s, 42, 75, 57, then 40. That fits a boom fed by merchants' orders. It has not been tried with 0.17.1.

## fruit-and-greens-rot: fact holds, cause doubtful, severity 3
Made less used less the change in stores gives fruit 40 to 49 in 100 lost, vegetables 51 to 63, bread 45 and sugar cane 65, in every stretch since 1751. The food of 200,000 people is right at 500 kcal a kilo. But a hot country without cooling loses much fruit in life as well (from memory: a third to a half), so the loss itself is less strange than that nobody hungry gets it. That farmers plant by crumb prices was not followed to any farm.

## farm-cost-too-low: fact holds, cause proven, severity 3
Followed to the line. In cost/src/whole.rs `offer`, everything beside the main product is taken off at its price and the rest is cut off at nought. A hectare gives 1.4 t of wheat and 2.2 t of straw; straw at 6.5 pounds takes the whole cost, and wheat shows 0.0036 pounds in Hollowferry.

The same table already holds a fair share under `earnest`: 6.1 pounds in Hollowferry and 12.9 in Windheath. Even that is a fifth to a tenth of the price of about 60, so hours, seed or fallow are missing too. The quick mend is to show `earnest`.

## corn-too-nervous: fact not checked, cause none given, severity 2
Not recomputed. One thing supports it: the spread of wheat prices between towns is 0.54 to 0.59 in single Decembers and 0.41 to 0.46 in means of the year. So about a quarter of what looks like distance between towns is the noise of single markets.

## relative-prices-hold: fact holds, cause likely, severity 4
Price over mean wage from 1800 to 1840: wheat 967 to 1,317 hours a tonne, bread 1,331 to 1,686, sugar 11,000 to 14,500, wool 8,700 to 11,100. This is steady and near life. In 1853 wheat costs 869 and bread 1,137. Wrought iron falls to 398 and is far too cheap. The English figures are from memory on both sides of this review.

## trade-evens-cloth-and-seasons-hold: fact holds with corrections, cause likely, severity 3
Spread of the logarithm of the price in 1840: clothes 0.11, linen 0.13, shoes 0.14, sugar 0.19, wheat 0.44, firewood 0.93, salt 1.73. So cloth does even out and bulky goods do not. The season of corn was not recomputed.

## no-coal-is-geology: fact holds, cause proven, severity 3
Counted in the list of beds: black coal 0, coking coal 0, anthracite 3, brown coal 2, none of them showing at the surface. In 104 years 1.1 t of coal was made. This decides more than they say, because it bears on steam, railways and canals in this game.

## dead_houses_keep_their_coin: fact holds, cause proven, severity 5
Recounted from purses and promises: 8,976,868 pounds of coin and 3,876,089 in savings books lie with houses that gave up, and they owe 10,326,271 in 461,511 bills. Only 24,916 of those bills are drawn on a purse that holds anything.

House 25655 has 77,092.33 pounds and owes exactly that, in 446 bills (not 491), most of them asked for 80 times. 22,069 dead houses owe exactly what they have, 6.0 million pounds: the bank wrote the debts down to the coin, and the coin is still not paid.

The code says so: clear() empties the desks into the purse at home, and settle() pays a bill only out of deal.from_purse. I also cleared all claims in a table: 99.9 in 100 of the debt could be paid, 3.0 million would go to living creditors and 9.9 million to the owners. All files named are the same in main.

## each_house_counts_the_whole_market: fact holds with corrections, cause likely, severity 4
The outlay is right: 11.63 million pounds a week in 1854 and 21.2 in 1843, against 0.39 and 0.47 really bought. But the line in sack.rs:384 is only a part of it. By my rebuild of the rule, sharing the offer among those who buy there would cut the outlay to about a quarter, not to a thirtieth. Horses and camels at mad prices make about two fifths of that rebuilt sum. The shelves also believe in far too many sales (see missed).

That the pinch stops trade I can support with single shelves, which they had not done. Where the gap is 1.6 to 2.5 times, 59 in 100 shelves of unpressed houses had moved within three weeks. With a pinch of 1 to 3 it was 36, and above 3 it was 29. It also holds for houses with coin at that desk.

## bankruptcies_of_the_dead: fact holds, cause proven, severity 3
Second way, by the day each house remembers its last failure: within the last year 3,485 dead houses and 143 living ones failed, so 96 in 100 were dead. The news tells 218,920 failures in all and 16,280 in 1852, for some 3,100 living houses. failed() in founding.rs never asks whether the house is gone.

## books_full_of_dead_merchants: fact holds, cause likely, severity 3
The counts are right: 435,594 of the open purses, 364,666 savings books and 461,511 bills belong to dead houses. That they are gone through daily and monthly I read in the code. How many milliseconds they cost nobody has measured, so this is no proven gain in speed yet.

## coin_dies_prices_fall: fact holds with corrections, cause likely, severity 3
Dead merchants hold 21 in 100 of all coin in 1853, but their share of the falling prices is about a quarter. From 1815 to 1850 the deflator falls by 0.58 in logarithms. Real output rises by 0.44 and coin outside dead houses falls by 0.16, together 0.60, which closes the sum. So most of the fall is a country that grew on a fixed stock of coin. Their figures without stuck coin also take off idle coin of works and farms, which is not the merchants'.

## horses_gone_men_pull: fact holds with corrections, cause none given, severity 4
Stock, sales and prices of horses are as they say. The price of about 90,000 pounds in 1853 is December; the mean of the year is 69,686. For the cause see horses-died-out. The total of 85,080 tonne-kilometres a day on roads is right. The share by handcart I did not count again; that yards lack horses stands in the gaps run.

## runaway_fare_by_water: fact holds, cause likely, severity 2
On the last day Orchidford asks 9,894 pounds a tonne-kilometre by sea, 11.0 million times its cost, and three other ports 39 to 2,978 times. Twelve of 76 yards ask over three times their cost on some water. The code allows it: `dear` is multiplied each week, and by_hand returns infinity for everything that is not a road. Few goods meet that fare, since others carry them.

## to_and_fro: fact holds with corrections, cause doubtful, severity 2
The 41 in 100 of 1845 is right, but the 23 of 1850 is no improvement: it is December alone (0.24 in 1846, 1850 and 1853). Within one month only a quarter goes both ways and in a year two fifths, so part of it is seasons and not an echo. Without live beasts it is 0.28 to 0.31 a year and 0.16 to 0.18 a month. Beasts are a third to two fifths of all value sent, so the mad prices of horses and camels swell it.

## shops_for_two_years: fact holds, cause likely, severity 3
In 1852 there were 1,059 set up and 1,188 ended among some 3,100. The living are 1.7 years old in the middle and the ended lived 2.8. TRIED_YEARS is 2 and LIVES_ON 0.5, and the founder in rivals.rs asks only for the gaps of the day. Small American shops also lost half in two years, by the source in given.rs. So the turnover is not absurd; that a hundred years teach nobody anything is the fault.

## markets_do_not_grow_together: fact holds with corrections, cause likely, severity 3
The figures for 1853 are December and look worse than the year. From twelve months the spread is wheat 0.46 (not 0.54), maize 0.42 (not 0.63), clothes 0.15 (not 0.25) and flour 0.31. Against 1780 (0.49, 0.43, 0.21, 0.37) that is the same or a little better, and 1760 was far worse for wheat (0.92). Firewood did drift apart, from 0.40 in 1752 to 0.78. So prices did not grow together in 75 years, but they did not come apart either.

## no_canal_no_bulk: fact holds with corrections, cause likely, severity 3
That nothing heavy travels is right, and I did not repeat the sum for the canals. But they say the land has much coal and ask why nobody digs it. There is no black coal bed in the region at all, so that question falls away.

## freight_is_true: fact holds, cause likely, severity 3
Rate over mean wage: by road 0.82 to 1.36 hours a tonne-kilometre from 1750 to 1845, by boat 0.02 to 0.08. Made roads grow from 0.4 to 1,520 km. This is near the quoted wagon rate and works well, apart from single ports (runaway_fare_by_water).

## trust_among_the_living_works: fact holds with corrections, cause likely, severity 3
4.47 million pounds in 212,935 bills between the living, and 9.4 in 100 of it has been asked for in vain at least once. Only 1.8 in 100 is past its day today, since late bills are given more time. The largest living debtor owes 105,538 pounds by my sum, not 42,787. It works well as they say.

## towns_grow_unlike: fact holds with corrections, cause likely, severity 2
The jump to 0.44 in 1850 did not happen. By my index, December alone gives 0.43 to 0.44 in 1846 to 1853, and all twelve months give 0.27 to 0.28, as in 1845 (0.28). Towns are a little more unlike than in 1750 and have stood still since about 1810. The net imports of 24 in 100 for 1850 come from the same single month.

## few_rich_houses: fact holds, cause likely, severity 2
Living houses are worth 24.3 million pounds; the first 50 hold 49 in 100 and the first 100 hold 63, and the middle one is worth 650 pounds. Whether that is as it should be is a matter of taste.

## MISSED BY BOTH (severity 4): The rent of a few rooms in single small towns drives the price level of the whole country; in 1829 one town made it more than triple.
linked.rs counts all lived-in rooms at `room_rent`, the last market's price for somebody moving in today. For 1843 that is 129 million pounds a year, 61 in 100 of the basket. The leases families really held in January 1843 come to 5.2 million. In 1829 the level goes from 7,258 to 25,468 and back to 10,546 in 1830. Hollowmoor's rent stood at 677 pounds a month that year, 0.9 the year before and 1.7 the year after; with 29,273 rooms it was 88 in 100 of the country's sum. In 1850 rooms alone lift the February index to 2.8. linked.rs and list/ground.rs are the same in main. Next step: take rents from the leases that run. OPEN.md:17 (prices rise tenfold on planet 5) should be read again by the deflator. Scripts skeptic_markets_02, 05, 06, 07, 08, 25.

## MISSED BY BOTH (severity 3): The market for rooms runs away in small towns: a room costs more than a man earns in a month, and some families really sign for it.
Oxbury (about 2,300 rooms, 565 people in its streets in 1829): 195 pounds a month in 1820, 466 in 1835, 1,120 in 1845, where the middle town asks 1.3 to 2. Towns where a room costs over 270 hours of wage a month: 3 in the 1800s, 12 in the 1830s, 21 in the 1840s. The dearest leases of families on the last day run at 995 and 976 pounds a month, in January 1843 at 1,735. Why nobody builds there at such rents I did not follow; it belongs to the side of towns. Script skeptic_markets_25, 11.

## MISSED BY BOTH (severity 5): Founders follow the size of a market and not its margin.
From what each works remembers of its founding, 1760 to 1845, 40 finished goods: works founded a year rise from about 0.05 in markets under 1,000 pounds a year to 0.23 to 0.27 at 10,000 to 100,000 and 0.6 to 1.6 above, but hardly change with price over cost inside each size. 9,220 of 50,659 dated foundings are for clothes, which also have the most idle works (3,664 on the last day). This is the entry side of supply-hardly-answers-price and gives it a place to look: the founder's own sum in works. Script skeptic_markets_20.

## MISSED BY BOTH (severity 4): Merchants' shelves believe they sell 2.7 times all that is sold in the country.
Sales a week times what the goods cost, summed over the shelves of living houses: 5.7 million pounds a week on the last day and 5.6 in 1843; everything sold in all towns is 2.1 and 2.8. Fruit alone is 1.23 million believed against 0.016 sold, vegetables 1.14 against 0.013, canned food 0.18 against 0.025. Dividing the offer among buyers (the proposed mend) does not touch this. Orders, outlay and pinch rest on this figure. Script skeptic_markets_14, 16.

## MISSED BY BOTH (severity 3): A third of all coin lies still at the end, and works are the second heap after dead merchants.
Coin that nobody has paid with for a year: 2.5 million pounds in 1815, 7.4 in 1845, 13.6 of 40.7 in December 1853. Of the last figure merchants hold 8.55 and works 3.31, and the works' part rose from 0.97 in 1845. I did not follow the works. Script skeptic_markets_24.

## MISSED BY BOTH (severity 2): `iso-run gaps` says 'bids for it and gets none' of merchants who do not bid at all.
In trade/src/gaps.rs:332 this answer is what is left over when every other reason fails and the shelf has not moved for 21 days. The pinch, which makes a house leave the good alone (sack.rs:366-369), has no answer of its own and lands there. So the largest reason in the list, 28.7 in 100 of the worth of gaps, mixes two opposite things and should not be read as competition. The pinch needs its own line. The same in main.

## MISSED BY BOTH (severity 3): The horse herd recovers far more slowly than its own rules allow, and nobody knows why.
With 59 in 100 of the young sold, a herd with room could grow 12 in 100 a year; from 1843 to 1854 it grew 2.6, from 378 to 506 heads. The tracts want only 4,509 horses in 1843 though one brings some 90,000 pounds, and tracts with horses fell from 1,014 to 642. The places to look are fields/src/ground.rs:199-231 (which kinds get grass, at most two at once) and choose.rs `beast`, and not breed.rs. Script skeptic_markets_29.

## Connections
- The clearest chain runs through dead merchant houses. Bills are drawn on emptied purses, so 9.0 million pounds of coin and 3.9 million of savings lie dead. The same houses are told as bankrupt month after month, fill a third of the books and take about a quarter of the blame for falling prices from 1815 to 1850. One mend in the winding up would touch all four findings.
- That mend has a side effect to watch. Clearing the dead sets free 8.98 million pounds of coin, against some 32 million in other hands, and lets 3.88 million of savings be drawn from banks whose own capital was minus 0.85 million in the mean of 1853. If an old game is mended in one day, a jump in prices and a run on banks are possible.
- Both sides describe the same horses. The merchants see the effect (handcarts, no beasts in the yards) and the markets side looks for the cause, but in the wrong rule. Mad prices of horses and camels then return as a cause: about two fifths of the outlay merchants believe in (my rebuild of the rule), a quarter of the value sent between towns, and part of the to-and-fro.
- Phantom orders, the salt boom, the merchants' overblown outlay and the echo are one family: a merchant's idea of what he can sell is not tied to what people use. 0.17.1 ties the price to users and stops counting sales to other merchants. The line in sack.rs that takes the whole offer of a town, and the endless factor `more`, are still there.
- Contradiction between the sides: the merchants say trade between towns does not level prices, the markets side says it does. Both are right for different goods. Cloth, shoes and sugar are level (0.11 to 0.19), corn is not (0.4 to 0.5), firewood and salt never (0.8 to 2).
- Contradiction: the merchants ask why nobody digs coal in a land rich in it; the markets side shows there is none, and the list of beds agrees. The missing canals, railways and steam engines of this game should not be read as faults of the founders before a region with coal has been played as long.
- Three trends that the merchants report after 1845 (towns suddenly unlike, less to-and-fro, prices further apart) are the December fault found by the markets side, and not history.
- The oddity about the real wage resolves itself. Counted in hours of work, staple food cost about the same in 1852 as in 1780 (wheat 0.97, maize 0.95, milk 1.10), while clothes fell to 0.51 and lamp oil to 0.40. People who live mostly on food gained little, so a flat real wage and a fall of paid prices to 0.44 can both be true.
- Too many idle works and supply that ignores margins hang together. Founders go where much is already sold, clothes above all, and not where a good is dear. That fills large markets with plants nobody needs and leaves dear goods dear. The founder's sum is the cause to look for, and idle capacity is its effect.