# Matter's inventions: the top layer, and the run from 1750 to 2050

Matter (`crates/isostate-matter`) grows a production tree from the elements ([matter.md](matter.md)), lays
materials and templates on it (`matter-principles.md`, in the tag `v0.6.0`) and puts deposits where the
planet says ([matter-crust.md](matter-crust.md)). This page is the top layer: the inventions, written by
hand, and the run of the whole menu from 1750 to 2050 by decade that tested them. The ask this stage
answered was to "tease out both if this creates good emergent behavior, has edges that easily explode,
and what it means for computation and design of the core".

The game does not run this layer. What it is for now is [goods.md](goods.md), piece 6, "Who knows how":
see "What piece 6 reads from here", below.

## The top layer

`crates/isostate-matter/data/inventions.toml`, read by `src/inventions.rs` (`file`, `build`, `extend`).

- **An invention** (`[[invention]]`, 140 rows, from Newcomen's engine of 1712 to the accelerator data
  centre) is one thing: an engine, a lamp, a chip, a power station. It has its components (`ins`: other
  inventions as `inv:KEY`, materials as `mat:KEY`, template products as `prod:KEY`, elements), its hours
  of making, its plant, the know-how of the lower layers it needs (`keys`) and its year. It makes the
  good `prod:inv:KEY` and is its own know-how, `inv:KEY`, known from its year.
- **Its year** is history's year of first practical use. Where the row names an idea of the game's tree
  (`abroad`, 13 rows), the year of `data/abroad.toml` is used instead (`abroad_years`), and history's is
  kept beside it (`Invention::year`, `Invention::history_year`).
