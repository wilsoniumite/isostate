# Prices: merchants who mark prices with the stock they hold

Merchants ask more while their shelves are thin, stop buying what piles up, and take their stock along when a district changes town.

## How it works

Code: `crates/isostate-core/src/prices.rs`, called from `econ::step_month` and `peopling.rs`.

1. **The month's price.** In "prices respond", after trade, `econ::step_month` reads each town and good's gap (`tree::price_gap`: stock against `price_target_months` of smoothed sales and shipments, 1 for bare shelves, 0 on target, toward -1) and the month's imbalance of asked against arriving. `prices::mark` moves a slow anchor by `price_speed × gap + price_flow × imbalance`, within `MAX_STEP` in logs, between the floor and the ceiling of [longrun.md](longrun.md). The price then goes toward `anchor × exp(markup × gap)`, again within `MAX_STEP`. Then `pexp`, the price farms and pits hire on, moves `expect_rate` of the way to the price.
2. **Merchants stop buying into a glut** (`merchants_take`, `take_at`, `take_from`). Before the wage is sought, each works gets the share of its capacity the merchants will take: all while the town's stock is under `glut_months` of smoothed sales and shipments (`st.outflow`), falling in a line to `GLUT_FLOOR` at `glut_stop_months`. Its utilisation is multiplied by it inside its demand for hands. A stock with no sales is the worst glut; no stock, or a crumb, is none.
3. **Goods that spoil.** A good losing more than `SPOILS` of its stock a month carries no markup (`markup_for`) and is not stocked (`unkept`, read by `tree::month_loss` and `tree::price_gap`): its price moves on the month's asking against its making, and what is unsold is lost at the month's end. Under the game's content that is services (0.5) and town gas (0.15).
4. **A new town's prices.** `found_town` (from `peopling::open_town`) copies the mother town's anchors, and sets `pexp` to hers less the carriage from the new site to her, never under the floor. `prices_go_with_trade` then averages each price with what the arriving district was used to, and `anchor_follows` moves the anchor in the same proportion, so the price stands as far off its anchor as it did.
5. **No price without a maker** (`priced`, `offered`, `can_source`, `open_new`). As each month begins, `econ::step_month` works out which goods have a price in which towns (`st.priced`): one that a method the town knows (more than `KNOWN`, as entry asks) makes, one the land gives (a mine's ore only where the region holds its ground, goods.md, piece 4), or one somebody there holds; and a good carried between towns has one everywhere if it has one in any. A good with none is infinitely dear to the households' choice and to the works' fuels (`offered`), so nobody asks for it; a need that no good with a price serves is bought of nothing, and its share of the budget is not spent. Entry proposes no works whose plant, inputs or fuels have no price in the town (`can_source`). Its price does not move by the rule, the island's price series is not a number, the live view and the books' months show none (`live::live_month`, `accounts`), the books' year counts only the months it had one (nought for a year it had none), and the record's town price is nought, none, where it has none as the year ends (`record`). Inside the core it is held at its ceiling (`hold_unpriced`), as the goods that opened dear were: the parts of the core that still choose by `st.price` and do not read `st.priced` (the machines for tasks, the land's machines, the lorries) then pass it by. Nobody pays that price, since nobody holds the good. The month a good first has a price in a town it opens at what its cheapest known maker there would ask (`open_new`): a run's inputs, heat and hands at the town's prices and wage, over what the run makes of it, less the rest of what the run makes, within the floor and ceiling; the months of the year it stood at the ceiling count in the year's mean price (`pbar`) at that opening price. Every good opens the game at its base price.
6. **A crumb is no shortage.** A quantity of a good under `UNIT_CRUMB`, a hundredth of a unit, is read as nothing by the price rule. Where no more than a crumb was asked of a good in a month, sold or sent, and made or brought, its price and anchor stand. (A glut still moves: what arrives and is not bought lowers the price.) The month's imbalance is nothing where both the asking and the arriving are crumbs, and the gaps of `tree::price_gap` are nothing where both the stock and the stock aimed at (or the asking and the making) are.
7. **The shelves go with the district.** Each year `peopling::move_with_cells` sends the share of a town's people whose cells now trade elsewhere to the new town, and the same share of the merchants' stock of every good, of their cash above nothing, and of their measure of sales (`st.outflow`), to a new town or one that stood. At most 0.95 of a town's people leave.

## Its numbers

All picked by hand.

