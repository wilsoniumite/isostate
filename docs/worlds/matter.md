# The matter world

Begun 15 December 2026 (README.md here says what a world is). Today's 30
goods, 7 land sectors and 51 methods, each as the matter model writes it:
its rows for 1750 with the hand pass on, compiled once into the core's own
keys and laid over the game's tree by name. It asks what the game becomes
when its cards are read from the world's physics and chemistry rather than
written by hand, and how far apart the two are. The design is
[../designs/matter-compile.md](../designs/matter-compile.md).

## The files

`data/worlds/matter/`, all written by the compile; none is edited by hand:

- `params.toml` lays `content.toml` over the tree (`tree.world`), reads
  `tasks.toml` for the tasks and sets the timber stock per square when
  the land is compiled. It reserves numbers for 500,000 works over the
  run. The capital orders table grows as they open.
- `content.toml`: each good's weight (its mass over grain's), base price and opening stock,
  each compiled method's labour, inputs, heat and capital; each land sector's
  alpha and A. A comment above every card names matter's row, its hours a unit,
  the share of those hours resting on estimates or fallbacks, the rows folded
  in for goods the world does not have, and its other outputs.
- `tasks.toml`: the game's `[tasks]`, its spread and every machine (`[[use]]`)
  copied as they stand, then one kind of task for each method, named by the
  method, with matter's split of its hours by class.
- `sidecar.toml`: what matter says of the world that today's keys cannot hold
  (other outputs, a plant's life and least size, the heat a method needs,
  deposits, mass not kept), one line each with the core piece whose key would
  take it. Read by nothing in a run.

The hand file, `crates/isostate-matter/data/hand.toml`, holds every choice:
matter's row for each method and sector, the goods each of the world's goods
stands for, the methods kept as today's with the reason, the chosen numbers
(wage 2.5 a month, margin 0.03, plant at 0.12 and 0.04 a year), and the land
measured in the game at the end of 1750. The compile:

    cargo run --profile work -p isostate-matter --example compile -- --out data/worlds/matter

`--only methods` or `--only land` writes one half over today's other.
`--prices today` keeps today's base prices. `--prices usual` costs the
goods at the size of a new works. `--hand FILE` reads a different set of
choices. These comparisons keep the game's opening stocks unless given
their own `--opening FILE`. `--gap FILE` saves the printed comparison.
The compile gives the same bytes every time and on any number of threads.
The test `the_world_is_what_the_compile_writes_now` (run with `--ignored`)
says when the world on disk is stale.

The full compile reads `crates/isostate-matter/data/opening.toml`. When
the cards change, compile once with the game's stocks, measure sales
on the gate's eight areas on each start and compile again. From the
repository root, with the planets available, run

    cargo run --profile work -p isostate-matter --example compile -- --opening game --out target/provisional
    cargo run --profile work -p isostate-core --example opening_sales -- --world target/provisional --out crates/isostate-matter/data/opening.toml --csv target/observations.csv
    cargo run --profile work -p isostate-matter --example compile -- --out data/worlds/matter

Add `--warmup target/warmup.csv` to the middle command to check the first
ten years with the new stocks. The table carries a fingerprint of both
sets of content and tasks and the world's parameters. The compiler refuses
a stale table. Comments, the two file paths and the stocks themselves can
change without affecting it. Remeasure after a change to the game's opening
rules or the planets too. The fingerprint cannot see those changes.

## How a card is written

- **Labour** is matter's hours for the row over 208, a worker-month, at the
  skill a method is found with (A0) and a new works of the usual size (K0):
  labour times A0 over 1.8, materials times A0 to the 0.35 over 1.1, heat
  times the root of A0 over 1.2, so that such a works uses what matter says.
