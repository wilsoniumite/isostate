# A walk: a railway tunnel, from the first thought to the first train

This is how it goes in the code as drafted. It was read, not run.

**0. The facts are loaded.** A metre of tunnel takes powder, and powder is one of the chemicals nobody has written yet, on purpose.
**Here it breaks:** the [loader](../crates/facts/src/load.rs) stops the whole program at a good that is missing. The treaty says to set the entry aside instead. Done to the letter that is no better: the [tunnel](../facts/builds/ways.toml) goes, then every kind of way that [names it](../facts/ways.toml), and those are all roads, canals and railways. The rest of this walk supposes both are mended.

**1. The idea.** A town has to know the steam railway (1812 at the earliest, after the high-pressure engine). A tunnel needs no idea, only somebody who sells powder.

**2. Who looks.** Once a year, on a day of its own, [each town](../crates/building/src/promote.rs) looks at every town within 140 km and at its two busiest pits. It reads [last month's loads](../crates/building/src/traffic.rs) and what a tonne pays now, and guesses how much more would go if it were cheaper. The six best are reckoned closely, the best two are walked.

**3. The line.** The [search](../crates/ways/src/line/search.rs) carries a height with it that climbs no faster than a train can. It pays for [every metre](../crates/ways/src/line/bill.rs) by the cheapest of earth, viaduct or tunnel. Before a steep hill the line falls behind the ground and is inside it. Whether it goes under or round is one sum: building, plus all the hauling there will ever be. This holds, and no rule mentions tunnels.

**4. The bill.** The [bill](../crates/cost/src/line.rs) comes from rails, sleepers, brick, timber and hours at the town's prices, with the ground on top. Three owners of fields in a hundred will not sell, and three streets in ten. The line goes round them. This holds.

**5. Does it pay?** A pound a year, after upkeep, is worth some 10 to 13 pounds to the founders. They ask about ten in a hundred for their own part and pay about eight for the lent part.

**6. The stakes.** Four tenths should come from people along the line.
**Here it goes wrong:** the [company](../crates/building/src/company.rs) takes the coin out of their purses without asking. Nobody sends the call for stakes that the treaty describes, and `people` would not hear it. Only coin beyond a whole year's income counts, and only in the towns on the line, so I doubt that many companies ever find enough.

**7. The loan.** Work begins when half a year of it is covered, and the bank fills the purse as it goes on.
**Here it goes wrong:** the [bank](../crates/banks/src/papers.rs) never hears what the line should earn. It takes it for a town hall, which earns nothing, and lends on the bill alone.
**Here it breaks:** the company puts only eight tenths of its four tenths into the work, and the bank lends at most 65 in a hundred. That is 97 in all, before interest and before anything turns out dearer. A short line never begins. A long one stops just before its end and is given up after six years, while the missing coin lies in the company's own purse.

**8. The ground.** It is [staked in stretches](../crates/building/src/ground.rs), leaving out what runs under the hill, and paid for once all of it is had.
**Here it goes wrong:** if one stretch is refused, those already staked go to the company and not back to the farmers, who were paid nothing. And if a station has to move, the rails still run to its old gate.

**9. Hands and goods.** [Week by week](../crates/building/src/project.rs) it buys what the next weeks need, hires no more hands than the goods in the yard keep busy, and builds as far as both reach: earth, then bridges and tunnels, then track. This holds.

**10. In the picture meanwhile.** Navvies stand at the head of a bed of bare earth.
**Here it goes wrong:** the [bed](../crates/scene/src/things/ways.rs) is drawn over the top of the hill where the tunnel will be, and vanishes on the day it opens.

**11. Opening.** [One step a day](../crates/building/src/ending.rs), for some days: the stations get their places on the net, the way is laid, the toll is set, the ground is entered as the railway's. Stations, coin and debts pass to the company. A line longer than 25 km opens piece by piece from one end, and the next piece is judged again when the first one earns. This holds.

**12. The first train.** [Carriers](../crates/trade/src/legs.rs) in the two end towns look for new routes the next day, all others within about two months. A load goes by cart to the station and on by rail if that is cheaper with the toll. Trains need engines and coal from the market. Without them loads wait, and freight gets dearer.

**13. Tolls.** Merchants pay the toll in the freight, and it reaches the company weekly. The owner moves it by 7 in a hundred a year and goes on in the direction that brings more. This holds for goods.
**Here it goes wrong:** for travellers the [carriers](../crates/trade/src/carrier.rs) owe the toll and never put it on the ticket. A good passenger line empties the purses of the town's own carriers.
**Here it goes wrong:** the owners' shares are paid, but `people` never count them as income.

**14. Both sides of the hill.** Cheaper freight makes merchants send more, so the dear side gets cheaper and the cheap side dearer, week by week. No rule does it but [the merchants' own](../crates/trade/src/sending.rs). This holds.

**15. The tunnel mouth.** It stands at both ends, at the height of the rails, in a walled cutting, and trains run through at that height. [This holds](../crates/scene/src/things/bridges.rs).

**16. Into the middle of a town.** The station goes where ground, houses to buy and carting to the middle come to least together. So a quiet line stops at the edge and a busy one buys houses. This holds, and it is one of the best things here. A second track never comes, though: the company pays out what it would need for it.

**17. To a works gate.** It is planned from what the works makes and takes.
**Here it breaks:** no load ever uses it. Works pay hands to [cart to town](../crates/works/src/sums.rs) and put nothing on any way. The line earns nothing and closes after about six years.

## Can it ever pay?

Yes, I think, at the patience people have. By my own reckoning by hand, with prices of about 1830 that I partly guessed, a kilometre of plain line comes to some 5,000 pounds. It pays with roughly 100,000 tonnes a year: coal to a large town, not the trade of two market towns. A kilometre of tunnel costs perhaps ten times its track, so a short one fits into a busy line, and a long one needs the whole trade of two halves of a region. That is what you asked for. What stands in the way is not the patience but steps 0 and 7.
