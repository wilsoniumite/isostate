# The reckoning: what a thing costs to make here

At each year's end, what every good costs to make in every town, or to bring there, at the year's wage, rents and 12%; in four parts, hours, ground, waiting and carriage; and how long a gap between it and the market lasts. Piece 1 of [designs/reckoning.md](../designs/reckoning.md), and what piece 2's plans read.

## How it works

Code: `crates/isostate-core/src/reckoning.rs`, called from `sim::end_year` after the books, the tasks and the machines close the year and before the gauges read it.

1. **On.** `reckoning::init` (from `sim::start_from`) turns it on when `reckoning.enabled` and `accounts.enabled` are both on. It reads the year's books: without them it does nothing.
2. **The ways each town knows** (`reckon`). For each town with a wage:
   - **A works' method** the town knows (`know` over `prices::KNOWN`, as a new good's opening price asks): at its usual size (`m_K0`) and the town's skill and productivity (`method_A`, the town's size after 1900, `city::scale`), its recipe a run (`econ::unit_factors`), with the town's machines for tasks where they hold work (`tasks::at_target`: fewer hours, their run goods among the inputs, their plant beside the works'). Its hours are its labour at the town's wage of the year (the books' mean). Its ground is the town's mean rent of a cell a works may stand on (`land_rent_only` over `firms::standable_cells`) on the ground it takes (`works::land_take`), over its capacity. Its plant is the method's bundle (`m_cap`): the rate, `hurdle` (12%), on the plant's worth at the reckoned prices is **waiting**, and its wear, `depreciation` (4%), is goods used up. Its heat is bought as the cheapest fuel there is.
   - **A land sector** that made something in the town in the year, read off the books a run at a time: its wages are hours, its carting to market is carriage, and the machinery, rails and machines' goods it bought are inputs. Its ground is what the land market says its share of each cell rents for (`State::bids` times `State::lam`, over the town's market area); a working that bids for no surface (a mine) pays the royalty the books say it paid.
   - A way with several outputs shares its cost among them by what each sold for in the year.
3. **Brought.** A good that travels (`tree::traded_goods`) may come from any town joined to this one: its reckoned price there, the handling on it (`handling`) and the freight on its weight over the path between them (`carriage::freight_at`, `town_cost`), as the merchants are charged (`econ::step_month`). That is its carriage.
4. **The passes.** A chain may close on itself: ore is dug with machinery, made of iron, made of ore. So every price starts at last year's reckoned price, or the year's market price where there is none, and at none elsewhere. Each pass goes over the towns and sets each price to the cheapest of every way and every town to bring from, at the prices of the pass before, with its parts. A way whose input, fuel or plant has no reckoned price in the pass borrows its market price of the year for that pass (`market`), and drops out only where the town has neither; what it pays at a borrowed price is not known to be hours, ground, waiting or carriage, so it is shared among them as the rest of the way's cost is (all hours where the way has no other). Until 19 December 2026 such a way dropped out, and on main a town could make hundreds of goods with no reckoned price of them (planets 1 to 3, both starts, 144 to 1,710 town-goods in 1800 to 1900, `reckoning::makeable_unpriced`); with the borrowing none. A town brings a good only from a town that makes it, never by way of a third (the path's cost between two towns is already the shortest), so that no ring of towns bringing a good from each other can hold a price up. The passes stop when no price moved by more than `SETTLED` of itself, or after `PASSES`. A starting price with no way under it is gone after the first.
5. **The parts.** Each price is kept with its four parts: hours (wages along the whole chain), ground (rents and royalties), waiting (the rate on plant), carriage (between towns, and the land's carting to market). An input's parts come into its user's by the quantity used, and wear's into the parts of what wore it. The price is the sum of its parts, to the bit. Of the hours, those of work no machine may do (`tasks::PRESENCE`) are kept too, for the gauges' floor.
6. **Kept** (`State::reckoning`, saved with the game): every year's price, its parts as shares (0 to 255) and where it came from (`Source`: a method, a sector or a town), and the last year whole. The run file has them as `reckoned`, `reckoned_parts` and `reckoned_from`, `[year, town, good]` (`record::pack`).

7. **Spells and their speed** (`close_year`, `median_spell`). A spell is the years a town's market price of a good stands above `SPELL` (2) times its reckoned price: it opens the first year it does, and closes the first year it does not or its town goes (`Reckoning::open`, `closed`). The speed a gap closes at in the region, `Reckoning::speed`, is one over the median spell: the closed spells and the open ones, each counted to the year after the last and known only to last at least that long, by the product-limit (Kaplan and Meier's), the first length by which half have closed; where fewer than half have closed by the longest seen, that length. Nought before any spell is seen. It is the game's own reading of its past, measured, not picked: on planets 1 to 3 and both starts it reads 0.09 to 0.25 a year in 1800 to 1900 (a gap lasts 4 to 11 years at the median), and 1 in the first year, when every spell is a year old.

