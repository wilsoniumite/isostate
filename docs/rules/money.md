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

### Nobody pays with money they lack

Code: `money::pay`, `settle`, `write_off`, and `State::debts`.

1. **One function pays.** `money::pay` takes what a purse holds. What it lacks it borrows, if the payer may: a town's merchants and its works borrow of the town's landlords and households (`lenders`), in proportion to what each holds, as far as they hold it and as far as the borrower's stock is worth (`limit`: the merchants' shelves, no more of each good than `SELLABLE_MONTHS` of its sales, and a works' plant, at the town's prices). Each loan is booked against its lender (`Debt`, in `st.debts`, in order of borrower and lender). It bears no interest. Nobody else borrows, and what a purse may not borrow it does not pay.
2. **The month's make.** The merchants buy all their town's land and works make, and pay for it no more than they hold, take in from the town's buyers that month (the households, the landlords, the lorries, the works' and the land's purchases) and may borrow. Past it every works in the town is paid that share of what its make fetches, its revenue and its carting out (`paid_share` in `econ::step_month`); the land is paid that share of its produce too, but never less than its hands, carting and inputs while the produce fetches that much, so that its rent goes unpaid first (`produce`, handed to the books by town and land use as `Month::paid`). The goods are the merchants' all the same, as a glut's are.
3. **Imports.** Before the month's trade moves, a town's merchants bring in no more, goods and carriage, than they hold after the month's takings and may borrow; past it every load into the town is cut in the same proportion.
4. **The month's end.** Once the merchants' takings and payments reach their purses, before prices move, each town's merchants `settle`: a purse below nothing borrows what it lacks, and a purse in debt pays it back, all of it or all it holds, each lender by what it is owed. Then, before the owners see any dividend, every works settles too. After the month's incomes reach the landlords and households, the merchants and the works that still lack borrow again of lenders who now hold that income.
5. **Works.** The yearly review reads a works' cash less what it owes (`money::net`) where it read its cash: the backers' top-up, the test of insolvency, the cash a growth needs. A works that closes has its debts struck out (`write_off`): its lenders lose them, and no money moves. What it still lacks then, if anything, the town's merchants pay through `money::pay`.
6. **Lines and berths.** Every line, berth, bridge and road orders no more materials than its cash will pay for (`ways::within_means`), so nothing below nothing is left when it opens. What is left goes back to the subscribers (`ways::repay`), and a last call, were there one, would be paid through `money::pay`.

## Its numbers

| Name | Value | What it does | Where it comes from |
|---|---|---|---|
| `money.growth` | 0.0175 a year | new money as a share of the money, a twelfth each month (1.764 per cent a year compounded) | picked by hand: the rate the islands really had under the older count, so the island the other rules were tuned on kept its money |
| `MoneyParams::default()` | 0.02 | the older rate; the game's is `MoneyParams::game()` | picked by hand |
| tolerance of the check | 1e-6 of the money | drift allowed in a month | picked by hand |
| lenders | the town's landlords and households | whom merchants and works borrow of | picked by hand, until savings and a rate of interest (W4) choose |
| `limit` | the stock's worth at the town's prices | the most a borrower may owe | the brief of 17 December 2026; a lender's own judgement later |
| `SELLABLE_MONTHS` | 8 | the most of a merchants' stock a lender counts, in months of its sales | picked by hand, at the glut brake's `glut_stop_months`; with the whole stock counted, a landing's merchants borrowed against goods nobody bought until they owed ten times the island's money |

## What must stay true

- The issue is reckoned on the money counted while nothing is between purses. The older count was taken when the month's incomes sat in a local vector of `econ::step_month` and were counted nowhere: the money grew slower than the setting, by a share that moved with what the merchants owed, and a month whose incomes were larger than the money issued less than nothing. A new purse that money_total does not count does the same.
- So the money grows every month, and never goes below nothing by the issue (`tests/money.rs`, `the_issue_is_never_below_nothing`).
- The money in every recorded month is what the island began with times (1 + 0.0175 / 12) to the power of the months since the warm-up began, to a thousand-millionth, with families or without (`the_level_of_money_is_what_the_island_began_with_grown_at_the_rate`), and the same rate on every island.
- An island that begins with every purse doubled has twice the money in every month after.
- What the player does moves money between purses and makes none: a family's works and land are paid to other purses (`what_the_player_does_moves_money_between_purses_and_makes_none`). Edits that do make or unmake money book it in `st.by_hand.money`.
- **A debt is no money.** `econ::money_total` does not count `st.debts`: a loan moves cash from the lender's purse to the borrower's, its paying back moves it home, and striking it out moves nothing (`tests/money.rs`). A purse that borrows what it lacks stands at nothing to the last digit, not at a rounding below it, or the probe counts it.
- **The rent goes unpaid first.** Paid only the merchants' share of their produce, the landing's farms still paid their hands in full, and their landlords stood below nothing by four times the island's money (planet 3, 1787). A farm is paid at least what it costs while its produce is worth that, and its landlords lose the rent.
- **The landing lived on what the merchants did not have.** Until 18 December 2026 a landing's merchants paid for the whole of every month's make and for every load brought in, whatever they held, and owed up to two thirds of the island's money by 1900; that money was in the households' purses, and it was spent. Refusing the imports alone starved the landing's towns (planet 7 fell to 17,000 people by 1800); lending against the whole of a glut drained the households' purses into goods nobody bought. Refuse a payment at its source, or not at all.
- `sim::check_money` names the first purse that is not a finite number, and stops a run whose money went below nothing rather than read rounding as a leak.

## What is wrong with it

New money appears from nowhere at a rate picked by hand, and is handed out by head. Nothing issues it, and no rate of interest prices what is lent.

Purses still go below nothing (`examples/purses.rs` counts them, planets 3, 7 and 11 on both starts to 1900, 18 December 2026). On the settled start the merchants' worst month fell from 4 to 9 per cent of the island's money to under one, and the works' from 7 to 12 to under 2.2; the landlords rose from a few hundredths to under a tenth. The landing is no better, and on planet 3 worse: its merchants' worst month was 181 per cent of the money where it was 69, its landlords' 145 where it was 3. Three ways remain. A works with next to no plant may borrow next to nothing, and a month's loss leaves it below nothing until the review closes it. A farm is paid at least its costs, so the merchants still pay for produce nobody buys where the costs alone are more than they have, as in a new town that makes far more than it eats. And a farm's own loss, below its costs, falls on its landlords. Each wants the payer refused at the moment it pays, and a price that says what a glut is worth: the rationing price of [designs/market.md](../designs/market.md). Until then the landing is poorer than it was: it had lived on money its merchants did not have.

**W3 and W4: savings and one rate of interest** ([designs/works.md](../designs/works.md)) and saving in **Incomes from work and property** ([designs/incomes.md](../designs/incomes.md)) give money a lender and a price.
