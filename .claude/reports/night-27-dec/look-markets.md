# look: markets

## The story

Prices began far from where the country wanted them. In 1750 a tonne of wheat cost 272 hours of the mean wage, and by 1760 it cost 1,364. The mean hourly wage rose from 0.0077 pounds in 1750 to 0.141 in 1780, and prices rose with it. Those first thirty years also hold the wildest single goods. Wool fell from 1.9 pounds a tonne in 1750 to 0.15 in 1760, with 7,500 tonnes lying unsold, and then climbed to 1,148 by 1800. Horses went the other way: 36,400 were brought to market in 1750, 363 in 1760 and 20 in 1780, while the price of one went from 9 to 56,000 pounds, and to 169,000 by 1800. After about 1780 most goods settled. What was really paid fell slowly, to about 0.44 of its 1780 level by 1853, while wages fell to 0.62. From then on, prices measured in hours of work look much like England's around 1800 for corn, sugar, wool and leather; iron and candles are far too cheap and horses and camels absurdly dear (English figures from memory). Corn kept a small, sensible season: in 1846 to 1853 it was dearest in November to January, some 15 in 100 above the cheapest month. Salt went through a swing of about fifty years: dear from 1760 to 1776, cheap to 1803, 83 pounds a tonne in 1812, then dug at up to 6,900 tonnes a year against some 1,200 used, until 79,000 tonnes lay in store in 1833 and the price was back at 2 to 7 pounds. Fruit, greens and other fresh food were grown far beyond what was eaten: some 40 in 100 of the fruit and 54 in 100 of the vegetables were lost between 1840 and 1853. Makers of finished goods stood with their doors open and nobody waiting: on the last day 10,962 of 14,428 works ran at a tenth of capacity or less, and in the middle one of them nobody in town went without what it makes. Of 409 goods 240 were made at some time and 169 never. Coal was never one of the fuels, because this region has no black coal in the ground.

## december-told-as-year: In the tables laid out for this review, every yearly figure from 1846 to 1853 is the figure of December alone and not of the year.
(fault, severity 4, cause proven; known: new)

**Evidence.** Fruit used by month 0 drops from 508,000 t (1845) to 125,000 t (1846); the mean of the twelve months of 1846 is 412,000 t, so the break is not real. For 1853 'month 0' against the mean of twelve months: hungry 114,374 / 78,071; dead of hunger a year 18,063 / 16,243; price level 8,752 / 7,436; output a head at steady prices 5.90 / 6.41; banks' own capital -1.76M / -0.85M pounds; bank losses 5.0M / 6.2M a year; loan rate none / 0.093 (8 months have one); without work 172,780 / 205,974. The 1853 column of the first look is therefore December 1853. market_base.py puts the twelve months together again (wareY, regionY).

**Cause.** The export tool asks the record for 31 December: crates/app/src/alone/opened.rs:131-134 pushes (year, end of year), and crates/record/src/ask.rs:46-51 (page_of) looks among the months first as long as months are kept. It is the reading tool of this review, not the game's own lines, which have `yearly` for that.

**In main.** opened.rs stands only in the copy hot-lands, not in main. page_of is the same in main, and there it is meant so.

**Next.** Let `opened` read years with Record::yearly (or write December as month 12 beside a true year). Every other side of this review should re-check whatever it says about 1846 to 1853.

## price-level-runs-away: The price level shown to the player says prices doubled from 1780 to 1853, while what was really paid fell to less than half.
(fault, severity 4, cause suspected; known: new as a drift; .claude/reports/figures.md:24 tells that a first way ran apart in 1752 and was replaced by this one)

**Evidence.** 1780 to 1853: price_level x2.08. Coin really paid over tonnes really sold, same two years held directly against each other: x0.44 (old basket 0.47, new basket 0.42, goods covering 97 in 100 of spending); the same chained year by year x0.41; the record's own deflator x0.45; mean wage x0.62. So the shown level is about 4.7 times too high after 73 years. Before 1780 horses make any index uncertain (old basket x93, new x10 from 1751), so I claim nothing there. Script market_cpi3.py. A first index of mine used bought_many and was circular; I threw it away (market_cpi.py and market_cpi2.py are marked).

