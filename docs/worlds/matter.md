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

- `params.toml`: lays `content.toml` over the tree (`tree.world`) and reads
  `tasks.toml` for the tasks.
- `content.toml`: each good's weight (its mass over grain's) and base price;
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

`--only methods` or `--only land` writes one half over today's other;
`--prices today` keeps today's base prices; `--gap` prints the gap table
alone. The compile gives the same bytes every time and on any number of
threads; the test `the_world_is_what_the_compile_writes_now` (run with
`--ignored`) says when the world on disk is stale.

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
  The world's grain is all the island's food; matter's row is wheat for bread.
- **Base prices** come from the cards' own cost recursion, the method of
  Leontief and Sraffa: inputs at their prices, heat at the cheapest fuel's,
  labour at the wage, plant at its charge, land at its share, grossed by the
  margin; a fixed point over all goods, and a good no method of 1750 makes
  priced by its first method.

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
