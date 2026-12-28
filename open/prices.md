# Prices, trust and what is known of them

How a price comes about, runs away or is told; goods on trust; who knows what a thing fetches elsewhere.

* **Silver floods planet 5: a tonne costs 500 to 4,000 pounds and the mint gives 8,800; prices rise tenfold in 25 years** | `state/treasury.rs`, `mint`; `banks/till.rs` | broken | `iso-run run --number 5`, to 1775 or from 1950 | no_echo, nothing_stuck, late_works; look-money, silver-fifty-times-too-cheap
* **A works that lacks one small thing bids all that the run leaves over, and that is told as the price** | `works/market_day.rs`, `holds_up` | broken | `iso-run coin`: rock salt at 454 times its cost, china clay at 600 | mad_prices
* **Salt stands at 100 to 180 times its cost in Stella's region from the sixties on, and sixty tonnes a month are sold** | `trade/sack.rs`, works | broken | `iso-run coin` | mad_prices; look-markets, salt-long-swing
* **Farmers pass the nearest market by: the mean way to market goes from 17 to 28 km in five years** | `fields/choose.rs` | broken | `iso-run towns` | few_markets; look-towns, markets_flicker
* **Prices of corn lie no closer since there are carts, and do not draw together in a century** | `trade/looking.rs`; `trade/gaps.rs`, `Grows`, `WontLast` | broken | `iso-run gaps`, four lucks | carts_and_horses; look-merchants, markets_do_not_grow_together
* **Rice costs hundreds to thousands of pounds a tonne and makes dung dear; nobody has followed why** | `fields/choose.rs`, `feeds_worth` | broken | `iso-run gaps`, planet 5, 1750 to 1754; not seen since no_echo | carts_and_horses
* **Stella's planet goes under from 1758: timber at forty times its price, tens of thousands hungry** | cause not looked for | broken | `iso-run coin`, to 1780, old program and new | nothing_stuck
* **The price level jumps by a tenth from month to month, since it takes the prices of single market days** | `record/linked.rs` | broken | `iso-run run`, planet 5 | figures; look-money, price-level-drifts
* **What is fetched from another town is reckoned at today's price there, so whoever builds or adds up a bill knows too much** | `cost/town.rs`, `elsewhere_in` | hard ground | asked for each good and town it would take a tenth of a day | who_hears
* **No merchant sees that a town will run out before its harvest; he sends once the price has risen** | `trade/seasons.rs`, `sack.rs` | not there yet | `iso-run dearth --number 3 --luck 3`, Mirestaithe, December 1751 | bread_moves
* **No merchant, mill or town stores corn against a bad year; buying it up brings nothing** | `trade/stores.rs`, `works/stores.rs` | not there yet | read; farmers ask what it is worth to keep | corn_over
* **Builders, councils, carriers and the government buy nothing on trust, though a timber merchant of 1750 lived by builders who did** | `building/buying.rs`, `trade/carrier.rs`, `state/hall.rs` | not there yet | read in the code, 28 Dec | on_credit
* **Nobody is told, and nobody remembers, what merchants lost on the road** | `judging/lost.rs`, `On` | not there yet | read in the code, 28 Dec | fear_and_hope
* **What is bought seldom draws nobody to large towns: 8 of 18 markets sent people to a smaller one** | `people/journeys.rs`, `plan` | not there yet | whole region, January 1755 | few_markets; look-towns, no_city
* **Families and farms lay nothing in before the ice; only works and merchants look ahead** | `board/pages.rs`, `dear_ahead`, read by `works/market_day.rs` alone | not there yet | read in the code | water_rest
* **Camels go for 15 to 25 times their cost, whose sum leaves out most of the mother's keep** | `cost/acres.rs` | small | `iso-run coin` | mad_prices; look-markets, farm-cost-too-low
* **The alarm for mad prices lives two years, and the program it was made against passes it** | `app/alone/smoke.rs`, `no_mad_prices` | small | `iso-run check`; long lives show it in `iso-run coin` | mad_prices; read-tests
* **A maker looks at the mean price of his town and not at each rival's door, so of two unlike sellers the dear one learns slowly** | `works/market_day.rs` (`next_among`) | small | read in the code, 28 Dec | money; look-works: glut-without-a-fall-in-price
* **After a loss the same sellers let the same shop have goods again, a fifth of what an old customer gets** | `cost/trust.rs`, `trusted_by` (`FIRST_TRUST`) | small | one firm failed fourteen times in five years | on_credit
* **That somebody is behind with a debt today is seen in every town at once** | `cost/trust.rs`, `buyer` | small | read in the code, 28 Dec | who_hears
* **What bills came to beyond the plan is known everywhere at once** | `board/pages.rs`, `came_to`; `building/company.rs` | small | read in the code, 28 Dec | fear_and_hope
* **Small works are owed 7 to 18 in 100 of what they have, where it was 37 to 47 around 1700** | `cost/trust.rs` | small | 24 Dec; comparison/reading/trust.md | on_credit
* **A bill runs 60 to 180 days in 1990 as in 1750** | `cost/given.rs`, `TRUST_DAYS` | small | read in the code, 28 Dec | on_credit
* **A seller takes half of what a plant cost for something to hold on to; the bank reckons what it would bring, often a few pounds** | `works/trust.rs` (`PLANT_SEEN`), `banks/worth.rs` | small | from the report | on_credit
* **The hours on the way to another town's stalls are in the sum and are taken off nobody's day** | `people/journeys.rs`, `week` | small | read in the code | few_markets
* **The price of those who went without still holds bids of merchants who would carry the thing off** | `market/meet.rs`, `in_earnest`; read by `building/traffic.rs`, `offered` | small | read in the code; `use_offer` has users alone | gaps_close
* **Map and graph of a price show the last market day, also where only a crumb was sold** | `record/list/goods.rs`, `price` | small | read in the code | gaps_close; look-markets, last-market-price-counts-as-value
* **The real wage is held against the first year of the same run, so two runs cannot be compared by it** | `people/living.rs`, `First` | small | 1900 and 1990, planet 7 | bread_moves
* **An hour buys perhaps 12 in 100 less on planet 5 since the echo is gone: wages fell with bread, other prices did not** | `people/living.rs` | small | `real_wage`, lucks 2 to 5, t -1.5: may be luck | no_echo
* **No figure from life says how far prices lay apart between towns** | `comparison/reading/markets.md` | wish | wanted before gaps are fitted | carts_and_horses
