# Mines

A quarry, clay pit, iron mine or colliery is a pit head on one square with the lease of the deposit round it: what is scarce is the deposit, not the acres on top.

A sector whose card says `digs = true` works a deposit (`mines::is_extractive`).

**Every ore is dug by a mine on its deposit** (goods.md, piece 4, since 18 December 2026). Matter's export never folds an ore into the works that buys it: each ore it meets is a good of its own, made by a sector of its own (`mine_<type>`, `digs` and `mine` on its card) whose field is the ore's ground in `data/deposits.toml` ("copper", "lead and zinc", "phosphate", ...). The ground's field is laid from the region's planet by matter's crust (`World::ores`), so a region with no copper in reach has no copper mine, and its copper works have no ore to buy: copper is made where ore can be had, and nowhere without it. The game has no trade beyond the region, so what the region lacks it goes without. The iron mine and the colliery are the tree's own, on the grounds "iron" (a card's `ore`) and "coal". A ground holds the deposit types one mine works alike (all the copper types for one copper ore): the card's recipe is that of the type matter found cheapest, standing in for the rest. A metal may also be made by other ways, each from an ore of another ground (`[[way]]` in `crates/isostate-matter/data/choices.toml`, since 21 December 2026; [goods-choices.md](../designs/goods-choices.md), "The other ways"): lead, zinc and gold from the massive sulphide, tin and platinum from placers, so a region without one ground may hold another. The code is `crates/isostate-core/src/mines.rs`, run yearly from `land::update_land_use` and monthly from `econ::step_month`.

## How it works

**A. The deposit is the fixed factor.** A working holds the lease of every square within `reach` of its pit head that no working had before (`Year::lease`), and nobody sinks inside another's lease. A square d away counts for `1 / (1 + haul * d)`. Each square is worked as `A * f * L^(1 - alpha)`; with hands spread so the last raises the same everywhere, this sums to one unit with `F = (sum of (f * haul)^(1/alpha))^alpha` (`mine_rich`, read by `unit_field`).

**B. The royalty** is the sale less the merchant's spread, carting, machines and wages. `royalty_cells` splits it over the lease's squares by share, the last taking the remainder, and `econ::pay_cell_rents` pays it as rent: to the town's landlords or, under the commons, the fund. It can be negative. A fund in debt pays no dividend until rents clear it (`commons::fund_to_share`).

**C. Sinking.** A newly opened working has `sink` extra hands for twelve months who raise nothing: taken from the town's supply (`take_crews`, at most a tenth of it), paid the town's wage on the working's bill (`pay_crews`), counted as its hands (`add_crews`). It raises from its first month.

**D. Opening and abandoning** (`review`, yearly on mean prices). A site's promise is the royalty, in town wages a month, from the free deposit in reach, smoothed by `memory`; the lesser of belief and this year's must reach `open_at`. Best first; none within two reaches of another opened that year; per town until the new make passes `year_room` of its monthly trade, though one may always open. **Where nobody digs the ore,** the prospect reads what its buyers would pay (`buyers_bid`, since 19 December 2026). In a town where no working of the good stands and the shelves hold less than a month of what is asked, the good's price in the prospect is the larger of the market's and the best buyer's margin: a run of the works that buys it, at the year's prices, less its other inputs, its heat at the cheapest fuel, its hands at the town's wage and its plant's rate and wear, over the loads of the good the run takes. One works' margin, the best, never the sum, so a crowd of bloomeries bids no more than one. A site is reckoned so only where its make would sell at the market's own price too, less its carting and machines: the working hires its hands at that price each month (`econ::step_month`), and one that could not would raise nothing. Once sunk it works at its market's size (G). The market's price of an ore nobody digs says nothing: it stands at its ceiling (`longrun::ceiling_at`), forty times a card's price at the pit, which the reckoning cannot lift while no way of making it is reckoned. The ironmaster reckoned the ore beside his furnace by what the furnace would make of it. A year is active at one hand on average or a royalty covering one hand's wages over the same months (`active`). After `idle_years` inactive years a working is given up and its squares freed; also when a town takes its square. A town does not take a pit head that is active or being sunk (`blocks_town`).

**E. Depth.** Output is counted against each leased square (`close_books`), and the richness met is `f / (1 + dug / (reserve * f))` (`worn`).

**F. Surface.** A working takes `hands / hands_per_cell` of its square (its sinkers in year one), at most `CELL_LIMIT` and what the works leave. `surface_bids` removes it from the land rule's bids; `write_surface` puts it back.

**G. At the size of the market.** Merchants take what a town's buyers ask in a month (the larger of last month's requests and smoothed sales and shipments), less as shelves pass `prices.glut_months` of it and nothing at `glut_stop_months`, plus what fills shelves to `glut_months` (`order`, `merchants_take`). Workings share that by make; share s hires s^(1/(1-alpha)) of the hands. No town sinks into a glut (`glutted`).

