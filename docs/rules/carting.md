# Carting

Carrying goods takes people: a load over a unit of path takes hands for a month, paid a wage, and each town's carting bill is paid as carters' wages; those hands are not there for its farms and works. Carting costs no sum of money and waits for no year.

## How it works

1. **The bill.** Wherever carting is paid in `econ::step_month`, the money goes to the paying town's households, as it always has, and the same sum goes on that town's bill (`carting::add_bill`, `add_bill_town`): a works' inputs and output, a district's produce on its way to market (`cart_ex`), and the charge on the trade a town sends out. That charge is the carriage plus a handling of 3 per cent of the goods' value at the sending town's price (`handling`).
2. **The carters.** At the start of the next month's labour market (`carting::take_carters`, carting.rs) each active town wants `labor × bill / wage` carters, at most `max_share` of its hands (`who_works::supply`). Its carters move `adjust` of the way there from last month's, the cap holding after the step; the first month of a run takes the whole number at once. They leave the supply before the mines' sinkers and the canals' navvies are taken. The bill is then emptied.
3. **The lorry.** Once a lorry is found (`tasks::cart_hiring`), an hour of carting takes `cart_hands` hands and costs `cart_hands × wage + cart_cost`, and the bill buys hours at that cost. How is [tasks.md](tasks.md#the-lorry)'s.
4. **Counted at work.** Carters are added to each town's employment (`carting::count_carters`) but belong to no sector. When cells and their people go to another town at a year's end, the same share of the town's carters goes with them (`peopling::move_with_cells`).
5. **The rate.** What a load costs a unit of path is `carriage::freight_at`: `carriage.hands` hands for a month for each unit of its weight, at a wage. The path's cost is the cost graph's; what each way on water costs in it is [modes.md](modes.md)'s, through `carting::carry`.

Nothing else changes and no money moves that did not before. A better road, a canal or a railway lowers the bill, and the hands come back a quarter at a time.

### Carriage in hands

A load over a unit of path (a cell of open lowland with no road, 2 km) takes `carriage.hands` hands for a month for each unit of its weight (18.1 kg, grain's unit), the same on every start, paid a wage. `carriage.wage` says whose:

- `town` (the default): `freight_at(t)` is the hands at town `t`'s wage of the month, where the reckoning is for one town (a works' gate price, the trade a town sends, the land's bids and delivered prices, a pit's review, a works' site, the founding test of a district, the prices a district takes along, a new town's expected prices). A town's carters are then exactly the hands its loads took, until the lorry.
- `island`: every reckoning reads the island's mean wage weighted by people, of the last closed year (`carriage::island_wage`, from `longrun`'s sums).

Reckonings over the whole island (the promoters of roads, canals, railways, bridges and trunk roads, the year's fares) read `longrun::freight`, the hands at the island's wage (`carriage::island`). The railway's station charge is laid from the first year (`haulage::build_graph`), since it only sits on a train's edges. `carriage::island_wage` is also read by `courses` and `rail_course` to put money into hand-months.

**The number is picked by hand.** `carriage.hands` is 0.015 / 4.49 = 0.0033: the old coin over the settled island's mean wage of 1750, so that a load costs in 1750 what it cost before, and has no source. What the sources give is a third of it. A wagon on a poor road with no slope cost 11.2 pence a ton-mile in England about 1680 (Bogart, Satchell, Alvarez-Palau, Shaw-Taylor and others, the multi-modal model of 1680 and 1830, Table 1, from Gerhold 2005 and MacNeil's draught formula of 1833; read 21 December 2026), and a farm labourer's winter day 10.3 pence from 1670 to 1730 (Clark, "Farm wages and living standards in the Industrial Revolution: England, 1670-1850", p. 13; read the same day). So a ton-mile took about a day's wage, horses, wagon and carter together; the game pays all of the bill as carters' wages (`labor` 1), which is where they go. A day's wage over 1.635 tonne-km, at 25 days a month (300 a year, picked by hand), over a unit of weight on a cell (0.0362 tonne-km) is 0.00096 hands a month (`carriage::SOURCED`). Played at that number, seven of the core's tests moved: the parishes built no bridge, the rent's fall with distance from market weakened (a rank correlation of −0.23 where the test wants under −0.3), a short harvest no longer lowered the real wage, merchants' long stocks cut the works' hands less, and the chronicle told no decade. Cheaper carting should do some of that; which of them it should do is a piece of its own, with its own histories, and the cure for the coin did not wait for it.

