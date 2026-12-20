# The far cost

Living far from town costs time: a family on a distant square pays to cart in what its land does not yield and walks to town for the shop and the doctor, so a hand there does less of a hand's work.

## How it works

The code is `far.rs`. No money moves: the hand is paid its town's wage, and the time lost is nobody's income.

1. **Each month** `far::note_month` (called from `econ::month_ledger`, after the kitchens have set the households' food) adds what each town's households spent on each need.
2. **At the year's turn** `far::year` (from `sim::yearly`, after the land is shared out for the year) turns that into each town's budget shares by need (a town that spent nothing takes the island's), keeps last year's mean prices, and reckons `c` on every land square a town works (`far::reckon`).
3. **`c` on a square** is what its household must spend more, as a share of its spending in town, to be as well off:
   `c(s) = sum over needs n of b(t, n) x (e_n(prices at s) - e_n(prices in t)) / u(t, n)`,
   with `b` the town's budget share, `u` a unit of the need in town by the households' logit (`town_units`), and `e_n` the logit's own cost, its log-sum at the town's scale `mu = width x the cheapest price a unit in town` (`rise`). The prices on the square (`square_prices`):
   - a good the square yields costs the town's price: the good of every land sector holding a share of the square, and timber where woods stand on a hundredth of it or more (`yields`);
   - a good had by a journey (`JOURNEYS`: `services`, `building`, `care`) costs the town's price plus `carriage.hands x wage x go(s) x journey weight`. Its weight is its base price in units of a coin of grain (`journey_weight`). `go(s)` is the carting's path re-weighed: walked, and on made roads and turnpikes times `1 - share x (1 - MOTOR)`, the share being how much of the town's hauling its lorries did last month (`motor_share`). Steps by train keep their cost, and steps by water the time they took before history's freight rates (`journey_paths`);
   - any other good costs the town's price plus the town's freight a unit of path times the square's path (`dcatch`) times the good's weight.
4. **Read through the coming year** (from the first turn that has reckoned it): a hand on the square does `1/(1 + c)` of a hand's work. In the month's hiring (`far::hiring`) a unit's hands are `(1 + c)^(1 - 1/alpha)` times as many where no machine holds the work; the land's and the pits' bids are reckoned at the dearer hour of work (`work_cost`); the wild's bid is times `1 + c`; the frontier's free land is weighed by `(1 + c)^(-1/alpha)` at the farm's alpha (`free_weight`).
5. The series `far_hands_share` is the share of land hands beyond `FAR` path units of their market.

## Its numbers

| Name | Value | What it does | From |
|---|---|---|---|
| `MOTOR` | 0.127 | a journey's time by motor over its time on foot | Department for Transport, *National Travel Survey: England 2015* (8 September 2016), key facts by mode: walking 0.92 miles in 18 minutes (3.07 mph), car or van 8.83 miles in 22 minutes (24.1 mph); 3.07 / 24.1 |
| `JOURNEYS` | services, building, care | goods fetched by a journey, not carted | picked by hand |
| wooded | a hundredth of the square | timber yielded at the town's price | the land rule's own floor for a share |
| `FAR` | 20 path units | the series' line | picked by hand; reads nothing |

Everything else is read: the content's weights, prices, props and widths, `carriage.hands`, the freight, paths, roads, land shares, cover, last year's prices and spending.

## What must stay true

- `c` is never below nothing: every price on the square is at or above the town's, and the log-sum rises in every price. Only the change in the log-sum is used; its level carries a constant.
- Before the motor the journey equals the walk on every square; with it, never longer than the walk nor shorter than `MOTOR` of it, and a step between made roads off river and rail is `MOTOR` of the walk to the bit, which shows the steps are read off the cost graph's own edges (`tests/far_cost.rs`). The lorry's cut on tracks is freight's, not the journey's.
- A unit's work is its hands over `1 + c` (`tests/far_cost.rs`, both starts).
- Where machines hold part of a land sector's work the hiring factor is fixed at last month's wage, so that the month's search for the wage keeps one sum for each town and sector. The power in `hiring` is kept by unit (`util::Kept`); taking it fresh each month was sixty million powers in a run to 2050.
- The town's log-sum is the same for every square of the town and is kept through the year's reckoning; working it out again on each square cost a fifth of the rule's time.
- The content's weights for building work (12), services and care are cargo weights for the cart bill. A journey must never read them: at 12 building work was a fifth to a half of `c` near the towns.
- It thins far squares; it does not empty them. The land rule gives every bidder a share by `bid^(1/3)`, so a bid cut to half keeps four fifths of its share. An edge to the settled land needs a cost the first hand must pay before earning anything.

## What is wrong with it

The journey follows the carting's path, which is cheapest for a load, not for a traveller. The motor spreads as the lorry does, and runs only on roads that traffic wore, with no lane to every farm. A copse of a hundredth of a square gives all the household's timber. Coal carted to a wooded square comes from the logit's taste for variety, which is only in part a real cost. Everything is read a year late. **Towns by cause** ([designs/regions.md](../designs/regions.md)) gives a town's reach from the cost of the daily journey; people's own journeys along each town's paths are in [designs/ways.md](../designs/ways.md).
