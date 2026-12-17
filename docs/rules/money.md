# Money: new money issued on the true total

Each month the island's money grows by a fixed share, paid to the households by head; it stands for coin and credit that grow with trade.

## How it works

Code: `crates/isostate-core/src/money.rs`, used in `econ::step_month` (econ.rs).

1. At the top of `econ::step_month`, before anything moves, `money::month_base` counts the money as it stands (`econ::money_total`). Money only moves between purses within a month, so this is all of it.
2. Under "dividends, common fund, issuance", after the works', the merchants' and the common fund's dividends have left their purses, the month's issue is `money::rate(P) / 12` times that count.
3. The issue and the fund's dividend are added to each town's household income by its share of the island's people, and reach the households' cash with the month's pay.
4. `st.issued` keeps the sum. Each recorded month `sim::check_money` holds the money to what the island began with (`st.money_start`, counted as the warm-up ends), plus what was issued, plus what the player's edits made or unmade (`st.by_hand.money`), within a millionth.

The issue runs in the warm-up too, so the money of January 1750 is the purses the island starts with, grown at the rate.

`econ::money_total` counts the households', landlords', merchants' and works' cash, the common fund, projects' cash, this month's incomes not yet credited, the state's treasury, the hauliers' tills and the families' cash. A purse added anywhere must be added there.

## Its numbers

| Name | Value | What it does | Where it comes from |
|---|---|---|---|
| `money.growth` | 0.0175 a year | new money as a share of the money, a twelfth each month (1.764 per cent a year compounded) | picked by hand: the rate the islands really had under the older count, so the island the other rules were tuned on kept its money |
| `MoneyParams::default()` | 0.02 | the older rate; the game's is `MoneyParams::game()` | picked by hand |
| tolerance of the check | 1e-6 of the money | drift allowed in a month | picked by hand |

## What must stay true

- The issue is reckoned on the money counted while nothing is between purses. The older count was taken when the month's incomes sat in a local vector of `econ::step_month` and were counted nowhere: the money grew slower than the setting, by a share that moved with what the merchants owed, and a month whose incomes were larger than the money issued less than nothing. A new purse that money_total does not count does the same.
- So the money grows every month, and never goes below nothing by the issue (`tests/money.rs`, `the_issue_is_never_below_nothing`).
- The money in every recorded month is what the island began with times (1 + 0.0175 / 12) to the power of the months since the warm-up began, to a thousand-millionth, with families or without (`the_level_of_money_is_what_the_island_began_with_grown_at_the_rate`), and the same rate on every island.
- An island that begins with every purse doubled has twice the money in every month after.
- What the player does moves money between purses and makes none: a family's works and land are paid to other purses (`what_the_player_does_moves_money_between_purses_and_makes_none`). Edits that do make or unmake money book it in `st.by_hand.money`.
- `sim::check_money` names the first purse that is not a finite number, and stops a run whose money went below nothing rather than read rounding as a leak.

## What is wrong with it

New money appears from nowhere at a rate picked by hand, and is handed out by head. Nothing issues it, nobody borrows it, and no rate of interest prices it. Merchants' and works' purses may go below nothing, and that debt is an overdraft at a bank that does not exist: every coin of it sits in another purse, and prices move with it.

**No price without a maker; nobody pays with money they lack** ([designs/market.md](../designs/market.md)) stops purses going below nothing except by borrowing. **W3 and W4: savings and one rate of interest** ([designs/works.md](../designs/works.md)) and saving in **Incomes from work and property** ([designs/incomes.md](../designs/incomes.md)) give money a lender and a price.
