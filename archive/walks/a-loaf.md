# A loaf, from the field to the table

For Stella. This is what the code does as drafted, found by reading it. Nothing has been run. The numbers are worked out by hand from the figures in the files.

## An ordinary year

1. **The farmer decides.** Once a year, on a day of the tract's own, he weighs every crop at the prices of the towns he can reach, less road, work, seed and tired soil ([fields/choose](../../crates/fields/src/choose.rs)). Most of the field goes to what leaves most. Some rests.
2. **Ploughing and sowing.** From about four weeks before the crop's day the ground is opened, a piece each day. How much gets done depends on the hands and teams the town's farms have ([fields/grow](../../crates/fields/src/grow.rs)). What is not sown in its weeks is not sown that year.
3. **Growing.** Every day adds that day's rain and warmth beside a usual year's, and whether the weeding was done. The weather is partly the region's, partly the district's ([fields/sky](../../crates/fields/src/sky.rs)).
4. **Reaping.** On its day the crop is ripe, and its yield follows from soil, weather and care. It is cut over some eighteen days. Short hands leave it standing, and it sheds.
5. **Ricks, then the barn.** Sheaves lie in ricks and are threshed through the winter, a small part each day. Only threshed grain is carted to the barn and entered in the books ([fields/town](../../crates/fields/src/town.rs)).
6. **Pacing and asking.** Each week the farms offer as much as lets the barn last until the next harvest, in four lots from cheap to dear ([fields/sell](../../crates/fields/src/sell.rs)).
   **Here it goes wrong:** the sum counts the barn and forgets the ricks. By the day of reaping the old grain has all been sold. The next day the farms spread the few threshed sacks over a whole year. In the four weeks after, they offer about a fiftieth, a tenth, a fifth and a quarter of what a week needs, and the first of it is kept for the beasts. Mills, merchants and larders hold some weeks of grain and flour, which bridges a part of the gap. Grain is still likely to be dearest in autumn, when it should be cheapest.
7. **The market.** Wheat meets its buyers on one weekday in each town. The cheapest sources go first, all pay one price, and if there is too little the price climbs until enough do without ([market/meet](../../crates/market/src/meet.rs), [world/market_day](../../crates/world/src/market_day.rs)). Coin and sacks change hands at once.
8. **Merchants.** They buy after the harvest to sell until the next. Once a month each looks round at nearby towns ([trade/looking](../../crates/trade/src/looking.rs)).
9. **Carriage.** In the evening a merchant sends on what is missing elsewhere and pays the carter first. The load leaves the next day and cannot be sold before it arrives ([trade/sending](../../crates/trade/src/sending.rs), [trade/carrier](../../crates/trade/src/carrier.rs)).
10. **The mill.** The small mills of a town are counted as one. It buys about three weeks of wheat ahead and grinds on the market day of flour ([works/week](../../crates/works/src/week.rs)).
    **Here it goes wrong:** a founder may plan a mill on the river. When it joins the town's small mills, the river is forgotten, and it runs at the cost of horses or sails ([works/begin](../../crates/works/src/begin.rs)).
11. **The bakery.** It bakes on the morning of bread's market day, from flour, salt and fuel, and sells the same day.
    **Here it goes wrong:** it bakes so that about a tenth is left over, but raises its price until a third is left over. With one baker to a town, bread creeps up, by about three in a hundred a week at first, until home baking undercuts it ([works/market_day](../../crates/works/src/market_day.rs)).
12. **The kitchen table.** A household with hours to spare may buy wheat and grind it, or bake, and sell it at the same market, even to itself ([people/making](../../crates/people/src/making.rs)). This holds the price down.
13. **Wages.** Farm hands are hired on their trade's market day, for a year or for the harvest, at what the last hour is worth ([fields/week](../../crates/fields/src/week.rs)). They are paid every week, before rents, lenders and owners ([books/due](../../crates/books/src/due.rs)).
14. **The budget.** About once a month a household works out what it can spend and what one more pound is worth to it. The least food comes first ([people/purse](../../crates/people/src/purse.rs)).
15. **The bid.** On market day it writes how much it would take at four prices, up to about twice last week's. It weighs bread against flour, barley, oats and potatoes ([people/buying](../../crates/people/src/buying.rs)).
16. **The meal.** Bread counts as eaten when it is bought. Flour and grain come out of the larder week by week. Whoever eats too little for some weeks grows weak, and then the deaths rise ([people/using](../../crates/people/src/using.rs)).

## After a bad harvest

**Does the price climb in weeks?** Yes. Less in the barn means smaller lots every week from the start, and a price can double in one market. That part works.

**Here it goes wrong:** the news passes badly up the chain. A baker counts flour at last week's price. He guesses what his bread will fetch from last week, last year and the mean of three years. If flour and bread both double, his loaf seems to lose money, and he bakes little or nothing with people at the door. The miller holds back his bid for wheat in the same way, so a doubled price of flour may reach the farmer as only about a quarter more ([works/sums](../../crates/works/src/sums.rs)).

**Do carts come?** Yes, but late. A shelf in a new town takes three or four weeks to begin working, after up to four weeks before anybody looks.
**Here it goes wrong:** the merchant only half believes a high price as well. If carriage costs three tenths of the grain, the price here must about double before he bids enough to buy there ([trade/sack](../../crates/trade/src/sack.rs)).

**Who goes short first?** Among people, the poor. A household that cannot pay for the least of everything buys what its coin allows, and the others outbid it. Kin help, and in a hungry year the parish may.
**Here it goes wrong:** horses, pigs and hens come before all of them. The farms keep up to four months of grain back for the beasts and feed them their full share at any price. The herds are thought about once a year ([fields/week](../../crates/fields/src/week.rs), [fields/town](../../crates/fields/src/town.rs)).

**Does the store last?** Until the day of reaping, yes: each week's lot is a part of what is left, so the barn cannot run out in spring. It fails just after, for the reason in step 6. Following a bad year, when mills and larders are empty too, that is when people would starve, with the new corn standing in ricks beside them.

## Before any of this can run

**Here it breaks:** three parts still use an older form of two messages about building projects ("halt" and "given up"), and the program will not compile until they agree: [works](../../crates/works/src/lib.rs), [building](../../crates/building/src/hearing.rs) and [banks](../../crates/banks/src/papers.rs).

## In short

Every hand-over from field to table is there, and grain, coin and promises pass through it. The faults are in what people believe and count. The ricks matter most, because they would bring a dear autumn every year.
