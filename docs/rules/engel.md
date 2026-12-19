# What households spent, and the chained index

What a household buys is the one rule for every need ([wants.md](wants.md)). This page is what is read off it: the hands' spending by need, their real income, and a cost of living chained on what was bought.

## How it works

- **Spending by need.** Each month `engel::note_month` keeps what the hands paid for each need (`need_spend`) and their real income: their goods budget a head over the cost of the floors bought the cheapest way (`real_income`).
- **The chained index.** The observer keeps `cpi_chained` (one Fisher link a year on what the hands and the owners bought, from the 1750 basket), `real_wage_chained`, `real_income` and `budget_<need>` (`engel::record_month`). [gauges.md](gauges.md#the-linked-measure) says which measure to read for what.

Engel's curve is no longer a rule here. A smaller share for food as people grow richer comes from food's end and from the floors bought first. The richer set (`shares_rich`), its lean after 1900 (`shares_lean`, `engel.lean_from`), the curve's `y_ref` and `strength`, the landlords' own set (`lord_shares`) and the five kitchens' fifths went on 18 December 2026.

## Two readings of the living

The living is read two ways, and they answer different questions. Neither moves anything.

- **The living a head** (`real_income`, the report's `living/head`): a head's goods budget over the floors a head (wants.md), bought the cheapest way. It is what the rules read: births, schooling (`births::school_line`, whose line is in baskets of about 400 dollars of 1990 a head, an income a head) and clean water.
- **Allen's ratio** (`basket.rs`, the report's `Allen ratio`): a hand's pay for a year over a family's three bare-bones baskets and 5% on them for rent, Allen's welfare ratio (Allen 2001, pp. 426-7; Allen, Bassino, Ma, Moll-Murata and van Zanden 2011, Table 4; read 19 December 2026). Each item of the basket is the game's good that stands nearest it, priced at each town's prices: oats and beans as grain and butter as milk by their calories, meat as meat, linen as cloth by weight, candles, lamp oil and soap as tallow (or laundry soap once there is some), fuel as warmth bought the cheapest way. `examples/living.rs` prints both baskets item by item, the respectable one too (Allen 2001, Table 3).

The two part because a whole people is not a labourer's family. The game counts every hand of a people, 0.40 men's years a head in 1750 (hands.md), and every head eats a ration; Allen counts one man's pay for a man, a woman and two small children, who eat three of a man's baskets. Two conversions are estimated: a metre of linen at 0.25 kg (0.15 to 0.4) and air-dry wood at 15 MJ a kg (14 to 16).

## Its numbers

None that move the game. Allen's baskets are written item by item in `basket.rs` with their sources; the two conversions above are estimated.

## What must stay true

- The budget shares by need add up to one in every month (`tests/engel.rs`).
- The chain is one Fisher link a year on what was bought, and a run repeats itself to the bit.
