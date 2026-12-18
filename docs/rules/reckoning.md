# The reckoning: what a thing costs to make here

At each year's end, what every good costs to make in every town, or to bring there, at the year's wage, rents and 12%; in four parts, hours, ground, waiting and carriage. It only watches. Piece 1 of [designs/reckoning.md](../designs/reckoning.md).

## How it works

Code: `crates/isostate-core/src/reckoning.rs`, called from `sim::end_year` after the books, the tasks and the machines close the year and before the gauges read it.

1. **On.** `reckoning::init` (from `sim::start_from`) turns it on when `reckoning.enabled` and `accounts.enabled` are both on. It reads the year's books: without them it does nothing.
2. **The ways each town knows** (`reckon`). For each town with a wage:
   - **A works' method** the town knows (`know` over `prices::KNOWN`, as a new good's opening price asks): at its usual size (`m_K0`) and the town's skill and productivity (`method_A`, the town's size after 1900, `city::scale`), its recipe a run (`econ::unit_factors`), with the town's machines for tasks where they hold work (`tasks::at_target`: fewer hours, their run goods among the inputs, their plant beside the works'). Its hours are its labour at the town's wage of the year (the books' mean). Its ground is the town's mean rent of a cell a works may stand on (`land_rent_only` over `firms::standable_cells`) on the ground it takes (`works::land_take`), over its capacity. Its plant is the method's bundle (`m_cap`): the rate, `hurdle` (12%), on the plant's worth at the reckoned prices is **waiting**, and its wear, `depreciation` (4%), is goods used up. Its heat is bought as the cheapest fuel there is.
   - **A land sector** that made something in the town in the year, read off the books a run at a time: its wages are hours, its carting to market is carriage, and the machinery, rails and machines' goods it bought are inputs. Its ground is what the land market says its share of each cell rents for (`State::bids` times `State::lam`, over the town's market area); a working that bids for no surface (a mine) pays the royalty the books say it paid.
   - A way with several outputs shares its cost among them by what each sold for in the year.
3. **Brought.** A good that travels (`tree::traded_goods`) may come from any town joined to this one: its reckoned price there, the handling on it (`handling`) and the freight on its weight over the path between them (`carriage::freight_at`, `town_cost`), as the merchants are charged (`econ::step_month`). That is its carriage.
4. **The passes.** A chain may close on itself: ore is dug with machinery, made of iron, made of ore. So every price starts at last year's reckoned price, or the year's market price where there is none, and at none elsewhere. Each pass goes over the towns and sets each price to the cheapest of every way and every town to bring from, at the prices of the pass before, with its parts. A way whose inputs, fuel or plant have no price is passed over. A town brings a good only from a town that makes it, never by way of a third (the path's cost between two towns is already the shortest), so that no ring of towns bringing a good from each other can hold a price up. The passes stop when no price moved by more than `SETTLED` of itself, or after `PASSES`. A starting price with no way under it is gone after the first.
5. **The parts.** Each price is kept with its four parts: hours (wages along the whole chain), ground (rents and royalties), waiting (the rate on plant), carriage (between towns, and the land's carting to market). An input's parts come into its user's by the quantity used, and wear's into the parts of what wore it. The price is the sum of its parts, to the bit. Of the hours, those of work no machine may do (`tasks::PRESENCE`) are kept too, for the gauges' floor.
6. **Kept** (`State::reckoning`, saved with the game): every year's price, its parts as shares (0 to 255) and where it came from (`Source`: a method, a sector or a town), and the last year whole. The run file has them as `reckoned`, `reckoned_parts` and `reckoned_from`, `[year, town, good]` (`record::pack`).

**Who reads it.** The gauges, town by town ([gauges.md](gauges.md)). The viewer: a row on the goods screen (Cost, with its four parts, and each town's in the tooltip) and two map measures, `cost` and `gap` (the market's price of the year over the reckoned, less one). The report prints, at every fiftieth year and the last, what grain, cloth and iron cost to make where they were made, in parts and in days of the wage, and the five widest gaps (`report::reckoned`).

## Its numbers

| name | value | what it does | where it comes from |
|---|---|---|---|
| `reckoning.enabled` | on | reckon each year (needs `accounts.enabled`) | |
| `hurdle` | 0.12 | the rate on plant: waiting | `Params`, entry's own; [designs/rate.md](../designs/rate.md) replaces it |
| `depreciation` | 0.04 | the plant's wear | `Params` |
| `handling`, freight | | carriage between towns | `Params`, the merchants' own |
| `SETTLED` | 1e-7 | the passes stop when no price moves by more of itself | picked by hand |
| `PASSES` | 200 | most passes | picked by hand; the game's content settles well within it |
| `report::DAYS_A_MONTH` | 25 | days of work in a month of the wage, for the report | picked by hand: six days a week |

Both the rule and the gauges default to off and are on in `game()`.

## What must stay true

- **It changes nothing.** A run with it on is the same run, to the byte, as with it off: every part of the state but the reckoning and the gauges, every part of the run, every series but the gauges' (`tests/reckoning.rs`). It draws no random number and writes nothing the month reads.
- **The four parts add up to the price** and none is below nothing (the same test, and the gauges' `chain_error`).
- **Every good with a maker has a reckoned price in every town that can reach one**: a good the land or a works made in the year is reckoned where it was made, and a good that travels and is reckoned in one town is reckoned in every town joined to it.
- **The gauges read it.** Without it their chain is no number.
- A price comes from somewhere: a method the town knows, a sector that worked there, or a town where it is cheaper.

## What is wrong with it

- **The land's ground is its bid,** which the land market sets from last year's prices; a short harvest raises the hours a unit and not the rent. The land's hours are the year's wages over the year's crop, the average and not the margin.
- **A works is reckoned at its usual size and at full use,** and its ground at the town's mean rent, not at the best site; its carting to and from its site is left out.
- **The plant is waited on at 12%,** entry's hurdle, until the rate ([designs/rate.md](../designs/rate.md)) finds one.
- **Wear is at the reckoned price of the plant's goods,** with no interest while it is built.
- **Joint outputs share a run's cost by what each sold for,** so the reckoned price of a by-product follows its market.
- **The land's machines for tasks** are inputs bought, not plant waited on.
- **It is once a year.** Whether a month's wage should move it is for piece 2's bench.
