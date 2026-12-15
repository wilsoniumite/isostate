# Matter's hauling by hand, from physics

Written on 11 December 2026, for the route's task margin (`matter-route.md`, "The task margin"). The route
gives each of matter's methods its labour as done by hand about 1750, split into the five classes of the
game's table of tasks: haul, tend, clerk, judge and presence. This page is the first class. On 11 December
she asked for it in so many words ("that hauling breakdown is what I want"), and the route puts it so:
hauling's hours are the tonnes a process moves, lifts and breaks for each unit it makes, at what a person
does by hand in an hour. Lean ore hauls more than rich ore, and a process with more slag or more fuel hauls
more.

**Asleep.** It lands behind `p.era.hand` (`matter-era.md`). Nothing reads it until the hand pass
(`tasks::hand_pass`, the tending piece's) does, so with the switch off, and on, matter prints what it printed
before: the history run on the generic endowment gives the same table, decade by decade, with the switch on as
off (only its timings differ).

## What was built

`src/hauling.rs` fills the hooks' `haul_hours(m, d, pr) -> Vec<f64>`, whose signature is unchanged: each
row's hours of haul for one unit of its main good, a side table beside the menu's rows. Multiply by the row's
output of its main good to have them for a unit of the row's activity, as `tasks::split` wants them (the
stub's comment said divide; the era page says multiply, and is right). Beside it:

- `breakdown`, the same hours in their parts (filling, wheeling over the lead, the charge handled again,
  breaking at the face, putting underground, overburden) with the tonnes behind each and the hours that rest
  on an estimate;
- `chain`, the whole chain's haul of every good: the cost recursion of Leontief and Sraffa, with haul hours in
  place of hours, along the rows the prices choose, a row's joint products sharing its haul by their value at
  those prices; and `ore_chain` and `along_ore`, the same along one ore's own mine, crush and dressing rows;
- `lift_mj`, a side table of what the templates' structures lift into place (below);
- `is_fluid` and `solid_waste_kg`, the two rules a reader will want to check.

The rates are in `data/handwork.toml`, each number on a line with its source and its arithmetic, committed
before any run read them. The example `cargo run --profile work -p isostate-matter --example hauling` prints
everything below; `tests/hauling.rs` holds the rules.

### The rules

- **What is hauled.** Every input and output with atoms, each moved once over its kind's lead inside the
  works: filled into a barrow and wheeled. A tonne that passes from one row to the next is taken out of the
  one and into the other, so it is counted at each. Energy carries no mass at the row that uses it: a fuel and
  its ash are hauled by the furnace row that burns it, so a row that buys heat hauls no coal; its coal shows
  in its whole chain. Products (a metre of bridge, a tonne-km) carry none either.
- **Fluids are not hauled**: air and water, the ore of a well, a brine and the sea, the minerals of a gas or a
  brine and crude oil, any compound that is a gas or a liquid at 25 C, any element that is not a solid there.
  On Earth's menu that is 74 goods, among them the acids, the light hydrocarbons, the industrial gases,
  mercury and bromine.
- **The solid part of a waste.** In a hot row (one that takes heat, or works at 100 C or more) hydrogen,
  carbon, nitrogen, oxygen, sulfur, the halogens, the noble gases and anything boiling below the row's
  temperature leave as gas; every other element stays as its oxide: ash and slag. In a cold row the waste is
  all solid but for the fluids the row took in. So a dressing row's tailings are its input less its output,
  and a furnace row's flue gas is never hauled. Waste "built into" a structure was hauled in as the material
  it is, and is not hauled again.
- **At the face.** Coal is hewn; rock is bored and blasted, at hours a tonne that rise geometrically with the
  ore's mean Mohs hardness between limestone's and granite's; loose ground (placers, bogs, sands, clays,
  laterites, bauxite) is dug with the shovel alone. A crush or a dressing row's breaking is its Bond's-law
  work, bought as energy, and is not counted again.
- **Underground**, the ore is put to the pit bottom over the putting lead. **Open pits** fill and wheel their
  overburden to the tip.

**One boundary** rests on the matter session's decision of 11 December, not hers, and she may overrule it:
lifting and pumping are bought as work from muscle or engines, so haul counts no lift; were it overruled,
haul would add the lift's hours, and the labour piece would stop the work input from counting the winding too.

### The rates and their sources

All read in full on 11 December 2026 in the Internet Archive's text of each book.

