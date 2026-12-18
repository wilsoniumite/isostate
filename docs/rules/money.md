# Money: new money issued on the true total

Each month the island's money grows by a fixed share, paid to the hands and the owners as far as each holds money; it stands for coin and credit that grow with trade.

## How it works

Code: `crates/isostate-core/src/money.rs`, used in `econ::step_month` (econ.rs).

1. At the top of `econ::step_month`, before anything moves, `money::month_base` counts the money as it stands (`econ::money_total`). Money only moves between purses within a month, so this is all of it.
2. Under "dividends, common fund, issuance", after the works', the merchants' and the common fund's dividends have left their purses, the month's issue is `money::rate(P) / 12` times that count.
3. The issue goes to each town's hands and owners as far as each holds money (`money::shares`): a purse's part is what it holds above nothing over what all the hands' and owners' purses of the island hold. The hands' part reaches their cash with the month's pay, the owners' with their rents. Where nobody holds any, the hands have it by head. The common fund's dividend goes to each town's hands by its share of the island's people.

### Who the new money reaches

Until 18 December 2026 the new money was the hands' by head: about a twentieth of their pay, which a labourer of 1750 never had. The rule now is the one that moves nothing: every holder's money grows at the one rate, so the issue changes no group's share of the money and nobody's living but through prices. Claude's reasoning, not a source: with no bank and no rate there is nobody the money is lent to. In history new money came as notes and deposits lent to merchants and makers by the country banks and the Bank of England, and as coin minted from the trade's bullion (remembered, not opened); that is the rule to come with the rate ([designs/rate.md](../designs/rate.md)), when a bank lends it and its interest is paid.
4. `st.issued` keeps the sum. Each recorded month `sim::check_money` holds the money to what the island began with (`st.money_start`, counted as the warm-up ends), plus what was issued, plus what the player's edits made or unmade (`st.by_hand.money`), within a millionth.

The issue runs in the warm-up too, so the money of January 1750 is the purses the island starts with, grown at the rate.

`econ::money_total` counts the households', landlords', merchants' and works' cash, the common fund, projects' cash, this month's incomes not yet credited, the state's treasury, the hauliers' tills and the families' cash. A purse added anywhere must be added there.

### Nobody pays with money they lack

Code: `money::pay`, `settle`, `write_off`, and `State::debts`.

1. **One function pays.** `money::pay` takes what a purse holds. What it lacks it borrows, if the payer may: a town's merchants and its works borrow of the town's landlords and households (`lenders`), in proportion to what each may lend, as far as they may lend it and as far as the borrower's stock is worth (`limit`: the merchants' shelves, no more of each good than `SELLABLE_MONTHS` of its sales, and a works' plant, at the town's prices). Each loan is booked against its lender (`Debt`, in `st.debts`, in order of borrower and lender). It bears no interest. Nobody else borrows, and what a purse may not borrow it does not pay (`money::take`).
2. **A lender lends what it will not spend.** A town's households and landlords lend only what they hold past what they would spend next month by their own rule of spending (`spends`: their cash, or a share of last month's income and of their cash, whichever is less), and past a loss of the month not yet taken from their purse (`spare`).
3. **The month's make.** The merchants buy all their town's land and works make, and pay for it no more than they hold, take in from the town's buyers that month (the households, the landlords, the lorries, the works' and the land's purchases) and may borrow. Past it every works and every farm, pit and forest in the town is paid that share of what its make fetches (`paid_share` in `econ::step_month`, handed to the books by town and land use as `Month::paid`). The goods are the merchants' all the same, as a glut's are.
4. **The land's loss.** The land pays its hands, its carting and its inputs out of what it was paid, and the rent is what is left: it goes unpaid first. A loss below nothing falls on the town's landlords, as far as they hold what they will not spend this month; past that, the land's hands and carters are paid short, all alike, by town (`hands_paid`, handed to the books as `Month::hands_paid`). (Only under the landlords' regime and with no great families, whose cells' rents go elsewhere.)
5. **What the makers expect.** A town's makers expect the price they were paid (`st.pexp` follows the price times `paid_share`), so a farm the merchants could not pay hires fewer hands the next month.
6. **Imports.** Before the month's trade moves, a town's merchants bring in no more, goods and carriage, than they hold after the month's takings and may borrow; past it every load into the town is cut in the same proportion.
7. **The month's end.** Once the merchants' takings and payments reach their purses, before prices move, each town's merchants `settle`: a purse below nothing borrows what it lacks, and a purse in debt pays it back, all of it or all it holds, each lender by what it is owed. Then, before the owners see any dividend, every works settles too. After the month's incomes reach the landlords and households, the merchants and the works that still lack borrow again of what their lenders may then lend.
8. **Works.** The yearly review reads a works' cash less what it owes (`money::net`) where it read its cash: the backers' top-up, the test of insolvency, the cash a growth needs. A works that closes pays its lenders back first out of its cash, and what it still owes is struck out (`write_off`): its lenders lose it, and no money moves. What is left of its cash goes to its owners; what it lacks, if anything, the town's merchants pay through `money::pay`.
9. **Lines and berths.** Every line, berth, bridge and road orders no more materials than its cash will pay for (`ways::within_means`, whose margin is wider than any rounding), so it never has less than nothing left when it opens, and what is left goes back to the subscribers (`ways::repay`). Nobody is called on for more.

## Its numbers

