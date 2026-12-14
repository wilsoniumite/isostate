# Matter's plant: goods with a life, interest at a rate, and what is built carried from decade to decade

Written on 11 December 2026, for the first step of matter's route (`matter-route.md`, "Also mended in the
crate": "plant as a bill of goods with a life and a least size, charged at (r + 1/life) of its price, with r at
0.06 until step 5 gives a rate"). The hooks it fills are on `matter-era.md`. Everything here sleeps behind
`--set p.era.plant=1`; with every switch off, matter prints what it printed before, to the digit.

## In short

- **Before:** a works' plant was a number of hours added to its labour (`Row::hours()`). Nothing was built,
  nothing wore out, and no rate of interest appeared anywhere. So the history run made only the metal built
  into what the basket asks for, and iron and steel a head came out 1.3 to 21 times under history's ruler
  (`matter-route.md`, "Truth where labour lives").
- **Now, with the switch on:** plant is goods. Each kind of plant with a bill becomes a product,
  `prod:plant:<kind>`, made from the bill's goods and building hours over its life. A row with a bill takes
  that product for every unit it makes, so the iron, brick and timber worn out of its works enter the
  quantities and the atoms. Interest is a price only: r times the bill's value at the decade before's
  prices, held in the row's plant hours. The run carries what stands from decade to decade and builds what
  growth needs.
