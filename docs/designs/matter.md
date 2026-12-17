# Matter: a production tree grown from the world

`crates/isostate-matter` says what things are made of and how, from the elements up: the elements,
minerals and ores, chemistry as rules that write the ways of making things, energy, materials and
templates sized from physics, inventions with their years, and two solvers that price any menu of
them. It writes the game's goods (`data/matter/`, which the core reads), and it lays deposits from the
planet. The game does not run the crate. This page is its entry: what it is for, its modules, how to
run it, what its first stage found, and where the other matter pages are. The crate's
[README](../../crates/isostate-matter/README.md) has the commands and the data files in more detail.

## Her words

The first note (her musing on other worlds):

> I was thinking about alternate worlds and I wanted to entertain an idea with you. Lets say, I want my worlds gravity to be half. I thought of this after thinking about the railway viaducts that get kilometers in height. Similarly, lets say my world has mithril, which is both incredibly strong, light, and easy to work, but extremely scarce. Then a world with the same mithril, but very plentiful, such that of course it would become the predominant structural building material. For any one of these changes it's hard to fully conceptualise how it changes how the world looks, but one can imagine they could be very impactful in an emergent way.

The second, which is the design:

> In the paper, we have our cost recursion. Do you think we could take that concept, think about elements, their crust abundance, chemistry rules, physical properties, construction/synthesis complexity, which would allow us to compute bottom up recipe possibilities, then add on two big sets of recipes on top, one generic attribute based one (like: conductor requires conductive elements, insulating elements, drawing tools), a kind of middle complexity level, and here, something like gravity might change the amont of some of the necessary inputs, perhaps following a curve that reaches an asymptote and making the recipe impossible. And then one top level layer that allows us to describe arbitrary recipes (like for our real world, a TV, which probably wouldn't come out of the middle level right?). And i think this can mix with a lot of what you already wrote.

The third, which starts this work:

> Ok I really like this, could you do a PoC on a branch, but go big because we really want to tease out both if this creates good emergent behavior, has edges that easily explode, and what it means for computation and design of the core. but also, do elements please, I want ores with compositions, and recipes for extracting pure elements, don't start small, nor only where it's needed. If we can do this and want it, it should be done soon since it may change significant parts of the core.

All three are her notes of 10 December 2026.

## The design in short

**One menu, three authors, one solver.** A row is a way of making things: goods in, goods out, hours of
labour and of plant, and units of what is not produced (a deposit, land, a river's fall). Nature
writes rows from the elements up. Principles write rows from templates over materials' properties.
Inventions are rows written by hand, with their years. One solver prices them all, whoever wrote them.

**The cost recursion** (Leontief 1936; Sraffa 1960). Each good's price is the least, over the rows that
make it, of the row's inputs at their prices plus its hours plus its rents, divided by its output:
p = Ap + λw + Br, swept until nothing falls. Each firm takes the cheapest row (the choice of
technique). A row that takes its own product (a mine pumped by engines burning its own coal) is solved
in closed form, p = c / (q − a), and has no price once a ≥ q.

**The activity-analysis programme.** The same menu as a linear programme: the least hours that meet a
final demand within each deposit's yearly capacity. Its dual values are the prices and the deposits'
rents. Where no row has two products and no deposit fills, it gives the recursion's prices (the
non-substitution theorem). Where they differ, the difference is joint production or scarcity.

**Capability** is the hottest furnace, the best engine and a set of keys (bellows, condenser, acids,
electricity, flotation, Bayer, Kroll and others). A row needs a temperature and keys.

## Joint products

Joint products are the core's open decision. Every real ore gives several things at once, and the
recursion cannot price them. It treats them two ways (`solve::Joint`): thrown away, charging a row's
whole cost to each product in turn, or credited, subtracting the other products at their prices. The
credited recursion runs away to nought: crediting a by-product priced by crediting the first drove 25
elements' prices to nothing. Only the programme prices joint products properly. Short of a programme,
a stated rule must split a row's cost. `living.rs` splits each animal's feed and care among its
products by their value in the markets of 1750 to 1900; that is the decision taken one way. The
core's answer is `joint.rs` ([goods.md](goods.md), piece 8; [core-interfaces.md](core-interfaces.md)).

## The modules

Every module is declared in `src/lib.rs`, grouped by the stage that wrote it.

| What | Modules |
|---|---|
| Nature: the elements, compounds, minerals and their tables | `elements`, `thermo`, `minerals`, `formula`, `csv` |
| Ores and deposits: the types, the generic endowment, and deposits laid from the planet | `deposits`, `crust`, `sites_land` ([matter-crust.md](matter-crust.md)) |
| Chemistry as rules, and the menu built from them | `rules`, `chem`, `industry`, `generate`, `menu` |
| Energy, capability and the metal ages | `energy`, `capability`, `ages` |
| The two solvers | `solve` (the recursion), `lp` (a dense simplex), `sites_lp` (a sparse revised simplex) |
| Principles: materials, templates, living things, needs | `principles`, `materials`, `templates`, `machines`, `living`, `crops`, `needs`, `carriage`, `cover`, `draught`, `warmth`, `farms`, `coalprep` |
| Sites and haulage on a played region | `sites`, `sites_solve`, `haul` ([matter-crust.md](matter-crust.md)) |
| The era's hooks: kinds of process, hours by class of task, plant, carting, depth | `era`, `kinds`, `tasks`, `hauling`, `tending`, `labour`, `tasks_rule`, `plant`, `plant_bills`, `carting`, `reach`, `drilling` |
| Inventions, matter's own run from 1750 to 2050, other worlds, history's rulers | `inventions`, `history`, `worlds`, `rulers`, `world` |
| The compile: matter's rows written as the game's goods | `compile` (with `compile/trade.rs`, `compile/fingerprint.rs`), `catalogue`, `soap` |
| Timings and the probe of joint products | `bench`, `bench_market`, `bench_core`, `bench_cases` |
| Pictures with no picture crate | `picture` |

Several of the era's modules sleep behind switches (`p.era.NAME`) and change nothing until one is
set. The pages that some module heads name (`matter-era.md`, `matter-principles.md`,
`matter-core.md` and others) are in the tag `v0.6.0`.

## How it is run

From the repository's root:

```bash
cargo run --profile work -p isostate-matter --example compile -- --out DIR
cargo run --profile work -p isostate-matter --example catalogue -- --out DIR
cargo run --profile work -p isostate-matter --example history -- all --out DIR
cargo run --profile work -p isostate-matter --example crust_planets -- --seeds 1-8 --out DIR
cargo run --profile work -p isostate-matter --example open_check -- --out DIR
cargo test --profile work -p isostate-matter
```

The README gives every flag. Any example takes world settings: `--set name=value` (gravity `g`, the
air, `land_km2`, `deposit_years`, `abundance.X`) or `--world FILE` (`data/worlds/others/`). The
examples that measured stage 1 (`menu`, `solve`, `ages`, `edges`) and drew its pictures are in the
tag `v0.6.0`. Their checks live on as tests (`tests/invariants.rs`).

## What the first stage found

Stage 1 built nature: 92 elements, 317 compounds, 232 minerals with their trace elements, and 64
deposit types cut into ores by grade and depth, every number with its source code in `data/`. It wrote
rows by classes of rule, from mining and Bond's law of grinding to the Kroll process, all by
stoichiometry and each conserving atoms. It found:

- **The order of the metal ages comes from free energy alone.** Copper, tin, lead, silver and gold
  from a charcoal fire; iron as a bloom at 800 °C; zinc only with a condenser, because it boils at
  the temperature carbon takes its oxide; aluminium by no fire at all; titanium only under argon. The
  model's order against history's years of first isolation has a rank correlation of 0.77 over 72
  elements. Against simple baselines that is mostly the eras, not the order within one
  ([matter-verdict.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-verdict.md)).
- **An invention's worth can be measured** as what is lost without it. The condenser is worth zinc and
  phosphorus.
- **Gravity has an optimum** for metals won by settling: concentration runs faster as g rises, and
  lifting costs more.
- **By-products carry the rare metals.** Indium, germanium, gallium, cadmium and others come out of
  other metals' rows, and their price is the price of what they ride on.
- **The model frees what a smith could make, not what a smith would know is there.** Knowing an
  element exists is a capability the menu lacks.
- **Abundance moves nothing in the recursion**, since the generic endowment scales tonnage, not grade.
  The crust reverses this ([matter-crust.md](matter-crust.md)).
- **The menu is cheap and the dense programme is not.** A few thousand rows build in a tenth of a
  second and the recursion takes a millisecond; the dense simplex took seconds an element and needed
  care to keep its books.

## What must stay true

- The same data gives the same bytes, whatever the number of threads (`tests/invariants.rs`).
- Every row conserves atoms, and the books balance at the programme's prices.
- A number has a source, or says it was picked. Every row of a data file carries its source code and a
  read mark; `data/SOURCES.md` names the works.
- Matter's own run (`history`) is a record. Nothing is mended to move it toward history's figures.

## The other matter pages

| Page | For |
|---|---|
| [matter-compile.md](matter-compile.md) | What the compile writes into the game's content, and what stays by hand |
| [units.md](units.md) | What a unit of each good weighs |
| [matter-crust.md](matter-crust.md) | Deposits from the planet's history, and what the core receives |
| [matter-inventions.md](matter-inventions.md) | The inventions, and matter's run from 1750 to 2050 |
| [ladders.md](ladders.md) | Each machine's generations, with their sources |
| [matter-machines.md](matter-machines.md) | Machinery as a template, and machines that take tasks |
| [matter-plant-bills.md](matter-plant-bills.md) | The works behind each process, as bills of goods |
| [matter-labour.md](matter-labour.md) | Hours by class of work, and the game's tasks rule |
| [matter-card.md](matter-card.md) | Timber's wall, and the railway's works as a ruler |
| [matter-sources.md](matter-sources.md) | Where matter's numbers come from, and what has been checked |
| [core-interfaces.md](core-interfaces.md) | The joins between matter and the core |
| [husbandry.md](husbandry.md) | Crops and animals by climate |
| [goods.md](goods.md) | The road: matter's goods made honest in the game |