| Name | Value | What it does | Where it comes from |
|---|---|---|---|
| `money.growth` | 0.0175 a year | new money as a share of the money, a twelfth each month (1.764 per cent a year compounded) | picked by hand: the rate the islands really had under the older count, so the island the other rules were tuned on kept its money |
| `MoneyParams::default()` | 0.02 | the older rate; the game's is `MoneyParams::game()` | picked by hand |
| tolerance of the check | 1e-6 of the money | drift allowed in a month | picked by hand |
| lenders | the town's landlords and households | whom merchants and works borrow of | picked by hand, until savings and a rate of interest (W4) choose |
| what a lender keeps | what it would spend next month | the part of a lender's cash it does not lend | the households' and landlords' own rule of spending (`cons_income`, `cons_wealth` and the landlords' two), no number of its own |
| `limit` | the stock's worth at the town's prices | the most a borrower may owe | the brief of 17 December 2026; a lender's own judgement later |
| `SELLABLE_MONTHS` | 8 | the most of a merchants' stock a lender counts, in months of its sales | picked by hand, at the glut brake's `glut_stop_months`; with the whole stock counted, a landing's merchants borrowed against goods nobody bought until they owed ten times the island's money |

## What must stay true

- The issue is reckoned on the money counted while nothing is between purses. The older count was taken when the month's incomes sat in a local vector of `econ::step_month` and were counted nowhere: the money grew slower than the setting, by a share that moved with what the merchants owed, and a month whose incomes were larger than the money issued less than nothing. A new purse that money_total does not count does the same.
- So the money grows every month, and never goes below nothing by the issue (`tests/money.rs`, `the_issue_is_never_below_nothing`).
- The money in every recorded month is what the island began with times (1 + 0.0175 / 12) to the power of the months since the warm-up began, to a thousand-millionth, with families or without (`the_level_of_money_is_what_the_island_began_with_grown_at_the_rate`), and the same rate on every island.
- An island that begins with every purse doubled has twice the money in every month after.
- What the player does moves money between purses and makes none: a family's works and land are paid to other purses (`what_the_player_does_moves_money_between_purses_and_makes_none`). Edits that do make or unmake money book it in `st.by_hand.money`.
- **A debt is no money.** `econ::money_total` does not count `st.debts`: a loan moves cash from the lender's purse to the borrower's, its paying back moves it home, and striking it out moves nothing (`tests/money.rs`). A purse that borrows what it lacks stands at nothing to the last digit, not at a rounding below it, or the probe counts it.
- **The rent goes unpaid first, then the landlords, then the hands.** Paid only the merchants' share of their produce, the landing's farms still paid their hands in full, and their landlords stood below nothing by four times the island's money (planet 3, 1787). Paying a farm at least its costs moved the loss onto the merchants instead, who then paid for produce nobody bought whatever they held. A farm's loss now falls on what its landlords will not spend, and past that its hands are paid short; and a farm that was paid less expects less, and hires fewer.
- **A lender keeps what it will spend.** Until 18 December 2026, evening, a loan took all a town's households and landlords held, the month's wages included, at the month's end; their next month's spending is the smaller of their cash and their rule, so they bought next to nothing. The landing starved: planet 3 had 145,000 people in 1900 where it had 1.36 million, its merchants stood below nothing by 181 per cent of the money and its landlords by 145.
- **The landing lived on what the merchants did not have.** Until 18 December 2026 a landing's merchants paid for the whole of every month's make and for every load brought in, whatever they held, and owed up to two thirds of the island's money by 1900; that money was in the households' purses, and it was spent. Refusing the imports alone starved the landing's towns (planet 7 fell to 17,000 people by 1800); lending against the whole of a glut drained the households' purses into goods nobody bought. Refuse a payment at its source, or not at all.
- `sim::check_money` names the first purse that is not a finite number, and stops a run whose money went below nothing rather than read rounding as a leak.

## What is wrong with it

New money appears from nowhere at a rate picked by hand, and is handed to whoever holds money. Nothing issues it, and no rate of interest prices what is lent.

Purses still go below nothing, but by little (`examples/purses.rs`, planets 3, 7 and 11 on both starts to 1900, 18 December 2026): the landlords in no month; the merchants in 10 to 104 months of 1812, at worst 1.5 per cent of the island's money (planet 11's landing, 1755); the works in nearly every month, at worst 1.6 per cent. Main had the merchants at 4 to 69 per cent and the works at 1.4 to 12. A works pays its hands and inputs before it is paid, and a works with next to no plant may borrow next to nothing, so a month's loss leaves it below nothing until the review closes it. Where the merchants' few months come from is not traced. Each wants the payer refused at the moment it pays, and a price that says what a glut is worth: the rationing price of [designs/market.md](../designs/market.md). Hands paid short are paid less than the wage they were hired at, which the labour market does not yet know.

Hunger moved (`isostate-core report`, planets 3, 7 and 11 to 1900, before and after, 18 December 2026). The settled starts, which had no hungry month on main, have a few: planet 3 first in May 1776 in Shawby, whose merchants owed what their shelves were worth and could borrow no more, so no grain was brought in against 6,000 asked and 2,200 held; planet 7 in May 1784 in Bramham and planet 11 in February 1835 in Etherworth, whose merchants had money and room to borrow, where the grain did not come (Etherworth sent 945 away that month while short: the price that does not ration, [prices.md](prices.md)). The landings grew about as on main (1.28, 1.11 and 1.64 million people in 1900 against 1.36, 1.11 and 1.10), but planet 7's had 211 hungry months in 1900 against 38, and every landing makes fewer goods in its first year (94 to 104 against 120 to 133; not traced, and the merchants paying for less of the colony's make is only a guess).

**W3 and W4: savings and one rate of interest** ([designs/works.md](../designs/works.md)) and saving in **Incomes from work and property** ([designs/incomes.md](../designs/incomes.md)) give money a lender and a price.