- **A way** (`[[way]]`, 76 rows) is a row by which inventions meet a need or make a good the lower
  layers also make: travel, journeys, messages, reckoning, news, pictures and laundry, and electricity
  (ten stations), heat by heat pump, carriage by road, rail and sea. A way's inputs are inventions worn
  out a year, materials, energy and hours, the user's own hours counted. A way may read the world:
  `wind` (scaled by the air's density) and `fall` (by gravity).
- Every row is written through the lower layers' builder, so atoms balance on all three layers.

The file's head gives the source codes (Y for history's year, M for masses from specifications, A for
abroad's year, ~ for an estimate) and the `read` mark on each row: whether it was read against an open
witness, and what was corrected. The witnesses are named in `crates/isostate-matter/data/SOURCES.md`.
Hours of making are estimates throughout. Most rows are still unread.

## The run from 1750 to 2050

`src/history.rs`. Each decade it knows what history knew (`capability`): every key of the lower layers
whose year has come (`capability::KEYS`, `principles::KEYS`), every invention whose year has, the
hottest furnace of the year (`hottest_c`: 1,600 °C until 1856, 1,800 to 1900, then up to 3,000 by 2000)
and the best engine (`engine_eff`). People grow as Great Britain's did from the settled start's 135,000;
demand a head is a stated stand-in. One region is one place, with its deposits and land as sites.

The solve is the cost recursion with the choice of technique (Leontief 1936; Sraffa 1960): every good
at the cost of its cheapest row, self-inputs in closed form. The making of each good is shared over its
rows by a logit (`shares`, width `theta`), quantities are traced down the chosen rows, and each site's
rent is moved until no site is past its capacity. The linear programme is the check (`check_lp`).

Other worlds are files in `crates/isostate-matter/data/worlds/others/` (`src/worlds.rs`): half, double
and a fifth of gravity; scarce and plentiful mithril; no coal, no copper, no oil; thick air; scant forest.

```
cargo run --profile work -p isostate-matter --example history -- all --out DIR
```

(`inventions`, `run`, `lp`, `worlds` or `content` in place of `all` prints one part.) The example that
measured the edges is gone; its lessons are below.

With no date set anywhere but the inventions' years, the run chose history's ways in history's order,
most within a decade or two of history's year: the mail coach, the railway, the penny post, the central
station, the motor bus, the valve radio, television, the jet, the personal computer, the smartphone.

## What piece 6 reads from here

[goods.md](goods.md), piece 6: matter gives each idea its parents and the materials and heat it needs;
a find is triggered by work done near it, counted the same way for every idea; one number replaces the
113 `discover` thresholds of `data/matter/content.toml`; and what is known in 1750 is what matter's dates
say. Matter holds each of those today:

- **Parents.** An invention's `inv:` components are inventions it is made of, and its `keys` the
  lower layers' know-how it needs. Each key has its own year in `capability::KEYS` or
  `principles::KEYS`, and each lower row names the keys it needs (`capability::Req`).
- **Materials.** Its `mat:` inputs, and the materials inside the template products it takes. These are
  what "the steps that use the same materials" are counted on.
- **Heat.** The rows that make those materials each carry the heat they take (`Req::t_c`), allowed only
  under the hottest furnace of the year (`history::hottest_c`). An invention's own row takes no heat;
  its heat is its materials'.
- **Dates.** `year` (history's) on every invention and key, and abroad's year where the game names the
  idea. What 1750 knows is every key and invention dated 1750 or earlier.

What is not built: the compile (`src/compile.rs`) does not yet write an idea's parents or source onto
the game's content. Its own list of what it leaves out says so ("each idea's parents and source, from
matter's inventions: not written by this compile"). The game's ideas today carry `needs` and a
`discover` threshold written by the export ([goods.md](goods.md), "Today"). Piece 6 needs piece 2 first:
names from matter's own keys, so that an idea in the content is the same key as an invention or a key here.

## What must stay true

These are the run's lessons. Each cost a day to learn.

- **Know-how alone dates a technique too early and too fast.** With no stock of plant and no learning,
  a row is used at full scale the decade its key is known: gas and oil took most of the energy by 1870
  once the refinery (1859) was known, and hulls went from iron-free to three quarters iron in the one
  decade steel came. A find is half of it. Plant that wears out, and the logit across firms, are the
  other half.
- **The logit is what makes the market solvable.** With the cheapest row alone, no decade's rents
  settled: a site's chain is all in or all out. The game's own width, 0.25, settled every decade, at
  about 6 per cent more hours than the cheapest rows. Keep it, and say its cost.
- **A region needs abroad.** Closed, with fixed demand, it has no equilibrium once one mineral runs
  short: rents rise without end. Trade at a price is the backstop, for every site, land included.
- **Demand is for needs and services, never for one product.** A need met by one product (air carriage
  on the world with no oil) takes the run down when that product cannot be made. Needs met by several
  ways survive anything.
- **Self-inputs need the closed form**, on the price side and the quantity side: a row that takes back
  part of what it makes (a ship carrying part of its own cargo room) costs `1/(1-a)`, and a plain
  iteration does not get there. Rows that give back less than they take are carried dead.
- **By-products made beyond use are worth nothing**, not the cost of their own cheapest maker. The
  refinery's fixed split makes more diesel and heavy oil than anything takes ([goods.md](goods.md),
  piece 8, and `joint.rs`).
- **Many near ties.** Hours drawn within 1 per cent flip a few per cent of goods' cheapest rows; the logit
  turns flips into small shifts of share. What survives large draws is what know-how dates.
- **The home-made simplex cannot check a menu of this size.** It loses feasibility to rounding. The
  recursion's own books, exact to rounding, are the check that held.
- **The top layer is the weak layer.** Hand-written rows have one recipe each, carry hours rather than
  materials, and do not read the world: flight, sail and wind do not read the air's density. Inventions
  written as templates (a motor of any material, an aeroplane by the air) would close that.

## Faults seen and left

- Duralumin wins columns, rails and hulls from 1910 (aluminium's electricity is cheap in hours).
- Coke beats charcoal from 1750, since the menu does not see quality (coke pig would not forge before
  puddling).
- Lithium brines bind from 1750 (worked for their salts; not traced).
- Bridges and buildings have no year for their size: the templates price 5,000 m spans and 150 storeys
  in 1900.
- Thick air and gravity do not reach aeroplanes, sail or the choice of the wind's way.
