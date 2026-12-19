# Long run: bounds and freight that ride on the cost of living

The price bounds, the wage's bracket and the freight are sums of money; here they follow the island's own cost of living and wage, so that a game can run three centuries without a price stuck at a bound fixed in 1750's money.

## How it works

Code: `crates/isostate-core/src/longrun.rs`; its state is `st.longrun`.

1. **Start.** When the warm-up ends, `sim::start_from` calls `longrun::start`. The chain, the anchor and the wage scale are 1. The first link starts from the fixed 1750 basket and its prices (`st.cpi_basket`, `st.cpi_base_prices`); the wage scale from the warm-up's last mean wage (`st.wage_base`). Until then every bound and the freight are the plain constants.
2. **Each month.** After `econ::step_month`, `sim::run_month` calls `note_month`. It adds the towns' prices weighted by people (`observer::national_prices`), what households and landlords got of each good, and the island's mean wage weighted by people.
3. **Each December.** The year's mean prices and quantities make one Fisher link (`engel::fisher`) from last year's, multiplied onto the chain. The anchor is the mean of the chain's last `anchor_years` levels; the wage scale the mean of the last `anchor_years` mean wages over the warm-up's. If the year now beginning is `freight_from`, the anchor is kept as `freight_base`.
4. **Read where the constants were.**
   - `ceiling(g)` = `price_ceiling` × base price × max(anchor, wage scale); in a town, never under what last year's reckoning says the good costs to make or bring there (`ceiling_at`, [reckoning.md](reckoning.md)). Forty times a card at the pit is less than a load of iron ore, clay or bricks costs carried to the next town, so the ceiling stood under their cost where they had to be brought: no carrier brought them and no pit was sunk for the bloomeries and brickworks that asked (19 December 2026, the devlog's plant loop). The price rule, `prices::anchor_follows` and `peopling::prices_go_with_trade` read `ceiling_at`; a good with no price is held at `ceiling` (`prices::hold_unpriced`), and opens under it (`prices::open_new`);
   - `floor(g)` = `price_floor` × base price × anchor, or `joint::FLOOR` × base price for a good made together;
   - `wage_bounds` = `WAGE_LO` × anchor and `WAGE_HI` × max(anchor, wage scale);
   - `freight` = `freight` × anchor / `freight_base` from `freight_from` on, the constant before; under `carriage.in_hands` the hands' price instead.

   They are read by the price rule and the wage's bracket in `econ::step_month`, by `prices::found_town`, `prices::anchor_follows` and `peopling::prices_go_with_trade`, and wherever freight is read (`carriage::freight_at`).

### Why the freight waits for 1900

The chained cost of living falls over the first century, because machines cheapen what households buy. Freight riding on it from 1750 made carriage far cheaper by 1900, so fewer railways and towns paid. So on the settled start the freight is the constant until 1900 (`LongrunParams::game`), and after that it keeps its cost in the island's own money. The landing start rides from 1750 (`landfall::FREIGHT_FROM`).

### The record past 1900

`record::TownBytes::of(end_year)` picks the record's layout. A run that ends by 1900 packs the year a cell joined its town in single years from 1645, residents in eights, and rent in 1750's money. A run past 1900 packs years in steps of two (longer steps past 2155), residents in sixteens, and rent over the year's anchor, kept as `rent_scale`, so the viewer gives rent in that year's money.

### A game past 1900

The content's last year is 1900 (`end_year` in data/content.toml). A game's last year is chosen when it is begun (`save::Game::under_to`), from the content's to `save::LATEST_YEAR`, 2050 (`save::last_year_allowed`), and kept in its save as `to` only when it differs from the content's. `default_params()` does not say it.

## Its numbers

All picked by hand.

| Name | Value | What it does |
|---|---|---|
| `longrun.anchor_years` | 5 | years averaged, so one dear year does not lift every ceiling |
| `longrun.freight_from` | 1900 (settled), 1750 (landing, and `Default`) | first year whose freight rides on the anchor |
| `price_ceiling` | 40 | ceiling, times the base price |
| `price_floor` | 0.05 | floor, times the base price |
| `WAGE_LO`, `WAGE_HI` | 0.02, 500 a month | the wage's bracket in 1750's money |
| `freight` | 0.015 | carting a unit of weight one unit of path |
| `joint::FLOOR` | 1e-6 | floor of a good made together |

## What must stay true

- The chain is the Engel observer's sum made again inside the simulation. The observer's is never read by the economy and must stay so. `tests/longrun.rs` holds the two equal to a part in a million million at every year's end, and the anchor the mean of the last five levels.
- Ceilings ride on the higher of the anchor and the wage scale, because a shop's price is mostly the wage: on the cost of living alone they would stop the shops once the real wage grew far enough. Floors and freight ride on the cost of living alone.
- In the year `freight_from` the freight is the constant to the bit, since `freight_base` is that year's opening anchor (`the_freight_waits_for_its_year`).
- Before the warm-up ends every function returns the constant itself.
- A run that ends by 1900 writes the first record layout to the byte and no `rent_scale`, and a record that does not name its layout reads as the first (`tests/towns.rs`, `a_record_past_1900_packs_its_towns_in_two_year_steps`).

## What is wrong with it

None of these numbers stands for anything: a ceiling and a floor guard the arithmetic, and the freight is a sum of coins that follows a price index. The freight changes at a date, not a cause. The rent byte can still reach the top of its scale late in a long run.

**Prices that ration** ([designs/market.md](../designs/market.md)) deletes the ceiling and the floor, and keeps the wage's bracket only as a way to search. Freight becomes hands at the wage (`carriage.in_hands`), which ends the 1900 rule; **No dates left in the rules** checks that it went.