- **On this branch the bills are a stub** (the bills' piece writes them, and lands just before this one).
  So the only thing that moves the game's numbers here is the interest on the plant that matter's rows
  already wear out as goods (engines, boilers, wheels and mills, track, roads, wagons, carts, lorries,
  ships, aeroplanes and implements), and the carry of that stock. The mechanism itself is shown with test
  bills, marked as test values everywhere they appear.
- **What it moves.** Interest on the durable plant alone raises the price of a concrete road 3.2 to 3.8
  times at r = 0.06, sea carriage 1.7 to 1.8 times, electricity 1.9 times in 1950 and track 1.2 to 1.4 times;
  the median good made moves by a thousandth or less. That is within the 1.3 to 2.1 times one expects from
  interest (worked below), except for the longest-lived stocks. Iron and steel a head hardly move: interest
  cannot close a gap of ten or twenty times, and the plant is right because plant is goods, not because it
  closes the ruler.

## What was built (`src/plant.rs`)

Four parts, each taking its bills as an argument, so that the tests can give their own.

**The build** (`build_with`, from `era::build` under the switch). For each bill a row of the menu asks for
(each key once), and each further bill the bills' list holds, the build writes a product `prod:plant:<key>`
and its row. One unit of the product is the plant of a works able to make one unit of its good a year, worn
for a year; its row takes the bill's goods and building hours, each over the bill's life, and every atom the
goods hold leaves as "built in" waste, as every template's row does (`Ctx::row`). The rows carry the template
`plant`, whose kind `data/kinds.toml` already gives. A bill that is not a number (a life of nought, a least
size or an amount that is not a number) or that names a good the world lacks is written to
`Principles.failed` and builds nothing; its rows keep their stated plant hours.

**The unit.** The bills' stub (`plant_bills::Bill`) and the era page both say a bill is "for each unit of the
row's own good made a year, so that plant.rs converts nothing". So nothing here converts a unit: a row takes
`out_of(main)` units of its plant product for each unit of its activity. A test holds that a row's product
taken equals its own output, to 1e-15. If the real bills turn out to be per tonne a year, every charge here
would be a thousand times too large for a kilogram row: the batch that merges the bills should read one
bill's goods against its row by hand.

**The way in.** Each product has a second row, which buys the plant at ten times its price the decade before
(`WAY_IN_MARKUP`). It is there because the cost recursion (Leontief 1936; Sraffa 1960) prices from above:
every good starts with no price, and a row is priced only once all its inputs are. A cycle such as an
ironworks whose plant is made of cast iron, which only ironworks make, could never be opened, and iron had no
price at all in the first test. The way in gives the cycle a price to start from; the recursion then falls to
the cycle's own fixed point, where the row made of goods is the cheaper and the way in is never chosen. Ten
times is more than thirty of the logit's widths dearer (`history::shares`, at a width of a tenth), so it never
takes a share either. At build time it is closed (it takes as much of the product as it gives, which neither
solver can price), and each year's pass opens it. The ten is a setting of the method, not a fact; the example
counts every decade in which a way in is used, and none was.

**The year's pass** (`year_pass_with`, the last of `era::menu_at`'s passes). A row with a bill takes its plant
product for each unit it makes, in place of its stated plant hours, and its `plant` hours then hold the
interest alone: r times the bill's value at the decade before's prices. Keeping the interest in `Row.plant`
leaves `Row.labour` to the hand and tasks passes. A nature row (mine, forest, free, farm) takes its plant as
the product too; the product carries no atoms, so the row stays nature's. Rows with no bill keep their stated
plant hours, counted (below). Where a good of a bill or a stock had no price the decade before, the row is
held for that decade, counted, never priced at nought: it keeps its stated plant hours and takes no product,
as with plant off, and the carry demands no product for its growth. (Until the batch that landed this page,
a held row was priced out, its interest infinite. With the real bills that closed a cycle for good: the
crushing bill is of concrete and steel, steel is made of crushed ore, and a row priced out in 1750 left its
product without a price the decade after, so iron and steel stayed unmade to 2050 and the needs ran to
infinity. The carry, demanding the held rows' product, left it short as well.)

**The durable table** (`DURABLE`). Rows that already take their plant's wear as inputs gain only the interest
on the stock behind that wear, never a second wear: r times each durable input's amount times its life in
years, at the decade before's prices. Every life is its writer's, cited by file and line at the hooks'
commit; a test checks that each entry still finds its rows, so a writer renamed or rewritten breaks a test
and not a number. A row the table holds takes no bill even if one is given (the example counts any set aside),
so no plant is charged both ways.

| entry | the stock | life, years | its writer |
|---|---|---|---|
| steam engine | its boiler and its body | 25 | machines.rs :427-428, :433, :456-457 |
| internal combustion engine | its body | 0.75 (petrol), 2.5 (diesel): estimated | machines.rs :463-468 |
| dynamo, motor | wire, iron, magnet, insulation, frame | 20 | machines.rs :513 |
| water wheel and turbine | the machine | 30 | machines.rs :550, :556, :577 |
| windmill and wind turbine | the frame; the canvas | 30; 10 | machines.rs :582, :584 |
| implement | the implement | 3 (hardness / 1,500 MPa)^0.5, half if brittle | machines.rs :405-406 |
| track | rails; sleepers; ballast | min(the rail's life, 30); 15 oak, 50 concrete, 40 steel; 30 | carriage.rs :42, :53, :66-67, :72 |
| road surface | macadam, setts, tarmac, concrete | 3, 20, 10, 50: estimated | carriage.rs :97-100 |
| railway wagon | the wagon | 30 | carriage.rs :122-123, :148 |
| cart | the cart | 10 | carriage.rs :122-123, :160 |
| lorry | the lorry | 10: estimated | carriage.rs :161 |
| ship | the ship | 25 | carriage.rs :188-189, :233 |
| aeroplane | the aeroplane | 20 | carriage.rs :254, :291 |

The three estimates, each because its writer gives a life in hours, kilometres or tonnes and no use a year:

- the internal combustion engines' 3,000 and 10,000 hours become years at the 4,000 hours a year that the
  same writer states for the stationary steam engine and for dynamos and motors;
- a road's life in millions of tonnes carried becomes years at the settings' traffic over a way,
  `p.traffic_mt`, a million tonnes a year, the traffic `write_track` states for track;
- the lorry's literal of ten times 50,000 km is read, in the doc's own pattern of years times kilometres a
  year, as ten years.

Left out of the table, each for its reason:

- a lamp's bulb: its life is in hours and no use a year is stated, and at any use its life is about a year, so
  the stock behind a unit of light is about one year's wear;
- the flame lamps' brass and glass: no life is stated;
- an edge cutting wood and a machining tool: a wear a year or a kilogram is stated, the stock behind it is not;
- boilers, pipes and vessels as such: they are the stock of the rows that take them, and a steam engine's
  boiler is in the table through the engine;
- the canal's cut and the earth road: no life (an earth road is mended, five hours a metre);
- timber's renewals in `materials.rs`: a material's own, read where the material is built in.

**The reader for labour** (`charge`). The convention as one public function: what a bill whose value at the
prices is V hours (its goods at the prices and its building hours, for each unit of the row's good made a
year) and whose life is L years costs each unit of the row's good, at a rate r and a least size's factor f
(one or more):

- the product taken, f units of `prod:plant:<key>`, whose cost at the prices is f V / L (the wear, goods);
- the interest, f r V hours (a price only).

So a unit pays (r + 1/L) of the bill. A value, life, rate or factor that is not a number never makes the
charge nought: the interest is then infinite, and the row cannot be chosen. `bill_value` gives V from a bill's
goods by key and any prices; `product_value` gives the same from the product's price (L times it), and a test
holds the two equal. The labour piece calls `charge` for the machines it adds for tasks that a person's time
sets; the engines that sell work for tasks that physics sets by energy carry their wear already and are the
durable table's. This split rests on a decision of 11 December about two ways machines come, made in planning
this round and not by the designer, who may overrule it.

## Interest, the annuity and what interest can do (worked here)

(r + 1/L) charges interest on the whole bill for its whole life. The annuity, which charges it on what is
still owed, is smaller. For one case, at r = 0.06 over 30 years:

- (r + 1/L) = 0.06 + 1/30 = 0.093 of the bill a year;
- the annuity, r / (1 - (1 + r)^-L) = 0.06 / (1 - 1.06^-30) = 0.06 / 0.826 = 0.073 of the bill a year.

So (r + 1/L) charges about 28 per cent more than the annuity at a 30-year life. It is the simpler rule, and the
one the route agreed; the gap is worth remembering when matter's prices are set beside the core's.

Charged as goods, interest would overstate the metal: a bill charged at (r + 1/L) in goods takes 1 + r L
times its wear, 1 + 0.06 x 30 = 2.8 times at a 30-year life. Hence wear as goods and interest as a price.

How far interest alone can move a price, with the annuity: the charge on a plant of life L, against its wear
alone, is L r / (1 - (1 + r)^-L), which is 1.60 at r = 0.05 over 20 years and 3.18 at r = 0.10 over 30 years.
A row whose plant is as large as its labour then moves by (1 + 1.60) / 2 = 1.30 and (1 + 3.18) / 2 = 2.09
times. So interest moves plant-heavy goods by about 1.3 to 2.1 times; it cannot make ten or thirty.

## The carry and its accounting

`history::run_with` threads the carry from decade to decade (the hooks' contract). Plant's part keeps, for
every row with a bill or of the durable table, the plant standing, S, in units of the row's activity it can
serve. In a decade that runs at X:

- the plant in use, min(S, X), is renewed through the product (or the durable inputs) as it wears, so it is
  in the quantities already;
- what stands idle, max(0, S - X), wears 1/L a year with nothing renewing it;
- the new plant is max(0, X - S), built over the next decade: for a row with a bill, X - S times the row's
  output a unit times the least size's factor times L units of the product (its goods and its building
  hours); for a durable row, its stock's goods, each its amount times its life;
- so S' = X + max(0, S - X) (1 - 1/L)^10.

**One decade late.** The carry's `extra_demand` sees only the decade before: a decade's own activities reach
it after that decade is solved (the hooks' contract, chosen so that the carry never runs inside the year's
search for its rents). So the new plant a decade's growth needs is built in the decade after, spread over its
ten years. 1750 starts with what it needs (S = X). A steady activity adds no new plant after its first
decade, and a test holds that, together with growth building exactly (X - S) L units and idle plant not built
again in full.

**The durable rows are carried too.** That goes a step past the brief, on purpose: growth of rail traffic
needs new track and wagons, and growth of power new engines and boilers, whether or not a bill is written for
them. Their new stock is demanded as its own goods (boilers, ships and aeroplanes as products; rails, wagons'
iron and sleepers as materials). A fault this leaves: `history::materials_used`, which examples/history.rs
counts for iron and steel a head, reads only rows that take materials, not a final demand, so the durable
carry's metal demanded directly is not in that count. `examples/plant.rs` prints it beside, as "+carried".

## Least size and its damping

Where a row's output in the decade before was under one least works, the plant it takes a unit rises to the
least size over that output. The factor is lagged a decade and damped: each decade it moves half the way to
its target, in the logarithm (`LEAST_DAMPING`, a setting of the method, not a fact). Written before the run:
a row that made nothing in the decade before enters at one least works, with no rise (a factor of one); at a
step, and at a run's first decade, there is no output to measure and no rise. A least size of nought is no
least size.

What the test bills show (test values, with least works of 100 to 10,000 tonnes a year): the rule fights
itself. A row that the logit gives a sliver of a good (a deep or rich ore mined in grams) is charged a whole
least works for it, its price rises a million or a billion times, it makes nothing the next decade, enters
again at one least works with no rise, makes a sliver, and so on: 99 to 383 rows turn back each decade, at
both rates; the ones printed each decade are mines of ores the region barely uses (a rich volcanic sulphide
ore at 50, 300 and 850 m, say). Goods made only in such slivers become absurdly dear: in 1850, crucible steel
of 0.8 per cent carbon rose about ten billion times, and deep platinum and nickel ores a billion to a trillion
times in the run at r = 0.06, which that decade caught at the top of a swing (at r = 0.12 the same ores rose
about twofold). The median good made rose 1.08 times in 1850 and 1.31 times in 1950, against 1.0000 and
1.0002 with no least size. It fights the rents too: the rents' rounds average 53 a decade against 44 with
plant off, and in some decades rise from 36 to 98 (1960) or to the cap of 150 (2030), where with no least size
they stay near the run's own (43 a decade). This is the rule as written in a closed region, not damped harder
to hide it. Two readings of it are for the batch with the real bills: whether the
real least sizes are small enough for the region's slivers (a works of the 1750s was small), and whether a
least size belongs with trade (`Opts.abroad`), since a region that needs a few kilograms of a thing buys them.

## A step's fixed point

A step has no decade before. `era::step_prices` (the hooks') prices the step with every switch off, then the
step's year's menu at those prices, again and again at its own prices, until no price moves by more than a
millionth of itself (at most 50 rounds; both settings of the method). That is the fixed point
p = Ap + wl + (r + 1/L)Kp, the recursion's convergence at a rate. `principles::prices` stays era-off, since the
bridge to the game's content calls it. Rounds to settle, every step from 1750 to 2000:

| bills | r = 0.05 | r = 0.06 | r = 0.10 | r = 0.12 |
|---|---|---|---|---|
| the stub's (the durable table alone) | 2 | 2 | 2 | 2 |
| test values, with or without least sizes | 5 | 5 | 5 or 6 | 5 or 6 |

A test holds the identity row by row: at the fixed point, each good's chosen row priced again with its interest
at the fixed point's own prices is the good's price to a millionth, at r = 0.05 and 0.10, at 1850 and 1950.

## What was measured

All on the generic endowment of Earth, in the work profile, matter's crate alone. Every ratio rests on rows
nobody has yet read against a source (that check lands separately).

`cargo run --profile work -p isostate-matter --example plant -- --bills test --out DIR` prints all of it.

**Rows.** 21,768 rows; the durable table holds 563 of them (18 steam engines, 6 internal combustion engines,
90 dynamos, 90 motors, 20 water wheels and turbines, 3 mills, 28 implements, 204 rows of track, 4 roads, 34
wagons, 20 carts, 15 lorries, 18 ships, 13 aeroplanes). With the stub's bills no row has a bill; with the test
bills 882 do. The share of the run's hours resting on stated plant hours is the same with plant on as off on
this branch (0.126 in 1750, 0.083 in 1850, 0.094 in 1950, 0.064 in 2000); with the test bills it falls to
0.105, 0.062, 0.070 and 0.052. That mixed state, some rows charging plant as goods and most still as hours,
is reported, not hidden: the real bills decide how much of it goes.

**Prices, the durable table's interest alone (the stub's bills), on / off, at r = 0.06 and 0.12:**

| good | 1850 | 1950 |
|---|---|---|
| a metre of concrete road | 3.85, 6.70 | 3.16, 5.34 |
| electricity | | 1.93, 3.87 |
| a tonne carried a kilometre by sea | 1.78, 2.45 | 1.68, 2.32 |
| oxygen | | 1.45, 2.38 |
| a metre of track (10 to 25 t axles) | 1.32 to 1.40, 1.64 to 1.79 | 1.24 to 1.27, 1.48 to 1.53 |
| a metre of setts road | 1.35, 1.70 | 1.19, 1.37 |
| a tonne carried a kilometre by rail | 1.19, 1.38 | 1.24, 1.48 |
| a MJ of work from an electric motor | | 1.23, 1.71 |
| heat at 1,400 to 2,200 C | | 1.10, 1.31 |
| the median good made | 1.0000, 1.0000 | 1.0013, 1.0026 |

The concrete road's 3.85 is 1 + 0.06 x 50, nearly all of its price being its 50-year stock; at the core's
hurdle of 0.12 it is 6.7. Electricity nearly doubles in 1950 because its engines and dynamos are most of its
cost. These are inside the 1.3 to 2.1 times interest can give, except where a life is long and the stock is
nearly all of the price.

**Iron and steel a head, kg** (history's count of what rows build in; with plant on, at r = 0.06, the
"+carried" metal of the durable carry beside it):

| year | history's ruler | off | on | +carried |
|---|---|---|---|---|
| 1750 | 5 | 3.84 | 3.93 | 0.00 |
| 1800 | 24 | 4.55 | 4.65 | 0.17 |
| 1850 | 110 | 8.19 | 8.22 | 1.20 |
| 1900 | 240 | 11.54 | 11.47 | 2.70 |
| 1950 | 330 | 20.72 | 21.28 | 1.99 |
| 2000 | 250 | 50.17 | 50.52 | 0.41 |

At r = 0.12 the figures are within a kilogram of these. The ruler stays 4 to 20 times above the run: interest
on the durable plant moves iron by a few per cent and the carry of its stock by up to five kilograms a head
(1880). The bills are what can move it, and they are the next piece's.

**New plant the carry adds** (iron and steel in it, tonnes a decade, at r = 0.06, each for a decade's growth
and built in the decade after): from the durable table, 235 tonnes for the 1760s' growth, about 5,000 for the
1840s' and the 1850s', 16,000 to 34,000 a decade from 1860 to 1910 (the railways and the steamers), and 3,400
to 21,800 after 1950. From the test bills (test values, no least size): 47 to 7,100 tonnes a decade. The real
figure is the batch's to read with the real bills.

**With the real bills (the landing batch, 14 December 2026).** `--example plant` on the generic endowment
with data/plant.toml's bills: 1,400 rows take a bill's product, 563 the durable table's interest. A step
settles in 5 to 7 rounds at every rate. Iron and steel a head with plant on at r = 0.06, off first: 1850 8.19 to
9.19 (+0.89 carried), 1900 11.54 to 11.70 (+3.00), 1950 20.72 to 22.76 (+2.06), 2000 50.17 to 54.08. The
median good made rises 1.36 times in 1850 and 2.30 in 1950 (2.98 and 2.80 at r = 0.12). The least size
binds for 386 to 1,116 rows a decade and turns back for 150 to 520; goods made in slivers rise by up to 1e8
(tungsten in 1850, barite in 1950): the closed region's fault the page names below. The rents' rounds average
70 a decade (4 decades at the cap) against 44, and the run takes 2.2 times as long. The history run with plant
on still shows the recursion's books at 1.0: joint-output smelting rows of two ores (sedimentary exhalative
lead-zinc-silver, layered chromite-platinum) whose by-product's price the check sets beside the row's cost.

**Held a decade.** With the stub's bills, 0 to 72 rows a decade (72 in 1900) are held out for one decade
because a good of their stock had no price the decade before and has one now: a new material reaches the
durable rows a decade late, as new plant does.

**The rents.** With the stub's bills the rents' rounds average 44.5 a decade against 44.3 with plant off; the
interest does not fight them.

**The run's time.** `history::run` with plant off against `history::run_with` with plant on, timed the same
way, the lesser of two runs each, in wall time on a shared machine, at two sittings: 11.8 s against 14.1 s
(1.19 times) and 8.8 s against 11.4 s (1.29 times), for the 31 decades. The extra is the year's menu copied
each decade, the first decade's solve with every switch off, and the durable carry's demand.

## Left as hours

- The spatial programme keeps plant as hours: `sites_solve.rs` (its own mining table writes `r.plant`, :100-123
  and :190; its costs at :413) and `sites_lp.rs` (:398).
- The bench's hauls (`bench.rs` :165).
- Every row with no bill keeps its stated plant hours, which the real bills will shrink.

## What it means for the compile

- Plant as goods is the form the compile wants: a works' bill is goods the core can make and carry, with a
  life, and its interest is a price the core's rate can set (the core's `rail_hurdle` of 0.06 here; its
  `hurdle` of 0.12 is reported beside it, never set as a default).