**Cause.** Suspected, with two weaknesses read in the code. crates/record/src/linked.rs:88-93 holds this month's `price`, which is what the LAST market paid, against last year's coin divided by bought_many. bought_many itself is coin divided by last-market prices (list/country.rs:23-37), so in a month when fruit stands at 158 pounds families seem to buy 5,600 t a year where 93,000 t were sold (September 1850). Goods whose price jumps 30-fold from month to month, chained for a century, let the level drift up. My own rebuild of the sum for 1847 to 1853 did not reproduce the record year by year (0.86 against 0.67), so the exact path is not shown.

**In main.** The same: linked.rs and list/country.rs do not differ between the copy and main. 0.17.1 takes away many of the crumb prices that feed it (people/shelf.rs, takes_whole), which should make it milder.

**Next.** Take price and quantity from what was paid and sold in the whole month: price = coin paid / tonnes sold, quantity = tonnes. Then hold the level against a direct comparison every twenty years as a smoke test.

## last-market-price-counts-as-value: The record values a whole month at the price of the last market day, so fruit, vegetables and travel swell the country's output by about a sixth, and on the last day by three tenths.
(fault, severity 4, cause proven; known: new; it breaks treaty 104 in TREATIES.md)

**Evidence.** Last day, all towns, made x (price - goods and fuel in it): 183.8M pounds a year by `price`, 128.7M by `going` (what the month paid). The difference is vegetables 21.2M, fruit 19.2M, passenger travel 11.5M. Coin check: fruit sold 199,000 t a year, 15.6M by last price, 0.82M by going price, 0.94M really paid. By year fruit's recorded value was 9 to 95 times what was paid (95 in 1810), so it seems to be 21 in 100 of all sales where it is about 1. Share of recorded output that is only this, 1780-1853: 16 in 100 in the mean, 41 in 1812. Without fruit and greens recorded sales are still 1.1 to 1.2 times the coin paid; part of that may be goods bought on trust. Scripts market_paid.py, market_output.py.

**Cause.** crates/record/src/list/goods.rs:14 (price) and crates/record/src/list/money.rs:158 (output) read WareLine::price. Treaty 104 says that price is only for seeing that a thing is sold, and that whoever adds up takes WareLine::going. works_makes in money.rs does the same.

**In main.** The same: money.rs is unchanged in main. Main has a new measure use_price beside it, but output does not use it.

**Next.** Let output, works_makes, made_value, sold_value and bought_many go by `going`. Ask also whether food that rots should count as output at all.