**Why it is hands.** Until 21 December 2026 a load cost 0.015 coins, fixed until 1900 on the settled and half starts and riding on the cost of living after (`longrun.freight_from`; from 1750 at landfall). A region whose prices fell carted at 1750's coins: with money's growth None from 1800, prices on planet 1's half start fell to a ninth by 1900, carting cost nine times as much in goods, the merchants lost on every month's trade and borrowed of their towns until they owed 37 to 44 per cent of the money, the works' orders for plant stopped filling and their cash stood still, and the region fell from 818,000 people to 254,616 by 1950. With the freight riding on prices from 1800 the same history had 938,496 (the money trace, devlog of 21 December 2026). Under carting in hands at the sources' 0.00096 (a trial; the landed number is 0.0033), the same None history has 750,456 people in 1950 against the control's 738,673 in 1945, though grain's price falls to a twentieth of 1800's by 1950: the merchants owe 8 per cent of the money in 1950, the control's 10 in 1945 (the half start as it opened before 21 December, 135,000 people; on the thin old country, density 9.08, None has 799,819 people in 1930 against the control's 810,884).

The same coin starved the full countries from the other side. On the half start at England's density the freight rode on the cost of living from 1900; on planet 1 the cost of living rose from 1.18 in 1925 to 7.51 in 1965 while the wage scale fell from 5.6 to 3.1, so a cartload cost 0.63 of the carters' pay in 1925 and 6.4 times it in 1965. Grain is heavy for its price, the farm's bid takes its carriage off what a load fetches (`land.rs`, the sectors' bids), and by 1965 the farm had no bid on 63 to 96 per cent of the squares round the five largest towns: pasture took them, farm squares fell from 726 to 180 and the people from 4.7 million to 3.6 by 1975. Replayed from 1925 with carriage in hands, 655 farm squares were left in 1965 and 5.06 million people, with almost no hunger; from 1750, planet 1 had 6.5 million people in 2050 against 80 thousand, planet 3 10.2 million against 2.75 (the grain-short trace, 21 December 2026). Those runs paid 0.0033 hands a unit, the number landed.

