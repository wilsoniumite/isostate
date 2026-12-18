# Goods made together

One run of a works or of the land can give several goods (wool and mutton from a flock, coke and gas from coal) and the market must price a co-product nobody wants without blaming the run. `joint.enabled`, off in a new game.

## How it works

crates/isostate-core/src/joint.rs, read from econ.rs, land.rs, firms.rs, longrun.rs and sim.rs; tests in `tests/joint.rs`.

1. **Which content may be played.** A card may list `outputs = { wool = 1.0, mutton = 0.5 }`. Off, `content::one_output_each` refuses such a content. On, `tree::files` reads `joint::check_content` instead, which refuses, in plain words, only a pit or a quarry with several outputs, since the mines' review and take read the named output.
2. **The list.** When the game is made, `joint::start` marks every good that any card with several outputs makes, named or not (`State::joint.together`). If none has, the list is empty and nothing below is read.
3. **A co-product's floor.** `longrun::floor` gives a good on the list a floor of `joint::FLOOR` times its base price, in place of `price_floor` riding on the cost of living. Its ceiling is every good's.
4. **The brake on each output, for a works.** `joint::works_takes` reads the merchants' take of each output on its own (`prices::take_from` on the town's stock and sales of that good, against the works' make of it at full time). The run's revenue is `works_revenue`: the sum of yield × take × (price less carriage). Its use follows that margin and is not multiplied by any one take.
5. **The brake for the land.** `joint::land_takes` sets a take by town and good each month from last month's stock and sales; a stock under `prices.crumb` (0 in the game) times what the town's land offered of the good last month is no glut. The land's hiring, its value (`sector_revenue`), its carriage (`land_tau`) and its bids for ground read revenue at those takes. So does a new works choosing its site (`firms.rs`).
6. **What is refused is thrown away where it was made.** `joint::split_make` splits each make into kept (into the stocks and the books, and only that is paid for and carried) and thrown.
7. **The flow term reads what was offered.** In the month's price step a good on the list counts all that was made of it, kept and thrown, plus what came in. The stock takes only what was kept.
8. **The record.** `note_month` and `close_year` keep, by year, town and good, what was thrown and what was offered (`State::joint.years`).

A card with one output keeps the old rule in every respect, its take included, even where another card makes its good together.

## Its numbers

| Name | Value | What it does | Where it comes from |
|---|---|---|---|
| `joint.enabled` | false | the switch; fixed when the game is made | |
| `joint::FLOOR` | 1e-6 of the base price | a co-product's floor | picked: a thousand times under what the probe of joint products called nought |

The takes use the merchants' numbers ([prices.md](prices.md)).

## What must stay true

- **The floor is not nought.** The price rule steps in logarithms. At nought the next step is not a number: a run went to NaN when the yearly averaging of prices with trade (`peopling::prices_go_with_trade`) set a price to a floor of nought.
- **Brake and value each output.** Valued on its named output alone, a joint run's whole cost falls on one good (wool once sat at ten times its programme's price), and an unwanted co-product is stocked for ever and puts the wrong works on short time.
- **The flow term reads what was offered,** or an unwanted co-product's price never falls toward nought. **The land is braked too,** or the pasture's unwanted output is stocked for ever.
- **The books.** They count as made what was kept, so their goods' balance holds with no new line. What was thrown touches no purse and no stock and lives only in `State::joint.years`.
- **Off, or on with no card of several outputs, the game is the game to the byte.** `on_with_the_games_content_the_run_is_the_games_to_the_byte` checks this on both starts. `a_pit_with_two_outputs_is_refused_under_the_switch_by_name` and `the_flow_term_reads_what_was_offered` (iron beside the coke furnace's slag, partly refused) hold steps 1 and 7.
- **Readers of the named output alone,** for now: the mines; a site's depth of market for the hand's tools (`edits::market_depth`); the year's room of a trade (`works::town_trade`); `run.bin`, which writes each method's named output for the viewer. At every output's price, untaken, as a stand-in: the land machines (`machines.rs`) and the plant of the works of 1750 (`sim.rs`).

## The bar, written before the trial

Before it comes on, each co-product's price over its partner's (coke over gas, mutton over wool), should stay within a tenth of its centred ten-year mean in every year from 36 months after its first make, on both starts to 2050; with nothing lost and processor time within 1.1 times the game's. Read beside a control: the same ratio for two goods no joint rule touches (gas over coal, wool over grain).

Tried on the 30-goods game, the bar as written was not met, yet the co-products missed it far less often than the controls. The misses were the core's: the yearly review moving a town's works a quarter at a time, and the harvest moving food's prices. Read it as a share of years out, beside the core's own pairs.

## What is wrong with it

- **It is off.** The game's content nets its co-products out instead. It comes on with "Several goods from one run" in Honest goods ([designs/goods.md](../designs/goods.md), item 8) or at the latest W7 in [designs/works.md](../designs/works.md) (ROADMAP, "World" and "Economy").
- **A pit gives one good.** Lead with zinc waits for "Ores from the planet" and prospecting.
- **No price abroad.** A co-product nobody on the island wants falls toward nought; where ships can take it, its floor should be the price abroad less freight.
- **Thrown away is thrown away.** Nothing is tipped or kept for a later use: W7's tips.