**Who reads it.** A works' plan, on the price's path ([works.md](works.md), "What a plan reads"). The ceilings (`longrun::ceiling_at`). The gauges, town by town ([gauges.md](gauges.md)). The viewer: a row on the goods screen (Cost floor, with its four parts, and each town's in the tooltip; above it Running cost, which is not the reckoning's but what the works that make the good pay now, `line::Was::cost_year`, with no rent or equipment, so that the floor of a good heavy in plant can stand over it) and two map measures, `cost` and `gap` (the market's price of the year over the reckoned, less one). The report prints, at every fiftieth year and the last, what grain, cloth and iron cost to make where they were made, in parts and in days of the wage, and the five widest gaps (`report::reckoned`).

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `reckoning.enabled` | on | reckon each year (needs `accounts.enabled`) | |
| `hurdle` | 0.12 | the rate on plant: waiting | `Params`, entry's own; [designs/rate.md](../designs/rate.md) replaces it |
| `depreciation` | 0.04 | the plant's wear | `Params` |
| `handling`, freight | | carriage between towns | `Params`, the merchants' own |
| `SPELL` | 2 | a gap that wide opens a spell; the report's measure since 19 December 2026 | picked by hand |
| `SETTLED` | 1e-7 | the passes stop when no price moves by more of itself | picked by hand |
| `PASSES` | 200 | most passes | picked by hand; the game's content settles well within it |
| `report::DAYS_A_MONTH` | 25 | days of work in a month of the wage, for the report | picked by hand: six days a week |

Both the rule and the gauges default to off and are on in `game()`.

## What must stay true

- **It draws no random number and writes nothing the month reads.** The plans and the ceilings read it at the year's turn and in the reviews and entry; a run with it off plans on the market price (`tests/reckoning.rs`).
- **The four parts add up to the price** and none is below nothing (the same test, and the gauges' `chain_error`).
- **Every good a works can make has a reckoned price**: where a town knows a method and every good it buys has a price there, its output is reckoned (`makeable_unpriced` counts none, the report's line). **Every good with a maker has a reckoned price in every town that can reach one**: a good the land or a works made in the year is reckoned where it was made, and a good that travels and is reckoned in one town is reckoned in every town joined to it.
- **The gauges read it.** Without it their chain is no number.
- A price comes from somewhere: a method the town knows, a sector that worked there, or a town where it is cheaper.

## What is wrong with it

- **The land's ground is its bid,** which the land market sets from last year's prices; a short harvest raises the hours a unit and not the rent. The land's hours are the year's wages over the year's crop, the average and not the margin.
- **A works is reckoned at its usual size and at full use,** and its ground at the town's mean rent, not at the best site; its carting to and from its site is left out.
- **The plant is waited on at 12%,** entry's hurdle, until the rate ([designs/rate.md](../designs/rate.md)) finds one.
- **Wear is at the reckoned price of the plant's goods,** with no interest while it is built.
- **Joint outputs share a run's cost by what each sold for,** so the reckoned price of a by-product follows its market.
- **A borrowed price is the market's,** with whatever gap it holds: a way whose input stands at forty times its cost carries the forty into its own reckoned price until the input has one of its own.
- **One speed for the region,** for every good, from spells over twofold: a spell's depth is not read, and the speed is that of the median gap, not of each good's.
- **The land's machines for tasks** are inputs bought, not plant waited on.
- **It is once a year.** Whether a month's wage should move it is for piece 2's bench.
