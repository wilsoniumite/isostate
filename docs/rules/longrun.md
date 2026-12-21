# Long run: bounds that ride on the cost of living

The price bounds and the wage's bracket are sums of money; here they follow the island's own cost of living and wage, so that a game can run three centuries without a price stuck at a bound fixed in 1750's money.

## How it works

Code: `crates/isostate-core/src/longrun.rs`; its state is `st.longrun`.

1. **Start.** When the warm-up ends, `sim::start_from` calls `longrun::start`. The chain, the anchor and the wage scale are 1. The first link starts from the fixed 1750 basket and its prices (`st.cpi_basket`, `st.cpi_base_prices`); the wage scale from the warm-up's last mean wage (`st.wage_base`). Until then every bound and the freight are the plain constants.
2. **Each month.** After `econ::step_month`, `sim::run_month` calls `note_month`. It adds the towns' prices weighted by people (`observer::national_prices`), what households and landlords got of each good, and the island's mean wage weighted by people.
3. **Each December.** The year's mean prices and quantities make one Fisher link (`engel::fisher`) from last year's, multiplied onto the chain. The anchor is the mean of the chain's last `anchor_years` levels; the wage scale the mean of the last `anchor_years` mean wages over the warm-up's. If the year now beginning is `freight_from`, the anchor is kept as `freight_base`.
4. **Read where the constants were.**
   - `ceiling(g)` = `price_ceiling` × base price × max(anchor, wage scale); in a town, never under what last year's reckoning says the good costs to make or bring there (`ceiling_at`, [reckoning.md](reckoning.md)). Forty times a card at the pit is less than a load of iron ore, clay or bricks costs carried to the next town, so the ceiling stood under their cost where they had to be brought: no carrier brought them and no pit was sunk for the bloomeries and brickworks that asked (19 December 2026, the devlog's plant loop). The price rule, `prices::anchor_follows` and `peopling::prices_go_with_trade` read `ceiling_at`; a good with no price is held at `ceiling` (`prices::hold_unpriced`), and opens under it (`prices::open_new`);
   - `floor(g)` = `price_floor` × base price × anchor, or `joint::FLOOR` × base price for a good made together;
   - `wage_bounds` = `WAGE_LO` × anchor and `WAGE_HI` × max(anchor, wage scale);

   They are read by the price rule and the wage's bracket in `econ::step_month`, by `prices::found_town`, `prices::anchor_follows` and `peopling::prices_go_with_trade`. `longrun::freight`, kept under its name for the reckonings that read it, is the hands a load takes at the island's wage ([carting.md](carting.md)) and rides on nothing here.

### The freight was one of them

Until 21 December 2026 the freight was 0.015 coins, the constant until 1900 on the settled start and riding on the anchor after (`longrun.freight_from`; from 1750 at landfall). It waited for 1900 because riding on the cost of living from 1750 made carriage far cheaper by 1900, and fewer railways and towns paid. Fixed in coins, it held a real cost still while the money's worth moved, and a region whose money stopped growing carted at 1750's coins until it starved (carting.md, "Why it is hands"). Carting is hands at the wage now, which follows neither the anchor nor a year.

### The record past 1900

`record::TownBytes::of(end_year)` picks the record's layout. A run that ends by 1900 packs the year a cell joined its town in single years from 1645, residents in eights, and rent in 1750's money. A run past 1900 packs years in steps of two (longer steps past 2155), residents in sixteens, and rent over the year's anchor, kept as `rent_scale`, so the viewer gives rent in that year's money.

### A game past 1900

The content's last year is 1900 (`end_year` in data/content.toml). A game's last year is chosen when it is begun (`save::Game::under_to`), from the content's to `save::LATEST_YEAR`, 2050 (`save::last_year_allowed`), and kept in its save as `to` only when it differs from the content's. `default_params()` does not say it.

## Its numbers

All picked by hand.

| Name | Value | What it does |
|---|---|---|
| `longrun.anchor_years` | 5 | years averaged, so one dear year does not lift every ceiling |
| `price_ceiling` | 40 | ceiling, times the base price |
| `price_floor` | 0.05 | floor, times the base price |
| `WAGE_LO`, `WAGE_HI` | 0.02, 500 a month | the wage's bracket in 1750's money |
| `joint::FLOOR` | 1e-6 | floor of a good made together |

## What must stay true

- The chain is the Engel observer's sum made again inside the simulation. The observer's is never read by the economy and must stay so. `tests/longrun.rs` holds the two equal to a part in a million million at every year's end, and the anchor the mean of the last five levels.
- Ceilings ride on the higher of the anchor and the wage scale, because a shop's price is mostly the wage: on the cost of living alone they would stop the shops once the real wage grew far enough. Floors ride on the cost of living alone.
- The freight rides on nothing here: in every year it is the hands at the island's wage (`the_freight_is_hands_at_the_wage_in_every_year`).
- Before the warm-up ends every function returns the constant itself.
- A run that ends by 1900 writes the first record layout to the byte and no `rent_scale`, and a record that does not name its layout reads as the first (`tests/towns.rs`, `a_record_past_1900_packs_its_towns_in_two_year_steps`).

## What is wrong with it

None of these numbers stands for anything: a ceiling and a floor guard the arithmetic. The rent byte can still reach the top of its scale late in a long run.

**Prices that ration** ([designs/market.md](../designs/market.md)) deletes the ceiling and the floor, and keeps the wage's bracket only as a way to search. Freight became hands at the wage on 21 December 2026, which ended the 1900 rule.