| Name | Value | What it does |
|---|---|---|
| `prices.markup` | 0.5 | the price off its anchor; from 1 it over-corrects |
| `prices.glut_months` | 4 | merchants take all below this many months of sales |
| `prices.glut_stop_months` | 8 | and nothing from here |
| `GLUT_FLOOR` | 0 | the share taken in the worst glut |
| `prices.crumb` (`CRUMB`) | 0.01 | a stock under this share of a month of the works' make is no glut |
| `MAX_STEP` | 0.12 | most a price or anchor moves in a month, in logs |
| `SPOILS` | 0.1 | above this monthly loss a good is not stocked |
| `price_speed` | 0.03 | the anchor's answer to the stock gap |
| `price_flow` | 0.08 | its answer to the month's imbalance |
| `UNIT_CRUMB` | 0.01 of a unit | a quantity the price rule reads as nothing, at the glut brake's crumb |
| `price_target_months` | 2 | months of stock aimed at, unless a good's `stock_months` differs |
| `expect_rate` | 0.3 | how fast `pexp` follows the price |
| smoothing of sales | 0.8 / 0.2 | `st.outflow`, a month's weight 0.2 |

## What must stay true

- The take is fixed before the wage search, so the demand for hands still falls as the wage rises. The Newton slope is `take × s(1 − s)`. `tests/prices.rs` holds the shortcut to the plain bisection bit for bit with a brake that bites.
- `brake_floor` is the larger of `price_target_months` and `1 / trade_cap` (3.3): a town that only ships holds that much. A brake full on by then puts every trade, or every exporter, on short time for ever. `prices::check` refuses a `glut_stop_months` at or under it. A `Params` built in code is not checked, so tests may try harsher brakes.
- **A crumb is no glut.** A stock that decays by a share a month never reaches nothing, and its smoothed sales decay as fast, so it counts as many months of sales, and the works are turned away, for ever. Never test against exactly nothing on a quantity that falls by a factor.
- **Goods that spoil.** Marked up, a good that halves monthly saws from bare to glut, the trade ships months of it at once, and it rots at the merchants' cost, deep into debt. Building work, at exactly 0.1, keeps.
- **A new town's prices.** A town left expecting stale prices asked for many times its hands, and its wage doubled monthly. The mother's prices whole are worse: hers for coal are far from the pits.
- The brake is on works only: farms sell all, pits are braked in mines.rs, a works of several outputs is braked in its revenue (`take` 1).
- The shelves move nothing into or out of being: every good's stock, every measure of sales and every purse to the penny (`tests/shelves.rs`). A debt stays with the merchants who owe it; anchors and orders stay too. Without the measure of sales moving, merchants order for the old trade and the newcomers go hungry in spring.
- Anchors start at the prices when first read (`ensure_anchor`); the warm-up runs with them.
- **No price, no asking.** A good with no price is never asked for by the households or burnt by the works (`examples/makers.rs` counts the town-goods with neither maker nor stock that were asked for: none). Until 18 December 2026 such a good opened at its ceiling, forty times its base. Town gas stood at forty times its price in 1750, nobody able to make it, and 120,000 units of it asked for a month.
- **A crumb is no shortage.** Under the logit of the households' choice every good with a price is asked for, and one that stands dear is asked for in millionths of a unit. The rule reads a shortage as a share, `(asked - arriving) / (asked + arriving)`, so a millionth asked against nothing brought was a full shortage, and the price climbed a step a month to its ceiling on it (fault F198). The floor of 1e-9 under the divisor did not cause that: it damped asks under a thousand-millionth, and only those. A crumb is now a hundredth of a unit, as the glut brake's crumb is a hundredth of a works' month; a stock of a good that comes in large units (a hundredth of an engine) would be read as nothing too.
- A buyer's price of a good with none is infinity, never a number put in `st.price`: the purses multiply quantities by `st.price`, and nought times infinity is not a number.
- **Held at the ceiling, not at its base.** Opened at their base prices with no other change, the goods nobody could make looked cheap to every part of the core that picks by price without asking whether a thing can be had: the machines for the land's tasks, the lorries, a works' plant. On planet 7 the settled start's first year gave 47 per cent of its budget to food where it had given 12, and the landing fell to 700 people by 1800. Each of those parts should learn `st.priced` in its turn, and then the hold can go.

## What is wrong with it

The form is made up. A price drifts toward a stock target instead of rationing what is there: a town can be short of bread while its price is too low to say so. When the brake turns works away, nothing arrives, the flow term reads a shortage and the anchor climbs to the ceiling over full shelves: a lock. Its mirror: a bare shelf's sales decay, and the first small delivery reads as a glut. A town that gives away its farms keeps a share of its grain by people, not by good. A need nothing here can serve keeps its share of the budget unspent rather than share it among the others. A good opens at its maker's cost, which counts no plant and no rent. A good with no price is still a number, its ceiling, to the parts of the core that have not learnt `st.priced`.

**Prices that ration** ([designs/market.md](../designs/market.md)) replaces all of it: sell, keep or send, whichever is worth most.