## supply-hardly-answers-price: A price far above cost hardly calls up more of a good, and one far below cost hardly ends it, even after ten years.
(missing, severity 5, cause unknown; known: The market's own study asks for it (crates/market/src/lib.rs, what to measure first, point 5); no answer found in OPEN.md)

**Evidence.** Whole region, 1760-1843, price beside cost, finished goods. Where price stood at 2 to 4 times cost, 8 in 100 more was made ten years later in the middle case, and price still stood at 2.3 times cost; where it stood under half of cost, 21 in 100 more was made and it still stood at 0.38. With each good held against its own mean and the year taken out, the link between margin and later growth is nil (r between -0.07 and +0.01). Town by town over 32 finished goods (about 94,000 to 125,000 pairs) a doubled margin goes with 6 in 100 more made after a year and 9 after ten. Margins do fade: of an odd margin in a town 65 in 100 is left after one year, 41 after five, 26 after ten. Lack does not call either (r 0.02 to 0.07). These are correlations, not a trial, and `cost` is itself a rough sum. Scripts market_answer.py, market_answer2.py.

**Cause.** Not found. The next finding shows one half of it: for finished goods most works already stand idle with nobody lacking the good, so a high margin is not a sign of room. For farm goods the cost on the board is no guide (see farm-cost-too-low).

**In main.** Not measured. crates/works/src/market_day.rs is the same in main.

**Next.** Follow ten cases where price stood above twice cost for ten years in one town, from the founder's sum to what stopped it, with `iso-run wanted --why` and `ventures`.

## idle-works-lack-customers: The idle works do not stand beside people who want their goods: their towns are full of the good and the price still stays about half above cost.
(open_question, severity 4, cause suspected; known: OPEN.md speaks of unsold shelves and of works in use; this angle, that no customer is lacking, I did not find there)

**Evidence.** Last day, 14,428 works held against the market of their town: 10,962 run at 10 in 100 of capacity or less; in the middle one of them the part of buyers who went without is 0, and the price is 1.5 times the cheapest cost there. In only 784 of them (7 in 100) does the price stand above 1.2 times cost while more than a tenth of their own town's users go without. 1843: 886 of 10,063. State on the last day: 8,168 slack, 3,438 cold, 1,712 running, 1,110 derelict. Script market_idle.py.

**Cause.** Suspected: too many plants for the custom, each asking its own full cost. crates/works/src/market_day.rs lets an idle maker come down only towards `fair`, the full cost of his own plant with a margin, up to double that margin where he is alone. That keeps price above the cost of the best way while the plant stands still. Why so many were founded belongs to the side of works.

**In main.** The same code in main

**Next.** Ask what a maker with an idle plant would really do: sell for what hands and materials cost as long as that brings anything, which would empty the weaker works faster.

## horses-died-out: Farmers sold off their breeding horses in the first years, and in a hundred years the herds never came back.
(fault, severity 4, cause read_in_code; known: OPEN.md:17-30 (mad_prices): 'Farmers with a dear beast keep about half of the young ... a shortage lasts for some years longer than it should'. New: that mend is in 0.17.0, and here the shortage lasted some 90 years; and it begins with the first evening.)

**Evidence.** Horses on farms 13,596 on 31 December 1749, 388 in 1843, 504 in 1854. In stores and yards 41,800 in 1753, 3,100 in 1780, about 150 in 1820. Price in hours of the mean wage: 1,170 (1750), 9,200 (1770), 397,000 (1780), 1.28 million (1800), 791,000 (1853); an English horse of 1800 was some 2,000 to 3,000 hours (from memory). On the first evening the farms of all 28 towns think a mare worth 1.1 pounds to breed from (her hide and meat), with a market price near 9 and 33 pounds to rear a foal, so all 28 sell every grown foal. In 1854, at 100 to 1,000 times cost, the middle town still sells 60 in 100. Climate is not it: 44 in 100 of the land suits horses. `iso-run gaps` names horses as what carriers lack on most stone roads. Camels cost 10,500 pounds each in 1853. Scripts market_herds.py, market_climate.py.

**Cause.** crates/fields/src/breed.rs:46-81. On the first day the farm's sum for a foal (33 pounds) is four times the market price and four times the 8.2 pounds of the board's cost, so breeding looks like a loss. Later `worth` follows `price`, so half to two thirds of the young go to market whatever the price, and families spend 0.5 to 0.9 million pounds a year on a few dozen horses.

**In main.** The same: breed.rs does not differ in main.

**Next.** Make the board's cost of a horse and the farm's sum one sum, and begin the country with herds and prices that agree. Then ask why at a hundred times cost a farmer does not keep nearly every mare.

## merchants-phantom-orders: What the board calls short is mostly merchants' orders, and some of them ask for millions or billions of tonnes.
(fault, severity 3, cause read_in_code; known: The echo among merchants is in OPEN.md (no_echo, mended in 0.17.1); the billions I did not find)

**Evidence.** 1843: in Upper Garham 25.8 billion t of tin ore wanted in vain in one month; limonite 129 million t in Reedfell. Region, a year: limonite short 1.3 billion t in 1845 with 1,204 t used. Leaving out the 634 rows where the lack is over a hundred times all that is made, used and sold there, lacks on the last day are worth 9.8M pounds a month against 8.9M sold; 6.1M of that is to be carried off, 2.1M to fill stores, and 2.8M is what people there would use. 1843: 16.6M, 12.3M, 2.9M and 3.1M. The largest true lacks on the last day: fish 0.60M a month against 0.08M sold, horses 0.44M, building stone 0.16M.

**Cause.** crates/trade/src/sack.rs:245-255: a merchant wants more by the root of (what it fetches / what he paid), without end. Where a good nobody wants has sunk to a millionth of a pound, that factor is in the thousands. I read this and did not follow one such order to its house. The price near nought also turns a little coin into billions of tonnes (crates/market/src/meet.rs, wish and wished).

**In main.** Partly mended: in main merchants go by what users will take (trade/src/mouths.rs, sack.rs differ). Whether the billions are gone was not tried.

**Next.** Tie what a merchant wants to what users there took and lacked. Until then founders and makers should read lacking_here less to_keep and not lacking (works/src/market_day.rs, vain and missed).

## salt-long-swing: Salt went through a boom of forty years that nobody needed, and thirty years later the country still sits on the heap.
(fault, severity 3, cause suspected; known: OPEN.md (mad_prices): 'Salt stands at 100 to 180 times its cost in Stella's region from the sixties on ... was not looked into')

**Evidence.** Price a tonne: 3.8 (1758), 35 (1764), 1.7 (1791), 83 (1812), 62 (1821), 8 (1830), 2 (1842), 3 (1853). Made: 18 t (1794), 6,888 t (1821), 312 t (1839). Used 540 to 1,900 t all the while. In store 78,800 t in 1833 and 53,300 t in 1853, 37 years of use. In 1830 71,000 t were sold though 1,683 were used. Whitebank alone holds 7,725 t and uses 5 a month, and there it costs 0.04 pounds; the same week it costs 37.5 in Hollowmoor. Between the cheap and the dear tenth of the towns the price differs 57 to 215 times in 1800, 1840 and 1853.

**Cause.** Suspected: merchants bought salt from one another, and works were founded on their orders (merchants-phantom-orders). Merchants alone spent 0.3 to 0.8 million pounds a year on it from 1812 to 1824, two to three times what families did.

**In main.** 0.17.1 stops merchants selling to one another for ever; not tried on salt

**Next.** Live the region from 1800.world in main and see whether the boom still comes. Then ask why cheap salt does not travel to dear towns.

## fruit-and-greens-rot: Four tenths of the fruit and half of the vegetables rot, year after year, while people go hungry, and the farms plant more of both.
(fault, severity 4, cause suspected; known: OPEN.md: 'What rots at home' gives 48 to 59 in 100 for fruit, beets and vegetables on planet 7; and 'Whether so much fruit can be eaten or sold was not looked into')

**Evidence.** 1840-1853 in the mean of a year: fruit made 782,000 t, used 465,000, lost 316,000 (40 in 100); vegetables made 211,000, lost 113,000 (54); sugar cane lost 67; fish 28; bread 44. Fruit lost 42 to 50 in 100 in every stretch since 1751. At some 500 kcal a kilo (from memory) the fruit lost is the food of about 200,000 people a year; the hungry were 78,000 in the mean of 1853. Orchards, bananas and oranges hold 169,000 of 1.26 million hectares of crops on the last day. Between the cheap and the dear tenth of towns fruit differs 381 times in price in 1853. Script market_waste.py.

**Cause.** Not found. Suspected: farmers plant by a price that crumbs at the end of the season have set, as with the last-market price above.

**In main.** 0.17.1 sells food by the whole pound, which should end the crumb prices; what is planted was not tried

**Next.** Hold the price by which a farm plants an orchard against what the whole harvest brought in coin, and ask why the hungry do not eat it.

## farm-cost-too-low: The cost to make shown for everything that comes off the land is far too low, so the profit margin of corn, meat and milk says nothing.
(number, severity 3, cause read_in_code; known: The file says itself that it is only for goods nobody sells yet; that the page and the margin show it for all was not found in OPEN.md)

**Evidence.** Price beside cost in 1853: wheat 26, milk 23, meat 28, cattle 19, wool 20, oats 59. In Hollowferry, Heronhurst and Aldwincrag a tonne of wheat 'costs' 0.004 pounds and 0.06 hours. Held against wages the price itself is sensible: 970 to 1,320 hours of the mean wage a tonne from 1800 to 1840, where England had perhaps 1,500 to 3,000 (from memory). So the cost is at fault and not the price.

**Cause.** crates/cost/src/acres.rs:36-75 reckons one hectare on the ground of the town's middle at the full yield of the crop, with hours, rent and waiting, and I found no seed, fallow or road in it. By-products are taken off at their price, and where straw is dear nothing is left of the cost; that last step I infer from the figures.

**In main.** The same: crates/cost does not differ in main

**Next.** Show for farm goods what the farms of the town really spent on a tonne, which `fields` knows, or no margin at all.

## corn-too-nervous: The price of corn in a town jumps by a fifth from month to month.
(open_question, severity 2, cause unknown; known: crates/market/src/lib.rs, what to measure first, point 2)

**Evidence.** 1846-1854, price of the last market of each month in each town: middle change for wheat 19 in 100, one time in ten 94 in 100 or more; milk 39; clothes 9; vegetables 255. English corn prices moved by some 5 in 100 a month (from memory). Part of it is that one market day stands for a month. Whole region year to year: wheat 14 in 100, clothes 8. Script market_season.py.

**Cause.** Unknown. Towns are small and a market may have few buyers.

**In main.** Not tried

**Next.** Do the same with the going price before anything is changed.

## relative-prices-hold: In hours of work most goods cost about what they cost in England around 1800, and this held for seventy years with nobody setting it.
(works_well, severity 4, cause read_in_code; known: OPEN.md: 'Goods weigh too little against wages', with bar iron at 0.19)

**Evidence.** Hours of the mean wage, 1800 to 1840: wheat 970 to 1,320 a tonne, bread 1,330 to 1,710, sugar 11,000 to 14,500, wool 7,000 to 11,100, leather 12,100 to 18,900. My figures for England, from memory: bread about 2,100, sugar 10,600, wool 15,000, leather 20,000. Too cheap: meat (about a third), wrought iron 420 to 600 against some 2,700, candles about a third. Finished goods stay near cost: in the middle 1.3 to 1.6 times it in every year from 1770. Script market_top.py.

**Cause.** Makers price from their own cost and raw goods find a price of the day (crates/market/src/habit.rs, meet.rs).

**In main.** The same rule, with whole pounds of food added

**Next.** Keep it, and use these hours as a yardstick in long runs.

## trade-evens-cloth-and-seasons-hold: Trade evens out the prices of cloth and shoes between towns, and corn has a small, right season.
(works_well, severity 3, cause read_in_code; known: OPEN.md, gaps_close)

**Evidence.** The dear tenth of towns against the cheap tenth in 1840: clothes, linen, cotton and woollen cloth and leather 1.3, shoes 1.4, sugar 1.5, flour 1.8, but wheat 2.5, firewood 11, salt 57. Over 1846-1853 wheat, rye, maize, millet and barley are dearest in November to January, 14 to 17 in 100 above the cheapest month, with stores fullest from June to September. In 22 days from 16 June 1854 goods for 837,000 of 2.04 million pounds sold a week went from town to town. Gaps worth 810,000 pounds a week stayed open; the first reason was that the merchant bid and got none (29 in 100). Scripts market_spread.py, market_season2.py; market_out/gaps.txt.

**Cause.** Merchants bring goods where they fetch more, and whoever stores corn asks what it will be worth until the harvest (crates/trade/src/sack.rs).

**In main.** Kept, with merchants no longer selling to one another

**Next.** Keep it. Bulky goods and salt are where it fails.

## no-coal-is-geology: No coal was sold in 104 years because this region has none that could be dug, although Stella turned coal up more than fourfold.
(works_well, severity 2, cause read_in_code; known: new for this game)

**Evidence.** Coal setting 4.6. In the ground of the region: black coal 0 beds, anthracite 3 beds about 1 m thick at some 1,000 m, brown coal 2 beds, neither showing at the surface; one of them is known by 1853. One tonne of coal was made in 1810. Fuel is firewood (about 1 million t a year), peat (87,000 t in 1853, with 809,000 t in store) and charcoal. Script market_rest.py.

**Cause.** Where coal lies comes from the geology of the planet; the setting did not bring a bed to this place.

**In main.** 0.17.1 says that railways buy coal and that lodes count from their own day; it makes no beds

**Next.** Tell the player before the start what lies under the region she picks. It bears on why no steam engine was ever built here.

- SHE SAID: For the first years the economy adjusts itself because it does not begin near an equilibrium. -> right: By 1760 wheat cost five times as many hours of work as in 1750. Wool fell to a twelfth of its first price, and every town sold off its breeding horses from the first evening. For prices the adjusting took about thirty years, until about 1780, and for wool and salt longer.
- SHE SAID: After 50 to 100 years it settled. -> partly: From 1780 to 1853 prices really paid sank slowly and evenly to about 0.44, and finished goods kept the same distance from cost. But salt went through its largest boom from 1806 to 1830, and fruit, horses and camels never settled. The price level on the screen does not show the calm: it says prices doubled.
- SHE SAID: Many works stood far under capacity and were not cleared away. -> right: On the last day 10,962 of 14,428 works ran at a tenth or less. From the market's side they mostly have no customer waiting: in the middle one nobody in town lacks the good, and only 7 in 100 stand idle while a tenth of their town goes without at a good price.
- SHE SAID: Trade happened. -> right: In June and July 1854 about 41 in 100 of the worth of goods sold went from one town to another. Cloth and leather cost nearly the same everywhere in 1840, while salt and firewood did not.
- SHE SAID: Much silver was shipped about as coin came into circulation. -> cannot tell: I looked at goods and not at coin. The rise of prices and wages to about 1780 would fit it.
## Oddities
- Since 1780 the mean wage fell to 0.62 and prices really paid to 0.44, so an hour should buy about 1.4 times as much in 1853, yet real_wage stands at 0.93 in 1780 and 0.94 in 1853. Which of the two is right I did not find out.
- The carrier of Orchidford asks 9,372 pounds a tonne-kilometre by sea, 11 million times his usual price, because he has no ships (gaps run, July 1854).
- Limonite: 37,250 t dug in 1853 against 1,187 used, with 145,000 t lying about, 122 years of use. Of that, Orchidford dug at a rate of 86,528 t a year in December 1853 alone.
- Bees: 20.3 million in stores in December 1853, no price at all, 6,092 used in a year. As the good is counted by the piece this looks like a wrong unit.
- Aluminium was made from about 1820 and stood at 121 t a year in December 1853. In 1854 it 'costs' about 7,000 pounds a tonne in many towns and sells for tens or hundreds. The real metal was first made in the 1820s and sold from the 1850s (from memory).
- Candles cost less than the tallow they could be made of: 2,520 against 3,950 hours of work a tonne in 1820.
- Bread: 4,400 t baked a year in 1840-1853 and 44 in 100 of it stale, for some 2.7 million people. Nearly all bread must be baked at home.
- Broken glass went for 217 pounds a tonne in December 1853, about half the price of glass.
- Salt used is about 0.5 kg a head and year; several kilos were usual in Europe (from memory).
- Old goods dug out of the ground set the 'cost' of new ones in some towns on the last day: machinery in 7, doors, cast iron and printing presses in 4 each, tools and pottery in 1 each.
- Fifteen goods common before 1860 were never made, among them steam engine, rails, coke, power loom, water frame and cotton gin; the water frame has been asked for in vain since 1788.
- Steam engines have been asked for in vain since 1821.