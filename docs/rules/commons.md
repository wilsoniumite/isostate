# Commons: the common fund that carries its debt

Under the commons, the rent of land no family owns goes into one fund that pays it out to every household by head, and a fund in debt waits for its rents rather than levy anyone.

## How it works

Code: `crates/isostate-core/src/commons.rs` (one function), used in `econ::step_month`. The game plays under the landlords (`rent_regime` = `Landlords`), where the fund never holds a penny. The commons is the other choice: `isostate-core run --regime commons`, or `rent_regime = "commons"` in a parameters file.

1. `econ::pay_rent` takes the month's land rents of farms, works and town ground, after the great families have taken those of their own land. Under the landlords they go to each town's landlords. Under the commons they all go into `st.fund_cash`. Land a family buys from nobody is paid into the fund too (`families.rs`).
2. Under "dividends, common fund, issuance", `commons::fund_to_share` gives what the fund has to share: what it holds, and never less than nothing. Nine tenths of that leave the fund.
3. That dividend, with the month's new money ([money.md](money.md)), is added to each town's household income by its share of the island's people.

## Its numbers

| Name | Value | What it does | Where it comes from |
|---|---|---|---|
| share paid out | 0.9 a month | of what the fund holds, when it holds anything (econ.rs, `fund_div`) | picked by hand |

## What must stay true

- A fund in debt pays nothing and asks nobody for anything, as a town's landlords do. Paying nine tenths whatever the sign charged every household by head, whether it had the money or not: when a new town hired more hands than it had, the fund went deeper in debt than all the money there was and the levy emptied every purse until the money itself went below nothing.
- The debt is repaid by rents alone. While the fund is in debt it changes by the month's rents and nothing else, and the month it clears, nine tenths of what is over go out (`tests/mines.rs`, `a_fund_in_debt_is_repaid_by_its_rents_alone`). The older case, `under_the_commons_a_fund_in_debt_levies_nobody`, is ignored: the island it was written on no longer has its bad year, and another is to be found.
- The fund is part of the money (`econ::money_total`), and the books balance under the commons (`tests/accounts.rs`, `the_books_balance_under_the_commons`).
- `tests/lists.rs` needs a **commons** line in docs/rules/README.md that links this page, and `commons.rs`'s head must name `docs/rules/commons.md`.

## What is wrong with it

A fund that shares rent equally by head is a scenario, not a cause found on the land: nobody chose it, nobody runs it, and nine tenths a month is a guess. The rule also treats a symptom. A debt deep enough to matter came from a town hiring hands it did not have, which `hands.rs` now stops at its cause.

**Incomes from work and property** ([designs/incomes.md](../designs/incomes.md)) gives rent to the people who own the land, and the families' shares leave the core there; whether common land remains is for that piece to decide. Politics, after 1.0, is where a choice like this belongs.
