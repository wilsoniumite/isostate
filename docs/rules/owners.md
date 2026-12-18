# Owners: who is paid for what they put up

A works no family owns is held in shares by those whose money built it, and its dividends and its cash at the end go back to them in those shares.

The code is `crates/isostate-core/src/owners.rs`. It has no switch.

## How it works

Each works no family owns keeps four shares in `st.owners.stake[f]`: its town's households, its landlords, the savers' fund and the public (`owners::HOUSEHOLDS` to `PUBLIC`). The last two stay at nothing; they wait for their money to come.

1. **The pool.** Money for such a works comes from its town's pool: the households offer `invest_frac_hh` of their cash and the landlords `invest_frac_lord` of theirs, and each pays in proportion to what it offered (`firms::draw_pool_parts`, which returns what each paid).
2. **Founded.** A new works (`firms::entry`), a sister works (`firms::spawn_sister`) and a works a family sells to the town's savers (`families::wind_down`) get shares equal to what each holder paid over the whole (`owners::founded`).
3. **Paid into.** When a standing works is backed by the pool (`firms::back_firm`) or grows by a sister next door (`works::extend_sister`), its shares move (`owners::paid_in`). With `B` the works' book before the money comes in (`owners::book`: `families::works_value`, its capacity built and on order at today's prices, plus its cash above nothing) and `x_h` what holder `h` paid:

       share_h = (share_h * B + x_h) / (B + sum of x)

   The part of a sister's cost paid from its parent's cash is held as the parent is held. The parent's own shares do not move.
4. **Being paid.** Each month in `econ::step_month`, after the families take their own works' dividends, `owners::dividends` takes the landlords' part (`owners::lords_part`) out of each works' dividend; what is left goes to the households as before. The landlords' part is credited to `lord_income` beside the month's rents by `owners::credit`, after the month's money count, which it would otherwise enter.
5. **Paid out.** A works that closes (`firms::close_firm`, `owners::pay_out`) and the money a sister works hands back when it cannot be founded (`owners::pay_by`) are paid by shares to the purses of the town it stands in.
6. **Shares never set.** A works whose shares are all nothing (every works of the warm-up, and a works built by hand in `edits::build_works`) takes its town's pool ratio, `invest_frac_hh * hh_cash : invest_frac_lord * lord_cash`, the first time they are read (`owners::shares`). A town whose pool is empty gives all to the households. `owners::peek` reads the same without setting it.
7. **The year.** `owners::start` clears the sums when the played years begin, so the warm-up's dividends are not counted in 1750. `owners::close_year` writes an `OwnersYear`: the works' book held by families, landlords and households, the year's dividends to each, and the landlords' whole income.

A family's works pay the family and their shares are never read. A game begun today has no great families (`save.rs`, `MAX_FAMILIES`), so in a game every works is held by shares; the families' paths stay for the tests. A railway's or canal's subscription earns no share.

## Its numbers

| Name | Value | What it does | Where it comes from |
|---|---|---|---|
| `invest_frac_hh` | 0.08 | share of the households' cash offered to the pool | picked by hand (`params.rs`) |
| `invest_frac_lord` | 0.25 | share of the landlords' cash offered to the pool | picked by hand (`params.rs`) |

Nothing else to tune: what each holder is paid follows from what each put in.

## What must stay true

- **Shares sum to one.** `tests/owners.rs` runs island 7 to 1850 and checks at every year's end that each held works' shares lie between nothing and one and sum to one within 1e-9, that the savers' fund and the public hold nothing, and that `owners.worst` (the largest gap from one over the run) stays under 1e-9.
- **The books agree.** The same test checks that the year's dividends in `OwnersYear` are the books' `div_landlords`, `div_households` and `div_families` ([accounts.md](accounts.md)). The books count the landlords' part as dividends, not as rent.
- **Money balances.** Every flow is a move between purses that `econ::money_total` counts. A works' cash is paid out to the town it stands in, wherever its shares came from.
- **Order of the month.** The families take their dividends first, and `div` then holds nothing for their works; `owners::dividends` relies on that. Moving `credit` before the money count would count the landlords' dividends twice.
- **A works with no shares has built nothing.** The test asserts that a works whose shares were never read has no capacity. A new path that founds a works must call `owners::founded`, or `owners::shares` at once as a works built by hand does.
- **Hand edits read the shares.** `edits::build_works` tells the player how the new works is held, and `edits::close_works` how its cash was split, both through `owners::peek` and `lords_part` (`tests/edits.rs`).

## What is wrong with it

- The landlords hold about three quarters of the first works only because of the cash each purse was given at the start., an accident of the opening.
- A works' book is its capacity at today's prices, not what it earns. A holder paying into a works that earns well gets the same share as one paying into a works that earns badly. Shares have no price.
- The pool offers fixed shares of each purse's cash, whatever the return or the rate of interest.
- There is one kind of household. The savers' fund and the public hold nothing.

[ROADMAP.md](../ROADMAP.md) replaces it with W4, savings and interest ([works.md](../designs/works.md)): one rate clears what is saved against what is borrowed, and the fixed shares invested are deleted. Then "Incomes from work and property" ([incomes.md](../designs/incomes.md)): purses by group, where owners of land and shares are a group with wealth of their own, and `families.rs` and its shares leave the core.
