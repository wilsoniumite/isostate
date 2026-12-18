# What households spent, and the chained index

What a household buys is the one rule for every need ([wants.md](wants.md)). This page is what is read off it: the hands' spending by need, their real income, and a cost of living chained on what was bought.

## How it works

- **Spending by need.** Each month `engel::note_month` keeps what the hands paid for each need (`need_spend`) and their real income: their goods budget a head over the cost of the floors bought the cheapest way (`real_income`).
- **The chained index.** The observer keeps `cpi_chained` (one Fisher link a year on what the hands and the owners bought, from the 1750 basket), `real_wage_chained`, `real_income` and `budget_<need>` (`engel::record_month`). [gauges.md](gauges.md#the-linked-measure) says which measure to read for what.

Engel's curve is no longer a rule here. A smaller share for food as people grow richer comes from food's end and from the floors bought first. The richer set (`shares_rich`), its lean after 1900 (`shares_lean`, `engel.lean_from`), the curve's `y_ref` and `strength`, the landlords' own set (`lord_shares`) and the five kitchens' fifths went on 18 December 2026.

## Its numbers

None of its own.

## What must stay true

- The budget shares by need add up to one in every month (`tests/engel.rs`).
- The chain is one Fisher link a year on what was bought, and a run repeats itself to the bit.
