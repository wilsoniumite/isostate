# Prices: merchants who mark prices with the stock they hold

Merchants ask more while their shelves are thin, stop buying what piles up, and take their stock along when a district changes town.

## How it works

Code: `crates/isostate-core/src/prices.rs`, called from `econ::step_month` and `peopling.rs`.

1. **The month's price.** In "prices respond", after trade, `econ::step_month` reads each town and good's gap (`tree::price_gap`: stock against `price_target_months` of smoothed sales and shipments, 1 for bare shelves, 0 on target, toward -1) and the month's imbalance of asked against arriving. `prices::mark` moves a slow anchor by `price_speed × gap + price_flow × imbalance`, within `MAX_STEP` in logs, between the floor and the ceiling of [longrun.md](longrun.md). The price then goes toward `anchor × exp(markup × gap)`, again within `MAX_STEP`. Then `pexp`, the price farms and pits hire on, moves `expect_rate` of the way to the price.
2. **Merchants stop buying into a glut** (`merchants_take`, `take_at`, `take_from`). Before the wage is sought, each works gets the share of its capacity the merchants will take: all while the town's stock is under `glut_months` of smoothed sales and shipments (`st.outflow`), falling in a line to `GLUT_FLOOR` at `glut_stop_months`. Its utilisation is multiplied by it inside its demand for hands. A stock with no sales is the worst glut; no stock, or a crumb, is none.
3. **Goods that spoil.** A good losing more than `SPOILS` of its stock a month carries no markup (`markup_for`) and is not stocked (`unkept`, read by `tree::month_loss` and `tree::price_gap`): its price moves on the month's asking against its making, and what is unsold is lost at the month's end. Under the game's content that is services (0.5) and town gas (0.15).
4. **A new town's prices.** `found_town` (from `peopling::open_town`) copies the mother town's anchors, and sets `pexp` to hers less the carriage from the new site to her, never under the floor. `prices_go_with_trade` then averages each price with what the arriving district was used to, and `anchor_follows` moves the anchor in the same proportion, so the price stands as far off its anchor as it did.
5. **The shelves go with the district.** Each year `peopling::move_with_cells` sends the share of a town's people whose cells now trade elsewhere to the new town, and the same share of the merchants' stock of every good, of their cash above nothing, and of their measure of sales (`st.outflow`), to a new town or one that stood. At most 0.95 of a town's people leave.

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

## What is wrong with it

The form is made up. A price drifts toward a stock target instead of rationing what is there: a town can be short of bread while its price is too low to say so. When the brake turns works away, nothing arrives, the flow term reads a shortage and the anchor climbs to the ceiling over full shelves: a lock. Its mirror: a bare shelf's sales decay, and the first small delivery reads as a glut. A town that gives away its farms keeps a share of its grain by people, not by good. Merchants' purses can go below nothing.

**Prices that ration** ([designs/market.md](../designs/market.md)) replaces all of it: sell, keep or send, whichever is worth most. **No price without a maker; nobody pays with money they lack** comes first.
