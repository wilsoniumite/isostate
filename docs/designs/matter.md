# Matter: a production tree grown from the world

A proof of concept, built beside the game in `crates/isostate-matter` and used by nothing in it. This
page holds her words, the design as agreed, and what the first stage (nature: the elements, the ores
and the chemistry that frees them) built, measured, saw emerge and saw explode. Later stages have
pages of their own (`matter-principles.md`, `matter-crust.md`, `matter-inventions.md`,
`matter-core.md`, and the verdict).

## Her words

The first note (her musing on other worlds):

> I was thinking about alternate worlds and I wanted to entertain an idea with you. Lets say, I want my worlds gravity to be half. I thought of this after thinking about the railway viaducts that get kilometers in height. Similarly, lets say my world has mithril, which is both incredibly strong, light, and easy to work, but extremely scarce. Then a world with the same mithril, but very plentiful, such that of course it would become the predominant structural building material. For any one of these changes it's hard to fully conceptualise how it changes how the world looks, but one can imagine they could be very impactful in an emergent way.

The second, which is the design:

> In the paper, we have our cost recursion. Do you think we could take that concept, think about elements, their crust abundance, chemistry rules, physical properties, construction/synthesis complexity, which would allow us to compute bottom up recipe possibilities, then add on two big sets of recipes on top, one generic attribute based one (like: conductor requires conductive elements, insulating elements, drawing tools), a kind of middle complexity level, and here, something like gravity might change the amont of some of the necessary inputs, perhaps following a curve that reaches an asymptote and making the recipe impossible. And then one top level layer that allows us to describe arbitrary recipes (like for our real world, a TV, which probably wouldn't come out of the middle level right?). And i think this can mix with a lot of what you already wrote.

The third, which starts this work:

> Ok I really like this, could you do a PoC on a branch, but go big because we really want to tease out both if this creates good emergent behavior, has edges that easily explode, and what it means for computation and design of the core. but also, do elements please, I want ores with compositions, and recipes for extracting pure elements, don't start small, nor only where it's needed. If we can do this and want it, it should be done soon since it may change significant parts of the core.

## The design in short

**One menu, three authors, one solver.** A row is a way of making things: goods in, goods out, hours of
labour and of plant, and units of the non-produced inputs (a deposit, land, a river's fall). Nature
writes rows from the elements up; principles (stage 2) write rows from templates over properties;
inventions (stage 3) are rows written by hand. One solver prices them all, whoever wrote them.

**The cost recursion** (Leontief 1936; Sraffa 1960). Each good's price is the least, over the rows
known that make it, of the row's inputs at their prices plus its hours plus its rents, divided by what
it puts out: p = Ap + λw + Br, solved from above by sweeping until nothing falls. Firms take the
cheapest row (the choice of technique). A row that takes its own product (a mine pumped by engines
that burn its own coal) is solved in closed form, p = c / (q − a): it has no price once a ≥ q, which is
the Hawkins–Simon condition for one good.

**The activity-analysis programme.** The same menu as a linear programme: activity levels that meet a
final demand at the least hours, within each deposit's yearly capacity, every surplus disposed of
freely. Its dual values are the goods' prices and the deposits' rents. Where no row has two products
and no deposit fills, the two must give the same prices (the non-substitution theorem); where they
differ, the difference is joint production or scarcity, and is the point.

**Joint products, as the recursion treats them.** Two ways, both kept: *thrown away* charges a row's
whole cost to each of its products in turn, as if every by-product were dumped (the price of a good
made alone); *credited* subtracts the other products at their current prices. Only the programme
treats them properly.

## What this stage built

**Nature, as data** (`crates/isostate-matter/data/`, every number with its source code). The numbers were written from the standard tables named in the data files as they were remembered, not read from them, and are not yet checked against them line by line.

- 92 elements, hydrogen to uranium: atomic mass, phase, density, melting and boiling points, heats of
  fusion and vaporisation, entropy, crustal abundance, sea water, air, resistivity, conductivity,
  oxidation states, stiffness, strength, hardness (the handbook of chemistry and physics, the treatise
  on geochemistry's upper crust, the metals handbook). 86 have sourced properties; technetium,
  promethium and the short-lived daughters carry estimates and next to no abundance.
- 317 compounds with formation enthalpy and entropy (the NBS tables), each tagged with the
  role it plays for its element (oxide, lower oxide, chloride, fluoride, sulfide, sulfate, carbonate,
  hydroxide, carbide), so that every chain to an element meets at the same few compounds.
- 232 minerals with real formulas, trace elements in solid solution included (galena carries silver
  and bismuth, chalcopyrite silver, gold, selenium and tellurium, sphalerite cadmium, germanium,
  indium and gallium, molybdenite rhenium, pentlandite the platinum metals, bauxite's gibbsite
  gallium), coal, oil, gas, peat and wood among them.
- 64 deposit types, each a mixture of minerals in gangue with a depth band, a tonnage, a way of mining
  and a share of its element's endowment; each comes as rich, typical and lean ore at three depths,
  396 ores in all. The endowment is generic: crustal abundance × the land × a share, so an element's
  abundance (a world setting) scales how much of it there is.

**Chemistry as rules** (`src/rules.rs`, `src/chem.rs`, `src/industry.rs`). Rules read the goods and
write rows by stoichiometry; nothing is listed per metal. Every row conserves atoms (the waste is
written out as an atom vector) and lists its by-products as outputs. 43 classes of row: mining (work
g × depth × lift, pumping by water), crushing and grinding (Bond's law, the work index from hardness),
concentration (gravity, at a rate ∝ g; magnetic; flotation; hand-sorting; coal washing; the gas plant),
roasting, calcining, carbon reduction where the Ellingham lines cross (sponge, bloom, smelt with flux,
volatile metals as fume), matte smelting and converting, distillation with a condenser, fire refining,
cupellation, Parkes, parting with nitric acid, amalgamation and cyanidation, acid and alkali leaching
(the Bayer process), cementation, chlorination, hydrogen reduction, metallothermic reduction (Kroll
under argon for the reactive metals), molten-salt electrolysis (cryolite for aluminium), aqueous
electrowinning and electrorefining with their slimes, the separations of the rare earths, of zirconium
and hafnium, of niobium and tantalum, of cobalt and nickel and of the platinum metals (grouped unless
fractional crystallisation, solvent extraction or platinum-metal refining is known), the air's
liquefaction, Haber, the lead chamber and contact acid, Leblanc and Solvay, chlor-alkali, coke ovens,
the oil refinery, salt pans.

**Energy.** Fuels with their heating values (Dulong's formula for coal, wood and oil; the tables for
compounds). Heat is a good by temperature band, 200 to 3000 °C. A furnace's reach is the flame's
temperature (fuel, blast: natural, bellows, hot blast at 800 °C, oxygen) capped by its lining
(fireclay 1600 °C, basic 2000 °C, the arc's carbon 2800 °C), and its efficiency falls as the band nears
its reach. Work from people (0.27 MJ an hour), horses (on farmland), water (∝ g × head), wind
(∝ air density × v³) and engines of eight efficiencies from 1 to 38 per cent; electricity from engines
and turbines.

**Capability** (`src/capability.rs`) is the hottest furnace, the best engine and a set of 30 keys
(bellows, condenser, acids, electricity, flotation, Bayer, Kroll, …). A row needs a temperature and
keys; a ladder of capabilities sweeps them.

**The menu both ways.** Bottom-up: every rule on every good until nothing new appears. Top-down: from
the wanted elements back to the ores that hold them, then pruned.

**Two solvers**, both reusable on any menu (`src/solve.rs`, `src/lp.rs`): the recursion, and a dense
two-phase simplex of the crate's own (no linear-programming crate: writing one took less than the two
hours the brief allowed before adding one), with geometric scaling, lifted right-hand sides against
stalling, an exact presolve, and the final basis solved afresh and refined.

## What was measured

All on Earth, this machine, `--profile work`.

| What | Number | Command |
|---|---|---|
| Menu, bottom-up | 1596 goods, 5167 rows, 4 passes, 0.05–0.12 s, about 6 MB | `--example menu` |
| Menu, top-down, every freed element | 1562 goods, 4931 rows, 0.06 s | `--example menu` |
| Menu, top-down, copper alone | 963 goods, 2235 rows, 0.10 s | `--example menu` |
| Elements freed as pure substances | 83 of 92 (all but Tc, Pm, Tl, Po, At, Rn, Fr, Ac, Pa) | `--example menu` |
| Atoms, the worst row | 2.8e-14 mol | `--example menu`, `cargo test` |
| Recursion on the full menu | 4–6 sweeps, about 1 ms | `--example solve` |
| Programme on the full menu | 1600 goods × 4100 rows, 100–1000 pivots, 3–12 s an element | `--example solve` |
| Programme, single-product rows | 400–750 rows, 0.04–0.3 s an element | `--example solve -- --single --all` |
| Books at the programme's prices | worst profit of any row 7e-16 of its cost | `--example solve`, `cargo test` |
| The metal ages, 14 steps, all elements | 0.3–0.8 s | `--example ages` |

**The two solvers agree where they should.** With only single-product rows and no deposit full, the
programme's least hours equal the recursion's price within 1e-6 for all 15 elements those rows can
make (`--single --all --no-caps`; the other 68 need a row with two products somewhere in their
chain: an electrolysis that also gives chlorine, a smelt that also gives slag metal).
With the deposits' capacities they part where a deposit fills: ruthenium needs so much ore that its
richest deposit runs out within the year; the programme pays 6.3 million hours a kg against the
recursion's 5.1 million, and its price (the marginal kilogram) is 10.2 million, the rent on the
deposit (`--single --only Ru`, against `--no-caps`, which agrees to the digit). With joint products
the programme is cheaper for 10 of the 12 elements of the default run: copper 0.071 hours a kg
against the recursion's 0.123, titanium 0.18 against 0.25, zinc 12 per cent and gold 8 per cent less,
iron 1 per cent, because it can use a by-product where the recursion throws it away; for silver and
nickel the two agree to the digit.

**The metal ages** (`--example ages -- --out DIR`). The ladder: the oldest crafts at a hottest furnace
of 800, 1000, …, 2000 °C, then condensers, then the nineteenth century's chemistry (acids, alkali,
coke, steam, hot blast, Parkes, metallothermy, fractional crystallisation, converters, platinum
refining, Solvay, contact acid), then electricity, flotation, Bayer, Kroll and the twentieth century's
separations, then the arc. Each element's first step, set against the year history first had it:

- At 800 °C: carbon, iron (as a bloom), copper, silver, tin, lead, antimony, mercury, gold,
  platinum, bismuth, cobalt and ruthenium. At 1000 °C arsenic; at 1200 °C nickel, molybdenum,
  tungsten and gallium. Zinc, phosphorus, sodium, potassium, cadmium, tellurium, rubidium and caesium
  wait for the condenser. Aluminium, calcium, manganese, oxygen, fluorine and uranium wait for
  electricity; titanium, zirconium, hafnium, niobium, tantalum, rhenium and the noble gases for the
  Kroll step.
- The rank correlation between the model's order (first step, then hours a kg) and history's year of
  first isolation is **0.77** over 72 elements (0.73 by step alone), 0.78 over the 56 metals and
  metalloids. What it is worth against simple baselines and other datings of history is on
  [matter-verdict.md](https://github.com/wilsoniumite/isostate/blob/v0.6.0/docs/designs/matter-verdict.md): mostly the eras, not the order within one.
- Hours a kilogram against iron's, beside history's prices against iron's: copper 20 (1750: 6.5),
  tin 41 (4), silver 232 (460), gold 454,000 (7,600) at the oldest crafts' 1400 °C; and copper 5.9
  (1900: 19), tin 11 (35), silver 41 (1,050), gold 15,200 (35,000) with electricity.
- Each named key on its own, at 2000 °C with everything else: without electricity fluorine and
  calcium cannot be had and phosphorus is eight times dearer; without the condenser phosphorus is
  lost and zinc twice as dear; without flotation scandium is lost and beryllium fifteen times dearer;
  without Kroll hafnium is lost; without Bayer nothing changes at all.

**Edges** (`--example edges`): growth, rows never chosen, gravity.

- The menu grows about linearly with the deposits it knows: 4 types, 1238 rows; 16, 2455; 64, 5167.
  The furnace rows (one for each fuel, blast, lining and band) are a fixed 400–700; concentration
  grows fastest (1036 rows at 64 types).
- 68 per cent of rows (3501 of 5167) are never the cheapest way to anything at any step: almost all
  furnaces but a handful, 389 of 402 metallothermic rows, 311 of 320 fire-refining rows, every Bayer
  row. They are the menu's breadth; they matter only when a world changes the prices.
- Gravity, at the chemistry step (work from engines) and at the electric step (work from turbines),
  from 9.81 to 10,000 m/s². Copper and gold are cheapest near 100–300 m/s² and dearer either side:
  gravity separation runs faster as g rises and lifting costs more. At 10,000 the deepest coal costs
  3.6 hours a kg against 0.006 on Earth, gold costs four times as much, and nothing becomes
  impossible.

## What emerged

- **The order of the metal ages from free energy alone.** Copper, tin, lead, silver and gold from a
  charcoal fire; iron at 800 °C, but only as a bloom, cheaper by half once the furnace reaches 1200 °C
  and the metal runs; zinc only with a condenser, because it boils off at the temperature carbon takes
  its oxide; aluminium by no fire at all; titanium only under argon. No date and no rule of ours says
  so: the Ellingham lines from the tables do (picture: `ellingham.png`).
- **The value of each invention is measurable**: what is lost without it, and how much dearer the rest.
  The condenser is worth zinc and phosphorus; flotation is worth beryllium fifteen times over.
- **Gravity has an optimum for metals won by settling.** Half gravity makes copper 30 per cent dearer
  (sorting is slower), and mining is cheaper; a heavy world is a world of cheap concentration and dear
  lifting. No one wrote that in.
- **By-products carry rare metals.** Indium, germanium, gallium, cadmium, tellurium, selenium and
  rhenium come out of other metals' rows (zinc's distillation, copper's refining slimes, Bayer liquor,
  molybdenite's roast), and their price is the price of what they ride on (picture:
  `chain_copper.png`).

## What exploded

- **The recursion with by-products credited runs away to zero.** Crediting each by-product at its own
  price, when the by-product is itself priced by crediting the first, drives 25 elements' prices to
  nothing at the last step. Joint production cannot be priced by the recursion: the programme, or a
  rule for splitting cost, is needed. This is the stage's biggest finding for the core.
- **The model frees what a smith could make, not what a smith would know is there.** Cobalt and
  ruthenium at 800 °C, nickel and molybdenum at 1200 °C: a hand-sorted cobalt or laurite concentrate,
  roasted and reduced, does give the metal, but no one recognised it as a metal of its own until the
  eighteenth and nineteenth centuries. Knowing an element exists is a capability the menu does not
  have; it is why the rank correlation is 0.77 and not higher.
- **Gold is sixty times too dear before chemistry.** At the oldest crafts gold costs 454,000 times
  iron's hours against history's 7,600: the chain treats placer gold like hard rock (crushed and
  concentrated), where panning a river's gravel was cheap. A placer row of its own is missing.
- **Silver is too cheap once chemistry comes** (41 times iron against 1,050 in 1900): silver rides on
  lead's and copper's refining for almost nothing, which is how it was produced in 1900, but the
  price of 1900 was set by a monetary demand the model has no word for.
- **The Bayer process never matters.** Bauxite is also opened by chlorination and its alumina by soda
  roasting at nearly the same hours; nothing in the model makes Bayer the cheaper route it was.
- **Abundance moves nothing in the recursion.** Mithril ten thousand times as plentiful costs the
  same hours a kilogram: abundance scales how much ore there is, not how rich it is, and only the
  programme sees a deposit's size (through its rent). Plentiful mithril needs richer ore, a choice
  stage 2s (the crust) must make.
- **The dense programme does not scale.** 1600 goods × 4100 rows takes 3–12 seconds an element and
  needed scaling, lifted sides, a rebuilt tableau and relative pricing to keep its books to 1e-15;
  an earlier version cycled 200,000 pivots on carbon. The Ellingham lines themselves were wrong by a
factor of two for a while (per mole of oxygen atoms, not of O2), which hid the Kroll rows; the
picture showed it, as carbon's lines crossed nothing where they should. A game with thousands of goods and a demand of
  many goods needs a sparse revised simplex, or the recursion with a rule for joint products.
- **The self-use edge did not explode.** A coal mine pumped by engines that burn its own coal has no
  price once the coal it burns outweighs what it lifts, but the cheapest work is always had another
  way (engines burning wood, water turbines), so the loop never closes on Earth's menu, even at 10,000
  m/s².

## What it means for the core

- The menu is cheap: a few thousand rows built in a tenth of a second, a few megabytes. Generating
  rows from rules is not the cost.
- The recursion is nearly free (a millisecond) and exact where there is one product to a row; joint
  production, which every real ore makes, is where the core's design has to choose: a programme over
  the active rows, or a stated rule that splits a row's cost among its products.
- Capability as a hottest temperature and a set of keys is enough to reproduce the order of the metal
  ages from the tables; a key of knowledge (that an element exists) is the next thing it needs.
- Two thirds of the rows are never used on Earth; they are what makes a changed world (a different
  gravity, a new element) reorder itself without new rules.

## Pictures

Written by `ages -- --out DIR` into DIR (none is kept in the repository): `periodic.png` (the periodic table by the step that first
frees each element, with its hours a kg), `ellingham.png` (the free energy of each oxide against
carbon's lines, from the crate's own tables, with the ladder's furnace steps), `hours.png` (hours a kg
of sixteen metals at each step of the ladder), `chain_copper.png` (the cheapest chain to copper, every
row and its by-products).
