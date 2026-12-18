# Carting

Carrying goods takes people: each town's carting bill is paid as carters' wages, and those hands are not there for its farms and works. A second rule, carriage in hands, would price the bill itself in hands; it is in the code and off.

## How it works

1. **The bill.** Wherever carting is paid in `econ::step_month`, the money goes to the paying town's households, as it always has, and the same sum goes on that town's bill (`carting::add_bill`, `add_bill_town`): a works' inputs and output, a district's produce on its way to market (`cart_ex`), and the charge on the trade a town sends out. That charge is the carriage plus a handling of 3 per cent of the goods' value at the sending town's price (`handling`).
2. **The carters.** At the start of the next month's labour market (`carting::take_carters`, carting.rs) each active town wants `labor × bill / wage` carters, at most `max_share` of its hands (`who_works::supply`). Its carters move `adjust` of the way there from last month's, the cap holding after the step; the first month of a run takes the whole number at once. They leave the supply before the mines' sinkers and the canals' navvies are taken. The bill is then emptied.
3. **The lorry.** Once a lorry is found (`tasks::cart_hiring`), an hour of carting takes `cart_hands` hands and costs `cart_hands × wage + cart_cost`, and the bill buys hours at that cost. How is [tasks.md](tasks.md#the-lorry)'s.
4. **Counted at work.** Carters are added to each town's employment (`carting::count_carters`) but belong to no sector. When cells and their people go to another town at a year's end, the same share of the town's carters goes with them (`peopling::move_with_cells`).
5. **The rate.** What a load costs a unit of path is `carriage::freight_at`: with carriage in hands off, `longrun::freight`, the fixed coin `freight` that rides on the cost of living from `longrun.freight_from` ([longrun.md](longrun.md)). The path's cost is the cost graph's; what each way on water costs in it is [modes.md](modes.md)'s, through `carting::carry`.

Nothing else changes and no money moves that did not before. A better road, a canal or a railway lowers the bill, and the hands come back a quarter at a time.

### Carriage in hands (off)

`carriage.in_hands` (carriage.rs) makes a load over a unit of path take `carriage.hands` hands for a month, the same on both starts, paid a wage. `carriage.wage` says whose:

- `town` (the default): `freight_at(t)` is the hands at town `t`'s wage of the month, where the reckoning is for one town (a works' gate price, the trade a town sends, the land's bids and delivered prices, a pit's review, a works' site, the founding test of a district, the prices a district takes along, a new town's expected prices). A town's carters are then exactly the hands its loads took, until the lorry.
- `island`: every reckoning reads the island's mean wage weighted by people, of the last closed year (`carriage::island_wage`, from `longrun`'s sums).

Reckonings over the whole island (the promoters of roads, canals, railways, bridges and trunk roads, the year's fares) read `longrun::freight`, which under the switch returns the hands at the island's wage on its first line (`carriage::island`), so `freight_from` and landfall's `FREIGHT_FROM` go unread. The station's charge is then laid from the first year (`haulage::on`), since it only sits on a train's edges. Off, every function in carriage.rs returns what `longrun::freight` returns, to the bit. `carriage::island_wage` is also read, whatever the switch, by `courses` and `rail_course` to put money into hand-months.

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `carting.labor` | 1 | share of the bill that is carters' wages; 0 measures the bill and changes nothing | picked by hand |
| `carting.max_share` | 0.5 | most of a town's hands on the road | picked by hand |
| `carting.adjust` | 0.25 | how far carters move toward the bill's number in a month; between the farms' `labor_adjust_ex` 0.15 and the works' `labor_adjust_firm` 0.35 | tried at four values on two islands |
| `handling` | 0.03 | share of the goods' value charged on trade between towns | picked by hand |
| `freight` | 0.015 | coins a unit of weight over a unit of path, fixed until `freight_from` | picked by hand |
| `carriage.in_hands` | off | the rule above | |
| `carriage.hands` | 0.015 / 4.49 = 0.00334 | hands a month a unit of weight over a unit of path (`carriage::HANDS`) | the old coin over the settled island's mean wage in 1750; no source |
| `carriage.wage` | `town` | whose wage the hands are paid | |

## What must stay true

- **Money.** The carting money goes to households exactly as before; carters are a count of hands, not a new purse. `tests/carting.rs` holds money conserved and two runs the same to the bit, carters and the yearly totals (`cart_years`) included.
- **The supply.** Each town's carters equal the stepped target to 1e-9 and stay under its hands; carters are between 0.02 and 0.25 of all hands in 1759; and a run with `labor` 1 makes under 0.99 of the goods of one with `labor` 0 (`tests/carting.rs`).
- **The lag is a month.** The bill is known only once the month's goods have moved, so `take_carters` reads last month's bill at last month's wage. Keep the order in `step_month`: take carters, then fill the bill again.
- **Carters are a town's, not a road's.** They come from the town that is paid, wherever the cart is. Trade between two towns takes them from the sender.
- **Carriage in hands** (`tests/carriage.rs`): `HANDS × 4.49` is 0.015; in hands `longrun::freight` is the hands at the island's wage and `freight_at(t)` the hands at `t`'s, on both starts; off, `freight_at` is `longrun::freight`; the station needs no year in hands and waits for its year off.

### The wage that flipped

With carters hired all at once (`adjust` 1), a town with a heavy bill swings month about: many carters leave few hands, the wage is bid up to double, the same bill buys half the carters, the wage halves, and again. Farms and works hire by degrees, so their demand hardly bends in a month. It shows most in new towns that export: the cart onward to the towns that buy is on their own bill, a third to a half of their wage bill. The yearly facts cannot show it; look at the wage month by month. `adjust` 0.25 ends it; 0.5 still flips in some towns.

Also learnt: carting lowers the island from its first month, so a fact taken as a ratio to a run's own first year hides what it does. Compare levels.

## What is wrong with it

- **Every penny of the bill is a man's time.** Horses, fodder, wagons and tolls are not in the model, so `labor` 1 makes carters of them all. `labor` is the dial.
- **The rate is coins.** `freight` stands still until 1900 on the settled start while the money wage rises, so the same cartload takes fewer hands each decade with nothing on the road changed. Carriage in hands is the cure, and its `hands` is the old coin in disguise: it needs a number read from history before it can be on.
- **Handling is 3 per cent of all trade**, on the bill, and no road or railway lowers it.
- **`adjust` is a damper.** The cleaner cure is to hire carters in the month's own labour market, as one more demand that falls as the wage rises, inside the wage's root-finder.
- **An exporting town carts a great deal**: a quarry or colliery town can have three hands in ten on the road, because its whole onward cart is on its own bill.

The road has no piece of its own for these. The freight's year (`longrun.freight_from` 1900) goes with "No dates left in the rules" ([ROADMAP.md](../ROADMAP.md), part 3), which is where carriage in hands would be turned on.