**Against history's rulers.** Planets 2 and 7, the half start at England's density (45.4 a km², the game's own), to 1900, `examples/living.rs`; before is main of 21 December with the coin, after is this rule at 0.0033. The bands are data/history_ranges.toml's, mostly from memory.

| | band | planet 2 before | after | planet 7 before | after |
|---|---|---|---|---|---|
| a month's wage in grain, 1750 | 8 to 10 | 10.5 | 14.3 | 11.6 | 15.1 |
| a month's wage in grain, 1900 | 40 to 55 | 71.1 | 56.7 | 61.3 | 55.4 |
| hands on the land, 1750 | 40 to 50% | 47.5 | 44.2 | 49.0 | 44.2 |
| hands on the land, 1900 | 8 to 15% | 32.4 | 34.1 | 33.7 | 29.9 |
| the living a head, 1900 | | 12.5 | 12.0 | 18.3 | 19.1 |
| children a woman, 1900 | 3.3 to 3.7 | 3.81 | 3.74 | 3.12 | 2.97 |
| people, 1900 over 1750 | 5 to 5.6 | 3.99 | 3.89 | 4.21 | 4.29 |

The wage in grain of 1900 comes into its band on both planets, and that of 1750 moves further out of its own, by about two fifths; why it rises in the first year is not traced. The rest moves little.

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `carting.labor` | 1 | share of the bill that is carters' wages; 0 measures the bill and changes nothing | picked by hand |
| `carting.max_share` | 0.5 | most of a town's hands on the road | picked by hand |
| `carting.adjust` | 0.25 | how far carters move toward the bill's number in a month; between the farms' `labor_adjust_ex` 0.15 and the works' `labor_adjust_firm` 0.35 | tried at four values on two islands |
| `handling` | 0.03 | share of the goods' value charged on trade between towns | picked by hand |
| `carriage.hands` | 0.015 / 4.49 = 0.0033 | hands a month a unit of weight over a unit of path (`carriage::HANDS`) | picked by hand: the old coin over 1750's mean wage. The sources give 0.00096 (`carriage::SOURCED`): a day's wage a ton-mile, 11.2 pence by wagon about 1680 (Bogart and others, Table 1, after Gerhold 2005) over 10.3 pence a day (Clark, farm wages 1670 to 1850, p. 13), 25 days a month picked by hand |
| `carriage.wage` | `town` | whose wage the hands are paid | |

## What must stay true

- **Money.** The carting money goes to households exactly as before; carters are a count of hands, not a new purse. `tests/carting.rs` holds money conserved and two runs the same to the bit, carters and the yearly totals (`cart_years`) included.
- **The supply.** Each town's carters equal the stepped target to 1e-9 and stay under its hands; carters are between 0.02 and 0.25 of all hands in 1759; and a run with `labor` 1 makes under 0.99 of the goods of one with `labor` 0 (`tests/carting.rs`).
- **The lag is a month.** The bill is known only once the month's goods have moved, so `take_carters` reads last month's bill at last month's wage. Keep the order in `step_month`: take carters, then fill the bill again.
- **Carters are a town's, not a road's.** They come from the town that is paid, wherever the cart is. Trade between two towns takes them from the sender.
- **Carriage in hands** (`tests/carriage.rs`, `tests/longrun.rs`): `SOURCED` is its sources' day a ton-mile, to the bit, and `HANDS` the old coin over 1750's wage; `longrun::freight` is the hands at the island's wage in every year and `freight_at(t)` the hands at `t`'s, on both starts.
- **No coin.** Nothing in carting is a sum of money or a year: a region whose prices fall carts at the same hands.

### The wage that flipped

With carters hired all at once (`adjust` 1), a town with a heavy bill swings month about: many carters leave few hands, the wage is bid up to double, the same bill buys half the carters, the wage halves, and again. Farms and works hire by degrees, so their demand hardly bends in a month. It shows most in new towns that export: the cart onward to the towns that buy is on their own bill, a third to a half of their wage bill. The yearly facts cannot show it; look at the wage month by month. `adjust` 0.25 ends it; 0.5 still flips in some towns.

Also learnt: carting lowers the island from its first month, so a fact taken as a ratio to a run's own first year hides what it does. Compare levels.

## What is wrong with it

- **Every penny of the bill is a man's time.** Horses, fodder, wagons and tolls are not in the model, so `labor` 1 makes carters of them all. `labor` is the dial.
- **The number is three times the sources'.** Landing the sources' 0.00096 is its own piece: the seven tests above, and histories to 1900 and to 2050 against history's bands.
- **The sources' number is one wagon on one road.** Pack-horses cost a little more (11.9 pence), the London to Leeds road of 1830 less (7.5), and the day of 25 to a month is picked by hand. What a better road, a canal or a train saves is the path's cost, not this.
- **Handling is 3 per cent of all trade**, on the bill, and no road or railway lowers it.
- **`adjust` is a damper.** The cleaner cure is to hire carters in the month's own labour market, as one more demand that falls as the wage rises, inside the wage's root-finder.
- **An exporting town carts a great deal**: a quarry or colliery town can have three hands in ten on the road, because its whole onward cart is on its own bill.

The road has no piece of its own for these.