| rate | value | source |
|---|---|---|
| filling a tonne into barrows | 0.43 h | Rankine, *Manual of Civil Engineering* (1862), art. 194: a shoveller does 20 cubic yards of sand or 16 of clay a day; their weights, p. 317; a ten-hour day, as his *Applied Mechanics* (1858, art. 695) reckons shovelling and wheeling. Gillespie's trials (*Road-Making*, 1853, pp. 127-128) give 0.27 to 0.34 h |
| wheeling on the level | 12.8 h a tonne-km | Rankine (1862), art. 194: a wheeler goes 100 to 120 feet and back while one barrow is filled. Gillespie (1853, p. 128): 9.3 to 11.9 |
| putting underground | 16.9 h a tonne-km | Bald, *Coal Trade of Scotland* (1812), pp. 133-137: a bearer carries 170 lb 280 yards to the pit bottom thirty times in ten hours |
| the putting lead | 122 m | Galloway, *History of Coal Mining* (1882), pp. 84-85: a pit worked the coal within 200 yards of its shaft; the mean distance over that disc. The same for every band of depth, estimated |
| hewing coal | 1.89 h a tonne (2.31 until 15 December 2026, `matter-coal-price.md`) | Holland, *Fossil Fuel* (1835), about p. 300, quoting the pitmen's Appeal of 1826: twelve corves a day; Galloway, *Annals* (1898), p. 468: a day of six or seven hours; Galloway, *History of Coal Mining* (1882), p. 211: the corf of those years carried five or six cwt (the *Annals*' p. 178 gives the corf of about 1700, 4.5 cwt, which the rate first took) |
| boring and blasting rock | 0.28 h a tonne (limestone) to 1.35 (granite) | Rankine (1862), art. 207: a man's day of jumping, 500 to 700 cylindrical inches in limestone, 100 to 150 in granite; a pound of powder to 38.2 inches of hole; 10,000 times its weight of rock loosened. Half the hole charged and a ten-hour day are estimated |
| quarrying stone by wedges | 1.90 h a tonne, a check | Gauthey, through Rankine (1862), art. 207: 0.4 of a man's day a cubic yard |
| stripping, open pits | 1.36 t a tonne of ore | Peele, *Mining Engineers' Handbook* (1918), the Mesabi's pits: 65 feet of overburden on 36 of ore |
| the lead inside a works | 24.4 m (48.8 for furnaces, structures, buildings and ways) | one stage of the barrow, Gillespie (1853), p. 157; that a stage is a works' lead is estimated |
| re-handlings | 1 for furnaces | Percy, *Iron and Steel* (1864), pp. 484-486: the charge barrowed to the furnace top. Kilns, clamps and ovens: estimated |

Spalling and cobbing are described by Pryce (*Mineralogia Cornubiensis*, 1778) but no rate was found, so that
check is not made; quarries' and placers' stripping and the leads inside works are estimates, said so on their
lines.

## What was measured

Earth's generic endowment (deposits.rs's, not a played area), every switch off. Haul is one class of five:
wherever a figure of all the labour is set beside it, haul is a part of it.

**Hand haul hours a tonne, at the row and along the whole chain**, against matter's hours today (labour and
plant at the row, and the good's price in hours):

| good | haul at the row | of which | haul, whole chain, 1750 | matter today, row / chain |
|---|---|---|---|---|
| coal at the pit, underground, 50 m | 5.11 | fill 0.43, wheel 0.31, hew 2.31, put 2.06 | 5.18 | 1.55 / 1.60 |
| coal, washed (the mineral) | 1.94 | | 11.29 | 0.39 / 3.63 |
| ironstone of the coal measures at the pit, 50 m | 3.20 | break 0.39, put 2.06 | 3.26 | 1.55 / 1.60 |
| banded iron ore at the pit, 50 m | 3.01 | break 1.26, overburden 1.01 | 3.03 | 0.15 / 0.17 |
| limestone at the quarry | 1.12 | break 0.31 | 1.14 | 0.12 / 0.13 |
| fireclay and kaolin at the pit | 0.82 | dug, no breaking | 0.82 | 0.12 / 0.13 |
| copper concentrate (chalcopyrite) | 47.95 | | 48.61 | 32.30 / 85.25 |
| tin concentrate (cassiterite) | 82.48 | | 219.97 | 55.56 / 244.78 |

At 1900 the whole chains are the same for the ores and lower for the concentrates (copper 39.2, tin 176.7),
as other rows are chosen. Coal at the pit hauls three times the hours matter now charges for all its labour
there, which is the route's point: matter's labour is too light where people did the work. History's coal of
the 1740s is a ruler for all the labour of a tonne; haul alone is a part of it, and its ruler is read through
the rulers' command once that lands, not here.

