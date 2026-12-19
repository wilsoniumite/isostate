# Works

A works is one site making one good. It is founded where the return is best, grows where it stands and closes when it loses money. A works holds a list of steps, the ways it makes things (`works::Steps`); every list has one entry today, and its method and output are read through `State::method` and `State::output` (W1 of [the design](../designs/works.md)).

Code in `works.rs`, `firms.rs`, `entry.rs` and `by_month.rs`; tests in `tests/works.rs` and `tests/by_month.rs`.

## How it works

**Entry** (`firms::entry_month`), in each town's own month. For each method it knows (`know` over 0.02) it draws up to `candidates` sites (`firms::candidate_cells`), sizes the works (`works::entry_K`), keeps sites with room and reckons each one's return (`firms::evaluate_sites`) on the price's path (below). The best site is proposed if it beats the hurdle (below), with the rate three times over once the town has 2 + people/40,000 works of the method. Proposals are taken best first, one per town and method, paid by the town's savers (`town_pool`).

**Entry's weighing** (`entry::proposals`) proposes exactly what the full weighing (`firms::proposals_full`) does, with less work: `could_pay` bounds the best return any site could give and passes the method over below the hurdle, and sites are weighed over its own goods (`rois`).

**The review** (`firms::review_month`). Each works is reviewed in its own month on its own last twelve months, best earners first. Its return is its books' profit over its plant, with what its year's make would have earned more or less on the price's path (`firms::path_gain`); it grows by K × min(0.5, 0.2 × return / hurdle) if that beats the hurdle (the rate and the wear whole, its books being at the use it ran at) and its use is over 0.65, paid from its own cash (it orders when it holds half the bill: a works grows from its own earnings ploughed back, and the town's savers found new works and back a young one in its first three years, `firms::back_firm`); shrinks to 0.85 if use is under 0.25; closes after three loss years (return below nothing, use under 0.15), when insolvent, when under 0.03 of the usual size, or when still unbuilt after six years.