- **Inputs**: a good the world has is taken as it is; one it lacks is folded
  through the row that makes it in 1750 (the hand file's, else the cheapest),
  down to the world's goods. Heat is folded to the fuel matter's heat rows burn
  and counted at the core's own heat values, timber's 1.0.
- **Units**: a good with atoms counts in kilograms; a made thing with none
  (an implement, a cloth) by the material its row takes; machinery 21.8 kg a
  unit, gas the methane of 1.2 units of coal, electricity 927.7 MJ, building
  the kilograms the game's own card puts in place.
- **Other outputs** are netted against an input of the card, else split off
  by their value at 1750, else dropped; each is a line of the sidecar.
- **Capital** is matter's bill for the plant, folded to the world's goods; the
  size of a new works (K0) stays today's.
- **Land**: farm and pasture take alpha from matter's rent, rent over rent and
  hours; the others keep today's. A is set so that the hands the game puts on
  a unit of land in 1750 make what matter says they make there:
  A = 208 (L/lam)^alpha / (hours f mult), with L/lam, f and mult measured.
  The world's grain is all the island's food: a basket of matter's foods by
  the diet of 1750 (see "Food", below), its cereal part matter's wheat.
- **Base prices** come from the cards' own cost recursion, the method of
  Leontief and Sraffa: inputs at their prices, heat at the cheapest fuel's,
  labour at the wage, plant at its charge, land at its share, grossed by the
  margin; a fixed point over all goods, and a good no method of 1750 makes
  priced by its first method. Since 16 December, the local value of timber
  includes the wait for the trees to grow (see “Standing wood” below).
  Base prices use the scale of an established works at the initial skill.
- **Opening stock** is the number of months the shops aim to keep, at
  their sales per resident in the first month. The core doubles the
  number on the card when it fills the shelves, so the compiler writes
  half this quantity as `stock0`.

Fourteen methods are kept as today's: services, the brewhouse and steam
brewery, the emporium, oil from coal, offices and care homes (matter has no
row for them); the steel rolling mill (the core's three iron rails a steel
rail); the carpenters, saw pit, steam sawmill and soap boilers (matter's rows
take wood straight from forest land and buy no timber, so they would buy
nothing of the woods); the engineering and electrical works (matter's top
layer, not a row).

## Written before the first run

Written on 15 December 2026, after the compile and before any run of the
world; arm (a) is the game, arm (d) this world, each on the gate's areas,
both starts, six families, to 2050.

What the compile says before anything is played: matter's 1750 is far richer
than the game's. A unit of grain takes 0.05 of the game's hours, iron 0.006,
coal 0.003, timber 0.005, cloth 0.25, wool 0.5; services, care, beer and
lumber are about the game's, being kept or nearly so. The land's A rises from
22 to 280 on the farm and from 14 to 3,280 in the woods. The level is
matter's, not history's: its coal at 0.18 hours a unit against the ruler's
0.12 near 1745 is close, but most of its hours rest on estimates.

So I expect:

- **The run.** It plays to 2050 on both starts without a failure. If one
  fails, the likeliest cause is a number in the core written for today's
  price level: stone's base price (0.0009) is below the ports' floor of 0.001.
- **The real wage in 1750** (in grain, at the year's own prices): 8 to 20
  times the game's. In a basket that holds services, 3 to 8 times.
- **Hands by group.** Goods are cheap and services are not, so the hands go
  to services and to carriage, whose cost a ton is unchanged while a ton of
  goods is worth far less.

  | year | land | pits | works | services and carriage |
  |---|---|---|---|---|
  | 1750 | 0.15 to 0.35 | 0.00 to 0.02 | 0.10 to 0.25 | 0.45 to 0.70 |
  | 1850 | 0.08 to 0.25 | 0.00 to 0.03 | 0.08 to 0.25 | 0.55 to 0.80 |
  | 1950 | 0.03 to 0.12 | 0.00 to 0.02 | 0.05 to 0.20 | 0.65 to 0.90 |

  In every year the land's share lower than the game's and services' higher.
- **The twelve standing facts against the game's:** the people of 1800, 1850
  and 1900 the same or more (no hunger, an income far above subsistence);
  the chained real wage over 1750, at 1850 and 1900, lower (a high start, and
  the gains of the ideas fall on goods already cheap while services, which
  the basket leans to, gain little); towns in 1900 fewer and the townsfolk's
  share higher (carriage dear against the goods it carries draws work to the
  towns where services are); railway in 1900 more (rails cost 0.004 of the
  game's hours) and the first railway the same year or earlier; work's share
  of income in 1850 and 1900 higher and land's in 1900 lower (the land's A
  is so large that rent is small beside the services' wages).
- **First years.** The coke furnace later than the game's or not before 1800
  (charcoal is cheap: wood at 0.005 of the game's hours); the steam engine
  later (pits and works are small and their labour is cheap); the railway
  the same or earlier.
- **Coal and iron a head** far above the game's, by the same factors as their
  cheapness, at least five times, from 1750.

The fault I expect most is not a failure but a world that does not move:
if goods are so cheap that the ideas' savings are worth little, the
inventions the game finds by profit may come late or not at all, and the
chained wage may stay near 1 to 1900.

## What was run

Run on 15 December 2026, the gate's eight areas, six families, both starts,
to 2050, after the prediction above was committed: (a) the game, (d) this
world (`--params data/worlds/matter/params.toml`). All 32 runs played to
2050; none failed. The game itself is unchanged: its sweeps on both starts
read every one of their 1,284 and 1,279 facts as before, and the colony's
check meets 12 of its 24 as before.

**The twelve facts** (means of the eight areas; settled, then landfall):

| fact | (a) settled | (d) settled | (a) landfall | (d) landfall |
|---|---|---|---|---|
| people, 1800 | 154,994 | 218,763 | 59,925 | 82,686 |
| people, 1850 | 226,185 | 237,331 | 223,377 | 292,560 |
| people, 1900 | 413,208 | 222,146 | 583,130 | 700,988 |
| chained real wage, 1850 over 1750 | 2.99 | 2.61 | 1.24 | 0.40 |
| the same, 1900 | 5.63 | 4.11 | 2.88 | 1.24 |
| towns, 1900 | 10.4 | 20.2 | 11.8 | 31.8 |
| townsfolk's share, 1900 | 0.433 | 0.294 | 0.405 | 0.308 |
| railway, 1900, km | 1,224 | 0 | 1,116 | 312 |
| first railway | 1838 | 2021 (7 of 8; one none) | 1848 | 1860 (3 of 8) |
| work's share of income, 1850 | 0.642 | 0.667 | 0.611 | 0.550 |
| the same, 1900 | 0.657 | 0.650 | 0.594 | 0.505 |
| land's share of income, 1900 | 0.162 | 0.122 | 0.163 | 0.132 |

The settled island's people fall from 1850 on, to 186,000 in 1950 and
85,000 in 2050 (the game: 713,000 and 572,000); landfall's grow as the
game's do. The written check meets 9 of 29 bands settled and 6 of 25 from
landfall.

**Hands by group** (share of employment in December, mean of the areas;
settled, then landfall; "carriage and the rest" is everyone neither on the
land, in the pits, in a works nor in services, offices and care):

| year | land | pits | works | services | carriage and the rest |
|---|---|---|---|---|---|
| 1750 (a) | 0.55, 0.43 | 0.05, 0.09 | 0.20, 0.17 | 0.11, 0.19 | 0.09, 0.12 |
| 1750 (d) | 0.31, 0.21 | 0.05, 0.10 | 0.24, 0.19 | 0.13, 0.29 | 0.29, 0.21 |
| 1850 (a) | 0.36, 0.43 | 0.12, 0.13 | 0.28, 0.24 | 0.19, 0.14 | 0.05, 0.07 |
| 1850 (d) | 0.31, 0.33 | 0.12, 0.07 | 0.02, 0.07 | 0.33, 0.21 | 0.22, 0.32 |
| 1950 (a) | 0.19, 0.20 | 0.11, 0.13 | 0.25, 0.24 | 0.37, 0.36 | 0.08, 0.07 |
| 1950 (d) | 0.18, 0.29 | 0.11, 0.09 | 0.03, 0.02 | 0.46, 0.27 | 0.22, 0.33 |

The carters' own share of hands in 1900 is 0.26 settled and 0.30 from
landfall, against 0.06 and 0.05 in the game.

**The wage in grain** (a month's wage over grain's price, 1760): 27.5
against the game's 4.8 settled, 42 against 8.8 from landfall: five to six
times the game's.

**Prices over the wage**, settled: grain 0.048 of a month's wage in 1750
against the game's 0.21, iron 1.0 against 5.2, coal 0.044 against 0.87,
machinery 10 against 486, rails 1.5 against 134; services 9.4 against 1.7,
lumber 12 against 1.1, chemicals 10 against 2.7. The goods matter writes
are cheap; the goods of the methods kept as today's are dear beside them.

**Coal and iron a head a year**, settled: coal 13.6 units in 1750 against
1.5, 100 against 19 in 1900; iron 0.002 against 0.045 in 1750, 20 against
0.9 in 1900.

**First years** (median of the areas): the coke furnace's tenth of the iron
1777 against 1788 settled, 1776 against 1770 from landfall; the engine
works' 1827 against 1823 and 1790 against 1810; the mule and power loom's
1830 against 1782 and 1798 against 1782; the hot blast's 2009 (one area)
against 1853 settled.

### Against the prediction

- The run: as written, no failure.
- The wage in grain: five to six times the game's, not 8 to 20. Missed.
- Hands: the land's share lower than the game's in 1750, as written, but
  not after 1850 (0.31 against 0.36, then about the game's); the works'
  share falls to 0.02 to 0.07 from 1850 where I wrote 0.08 to 0.25; services
  with carriage 0.42 in 1750 (I wrote 0.45 to 0.70), 0.55 in 1850 and 0.68
  in 1950, inside. Carriage came as written; the works' collapse I did not
  see.
- The twelve: the people of 1800 more, as written; of 1900 fewer settled
  (wrong) and more from landfall (right). The chained wage lower, as written.
  Towns more and the townsfolk's share lower: both the wrong way. Railway
  none and late: the wrong way. Work's share higher in 1850 settled only;
  land's lower in 1900, as written.
- First years: the coke furnace not later but about the game's; the engine
  works about the game's settled and earlier from landfall. Wrong both.
- Coal a head far above the game's from 1750, as written; iron below it in
  1750 and far above from 1800.
- Not said, and should have been: the pasture's alpha is 0.188, below
  0.2 (the farm's 0.464 is inside 0.2 to 0.6). The prediction was written
  from the world as compiled, but I read the alphas from an earlier compile
  (0.231) before two mends of the hand file moved the pasture's rent.
  Printed, not clipped.

### What I traced

The world is not a richer game but another one, for one reason the gap
table shows: matter's goods cost 0.002 to 0.05 of the game's hours, while
carrying a ton costs what it always did. A good worth little a ton pays
little to carry, so carriage takes a quarter to a third of the hands, towns
multiply and stay small (the carts from a district to its market cost what
its people earn), and a good is made near where it is used.

The works' collapse after 1800 follows one chain, seen on area 7 settled:
the saw pits (a method kept as today's) stand with capacity and no hands
from 1750, and lumber opens at 24 times its base price and stays dear; the
millwright, whose card matter writes with timber framing, takes lumber, so
no machinery is made on area 7 before 1900; the railway's idea waits on
60,000 units of machinery made, so no railway comes. A saw pit there
expects hundreds of times its plant back a year (a millwright 8 to 12
times) and still hires nobody:
why it does not work is the first fault to read in the core (where it
stands: `econ.rs`, a works' hands by its margin and the merchants' take).

The settled island's falling people come with this: no railway, no
machinery to speak of, and a quarter of the hands carting.

The gap table's causes I expect switch-played's decomposition to find
heaviest: the level of matter's hours (most resting on estimates), then
the kept methods priced at today's hours beside matter's.

## Food (15 December 2026)

The game's grain is all the island's food in every rule of the core: a
ration is a ration of food, famine a want of food, farms make it. Until
today the compile costed a unit of it as matter's wheat alone, its field
work by plough and sickle. Now it is costed as a diet, read from sources
and kept in matter's data (`crates/isostate-matter/data/diet.toml`, every
number with its table and page, or marked estimated with why):

- **The diet by period**, calories a head a day by food: England and Wales
  in 1700, 1750, 1800 and 1850 (Floud, Fogel, Harris and Hong's Estimate A
  as Harris, Floud and Hong corrected it in 2015), working families of the
  1890s (Oddy, 1970), the nation in 1909/13 (Harris, Floud and Hong's
  Appendix 1) and food eaten at home in 1965 (the National Food Survey).
  In 1750: bread grains 27 per cent of the calories, barley, oats and
  pulses 31, potatoes 3, meat 22, dairy 12, sugar 3, the rest 2. By the
  1890s a working family took 57 per cent from bread and flour, 11 from
  meat and 11 from sugar.
- **Calories, not spending**, because a unit of grain is a quantity eaten,
  and prices are what the compile writes, not what it reads (in the 1890s
  meat was 11 per cent of the calories and 29 of the food money).
- **One basket, of 1750.** The compile reads all of matter at 1750, and the
  core's grain is one good with one land card. The diet's later change is
  mostly what richer people buy; a card that moved with it would put that
  into what a farm makes. The later periods go to the sidecar, for the
  content's era table when there is one.
- **The island's own foods**: cereals, potatoes, meat and dairy at their
  shares among themselves (sugar, wine and spirits came from abroad). A
  unit is 49.2 Mcal, 18.1 kg of wheat eaten as bread. Barley, oats, pulses
  and potatoes are grown as matter's wheat, calorie for calorie (matter has
  none of them); mutton by the sheep's row, beef, pork and lard by the
  dairy cow's (matter has no pig); milk, cheese and butter as milk. The
  animals' hay is matter's row at 3 t a hectare, since its cheapest in 1750
  is 12 t, which no meadow of the time gave.

**What it does to the card**: a unit of grain takes 8.26 hours and 5.58
of rent, where wheat alone took 3.19 and 2.76 (the game: 59.9); the farm's
alpha 0.403 (0.464; the game 0.280), its A 93.5 (280; the game 22); the
base price 0.166 (0.072; today 1.0). Meat is 23 per cent of the calories
and 62 per cent of the hours.

**What it does to the world** (the gate's eight areas, six families, both
starts, to 2050: the game, the world before and after; 48 runs, none
failed):

| | the game | wheat alone | the diet |
|---|---|---|---|
| grain in hours, 1750, settled | 44 | 10 | 20 |
| the same, 1900 | 9.0 | 2.6 | 10.7 |
| the same, 2050 | 2.3 | 0.8 | 11.6 |
| grain in hours, 1750, landfall | 19 | 3.3 | 7.2 |
| hands on the land, 1750, settled | 0.55 | 0.31 | 0.39 |
| the same, 1900 | 0.29 | 0.26 | 0.43 |
| hands on the land, 1750, landfall | 0.43 | 0.21 | 0.25 |
| carters' share of hands, 1900, settled | 0.06 | 0.25 | 0.23 |
| the same, landfall | 0.05 | 0.29 | 0.25 |
| people, settled, 1850 | 226,000 | 237,000 | 349,000 |
| the same, 1950 | 703,000 | 212,000 | 580,000 |
| the same, 2050 | 560,000 | 89,000 | 487,000 |
| people, landfall, 2050 | 1,590,000 | 1,622,000 | 1,125,000 |
| grain made a head a month, 1750, settled | 1.25 | 4.1 | 2.4 |
| famine years 1901-2050, settled | 0.1 | 0.4 | 6.5 |
| the same, landfall | 0 | 10.6 | 19.2 |

Grain is twice as dear in hours as it was, and half the game's in 1750;
more hands work the land, though still fewer than the game's in 1750. The
settled island's people no longer fall from 1850: they rise to 1950 and
fall to 2050 as the game's do. The carters' share hardly moves: carriage is
still four times the game's, for goods other than food are still cheap.
Late in the run the island meets its land: grain's price in hours stops
falling after 1850, famine years rise from 1900 on both starts, and the
landfall island ends with fewer people than the game's. What holds the
farm back after 1850 is not traced here; on landfall grain's dearness late
in the run was there with wheat alone too.

## The workshops, 16 December 2026

The smithy used to take 81 seconds to make 7.26 kg of tools. Two things went
wrong. The metal carried the hours of putting it into a building. Then the
hand pass inferred the whole job from moving the metal and keeping the books.
It lost even the hours the smith had been given. Now the workshop sets the
hours and the hand pass shares them out. An implement's life divides the
metal and the labour alike. A tonne of tools takes the same work however
many years of service that tonne gives.

| Method | kg a unit | Hours a unit before | Hours a unit now | Hours a tonne now |
|---|---:|---:|---:|---:|
| Smithy | 7.26 | 0.0225 | 29.3435 | 4,042 |
| Edge-tool works | 7.26 | 0.0225 | 29.3435 | 4,042 |
| Tool factory | 7.26 | 0.0225 | 1.5950 | 220 |
| Millwright | 21.8 | 1.4117 | 6.6620 | 306 |
| Engine works | 21.8 | 1.4204 | 7.8391 | 360 |
| Machine shop | 21.8 | 1.4202 | 8.3854 | 385 |

These are the card's hours, including the work folded into it. Other goods
bought by the workshop carry their own hours. The base price of tools rises
from 0.02773 to 0.391 and machinery from 0.5895 to 0.6796. The game has 8 and
70. It still uses its own cards.

The [source and arithmetic](../../crates/isostate-matter/data/machines.toml)
are estimates for the island. The US Commissioner of Labor's *Hand and Machine
Labor* (1898), [units 256 and 261](https://fraser.stlouisfed.org/files/docs/publications/dol/ar_laborcomm/ar_laborcomm_1898_vol1.pdf#page=42),
gives an axe for the woodcutting edge and a mattock for the implement.
The [hand observation](https://fraser.stlouisfed.org/files/docs/publications/dol/ar_laborcomm/ar_laborcomm_1898_vol2.pdf#page=576)
was one mattock scaled to a dozen. It cannot tell us the spread among smithies
or how much faster an edge-tool works was. The two share a rate until we have
better evidence. For machinery we take only the moulding, hammering and welding
of [unit 391's anvils](https://fraser.stlouisfed.org/files/docs/publications/dol/ar_laborcomm/ar_laborcomm_1898_vol2.pdf#page=804)
as guides to shaping parts. Cutting and fitting have their own hours.

The factory's hammer takes 0.683 MJ at the shaft per unit of tools.
The compound engine must supply 0.686 MJ because preparing its coal takes
power too. The same calculation raises the coal power station's input from
23.85 to 23.99 units of coal per unit of electricity. The station itself is
still carried in the game's capital bill.

## Standing wood, 16 December 2026

By 2050, on the eight settled islands after the workshop change, 278
railway lines had waited at least ten years. On 275 of them the timber
alone still to come exceeded the allowance for opening a line. Of those,
272 could pay for the next month's order at the prices at year's end.

A full square held 16,000 units of wood. At 29 kg a unit on 400 hectares,
that is 1.16 tonnes to the hectare. Matter allows a woodcutter to take
five tonnes a hectare **each year**. These two measures cannot describe
the same wood. The [hand file](../../crates/isostate-matter/data/hand.toml)
now gives a stock of 118.57 air-dry tonnes a hectare, from the six plots
of ash, birch and oak aged at least thirty in the Forestry Commission's
[table 58](https://cdn.forestresearch.gov.uk/2022/02/fcrfr_1960.pdf#page=220).
That is an estimate for a fully stocked square. Land use and cover reduce
it. At half cover on a site that can carry full cover the existing rule
grows 4.15 tonnes a hectare a year before managed woodland. We left the
timber salvaged when land is cleared alone. That timber goes into the
town's store without hiring a woodcutter.

Felling takes 0.232 hours per unit as before. Waiting for the wood to grow
and bringing it to a road also cost something. For the base price we use
[Clark's estimate for English fuelwood in 1700–49](https://www.econ.ucdavis.edu/faculty/gclark/papers/Agprice.pdf#page=12)
and his [farm wages for the same decades](https://www.econstor.eu/bitstream/10419/31320/1/50512257X.pdf#page=47).
The raw wood serves both fires and saw pits. This gives one unit the value
of 2.47 hours of wages and raises its base price from 0.003984 to 0.02972.
It includes rent. The core charges for the onward journey as before.

The same eight areas, six families, both starts, 1750 to 2050. “Prices”
includes the goods that use timber. The first two rows divide sales by
orders across all settled towns and months of the decade. The cover is the
mean fraction of potential on woodland and wild land.

| Measure | Before | Prices only | Stock only | Both |
|---|---:|---:|---:|---:|
| Timber orders filled in the 1750s | 41.87% | 99.50% | 98.46% | 97.70% |
| Timber orders filled in the 1840s | 0.20% | 0.33% | 96.44% | 95.68% |
| Settled cover in 1850 | 19.7% | 17.5% | 50.7% | 48.5% |
| Settled islands with open track by 2050 | 2 | 4 | 8 | 8 |
| Landfall islands with open track by 2050 | 2 | 7 | 8 | 8 |
| Lines at least ten years unfinished in 2050, settled | 278 | 80 | 0 | 0 |
| Same, landfall | 317 | 204 | 31 | 7 |
| Settled hands in works in 1900 | 2.33% | 11.87% | 16.71% | 17.02% |
| Settled carters in 1900 | 23.91% | 17.96% | 17.09% | 16.02% |
| Settled people in 1900 | 484,739 | 375,034 | 599,742 | 516,964 |
| Settled people in 2050 | 463,970 | 388,133 | 230,635 | 183,081 |

Stock accounts for most of the difference in railways. Prices alone buy
about thirty years. We keep the delivery estimate because a standing crop
ties up land for years and the wood at the road has already travelled.
The base price sets the starting price and the bounds within which the
market sets later prices. In the 2040s, 97.55% of settled
timber orders are filled. In 2050 cover is back to 94% of potential.

The earlier loss of people on the settled islands needs explaining. In
1900–24 there are already 12.5 births and 14.7 deaths per thousand a year
and food takes only 7% of spending on goods. Stone per head in 1900
almost doubles to 52.33, against 0.41 in the game. On landfall, area 39
has 46 years with a town short of food after 1900, against four with
stock alone. The other seven together have one such year with both changes.
Keep those two population questions apart. All these figures are for
the thirty-good experiment. The game still uses its own woods and prices.

## Paper and stone, 16 December 2026

**Paper.** The hand pass gave the paper mill a tanner's pit to mind.
It turned a written 13.605 hours of work for 9.07 kg of rag paper into
0.468 hours. The mill now has its own kind. The time taken to make paper
comes from the [two mill estimates](../../crates/isostate-matter/src/living.rs).
The division of the remaining work after the haul and the books is still an
estimate, four parts tending to one part judgement.

For the vat, combine [eight people at Saltoun in the 1790s](https://era.ed.ac.uk/server/api/core/bitstreams/e8f9cf26-0f4c-4eca-b349-76ef667b532b/content#page=80),
[a twelve-hour day](https://www.cambridge.org/core/journals/continuity-and-change/article/industriousness-and-its-discontents-wages-workloads-and-the-mechanisation-of-papermaking-17501820/11F76A7BA85B44C5A97DDEC863E35A5A)
and [111.1 lb a day at a busy British vat](https://libraetd.lib.virginia.edu/downloads/ns0647295?filename=VanHoose_Michael_2023_Dissertation.pdf#page=116).
That comes to 1.905 worker-hours per kg, or 17.28 per unit. The day is
taken from French practice and the output from an estimate for 1804.
No one mill supplied all three figures.

For machine paper the [US census for 1909](https://www2.census.gov/library/publications/decennial/1910/volume-10/volume-10-p6.pdf#page=73)
counts 75,978 wage earners in paper and pulp. At [the most common week
of 60 hours](https://www2.census.gov/library/publications/decennial/1910/volume-10/volume-10-p6.pdf#page=76)
for 52 weeks, divided by [4,216,708 tons of paper](https://www2.census.gov/library/publications/decennial/1910/volume-10/volume-10-p6.pdf#page=82),
that is 0.062 hours per kg, taking a ton as 2,000 lb. The census includes
other grades and pulp sold separately. It is also late for the first
paper machines.

**Stone.** A mason was paid the time it took to mix the ingredients.
For dressed limestone, the [Erie Canal estimate for lock faces](https://upload.wikimedia.org/wikipedia/commons/0/0d/Engineering_News_1888-12-08-_Vol_20_%28IA_sim_enr_1888-12-08_20%29.pdf#page=8)
gives half a cubic yard cut or three laid in a twelve-hour day. That is
36.62 hours for a cubic metre both cut and laid, 15.26 hours a tonne at
2,400 kg per cubic metre. This excludes quarrying and transport. A carved
façade or the rough backing to a lock face would take different work.

The [cost of a cubic yard of brickwork in a small reservoir](https://upload.wikimedia.org/wikipedia/commons/b/ba/Rural_water_supply_-_a_practical_handbook_on_the_supply_of_water_%26_construction_of_waterworks_for_small_country_districts_%28IA_b2810755x%29.pdf#page=97)
allows five hours each for bricklayer and labourer. With the density
of the cement brickwork in the [materials file](../../crates/isostate-matter/data/materials.toml),
that is 6.54 hours a tonne. The existing card comes to 7.00 including
the other work folded into it. We left both brickwork rows alone.

The cards include making the goods for which this world has no market.
One unit weighs 9.07 kg for paper. The masons put 50.97 kg in place.

| Hours including the work folded in | Before, per unit | Now, per unit | Before, per tonne | Now, per tonne |
|---|---:|---:|---:|---:|
| Rag paper | 6.4889 | 23.2989 | 715 | 2,569 |
| Machine paper | 0.5777 | 0.6215 | 63.7 | 68.5 |
| Dressed stone | 0.2380 | 0.8371 | 4.67 | 16.42 |

**What the islands made.** Each column uses the same eight areas, both
starts, six families and the game's rules to 2050. “Before” includes the
timber changes. The share of paper made by machine is pooled by volume.
Output is monthly per 1,000 people, averaged over areas and years.
All rows cover 1850–1900.

| Measure | Game | Before | Paper alone | Paper and stone |
|---|---:|---:|---:|---:|
| Paper, settled | 29 | 326 | 51 | 46 |
| Made by machine, settled | 99.8% | 15.1% | 74.1% | 63.8% |
| Paper, landfall | 21 | 663 | 496 | 559 |
| Made by machine, landfall | 99.8% | 50.0% | 87.6% | 87.0% |
| Masons, settled | 71 | 24,828 | 25,297 | 6,165 |
| Bricklayers in lime mortar, settled | 76 | 12,409 | 15,149 | 24,753 |
| All building, settled | 284 | 50,400 | 51,563 | 49,545 |
| Stone, settled | 484 | 57,674 | 60,106 | 43,924 |

The price of building work starts at 0.01111 against 0.006654 before.
Bricklayers now set it. On the settled islands the fall in the masons'
work is largely made up by brickwork. Shelter still takes about a fifth
of household spending on goods. The volume bought with that fifth needs
a separate test. The mill still grows flax for paper when rags would
have come from used linen. We have no market for rags here.

On landfall area 39, a town goes short of food in 46 years after 1900
before these changes, in 13 after paper and in one after both. Area 4
goes from none to 24 such years. The results are sensitive to changes far
from food. The game still uses its own cards.

## Pottery and glass, 16 December 2026

A kiln roof needs tiles. It was buying them at the price of household
pottery. Counting them with bricks keeps the weight of the roof and lets
the potter charge for the work of making a dinner service. Nine bills for
plant change. The change to tiles alone is measured below.

| Works | Earlier hours per tonne | Now | What the estimate counts |
|---|---:|---:|---|
| Country pottery | 26 | 475 | A redware shop making pots, jars and dishes |
| Pottery manufactory | 94 | 649 | Plain creamware with separate biscuit and glaze firings |
| Glass cone | 118 | 1,452 | Vessels and windows at a forest glasshouse |
| Sheet glass works | 66 | 119 | Blowing and flattening cylinders |
| Tank glass furnace | 66 | 119 | The same work after the melt |

These are hours on the card, including the work of inputs made on the
premises. The records give the labour of parts of that work. The
[rows](../../crates/isostate-matter/src/needs.rs) give the sums and their
assumptions. In particular, labour per tonne depends on what the shop
sold. A tonne of pitchers and a tonne of cups take quite different work.

- **Country ware.** [The Indiana return of 1820, table 6.1](https://www.academia.edu/4223135/_An_Exceedingly_Industrious_Race_of_People_Investigations_at_the_Harmonist_Redware_Kiln_Site_Posey_County_Indiana)
  gives two people at Rising Sun and 22 tons of clay a year. Assume
  3,000 hours each, short tons and a weight of clay halfway between the
  wet and dry weights below. This gives 455 hours per finished tonne.
- **Creamware.** [Dingler, 1826, pp. 45–51](https://dingler.bbaw.de/articles/ar022009.html)
  describes a Staffordshire shop working through 4½ tons of clay a week.
  Count 23 people on paste, forming and firing. Leave out six decorating
  and one carting. At six twelve-hour days and 1,709 kg of shaped clay
  per tonne sold, this gives 619 hours. If the account weighed dry clay
  it gives 477. The [modern mass balance, figure 3.7](https://bureau-industrial-transformation.jrc.ec.europa.eu/sites/default/files/2019-11/cer_bref_0807.pdf#page=154)
  supplies both weights as estimates. The game's cream-coloured ware used
  to take the body and heat of porcelain. It now takes ordinary fired clay
  as a stand-in for the flint body, with another firing and its wear.
  Both potteries deduct the 5.4 hours a tonne already in the kiln row.
- **Forest glass.** [Gerber and others, pp. 233–239](https://www.academia.edu/36090927/Court_P%C3%A2turage_de_lEnvers_Volume_2)
  reconstruct a glasshouse of 1699–1714. Take 15 people on ten openings,
  a twelve-hour day and 135 kg of saleable glass. One or two people per
  opening and 120 to 150 kg a day give a wide range, 800 to 2,000 hours
  a tonne. The middle assumptions give 1,333. Offcuts can be melted again.
- **Sheet glass.** The [US labour survey, pp. 159–164](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0441_1927.pdf#page=163)
  gives 0.709 boxes of single-strength glass per worker-hour by the hand
  process. At [58.64 lb a box, p. 24](https://www.finance.senate.gov/wp-content/uploads/media/doc/71PrtGlass.pdf#page=28)
  the work after melting is 53 hours per tonne. Blowing stays manual with a
  continuous tank. The two methods still share a melt
  row, so the economy of a continuous furnace remains to be measured.

Matter also has [porcelain](https://alt.kahlaporzellan.com/fileadmin/website/media/download/KAHLA_150_Jahre_Porzellan_Geschichte.pdf#page=22)
and [drinking glasses](https://fraser.stlouisfed.org/files/docs/publications/bls/bls_0441_1927.pdf#page=140)
in its household basket. The service life changes how much a household
buys each year. It does not divide the work on a kilogram sold. Industrial
glass and porcelain remain available for lamps and insulators.

For 1850–1900 the quantities below are monthly units per thousand people,
averaged over the eight islands of each start and the 51 years. Each unit
weighs 18.1 kg. The share made at the manufactory divides its mean output
by the mean for pottery. Hours of pay divide the price by the wage of the
island that year, with 208 hours to a working month.

| Measure | Game | Before | Tiles alone | Tiles and ware |
|---|---:|---:|---:|---:|
| Pottery, settled | 36 | 3,867 | 3,920 | 1,279 |
| Made at the manufactory, settled | 100% | 0.0% | 1.1% | 99.7% |
| Hours of pay for pottery, settled | 83 | 1.86 | 1.79 | 12.49 |
| Glass, settled | 14 | 4,120 | 4,210 | 3,903 |
| Hours of pay for glass, settled | 386 | 2.29 | 2.22 | 18.46 |
| Pottery, landfall | 26 | 2,479 | 2,888 | 929 |
| Made at the manufactory, landfall | 100% | 8.6% | 8.0% | 98.6% |
| Glass, landfall | 12 | 2,057 | 2,311 | 1,471 |

The later pottery now supplies most of the ware. It starts with more
hours per kilogram than the country potter but can learn as output grows.
The household in matter still gets the same service from a kilogram of
either. The records give different mixes of vessels, so the comparison
says little about the cost of the same dinner service in both places.
A single market still lets window glass replace glasses at table in the
thirty-good world. Once sheets arrive the cost of blowing other vessels
barely limits how much glass an island buys.

The averages conceal a remarkable pair of runs on area 39. The settled
island never opens a railway or a creamware works, yet reaches 1.70 million
people by 2050. The landfall island opens a railway in 1850 and falls from
1.04 million people in 1900 to 40,515 in 2050. In 68 of those years a town
goes short of food. Across the 150 years, 9.37% of person-months are in
towns below the food line. For 29% of those person-months filling every
order would have been enough. For 47% the shop has the stock but the
household order falls short. The remaining 23% face both problems.
Nearly all the exposure falls in 1951–2000. A count of years gives the
late shortages much the same weight as the earlier ones when the island
had far more people. These results belong to the thirty-good comparison.
The playing game keeps its own cards.

## What a shop opens with, 16 December 2026

A town bases its first prices on an established works. It still has to
build a small works and pay its full costs. At the usual starting size
labour costs 1.8 times as much per unit of output as at large scale,
materials 1.1 times and heat 1.2 times. Those differences belong in
the works' accounts. If we also put them into a base price they affect
the price limits faced by every buyer and seller for years to come.
The new calculation keeps the starting skill, the wage, the return and
wear on plant and the merchant's margin. Care homes already pay the
same labour per resident at all sizes. Correcting that alone takes
their base price from 3.812 to 2.162.

With that correction in place, moving the cost calculation from a
small works to a large one lowers the price of glass by 46.4% and care
by 2.2%. The seven land prices stand. The cards use exactly the same
hours and materials. Oil still comes from coal. An alternative quote
of 1.0 instead of 0.2247 changed oil's price limits but brought no oil
to the island. None of the eight settled areas produced any in either
trial. Both used the game's opening stocks.

### The first month

Begin with empty shops and take orders. Play the same month again
with each shop supplied for its orders. A town in area 11 on landfall
now ordered rails. Filling its shelves a second time let it buy the
rails too. Take the sales per resident, averaged over the eight areas
of each start and then over the two starts. This gives one table for
all the islands. A large settled island and a small colony count equally.

| Good | Old stock per head | New stock per head | Sales per head in year 10, settled | Sales per head in year 10, landfall |
|---|---:|---:|---:|---:|
| Grain | 2.60 | 4.217 | 2.069 | 3.205 |
| Timber | 0.90 | 2.193 | 3.010 | 7.956 |
| Stone | 0.12 | 134.693 | 3.461 | 19.394 |
| Clay | 0.06 | 0.01155 | 0.00716 | 0.02323 |
| Iron ore | 0.04 | 0.00266 | 0.00227 | 0.00879 |
| Coal | 0.06 | 3.078 | 0.909 | 1.622 |

Stocks here are the units actually on the shelves. Sales are per month.
The stock for a good that keeps is two months of the opening sales. The
ten years of warm-up play out with those stocks. Their last year is a
check on where the shops went from there.

Stone shows why it matters when one measures. At the opening price
the average customer buys 67 units in the first month. A year near
the end of warm-up sees much less stone sold. The same stock per head
can leave a town short. Only one area on one start wanted rails that
month. At the average stock it gets an eighth of what it ordered.
By month 120 all eight settled areas have over eight months of both
clay and ore on hand, measured against the shops' smoothed outflow.
Starting the shops closer to demand leaves the problem of a glut.

### A closed works keeps its number

The number of places in the works table proved more important than
several of the prices. In the first comparison we kept the game's
60,000 places. Six runs with the new opening stocks filled them all.
No works could open after that, even in a town with buyers and hands
to spare. In area 5 on landfall the last place went in 1917. The
island reached 2050 with 100,890 people and no railway. With 200,000
places it founded 140,489 works, opened a railway in 1943 and reached
3,308,830 people. Its 77 years with a town hungry after 1900 fell to
none. Nothing about the cost of a rail or the yield of a field changed.

| Landfall area | Table full at 60,000 | Years of hunger after 1900 | Table full at 200,000 | Years of hunger after 1900 |
|---|---:|---:|---:|---:|
| 5 | 1917 | 77 | Never | 0 |
| 4 | 1914 | 66 | 2028 | 3 |
| 39 | 1918 | 33 | 2018 | 10 |

The other five landfall areas had no such years in either trial.
The extra places can change the outcome in either direction. On
settled area 4 the count goes from two to eleven. With every version
of the cards, islands that never filled the smaller table kept the
same population, first railway and hunger counts in both trials.

The compiled world now has 500,000 places. Landfall area 4 used
229,602, area 39 used 246,582 and no other island used as many.
Against the run with 200,000 places every annual series agreed until
the year the smaller table filled, 2028 and 2018 respectively. The
other fourteen runs agreed throughout. Landfall finished with twelve
years of hunger after 1900, three on area 4 and nine on area 39.
The game's own limit stays at 60,000. The most it used was 8,948.

### The same islands with room to open

Eight areas of each start, with six families, through 2050. Each area
has equal weight. Before means the pottery and glass cards with the
old prices and stocks. The middle column changes the prices and the
last also sets stocks from sales. The comparison uses runs where
every works could open. All changes through 1900 precede even the
first limit of 60,000 in the runs with new stocks.

| Measure | Game | Before | New prices | New prices and stocks |
|---|---:|---:|---:|---:|
| Settled, carters in 1850 | 5.15% | 18.74% | 27.60% | 27.55% |
| Settled, hands at works in 1850 | 27.72% | 17.65% | 15.60% | 21.93% |
| Settled, stone per head in 1900 | 0.41 | 34.21 | 40.38 | 40.31 |
| Settled, baskets per head in 1900 | 8.40 | 58.50 | 57.36 | 51.93 |
| Settled, people in 1900 | 408,856 | 624,335 | 570,020 | 563,877 |
| Settled, people in 2050 | 559,615 | 387,313 | 226,362 | 233,574 |
| Settled, years of hunger after 1900 | 1 | 42 | 22 | 22 |
| Landfall, carters in 1850 | 6.29% | 25.50% | 27.63% | 28.72% |
| Landfall, hands at works in 1850 | 23.73% | 18.89% | 16.79% | 16.50% |
| Landfall, stone per head in 1900 | 0.55 | 39.58 | 33.96 | 30.28 |
| Landfall, baskets per head in 1900 | 7.43 | 45.81 | 40.20 | 39.94 |
| Landfall, people in 1900 | 560,024 | 885,656 | 1,054,495 | 1,028,033 |
| Landfall, people in 2050 | 1,589,522 | 1,347,346 | 1,370,957 | 1,575,834 |
| Landfall, years of hunger after 1900 | 0 | 21 | 65 | 12 |

Years of hunger are summed over the eight areas. A year counts once
per island if any town went hungry. The old opening stocks with the
new prices give the worst result of the three compiled worlds on
landfall. Measuring the stocks at those same prices takes 53 years
off that count. On settled islands the total holds at 22, although
the years and the places change.

All sixteen islands with the new stocks have a railway by 1951. On
landfall area 4 there are also forty lines unfinished for at least ten
years. The mean first year of rail is 1866 on settled islands and
1851 on landfall. Area 5 brings both means up by opening so late.

Three problems remain large. The island still buys enormous amounts
of stone. Carters still take over a tenth of the hands even in 2050.
And a unit of grain on landfall costs 7.62 hours of wages on average
in 1850–1900 and 16.40 in 2001–2050. In the game the same averages
are 14.27 and 2.61. Keeping the doors open has removed much of the
late hunger. Food still gets dearer. The [comparison of two ways of
harvesting wheat](../designs/matter-compile.md#two-ways-of-harvesting-the-same-wheat-16-december-2026)
asks what a farmer could save on one part of that bill.

## Bringing in the harvest, 16 December 2026

A horse reaper and thresher make a unit of food about 3% cheaper in
hours of wages. That is the mean effect on each start. The island
with the lowest share equipped on landfall sees very little
change. The one where food gets dearer has a reaper almost everywhere.

[Write the two trials](../designs/matter-compile.md#let-the-farms-choose)
and run each on the same eight areas, settled and landfall. Compare
them with the same years of the compiled world above, which still
has the game's general improvement for farm machinery. The dates of
discovery were identical across all three runs for each island. All
annual readings agreed until at least the year of discovery. No
tractor or combine was discovered in either trial.

| Start and equipment | Working the land | Hours for food | People in 1900 | Years of hunger |
|---|---:|---:|---:|---:|
| Settled, sickle | 30.11% | 9.49 | 554,649 | 12 |
| Settled, reaper | 29.78% | 9.19 | 557,060 | 11 |
| Settled, general improvement | 24.59% | 3.31 | 563,877 | 8 |
| Landfall, sickle | 34.26% | 15.06 | 1,023,523 | 14 |
| Landfall, reaper | 33.87% | 14.61 | 1,018,467 | 21 |
| Landfall, general improvement | 26.22% | 4.94 | 1,028,033 | 14 |

The first two columns are means for 1881–1900, giving each year
and each area the same weight. Take the share of employment in
farming, pasture and forestry together. For food take 208 times
the annual mean price of grain divided by the annual mean wage.
The last column counts years in 1770–1900 when at least one
established town got less than 82% of its food requirement in a
month. Sum over the eight areas.

The first sign of a machine in use came between one and 29 years
after discovery, looking each November and weighting towns by the
month's farm output. By November 1900 the share equipped averaged
87.5% on settled islands and 78.8% on landfall. Two landfalls never
passed half in any November. On area 4 the share equipped reached
15.3% at the end, though 47.4% would keep one up at the prices then
expected. On area 5 the two shares were 43.6% and 86.1%.

Food grew cheaper than with sickles on fifteen of the sixteen
islands. The exception was landfall 17. Here 99.4% were equipped
by the last November, yet the food unit cost an extra 0.71 hours
and there were ten hungry years against four. A monthly check
found 46 hungry months of established towns with reapers against
six with sickles. In every case the household order would have
sufficed if it had been filled. Wyrford accounts for nineteen of
the 46. At the end of 1865 it lost the fields that had grown
47,044 of its 48,487 units of grain that December. Most went to
Redgate. A machine on a field cannot settle who eats its crop.

Treat the island counts with care. Rounding just the productivity
gain and the machinery bill to fifteen significant figures gave
fourteen islands with cheaper food and twelve hungry years on
landfall 17. In both runs the saving was small beside that of the
game's general improvement. That grows with steelmaking and covers
a succession of machines. A change to
the harvest of one crop cannot stand in for all of them.

## A separate coke trade, 16 December 2026

A furnace can make its own coke or buy it. The [comparison](../designs/matter-compile.md#a-supplier-of-lump-coke)
counts the same coal, heat and labour either way at the size and
skill used for the bill. Buying means paying separately for the oven,
paying to move the coke and sometimes waiting for a delivery. Later
the oven has its own cost of working at scale. The furnace and the oven
can grow to quite different sizes.

Give both islands 31 goods and the same methods. Adding a known
trade changes which sites people consider for other works. In all
sixteen runs, going from thirty goods to 31 with no outside buyers
already changed the first year's figures. With the oven in both,
each pair agrees on every annual series through the discovery of
the cold blast coke furnace. Every pair first differs the next year.

| Start | Where coke is made | Iron per head 1881–1900 | Hours 1881–1900 | Iron per head 2031–50 | Hours 2031–50 |
|---|---|---:|---:|---:|---:|
| Settled | Inside | 3.30 | 5.37 | 5.01 | 1.96 |
| Settled | Separate | 2.30 | 5.97 | 4.50 | 2.21 |
| Landfall | Inside | 2.20 | 10.65 | 3.02 | 99.41 |
| Landfall | Separate | 1.81 | 16.57 | 2.52 | 138.05 |

Iron is in units of 18.1 kg per resident per month. Hours are
208 times the year's mean price over the year's mean wage. Each
area and each year counts equally.

With separate works the first coke and the first iron smelted
with it came in the same year on fifteen islands. On settled 17
the oven was a year ahead. On eleven islands the oven was at work
before the gasworks. Even without a buyer the ovens sometimes
tried a batch. Across all 301 years the most any island made in
that comparison was 38 loads, on landfall 5.

Buying coke made iron dearer on fourteen islands in 1881–1900
and ten in 2031–50. The landfall mean hides large differences.
On area 3 with separate works a unit cost 16 hours in 2050.
On area 5 it cost 492. On that island population fell from
3.08 million in 1985 to 511,000 in 2050. Area 4 went from
2.28 million in 1927 to 226,000. Each had sixteen years with
hunger after 1900, against none and one respectively when the
furnaces made their own coke. The busiest island had used
276,266 places for works out of 500,000. All sixteen had a
railway by 1877. Neither a full table nor the absence of rail
explains those two falls.

The trial leaves the thirty-good world as it was. The new chain
can open and keep going. Why the price of iron runs away on
some landfalls needs a closer look at the ore, the fuel and
what happens to their buyers.

## A stream for the edge-tool works

Run the following from the root, then use each of the four
`params.toml` files on both starts of area 7 through 1900 with
six families and the game's rules.

```
cargo run --profile work -p isostate-matter --example water_works -- --trial runs/water
```

`old` repeats the thirty-good island. `site` requires
[enough water power](../rules/works.md#sharing-a-stream) at
the old hours. The last two change the hours there as well.
All four keep the steel bill, opening stocks and other methods.

An American works took 20 hours 24 minutes to make a dozen grass
scythes in 1835. Four operations used water. See *Hand and Machine
Labor*, [unit 262, volume I, p. 230](https://fraser.stlouisfed.org/files/docs/publications/dol/ar_laborcomm/ar_laborcomm_1898_vol1.pdf#page=230)
and [volume II, pp. 1000–01](https://fraser.stlouisfed.org/files/docs/publications/dol/ar_laborcomm/ar_laborcomm_1898_vol2.pdf#page=578).
The return gives length but no weight. [Myrdal's Swedish
examples, pp. 11–14](https://www.su.se/download/18.11777a0b1993704a0586b52/1758028100524/MyrdalJ15J15_myrdal.pdf#page=7)
suggest about a kilogram for a blade that long. At that weight
(`kilogram`) the works takes 1.70 hours per kg. At 700 g
(`light`) it takes 2.43. Both estimates use a single implement
to stand for a whole trade.

| On landfall 7 through 1900 | First output | Share of tools made | Squares in use, summed over year ends | Of which over capacity |
|---|---:|---:|---:|---:|
| Old | 1770 | 3.87% | 2,873 | 2,381 |
| Requiring water | 1770 | 2.01% | 2,204 | 0 |
| Water and 1 kg | 1770 | 12.04% | 5,954 | 0 |
| Water and 700 g | 1770 | 4.02% | 3,687 | 0 |

In the first run 2,016 of the 2,873 observations were on dry
ground. Count a square once at each year end, however many works
share it. The limit held even as the works grew. In the 1 kg
case there were 1,328 instances of an existing works ending the
year with more capacity built or on order.

On settled 7, all four knew the method by 1797. Neither of the
first two opened such a works. The last two first made tools in
1800 and 1802 and supplied just 0.108% and 0.034% of tools
through 1900. The importance of the trade depends on much more
than the hours saved at the hammer.

## The furnace lining, 16 December 2026

Add [a kiln for firebrick](../designs/matter-compile.md) to the
coke trial. Both islands have the same 32 goods and the same
list of works. In one, five makers of iron and steel buy their
lining. An oven or gasworks also buys firebrick to build with.
In the comparison those works do the extra work themselves.
Each has its own opening prices and stocks, so the two histories
can part in 1750. Measure a load of iron as above.

| Start | Firebrick | Iron per head 1881–1900 | Hours 1881–1900 | Iron per head 2031–50 | Hours 2031–50 |
|---|---|---:|---:|---:|---:|
| Settled | Made inside | 2.19 | 11.19 | 4.22 | 3.76 |
| Settled | Bought | 2.45 | 5.01 | 4.42 | 2.16 |
| Landfall | Made inside | 1.76 | 16.16 | 3.07 | 99.31 |
| Landfall | Bought | 2.33 | 14.14 | 2.58 | 167.14 |

On fifteen islands the separate kiln made firebrick in 1750.
On landfall 5 it started in 1753. The eight landfalls together
went from fifteen years with hunger to ten in 1770–1900, and
from one to 73 in 1901–2050. Of those 73 years, 70 were on
area 4. The most places for works used on any island came to
275,781 out of 500,000.

### Oakham loses its ore

On landfall 4 with the separate kiln, the cold and hot blast
furnaces burning coke in Oakham made 32,913 loads of iron a
month in 1927. In 1928 they had capacity for 122,141 loads a
month and made less than one. The town could fill their orders
for coke, ore and stone. Almost no firebrick reached them. When
the lining came back the furnaces made over 32,000 loads a
month in both 1929 and 1930.

The mine had opened in 1834. In 1928 the town held over a
million loads of ore. The merchants ordered no more from the
pit that year. The men still on the books raised 23,300 loads
a month. In 1929 the mine raised 7,250 with 0.63 of a hand
on average. Below one hand the pit ceased to reserve its square.
The town took it at the end of 1929, in the first year of
slack work. The usual ten idle years before abandonment never
came into play. By 1931 the furnaces had their lining but no
ore. They made nothing. The island
still had over a million loads of ore on hand.

The island's population peaked at 2.67 million in 1941.
In 2050 it had 9,182 people, against 2.92 million with
firebrick made inside. The comparison from 1750 alone cannot
tell us how much of that fall came from the loss of one pit.

### What one more December buys

Take a copy of that island after December's work in 1929, before
the yearly review. In one copy let the town grow as usual. In a
second mark just that square as mine ground for the review. In a
third do so every December the pit still has its lease and the
town could take the site. Leave the workers, wages, stores,
machinery and random draws alone. The copy left alone repeats
every year's population and output of ore and iron to the
precision of the survey.

With the ground kept, the mine hired 18.86 hands in 1930 and
raised 79,545 loads a month. In 1931 Oakham made 62,050 loads
of iron a month. The island went on growing past three million
people. In the second copy the town took the pit at the end of
1955. In the third the pit closed after ten slack years at the
end of 1964. Even with the ground secure the last year's output
was under one load.

| Keep the ground | Peak year | Peak population | Population in 2050 | Years with hunger from 1929 |
|---|---:|---:|---:|---:|
| As usual | 1941 | 2,672,566 | 9,182 | 70 |
| December 1929 | 1957 | 3,104,966 | 17,103 | 69 |
| While leased | 1958 | 3,108,386 | 17,948 | 67 |

Taking the ground explains the loss of this supply in 1931.
Keeping it buys another generation. Look next at why it paid
so little to mine the ore still there. On landfall 5 with a
separate oven, following the [shortage of iron](../designs/iron-supply.md)
leads all the way back to orders for ordinary bricks.

## Two kinds of iron, 16 December 2026

[Give wrought iron a market of its own](../designs/matter-compile.md)
alongside coke and firebrick. Keep all 33 goods in both runs. With
the irons pooled the finery can still open and put bars in store.
No works orders them separately. With the irons apart the bloomery
and finery supply the smiths and the builders of new ironworks.

### What the smith charges

Hours of wages for a unit of tools, averaged over 1881–1900 on
each island. Give the eight islands of each start equal weight.

| Start | Iron market | Mean hours | Median hours | Years with hunger 1770–1900 | Years with hunger 1901–2050 |
|---|---|---:|---:|---:|---:|
| Settled | Pooled | 14.13 | 9.45 | 7 | 12 |
| Settled | Separate | 13.32 | 6.08 | 5 | 26 |
| Landfall | Pooled | 27.09 | 3.92 | 7 | 57 |
| Landfall | Separate | 102.34 | 1.44 | 3 | 71 |

On ten of the sixteen islands tools became cheaper. On landfall 39
the price rose from 70.46 hours to 715.54. That one island is
enough to turn the mean for the landfalls. The figures for hunger
are sums of island years. Area 4 accounts for 54 of the 57 late
years on landfall with pooled iron and 69 of the 71 with the
markets apart.

### Where the first bar comes from

The first forge's building bill calls for bars. The opening can
provide works already built and stock on hand.
The island still guarantees a maker of `iron`, which now means
cast iron. It makes no such promise for bars. Count a trade as
under way when it averages at least a load a month for a year.
With two irons the finery reached that mark between 1761 and
1849. On landfall 4 the bloomery reached it in 1825, the smiths
in 1837 and the finery in 1849. With one iron the smiths reached
it in 1781.

The split also leaves some old uses of `iron` in place. The
household price of implements, the names read by discoveries and
the rails made by works with their own refining still refer to
the old good. Before making this the usual world, try providing
the tools and bars that founding a works actually takes and
check each of those uses.

### The first three bloomeries on landfall 4

With the irons apart, Larkness starts the warm-up with a smithy,
a charcoal furnace and 0.352 loads of bars. The smiths use up the
bars in October 1740. In February 1745 three bloomeries make
0.0215 loads between them from ore brought ashore. The builders
have received lumber and a little lime, with both irons still
entirely on order. The game lets a works start in proportion to
the value of plant delivered, even with an essential part
missing. By May 1746 the ore is gone too.

With one iron Penport opens a pit on cell 383 in 1777. The town
builds over it after 1786, when 0.63 hands raised 65 loads of ore
a month. The island raises none in 1787–1834. With two irons
Stonewell opens the first pit on cell 272 in 1822. In 1833 it
raises 431 loads a month with 0.90 hands. That is its tenth year
running below one hand, so it closes. The town builds over its
successor on 271 after 1837, when 0.52 hands raised 454 loads
a month.

With one iron the smiths reach a load a month in 1781–87, then
fall short for fifty years. With two they reach it in 1837 and
fall short again. They keep it up through 1850 from 1838 with
one iron and from 1840 with two.

## Does a larger works need less limestone?

Try the [fixed ingredients](../designs/matter-compile.md#keeping-the-ingredients-fixed)
at the Solvay works, with coke, firebrick, crushed limestone and
calcium carbonate all sold separately. Run the eight islands of
each start to 1900 with six families. Read the carbonate used by
that method in the works accounts, since the glasshouses buy the
same good.

On area 7 in 1900, making a 16.3 kg load of soda takes 8.52 kg
of calcium carbonate settled and 8.26 kg on landfall. The fixed
bill asks for 15.39342 kg. In all 350 island years making at
least one load under that rule the amount used per load comes
within 0.000002 kg of the bill.

The table gives medians across the eight islands in 1900.
Count a works as making soda at one load a year. Take the
carbonate per load over the islands making it. The price
and household purchases cover the whole chemicals trade.

| Start | Bill | Islands making Solvay soda | kg carbonate per load | Solvay share of chemicals | Hours for a load of chemicals | kg bought by households per head |
|---|---|---:|---:|---:|---:|---:|
| Settled | Usual | 6 | 10.57 | 22% | 2.37 | 279 |
| Settled | Fixed | 6 | 15.39 | 13% | 2.87 | 257 |
| Landfall | Usual | 8 | 8.31 | 89% | 0.72 | 829 |
| Landfall | Fixed | 5 | 15.39 | 53% | 0.97 | 551 |

On landfalls 33, 5 and 17 the fixed works have all made soda
by 1900 and all three have stopped that year. On settled 33
and 4 neither version makes any and the printed annual figures
agree throughout. Chemicals cost more on twelve of the sixteen
islands. The median change in price across the pairs is a rise
of 12%.

Fixing the ingredient keeps a large works from saving half
the stone. It still leaves households buying bulk chemicals
as soap. It also leaves discovery in the island's hands.
Landfall 7 makes its first Solvay soda in 1852. The date of
1870 on the row in matter is no bar to finding it earlier.

## A machine the island knows and never builds, 16 December 2026

Add [mule spinning with hand weaving](../designs/matter-compile.md#learning-a-further-method)
to the cloth trade. Keep the existing mill that drives the
looms too. In a second run ask for `experience = 1e30` on
the mule so that the island never learns it. The two sets
of opening orders and the records of the warm-up agreed
to the byte.

All sixteen islands learnt the mule, between 1759 and 1815.
None used it by 2050. All sixteen made cloth at the powered
mill. Even an unused idea changes the comparison. The first
annual differences appeared between the year the idea was
found and two years later. Cloth was cheaper on nine islands
and dearer on seven in 1881–1900. No cloth from a mule
explains those changes.

### Can anyone afford the mill?

On settled 7, between learning the mule in 1775 and learning
the powered mill in 1815, the founders had 550 occasions to
consider a site in a town. Only 41 offered a surplus after
rent. None of those was within the town's means. Even the
best return was 4.90% against the 12% required. The families
did no better. Machinery accounted for a median 96.7% of
the cost of putting up the works. By 1818 the powered mill,
with the same cost of plant per unit of capacity and less
labour per load, offered 23.03%.

Try the mule with the usual size `K0` set to 150 loads a
month in place of 2,335. Now the first successful offer comes
in 1855 and production begins in 1856. At its best, in 1858,
it makes just under 1% of the island's cloth.

That first offer was for 1,485 loads a month, already above
the old minimum of 934. Hold its site, output capacity, rent,
prices and skill fixed. Restoring the old scale in the costs
alone raises labour from 1.04 to 1.66 and wool from 0.48
to 0.52 a load. The expected return goes from 12.62% to
−10.98%. Changing the usual size changes both the smallest
works and what a works of any size must pay to make a load.

## When a bar of soap reaches the shops

Add the [soap works](../designs/matter-compile.md#a-trade-that-starts-with-an-invention)
and try them four ways. Use the same plant and fixed recipe each
time. Take a new survey of the opening sales for each basket. The
older good, chemicals, stands for both the industrial alkali and soap
for the home.

| What counts towards wares | Islands making bars by 1900 | First year different from the first row |
|---|---:|---|
| Chemicals alone | 9 | — |
| Chemicals, and bars once known | 16 | The year after discovery |
| Chemicals and bars from the opening | 16 | 1750 |
| Bars alone from the opening | 16 | 1750 |

Each row covers the eight islands on both starts. In the first two
rows the new method was found between 1802 and 1849. All 1,187
annual records through the year of discovery agreed on the printed
figures, counting a missing share as zero. In the second row, actual
output took another one to four years. In the last two rows the
households had set aside money for the bar even in the warm-up.
That changes the whole course of the island before the method is
known.

The four shop trials tell us how much buyers took home.
Count each year by the number of people buying in it.
These are the medians across the sixteen runs, in kilograms
a head a year in 1891–1900.

| On offer as wares | Bars bought | Mixed chemicals bought |
|---|---:|---:|
| Chemicals alone | 0 | 1,253 |
| Chemicals, and bars once known | 1.20 | 1,646 |
| Chemicals and bars from the opening | 2.17 | 941 |
| Bars alone from the opening | 13.80 | 0 |

When both are on offer a household can meet its demand for
wares by bringing home more than a tonne of the industrial
ingredient a head a year. Selling bars alone still leaves a
range from less than 4 grams to 57 kg.

### When a buyer asks for soap alone

In [the washing example](../designs/matter-compile.md#soap-for-washing-at-home)
on settled 7, the island learnt to make the bar in 1840.
The first sale came in 1843. With the larger share for
washing, buyers first got nine tenths of their order in
1846. On landfall 7 the corresponding years were 1826,
1827 and 1830.

| Purchases per resident per year, 1891–1900 | Settled | Landfall |
|---|---:|---:|
| Bars, kg, with one point for washing | 4.23 | 4.42 |
| Bars, kg, with two points for washing | 5.19 | 5.23 |
| Cloth those households could wash, kg, at two points | 223 | 225 |

These are means of the ten annual figures. Purchases include
landlords and families. The cloth row counts ordinary households
alone. In the comparison without a budget for washing, nobody
bought a bar, yet on landfall the works made 16,101 kg by 1900.
A founder can try the smallest works even when no orders have
come in.

With a separate allowance for washing, fifteen of the sixteen
runs learnt to boil soap by 1900. In those fifteen the first
sale followed one to five years later. All fifteen filled
nine tenths of a year's orders at least once with either
allowance. Taking the mean of the ten annual figures in
1891–1900 in each run, the median purchase was 3.90 kg a
head at one point and 4.76 kg at two. With no allowance
fourteen made some soap and nobody bought any.

The sixteenth, settled 3, learnt the method in 2012. With two
points for washing, the first sale came in 2016 and purchases
reached 4.85 kg a head in 2050.

## The first smith in a world with 36 goods

Put the [coke ovens](#a-separate-coke-trade-16-december-2026), firebrick, bar iron,
crushed limestone, calcium carbonate and hard soap in the same
world. Add the spinning mule as another way of making cloth.
Keep the recipe fixed at the soap works and the ammonia soda
works. This gives 36 goods, 58 methods and seven land sectors.

Compare the usual equipment with the [clay shaft, brick clamp and
lighter spinning mill](../designs/matter-compile.md#trying-a-different-bill-for-the-same-works)
together. Take a new survey of opening sales for each set of
bills. Play each with the usual rule for building a works and
again with `works.plant_parts`, where the works waits for
each material. Count an industry as established here if output
averages at least a load a month over 1891–1900.

| Bills | Builder waits for each part | Ore | Bars | Bricks | Tools | Cast iron | Machinery |
|---|---|---:|---:|---:|---:|---:|---:|
| Usual | No | 16 | 16 | 16 | 16 | 16 | 16 |
| Lighter | No | 16 | 16 | 16 | 16 | 16 | 16 |
| Usual | Yes | 0 | 0 | 2 | 0 | 0 | 0 |
| Lighter | Yes | 16 | 16 | 16 | 16 | 0 | 0 |

All sixteen runs with the lighter bills and a wait for each
part made ore, bars, bricks and tools at that rate in at least
one year after 1850. Thirteen did so in all fifty years.
No firebrick, cast iron or machinery came out in the last
decade. Breaking the circle for the smith still leaves another
at the foundry.

In the first row alone, one island used the spinning mule.
Settled 4 made cloth that way from 1860 to 1875, at most
1.36% of its cloth in 1868. The share over those sixteen
years was 0.34%. Changing all three bills and opening stocks
together leaves the cost of the spinning mill only one of
several possible reasons for the change.

### Where to put the first hammers

Carry the last row of the previous table through 2050.
All sixteen starts still make at least a load of both bars
and tools a month in some year after 1900. None does so
for firebrick, broken limestone, lime or cast iron. Waiting
longer does not get the foundry started.

Keep the same 36 goods. Add the [lighter stack, stone mill
and field kiln](../designs/matter-compile.md#the-first-cast-iron).
The 33-good world could buy stone for its lime and iron.
Here both the kiln and the furnace need broken limestone.
The building bill of the stamp mill includes lime, iron
and steel. Try a [yard of hand breakers](../designs/matter-compile.md#a-pair-of-hammers-before-the-first-stamp-mill).
Keep the same least size and charge the full weight of
stone to both yards. Measure opening stocks afresh for
each world. Count starts averaging a load a month over
1891–1900 as before.

| Additions to the lighter bills | Firebrick | Broken stone | Lime | Cast iron | Steel | Machinery |
|---|---:|---:|---:|---:|---:|---:|
| Stack and mill for clay | 10 | 0 | 0 | 0 | 0 | 0 |
| Also the field kiln | 13 | 0 | 0 | 0 | 0 | 0 |
| Also the full weight of stone at the stamp mill | 12 | 0 | 0 | 0 | 0 | 0 |
| Two hammers in place of the stamps | 16 | 16 | 16 | 16 | 16 | 14 |
| Hammers and a fresh shaft at every firing | 16 | 16 | 16 | 16 | 15 | 15 |

The hand breaker costs more per load at the start, 0.005785
against 0.002266. The island can buy the tools. On landfall
4 annual output reached a load a month of bars in 1837,
lime in 1838 and both tools and cast iron in 1839. The
first machinery reached that rate in 1897. Landfall 39
still had none by 1900.

The last row fixes the bloomery's material inputs and adds
[14 kg of clay for each kg of bar](../designs/matter-compile.md#repairing-a-shaft-between-firings).
Without hand breaking, even the smallest allowance for repairs
left the furnace without limestone. In twelve replays on
islands 4 and 7 the quantities of extra clay bought agreed
with the three recipes to within 0.000002 kg per kg of bar
in every year that made at least one load.

These comparisons allow a fraction of a working stack.
A steelworks can also save iron as its productivity rises.
Count the metal it buys before accepting its output.

### How much iron went into the steel?

Take the fourth row of the previous table. In settled and
landfall starts on islands 4 and 7, compare each steelworks'
orders filled with its output. Count years making at least
one load by that method. Across the four histories the
converters bought less than a kilogram of cast iron per kg
of steel in 100 of 126 such years. For the crucibles it was
298 of 333 years with less than a kilogram of bars per kg.
Across those years the converter bought 0.435 kg per kg of
steel and the crucible works bought 0.419 kg.

The source of the saving is the fall in material per unit
as a works grows more productive. Keep the two [steel
recipes](../../crates/isostate-matter/src/materials.rs)
fixed. The converter now buys 1.045 kg of cast iron per kg
of steel and the crucible works 0.9939 kg of bars. The
crucible recipe also adds carbon. The change to the bill
reaches actual purchases. Both rates hold to within 0.000001
kg per kg across all 454 qualifying years in the second trial.

To repeat that comparison, add `--fixed-inputs bessemer`
and `--fixed-inputs crucible_steel`. Then use the same
option for `bloomery`, `charcoal_furnace` and `coke_furnace`
as well. Keep the same hammers and no extra clay at the
shaft. Measure opening stocks afresh for each set of prices.

| Further fixed recipes | Ore | Bars | Cast iron | Steel | Machinery |
|---|---:|---:|---:|---:|---:|
| None | 1,296,624 | 10,102 | 876,398 | 1,940,257 | 48,271 |
| Both steelworks | 1,967,995 | 35,466 | 1,271,770 | 935,176 | 219,436 |
| Also the three iron works | 2,118,417 | 40,800 | 1,108,947 | 710,427 | 204,157 |

Each entry is the median across sixteen starts of mean
monthly output in loads over 1891–1900. All sixteen still
make steel at a load a month or more in all three trials.
Each column takes its own median. For a material balance
use the purchases of the individual works as above.

### When did the island learn to drive the stamps?

Keep the hammers and give each island the same new method
for [driving the stamps](../designs/matter-compile.md#learning-to-use-the-stamp-mill).
Use the fourth row of the hand breaking comparison, before
fixing the five iron and steel recipes. Set the quantity of
broken stone at which the yearly chance of discovery reaches
half its maximum in three different ways.

| Quantity | Islands that learnt by 1900 | First discoveries | Used stamps | Still broke stone by hand |
|---|---:|---|---:|---:|
| Beyond reach | 0 | – | 0 | 16 |
| One year's output in the warm-up | 13 | 1750–1763 | 12 | 9 |
| A year at full capacity, 136,440 loads | 16 | 1755–1889 | 14 | 8 |

The last two columns count islands averaging at least a load
a month by that method over 1891–1900. In the last row six
islands used both methods. Landfalls 4 and 39 learnt to drive
the stamps but neither used them by 1900. Both made less
than a tenth of a load of machinery a month in that decade.

In the middle row the three islands that missed the discovery
had made no broken stone in the warm-up. All three drew the
fallback quantity of 10¹⁸ loads. Landfall 7 went on to break
about 262 million loads by hand. With the last rule, an island
can learn from the work it does after the game begins.

All three trials had identical opening sales. Up to the year
before each discovery the annual figures agreed with the
first row on every island.