**Grades.** Leaner ore hauls more, all along its chain: in 950 pairs of grades across every deposit type,
band and dressing method, a kilogram of concentrate from the leaner ore hauls more, and so does a kilogram of
the freed metal in all 356 pairs where its chain passes through that ore. Porphyry copper's concentrate takes
151, 303 and 758 hours a tonne from rich, typical and lean ore at the 1900 step. The picture
(`matter-haul-grades.png`, written by the example) draws every type.

**More slag or more fuel hauls more**: in 64 pairs of rows making one metal, the row that takes more of
something hauled or burnt, or throws away more slag, hauls more along its chain at 1750; and one iron row given
more slag, or twice its heat, hauls more.

**What rests on estimates**: along the chains above at 1750, 6 per cent of coal's haul at the pit, 20 for washed
coal, 22 for ironstone and 66 for banded ore (its overburden's wheeling and its blasting), 61 for limestone, 47
for clay, 44 for copper concentrate and 37 for tin. Over the whole menu, summed row by row, 59 per cent: the
leads inside works are the largest estimate, and a source for them would carry the most weight.

**Keyed rows.** Of 677 keyed rows (their labour written in hand and machine variants), 8 haul more by physics
than their written labour: steel by the basic oxygen furnace, 1.4 times, and hay and wheat by tractor and
combine, 1.1 to 1.3 times. Those methods' written labour is lighter than moving their own tonnes by hand,
which is right for a machine method; how the tending piece splits it is its own.

**Spalling.** No sourced rate, so the check is one-sided: the crush rows' Bond's-law work, 2.0 to 4.4 MJ a
tonne, is 7.5 to 16.4 hours a tonne of a man's work at 0.27 MJ an hour, against 0.2 to 0.9 hours a tonne to
bore and blast the same ore at the face.

**The templates' lift** (`lift_mj`, the material's mass times g times half the product's height): nought
where a template already buys its lift (embankments, cuttings, tunnels, locks). Five templates have a height
and buy no lift for their material: buildings (0.12 MJ, 0.44 of a man's hours, a square metre of floor,
against 0.09 hours of haul), columns and piers (0.26 MJ, about an hour, against 0.2), viaducts (239 MJ, 885
man-hours a metre, against 162) and towers (684 MJ, 2,533 man-hours, against 490). Under the boundary this is
energy, to be bought as work in the template's own row; nothing reads the table yet.

## What it means for the compile

Each of matter's rows now carries a haul for 1750 hands from its own tonnes, with no number written for the
row itself, so a world with other ores, other slags or another gravity's grades hauls differently without
anyone writing it. Mines, dressing and smelting are where it bites: a lean ore's concentrate takes two and a
half times the hauling of the typical, and a placer's gold hundreds of thousands of hours a tonne. When the
hand pass lands, those hours replace matter's flat hours of 1900 at the task margin, and the tasks rule then
takes them as machines come.

## Faults found, left for their owners

- Stripping: `sites_solve.rs` states a tonne of waste for each 50 m of depth on top of one (2 t a tonne at
  50 m, 7 at 300 m, quarries the same); the sourced open pit here is 1.36 flat and a quarry 0.1. One figure
  should serve both.
- Earth: `templates.rs` moves a cubic metre 500 m by hand in one hour; by barrow at these rates it is 12.2
  hours (0.77 to dig and fill), near a cart's at Rankine's fourteen barrows to a cart. The core's five cubic
  metres a man-day (`docs/rules/courses.md`) is about 2 hours a cubic metre dug and loaded, against 0.77 here
  for filling alone, the loosening by pick not counted. Rock agrees: 3.65 hours a cubic metre of granite to bore
  and blast, 4.8 with loading, against the templates' 4.5 for hand drilling with the blast and mucking.
- The rich grade (`deposits.rs`) is capped at nine tenths of the rock, so where a type's valuable minerals
  pass 0.45 the rich ore is no richer than the typical (limestone, dolomite, silica sand, gypsum, magnesite,
  marine evaporite).
- The crate's coals and fuels are dry and ash-free, so no furnace row throws away ash: the ash stays behind in
  the washing's tailings.
- No row buys the lift of an open pit's overburden (`rules.rs`'s mine rows lift the ore only), nor of a
  furnace's charge to its top; and the five templates above buy none for their material.