- **A. Building.** A works is building while over `built_share` of its capacity is on order (`works::building`), and then neither grows, shrinks nor counts idle. It asks each month for `pace::share` of its order.
- **B. Land.** `works::land_take` alone sizes a works' ground: capacity × labour a unit / hands a cell. A works grows to `cell_limit` of its cell (`max_K`), then into a sister of its concern with room (`extend_sister`), or a new sister within two cells (`firms::spawn_sister`). New ground is leased at the higher of what it pays now and 1.25 × the cell's rent (`ordered`, `lease_more`).
- **C. Spread.** Entry takes the merchant's spread off the price (`entry_spread`).
- **D. Size and order.** A new works is `entry_share` of the town's trade in its good, within what a cell holds and never under the smallest works (`entry_K`). The works are reviewed the best earners first (`best_first`), so the owners' money goes to the best first. Until 19 December 2026 a trade in a town could add only `year_room` (15%) of its monthly trade a year, which slowed building most where least was made. Taken out alone, on planets 1 to 3 and both starts to 1900, the real wage rose from 1.72 to 2.45 at the mean, goods made from 141 to 164 and rail from 1,662 to 2,461 km, with fewer people (704,000 to 652,000): planet 1's landing, richer by 1850 (a real wage of 2.44 against 0.50), schooled its children 7.6 years against 3.2 and had 2.5 a woman against 4.6.
- **E.** (Gone on 19 December 2026 with the great families: they extended a works they had in the town before founding another, and founded what their purse paid for.)
- **F. Walk.** Labour a unit × (1 + `walk` × path cost to the town) (`works::walk`).
- **G. The first works** take cells free of their own trade (`first_sites`, from `sim::seed_firms`).
- **H. Dividends** wait for the order: the cash a dividend is reckoned on is less what is still to come (`kept_for_order`).
- **I. Ground by method.** A method with `ground` in the content and no `ground_history` (`by_method`) holds its hands at work × that many m², less what machines do (`ground_need`). Once a year (`settle_ground`) a works gives ground back only below `keep` of what it holds. Other methods hold 2,000 m² a hand of plant. A `by_method` works has no `cell_limit`.
- **J. In the blocks.** A method whose history's ground is at most `block_m2` and whose good is a need sold where it is made (`in_blocks`) lets floor in a town cell's house blocks where it is also `by_method` (`floor_in_books`).
- **What a plan reads** (`plans::path`, `plans::hurdle`; [reckoning.md](../designs/reckoning.md), piece 2). A new works, a sister and a works' growth read what they buy and sell on the price's path: the market price `p` (the ring's mean) faded to the town's reckoned price `r` at the speed `s` a gap closes in the region ([rules/reckoning.md](reckoning.md), "Spells and their speed"), earned on plant that wears at `depreciation` and discounted at the rate (`hurdle`). Over the plant's life that is worth what `r + (p - r) k` would be for ever, `k = (rate + wear) / (rate + wear + s)` (`gap_share`). Its plant is paid for at today's market price. Where the town has no reckoned price of a good, or no spell has been seen, the plan reads the market's. The hurdle is the reckoning's own terms: the reckoning prices a way with its plant at full use paying the rate and its wear, so a site, reckoned at 0.85 of its use (`SITE_USE`), must return 0.85 × (rate + wear), 13.6%, and a works' growth on its own books the rate and wear whole, 16%. Where a site's way is the town's cheapest and it reads the reckoned prices, it ties: only a gap calls a builder.
- **K. Each works in its own month** (`by_month.rs`), at the mean of a twelve-month ring of prices and wages; a town's month is its place × 7 modulo 12. Ground, the counts of works near and the warm-up stay yearly.
- **L. Shops are counted** (W2 of [the design](../designs/works.md)). A step whose hands at its least size (`least_hands`: `K0` times its hands a unit at that size and a skill of one) are under `counted_hands` is counted (`counted`). `K0` is what matter's export writes: the least works of the row's plant bill where a source names one (`plant_bills.rs`, `least`), else the usual size (`isostate-matter` `export::plant`). The town's shops of a counted step on one cell are one record, which keeps their number (`State::f_shops`), their capacity, cash and skill. A new shop that entry or a sister puts on a cell where the town's shops of its step stand joins them (`join`): its plant is ordered as the record's growth, its money paid in by the same holders. A new shop has no years of loss, and its building does not hold back the shops at work (`f_joined`, `own_order`). A record's running costs are a shop's, at its capacity, with what its new shops build, over its shops (`shop_K`); a shop grows to the largest a works grows where it stands; it is tiny when a shop is; and the counts of works near and the cap on a town's works of a method count its shops. While it counts years of loss its shops close as a flow, as each would after three such years with their years spread: a third after the first, half the rest after the second, the last after the third (`close_shops`; their cash goes to the holders, their ground back at the year's settling).

- **M. Asking when short** (`econ::step_month`). A works hires on its smoothed fill and runs what those hands can work up, as much again as they fall short of the fill it expects, that fill read at no less than 0.05 (`q_des`); it asks for its inputs and heat on the same. An input that came short last month (its fill in the town, `st.fill`) it asks for grossed up by that input's own fill: what its hands would work up at a full fill over the share of the input that came (no more than it has built). So a works whose ore never comes keeps asking for about `labor_adjust_firm` of the ore its hands would use, and the shortage reaches the price and the mines. Until 19 December 2026 the floor of 0.05 held the asks down with the hands, and they fell with the root of what arrived: the bloomeries' asks for iron ore fell to a tenth of a load a month, the ore read as a glut on the shelves of towns with no bloomery, and no pit was sunk (the devlog, the plant loop). Two ways that were tried are not built: asking for the whole plan in place of the hands' work (new works and works short of hands took a share of thin markets they could not use; the landing on the tests' land made 51 of its goods by 1800 where it made 78), and taking the floor off the fill for every input (a works short of one input took shares of the others it could not use: 67 goods, the builders' trades among those lost).
- **N. The opening's trades** (`sim::seed_firms`, `opening_chain`). The works of 1750 are sized to what a head buys at 2.1 a month, and the trades that feed them by the content's own recipes: each good's need goes up its cheapest known maker at the opening prices to that maker's inputs that a known method makes. A smithy of matter's world works wrought iron, so the opening has bloomeries. Until 19 December 2026 the chain was stage 0's, written in (cast iron 0.55 of the tools, charcoal 2.3 of the iron): the opening had charcoal furnaces whose cast iron nobody bought, and no maker of the wrought iron its smiths worked.

**Fixed ingredients.** A method with `fixed_inputs = true` takes its listed inputs at any size and skill. **Water.** A required power site is shared by capacity built and ordered (`water_fits`).

## Its numbers

| name | value | what it does | from |
|---|---|---|---|
| `hurdle`, `candidates` | 0.12, 32 | the rate, which the hurdle and the reckoning read; sites drawn | picked by hand |
| `SITE_USE` | 0.85 | the use a site's plan reckons its works at | picked by hand |
| `built_share` | 0.05 | still building above it | picked by hand |
| `hands_per_cell`, `cell_limit` | 2,000, 0.8 | 2,000 m² a hand; largest share of a cell | picked by hand |
| `entry_share` | 0.10 | a new works' size, of its town's trade | picked by hand |
| `walk`, `keep` | 0.02, 0.8 | the walk; ground kept | picked by hand |
| `block_m2`, `block_weight` | 65, 4 | works in the blocks | ground table in `data/content.toml` |
| `BUILD_YEARS`, founding | 6, 1.15 | unbuilt closed; over the plant bill | picked by hand |
| bricks a head at the opening | 0.03 | `seed_firms`: the opening's brickworks over what households buy | picked by hand |
| `counted_hands` | 20 | under it a step's shops on a cell are one record | the computer's number: counted and one by one must agree (`tests/works_counted.rs`) |

## What must stay true

- Every payment is between purses `econ::money_total` counts.
- No cell holds more ground than it has (`cell_fits`).
- The weighing and the full one agree to the bit (`ISOSTATE_ENTRY_CHECK=1` runs both). Every method's draw is made even when the bound passes it over, or the random stream moves. A method with labour in the tasks' classes is never bounded.
- In 1750 a works' return and wear are scaled from its months held to a year (`year_profit`, `kept_after_wear`), or none could grow.
- Ground is taken when ordered, so the next asker sees the cell fuller.
- A concern that cannot pay for growth touches nobody's money (`extend_sister`).
- New ground costs at least what the works pays: on a cell the works fill, nothing else prices it.
- The same trade played counted and one by one (`counted_hands` 0) comes out the same within the spread a change that means nothing makes (`tests/works_counted.rs`). If it does not, counting is wrong: `counted_hands` is not to be tuned.
- With `whole_plant` (off) the first plant asks a fixed part of its bill a month (`first_instalment`); a share of what is left never finishes. Traces under 1e-9 build nothing (`plant_ready`).

## What is wrong with it

The hurdle, its tripling, the savers' shares, the year's room and the cell limit are picked by hand. A trade too small for its market grows only at the room's pace; old methods hold 2,000 m² a hand. W1 to W4 in [../designs/works.md](../designs/works.md) replace them: counted shops, plant at its real size, one rate of interest.