- The way in is the recursion's, not the core's: a market that prices month by month from last month's prices
  never meets the cycle, since last month's price of the plant is always there.
- The carry is the core's step 5 in small: plant standing, built for growth, worn when idle. A plant keeping
  its fuel for life is step 5's, not this piece's.
- Least size, as written, needs trade beside it before it can be on in a closed region.

## Commands

- the tests: `cargo test --profile work -p isostate-matter` (`tests/plant.rs` holds seven, each played with
  plant on, every other switch off, and plant.rs's test values for bills: off is main's; atoms balance to 1e-9
  mole with plant goods counted and nature's rows stay nature's; the books balance to 1e-9 at the recursion's
  prices and the programme's; the two solvers agree, to 1e-5, on the year's menu with the interest in its
  hours, since the programme perturbs degenerate rows by 1e-7 of their scale; a step's fixed point settles at
  r = 0.05 and 0.10 and the identity holds row by row; the carry builds for growth and nothing for a steady
  activity; a bill that is not a number never makes a good free; every entry of the durable table finds its
  rows);
- the measure: `cargo run --profile work -p isostate-matter --example plant -- [--bills test] [--out DIR]`;
- a switch on in the history run: `cargo run --profile work -p isostate-matter --example history -- run --set p.era.plant=1`
  (its iron and steel a head are the example's to the third decimal);
- off is main's: `--example history -- run`, on this branch merged with main and on main itself, prints the same
  but for the seconds each decade took, and draws its six pictures the same to the byte.
