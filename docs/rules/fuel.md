# Which fuels a works burns

A works that cannot get all the fuel it ordered burns the fuels that came, in the mix that came, and leaves the rest on the shelf. It is how every game plays; there is no switch.

## How it works

All in `econ::month_ledger` (crates/isostate-core/src/econ.rs) and `fuel::delivered` (fuel.rs).

1. **The order.** Each works prices every fuel at the works: the town's price plus the carriage to its cell, never under a quarter of the town's price (`pin`). `econ::heat_mix` turns those prices into shares of heat by a logit on the cost of a unit of heat, of width `heat_theta`. The works asks the market for the heat its wanted output needs, split by those shares (`req_f`).
2. **The town divides its stock.** The ledger fills every buyer's order; *f* is the town's fill for a fuel.
3. **How much it can make.** Let *s* be a fuel's share of the heat asked for. The heat to be had, as a share of the heat asked, is *H* = Σ *s* × *f* (`fill_heat`). The works' output is held to the least of its materials' fills and *H*, times what its machines' run goods allow.
4. **The mix it burns.** `fuel::delivered` sets each fuel's share to *s* × *f* / *H*. If *H* is nought every share is nought: no fire. At any output up to *H* of the wanted one, no fuel is burnt beyond its share of the stock; if another input is shorter, each fuel is left on the shelf in the same proportion.
5. **What it pays and books.** The works buys `q × h × share / heat` of each fuel (`use_f`). The bill, the merchants' stock, the books (`works_fuel`) and the series of heat by fuel (`heat_use`) all read that one mix.
6. **A drive short of current.** Where a works' machines run on a good (electricity, say) and get less of it than the recipe asked, the shortfall is taken off what is bought as material before the furnace's heat is added. The books' table of materials (`materials`, "before furnace fuel") holds only the drive inputs bought.

The bids, the order in which a town serves its buyers and the hiring are not touched.

## Its numbers

| Name | Value | What it does | Where it comes from |
|---|---|---|---|
| `heat_theta` | 0.2 | width of the logit that splits a works' heat among fuels by their cost a unit of heat | picked by hand |
| floor on a fuel's price at the works | 0.25 × the town's price | so carriage credits never make a fuel free | picked by hand |
| fuels a works can choose among | at most 8 | `heat_mix` keeps its sums in arrays of eight | the code's limit |

`fuel::delivered` itself has no number.

## What must stay true

- **Burn only what you bought.** The merchants' stock was once floored at nought when a works burnt fuel it wanted but could not get. A town that held a millionth of a unit of coal, made none and received none, then had its works burn over a thousand units, and the books found them all in the line for goods oversold ([accounts.md](accounts.md#what-does-not-balance)). The share of a whole town's heat that came from nowhere was near one per cent. A rule that changes how much a works makes must keep step 3's *H* as a ceiling on output, or this comes back.
- **One mix for the bill, the stock, the books and the heat series.** If any of them reads the ordered mix and another the delivered one, the books stop balancing.
- **The drive's shortfall comes off materials before heat is added.** Otherwise a works with no furnace at all shows a negative purchase of fuel (a colony town in the 1900s once "burnt" −8.5 units of electricity).
- **A trace is not a fault.** The goods check divides a residue by the opening stock, output and receipts. A town whose market changes may receive a lot of a good of which it had almost nothing, and a residue of 10⁻¹⁵ units then reads as an error of 10⁻⁹. Keep the check as it is.
- **The tests.** `fuel.rs`'s own test holds that the delivered mix gives exactly the heat used and never exceeds any fuel's share, for full, partial, nought and trace fills, at several outputs. `tests/fuel.rs`: `a_short_fuel_stays_within_the_works_allocation` empties every market of coal and checks no works gets more of any fuel than its order times the fill, and no coal is sold; `running_a_motor_cannot_burn_negative_fuel` (ignored, slow) plays a colony to 1940 and checks no town buys a negative fuel and the books' fuel matches the heat series.

## What is wrong with it

- **Any furnace burns any fuel it bids for.** A coke furnace cannot fire on timber, but here it can, if timber is what came. When a works' plant decides its fuel, that limit belongs in the order, before the town divides its stock. That comes with plant from matter and heat kept on one site: W3 and W5 in [designs/works.md](../designs/works.md) (ROADMAP, "Economy").
- **No second try.** A buyer short of one fuel does not try another in the same month, though another may sit unsold on the shelf. A trial of that (`fuel.fallback`) was removed; prices that ration ([designs/market.md](../designs/market.md), ROADMAP "Prices that ration") are the cure.
- **The shelf's price is last month's.** An empty shelf at a low price draws nearly every order and fills almost none. Same cure.
