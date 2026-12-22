# Accounts

The books of the island: who made, moved, bought and earned what, for every town, good and works, and the island's income account, year by year.

## How it works

Code: `accounts.rs`. Every hook returns at once unless `Books::on`.

1. `init` (from `sim.rs`) opens the books on the towns' stocks. Nothing is reserved for the years to come: each year's tables are put away as it closes.
2. Each month, in `econ::step_month`: `open_month` first, which books any change in stock since last month as `moved` (`sync_stock`); `note_trade` inside the trade block; `note_month` before prices move, reading the month's locals through `accounts::Month` and what every buyer got from the month's ledger (`ledger.rs`); `note_dividends`; `close_month` before the purses are credited, which checks the incomes and keeps the month's end.
3. Outside the month: `note_cleared` (timber from clearing, `land.rs`) and `note_state` (the treasury's pay, pensions and rate on pay, `purse.rs`).
4. `close_year` (`sim::end_year`) works out means, the balances and the island's `IslandYear`, then puts the year away in `Books::hist` in single precision and wipes the year's tables. The two large tables, goods by town and methods by town, are kept sparse (`Sparse`): the books' first year whole, and of every later year only the numbers that differ from it, a bit to each column saying which. The last complete year is laid out whole beside them (`Hist::last_goods`, `last_methods`), which is what the rules that read last year's books read; an earlier year is laid out again when asked for (`Hist::goods_of`), the same to the bit.
5. Reading: `town_books`, `works_books`, `island_year` (re-exported at the crate root), `month_ends` and `month_end`, `year_series` (the eight `acct_*` series). `tables` and `header` write them into `run.bin`; `lite` leaves the works out.

What is kept, a row per year: goods by town (`GOODS_FIELDS`, 21 columns), land by town and sector (`LAND_FIELDS`, 7), methods by town (`METHOD_FIELDS`, 13), the town's own figures (`TOWN_FIELDS`, 29), spending by need, trade `(from, to, good)`, and what each method used of each good. For the last complete year only: every works (`WORKS_FIELDS`, 19) and its inputs by good, each month's price, make, sales and stock, and wages.

For every town and good:

    made + received + moved + oversold
      = the eight buyers + sent + spoiled + (stock - stock_open)

Headlines: `wage_bill` is all pay (works, land, projects, carting, teachers). `income` adds works' profit, merchants' net and the four rents, and equals `spending`. The four shares of income add up to one. `works_value` is `owners::works_value` summed; `land_value` is `years_purchase` times the year's rents.

## Its numbers

| name | value | what it does | where from |
|---|---|---|---|
| `accounts.enabled` | true (`game()`); false in `Default` | keep the books | picked by hand |
| `accounts.works` | true | keep every works' rows | picked by hand |
| `years_purchase` | 25 | land's value in years of its rent | picked by hand |
| `merchant_spread` | 0.06 | the books read it: land rent is value times (1 - spread) less carting, wages and inputs | the merchants' rule |

## What must stay true

- **They only watch.** Nothing in the economy reads `State::acct`; only the interface and other observers do. No random number is drawn. `save::check` leaves the books' series out (`own_series`), so a save made with them off loads with them on and is the same game.
- **Every hook comes before what it reads is changed** (the list above `econ::step_month`).
- **The land's rent is worked out, not read.** `note_month` sums each sector's out, hands, carting and machines by town and prices them. A rule that changes how a unit's rent is made must change `note_month` too, or the income check fails. The mines' sinkers are hands at the working (`mines::crew`), and rents are read as `econ::pay_cell_rents` was handed them (`Month::land_rents`).
- **A NaN is the worst balance.** `worse` counts a value that is not a number as infinite; `f64::max` would pass it as balanced (`tests/checks.rs`).
- **Ask the allocator for nothing month by month.** A block held from month to month once slowed eight islands in one process by half, while the books' own clock showed one second. The year's own tables are made in `init` and wiped each year, the month's scratch is reused. The years put away grow once a year, in steps of an eighth (`room`), so neither month nor year asks for much, and no room stands for years not yet played (docs/designs/memory.md).
- **Copies share the years put away.** `Books::hist` is an `Arc` (an order in mid-year is tried on a copy); only `close_year` writes it, through `make_mut`. Works' rows are for the works there are (`fit_works`).
- **A game reached any way has the same books**, bit for bit: by the month, saved mid-year and loaded, by the year (`tests/accounts.rs`). The three balances there hold to 1e-9.
- **December is read from the books.** The year closes inside December's call, so `live::live_month` takes a closed month from `month_end`, and `live::months_kept` gives a loaded game the months it did not watch. The `acct_*` series are NaN until the year closes; `LiveYear::year_series` brings all twelve.

### When another mechanism moves goods or money

- Goods entering or leaving a stock inside the month need an entry in `accounts::Month` and a column.
- Goods appearing between months are booked as `moved` unless the mechanism says they were made (`note_cleared`).
- Income paid inside the month must be one of the kinds in `TOWN_FIELDS`, or the month's income check fails. Flows paid after the check go through their own hook, as `note_state` does.

## What is wrong with it

### What does not balance

- `oversold` is what the floor at nothing made up when more was sold than was in store. Works burn only the fuel they got ([fuel.md](fuel.md)); the test holds `oversold_share` under a thousandth of all that was bought.
- Land rent is a remainder and can be below nothing, and `land_value` with it.

### Other faults

- Only complete years can be read; of the year in progress only how each month ended.
- The merchants' share is cash, not profit: a year of stock-building reads low. `stock_value` is kept beside it.
- Land has no market price: 25 years' rent by rule, so `land_years` says only the ratio of rent to wages.
- Capital movements (saving into works, land sold, migrants' cash) show only as their result, in `money`.

In [ROADMAP.md](../ROADMAP.md), Economy: "W3 and W4" (savings and one rate of interest) and "Incomes from work and property" ([incomes](../designs/incomes.md)) replace the land price by rule and give capital movements an account.