**Prospecting.** After the warm-up a square's deposit counts only once known (`MarketNews::proved`): leased, showing at the surface, laid by hand, or found within 150 m by a town's monthly test (`market_news.rs`, `survey`). `prospect.rs` keeps the deposit node by node.

## Its numbers

`MineParams::game()`, all picked by hand. Tests: `tests/mines.rs`.

| name | value | what it does |
|---|---|---|
| `reach` | 2 | squares (2 km) a lease reaches |
| `haul` | 0.05 | richness lost a square of haul |
| `sink` | 40 | hands for a year to sink a working |
| `open_at` | 10 | wages a month a site must promise (40 hands repaid in 4 years) |
| `idle_years` | 10 | inactive years before giving up; 0 runs as 1; a byte, so 256+ is never |
| `memory` | 0.3 | weight of this year's promise |
| `year_room` | 0.15 | new make a year, of the town's monthly trade |
| `reserve` | 2e7 | output a unit of richness at which richness halves; set to be felt and small |
| `hands_per_cell` | 8,000 | hands that fill a square |
| `CELL_LIMIT` | 0.5 | most of a square the workings take |
| `FIRST_ROUNDS` | 3 | rounds placing a run's first workings |
| `COAL_FLOOR`, `ORE_FLOOR` | 0.18, 0.15 | grade a node must pass to hold deposit (`prospect.rs`) |

## What must stay true

- A lease is whole and in reach, with no pit head inside another's. Without it every rich square gets a pit head, since one on a square always outbids its neighbour.
- Royalty parts sum to the whole; every square's land shares still sum; the month has one unit per working.
- Works filling a square or leaving it derelict never end a working. Ending them lost the largest collieries at their height.
- The first review opens the best sites in three rounds whatever they pay, as first prices are guesses. What the warm-up gives up leaves no row in the record.
- At `market_news::start` unopened sites forget their promise, so no belief rests on unknown deposit.
- `idle_years` 0 and 1 give the same run, bit for bit.
- The record's `workings` (`mines::Working`, in `run.bin`) keep abandoned ones for their spoil heaps.
- The money issue is a share of the money counted before wages reach households, so a month of huge wages can take money below nothing. `sim::run_month` stops such a run and says so; the drift check is unchanged.

## What is wrong with it

- Landowners are the adventurers: no company, no capital, the royalty is the residual. "W3 and W4" and "Incomes from work and property" (docs/ROADMAP.md) replace it.
- A working raises while it is sunk.
- The lease is first come, for ever; nobody buys out a badly placed working, and pit heads can box a town in.
- Depth is one uncalibrated number, and rock lies under every square. "Ores from the planet" and the slice's "open pits and deep mines" replace it.
- Wages are a fixed share (1 - alpha) of the sale, so a better deposit raises more with the same hands.
- G reads only the named good; goods made together wait for "W5 and W6".
- The buyers' bid prices a prospect only. The working then sells at the market's price, its ceiling until a reckoned cost lifts it, so the landowner who sank it for the ironmaster's margin is paid the capped price; an ironmaster who sank his own pit and billed it to his works as plant would be truer (works.md's piece).
