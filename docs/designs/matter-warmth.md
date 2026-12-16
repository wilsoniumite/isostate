# Matter's warmth: the home fire, cooking and firewood

Written on 15 December 2026, a piece of matter's route (`matter-route.md`; item 4 of `matter-mended.md`'s "What
remains"). Everything here is in `crates/isostate-matter`, which the game does not read, and it sleeps behind a
switch of its own, `p.era.warmth`, off by default. With the switch off matter prints what it printed before, to the
digit.

## In short

- **What was wrong.** A home's warmth in matter was a square metre kept at 18 C through a winter of 3,000
  degree-days, every number of it stated. It took heat at 200 C from a works' furnace and divided it by a fire's
  efficiency again, so the fire was charged twice. A closed cast-iron stove warmed every home from 1750, since the
  stove needed no key, and the open fire was never chosen. Firewood's hours and the woods' yield were stated too.
- **What the switch does.** A home is warmed on a hearth of its own: the open hearth, the iron grate, Rumford's
  fireplace, the cast-iron stove, central heating, the boiler of today, the gas fire and the electric fire, each from
  the year sources give it in Britain, each burning its fuel at its own efficiency from fuel to room. Warmth's level
  is read from the winter: the floor kept warm a head, times the decade's heating degree-days from the Central
  England Temperature, counted at the temperature inside. Meat is cooked on the open fire, the range, the gas cooker
  or the electric cooker. Every number is a line of `data/warmth.toml`, read from an open source or marked estimated
  with its range.
- **What it says.** In 1750, on the generic endowment, a head is kept warm on 4 square metres at about 13 C, which
  takes 0.42 GJ of heat in the room, and 3.6 GJ of coal burnt on an iron grate to give it. Energy a head as history
  counts it falls from 14.5 GJ to 12.3 (England and Wales drew 35.3), coal's share from 0.48 to 0.39 (0.59), and no
  wood is burnt, because a megajoule of coal costs less than one of wood at the hours the crate has. On a world with
  no coal, wood is burnt: 0.19 tonnes a head in 1750, 0.69 of the fuel drawn. Run at the ends of its estimates'
  ranges, 1750's figure is 9.2 or 22.6 GJ: warmth's level rests on estimates, and the page says which.
- **What it is not.** Warmth cannot close 1900's gap. England and Wales drew 151.7 GJ a head then, most of it for
  industry and carriage, which matter's basket of needs (a stand-in) does not ask for. That gap is not warmth's.

## What was built

### The hearths

Two goods of the switch's own: a megajoule of heat in a room (`prod:warmth:room`) and a megajoule of heat in a pot
(`prod:warmth:pot`). Each kind of hearth is a row for each fuel it burns: the fuel at its heating value (matter's
own, the same `history::heating_value` the count of energy uses) over the hearth's efficiency, and the hearth's
material over its life. So the rows add: the hearths and their fuels on one side, the walls and linings on the
other, and warmth's price is the cheaper hearth's heat times what the cheaper wall loses.

| hearth | from | fuels | efficiency, fuel to room or pot | where the efficiency comes from |
|---|---|---|---|---|
| an open hearth | always | wood, peat | 0.117 (0.067 to 0.167) | estimated between Franklin's and Rumford's bounds |
| an iron grate | 1678 | coal, wood, peat, charcoal | as the open hearth | the same chimneys burnt both |
| Rumford's fireplace | 1796 | coal, wood, peat | 0.225 (0.20 to 0.25) | Rumford, read |
| a cast-iron stove | 1838 | coal, wood, peat, charcoal | 0.35 (0.20 to 0.50) | estimated from two bulletins' ratios |
| central heating, a boiler and radiators | 1855 | coal, gas, oil | 0.49 | the fact file, 1970's boilers |
| central heating, a boiler of today | 2005 | gas, oil | 0.825 | the fact file, 2011's boilers |
| a gas fire | 1881 | gas | 0.5 (0.35 to 0.65) | estimated |
| an electric fire | 1913 | electricity | 1.0 | physics |
| an open fire under the pot | always | wood, peat, coal | the range's over 4.75 (4.5 to 5) | Rumford's measured ratio, read |
| a closed range | 1799 | coal, wood | 0.25 (0.15 to 0.35) | estimated |
| a gas cooker | 1880 | gas | 0.375 (0.25 to 0.5) | estimated |
| an electric cooker | 1905 | electricity | 0.65 (0.5 to 0.8) | estimated |

What the sources said, in our own words:

- Franklin's account of his Pennsylvanian fire-place (1744) says that a common chimney wastes five sixths at least of
  the fire's heat, and that his fire-place spends two thirds less fuel.
- Rumford's essay on chimney fire-places (1796) says that the heat which goes up with the smoke, the vapour and the
  heated air is perhaps three or four times the radiant heat, and all of it is lost: his fireplace gives the room its
  radiant heat, a fifth to a quarter of the fire's. His alterations saved more than half the fuel, and in many cases
  more than two thirds, so the old fireplace gave a third to a half of his. The open hearth's range, 0.067 to 0.167,
  is those two bounds; it is an estimate, not a reading.
- Two bulletins of the United States Department of Agriculture give ratios: a fireplace is about a third as efficient
  as a good stove (No. 1889, 1941), and takes nearly ten times as much wood to heat a room equally well (No. 1912,
  1942). The stove's range is three times the open hearth's. The tenfold ratio would put a stove above one, and is
  not used.
- Rumford's essay on the management of fire measured fuel for the same boiling: about 13 3/4 pounds of wood on the
  boiler's own closed fireplace against 62 over an open fire, and nearly five times as much for a sauce-pan. That is
  the open fire's penalty under the pot. His measures of fuel are of fuel, not of heat in the pot, so the range's own
  efficiency is estimated.
- The United Kingdom housing energy fact file (2013) gives boilers' average efficiency: 49 per cent in 1970 and 82.5
  in 2011.

Each hearth's year is a key at the end of `capability.rs`'s `KEYS` (named `hearth_*`, since `open_hearth` is the steel
furnace's) and at its step in `principles::steps`: the grate from Prince Rupert's raised grate of 1678; Rumford's
essay of 1796; the range in Rumford's 1790s (taken at 1799); the stove at 1838, Neil Arnott's treatise on warming,
since Franklin's stove of 1742 was American and sold poorly (an estimate: the page names the Arnott stove without
its own year); radiators from San Galli's of 1855; the gas cooker's commercial success in England in the 1880s; the
asbestos radiant gas fire of 1881; Curle Smith's practical electric cooker of 1905; Belling's first electric fire in
production, 1913 (the Science Museum's record); the condensing boiler from the regulation of 2005, which comes after
the last step and is at none. Gas fires and cookers need piped gas too (`gas_light`), oil the refinery, and the
electric hearths electricity.

Each hearth's material (cast iron, brick or steel, its mass and its life, over the heat it gives a year) is
estimated: no source read gave them. They move what a hearth costs a little, never the fuel it burns.

### The old rows, the heat at 200 C, and the heat pump

The template's warmth rows (`templates.rs`) are changed in place at build time, so that no index moves: each wall
and lining's open-fire row becomes the envelope's row, which takes the heat in the room its walls lose, by the
template's own physics, for a square metre kept warm through a thousand degree-days; the stove's and central
heating's rows of each wall take the same and are made unreachable, since a hearth row now stands for each. No warmth
row takes heat at 200 C from a works, and no fire is charged twice. No row turns heat at 200 C (a works' or the heat
pump's) into heat in a room: no source for what a radiator system loses was read, so under the switch the heat pump
does not warm homes. That is a gap, named.

### Warmth's level

Warmth's demand a head in a year is the floor kept warm a head times the decade's heating degree-days at the base,
over a thousand:

- **The winter.** The Met Office's Central England Temperature, monthly from 1659 (HadCET, Open Government Licence).
  Each decade's mean month (the mean of its years' months), and a month's degree-days its days times how far its mean
  falls below the base. Counting from a month's mean misses the warm days of a cold month and the cold days of a mild
  one: on the government's own monthly means for 1981 to 2010 and 1991 to 2020 it gives 2,085 and 1,964 degree-days
  at 15.5 C, against the 2,176 and 2,061 the government counts day by day (BEIS's article on long-term means, 2022).
  So the monthly count is multiplied by 1.047. On CET the monthly count at 15.5 C was 2,381 degree-days in the 1750s,
  2,356 in the 1900s, 2,067 in the 1990s and 1,793 in the 2020s. From 2030 the 2020s are held.
- **The temperature inside.** From 1970, the fact file's winter temperature in centrally heated homes, modelled from
  the national energy statistics: 14.2 C in the 1970s, rising to 18.0 in the 2000s. Before 1970 it is estimated at 13 C
  (10 to 16): no older series was found.
- **The free gains.** People, lamps, cooking and the sun warm a home a little without a fire. Estimated at 1.5 K (none
  to 3). The base is the temperature inside less this.
- **The floor kept warm.** Not the whole dwelling: in 1750 a hearth warmed a room. The floor is the basket's floor a
  head (shelter's, left alone), and the share warmed is all of it where a home has central heating and half of it
  where it has not (estimated 0.3 to 0.6, read from the fact file's remark that a centrally heated home takes about
  twice the energy of the same home with its living room alone heated). Central heating's spread is the fact file's: a
  quarter of homes in 1970, nearly three quarters in 1990, four in five in 2000, nine in ten in 2011; none in 1900
  and 0.05 in 1950 are estimates.

| | 1750 | 1850 | 1950 | 1970 | 2000 | 2050 |
|---|---|---|---|---|---|---|
| floor kept warm a head, m2 | 4.0 | 5.0 | 10.5 | 17.5 | 36.0 | 43.9 |
| temperature inside, C | 13.0 | 13.0 | 13.0 | 14.2 | 18.0 | 18.0 |
| heating degree-days at the base | 1,357 | 1,320 | 1,199 | 1,500 | 2,330 | 2,161 |
| demand, m2 through a thousand degree-days | 5.4 | 6.6 | 12.6 | 26.2 | 83.9 | 94.8 |

Printed by `warmth` (every region reads the same winter). A played area's land file keeps
only the year's mean temperature and the Koppen class (`sites_land::Land`), not the months, so area 22 reads the
Central England decade too. What it lacks is the globe's twelve months (`isostate-globe`'s `climate.rs`, `temp_c`),
which the land's maker averages away.

### Cooking

The one food row that cooks at home, "butcher and cook", takes heat in the pot in place of heat at 200 C, the same
0.5 MJ a megacalorie. The baker's oven of "mill and bake" and the canner stay works: no source read said how much
bread was baked at home. In winter the cooking fire warms the room as well; the rows count that nowhere, neither as
a joint product nor as a share, since no source gave the share and a joint product of the room's heat would be
priced whole on both. So warmth's fuel is a little overstated where the kitchen fire is the room's fire.

### Firewood

"cut wood" is changed in place to the file's hours a tonne and tonnes a hectare a year, on the one forest site that
timber, bark and potash share, so fuel and building compete through its rent. No source named for them gave either
number in this sitting: Graves's Woodsman's Handbook gives the cord (128 cubic feet stacked, 80 to 100 of solid wood),
the bulletin on wood fuel gives a cord of heavy hardwood about two tons and the cost of power sawing, and Brown's
Forester gives coppice cut every 25 or 30 years, but none gives the hours or the yield. So both stay at the crate's
stated 8 hours and 5 tonnes, marked estimated, with ranges of 4 to 12 hours and 2.5 to 7.5 tonnes. Faggots, lop and
top and hedgerow wood, the chain saw, and carriage of firewood and coal to the house are not written: no source gave
their hours and yield, or a lead. The region is one place (`history.rs`'s head): it carries nothing to the hearth.

### Counted

`history::energy_by_source` counts a hearth row as the heat it gives the room or the pot, at first conversion, its
source (coal, wood and peat, gas, oil) from the list warmth.rs writes (`warmth::makers`), never from a part of a name;
an electric hearth's electricity is counted where it was made. `history::fuel_by_source` counts each hearth's fuel at
its heating value as burnt, by "hearths", its source named by the same list. Charcoal burnt at home is counted as
wood's.

## What was measured

Every command is `cargo run --profile work -p isostate-matter --example warmth -- ...`, warmth off and on in one run,
with the other switches off unless said. The rulers are `energy_gj_ew` and `coal_share_ew` (England and Wales) and
`wood_share_fuels_us` (the United States). They are rulers, never targets.

### Energy a head

Energy a head as history counts it (the fuel drawn, food, fodder, water, wind, primary electricity), GJ, and coal's
share of it, off and on:

| | 1750 | 1800 | 1850 | 1900 | 1950 | 2000 |
|---|---|---|---|---|---|---|
| England and Wales, `energy_gj_ew` | 35.3 | 50.8 | 91.3 | 151.7 | 140.4 | 208.0 |
| generic endowment, off | 14.53 | 16.04 | 24.27 | 18.42 | 49.00 | 86.39 |
| generic endowment, on | 12.27 | 11.75 | 18.88 | 13.71 | 48.91 | 95.58 |
| area 22, off | 14.57 | 16.07 | 24.40 | 20.26 | 41.68 | 123.38 |
| area 22, on | 12.31 | 11.78 | 18.98 | 14.98 | 39.18 | 121.56 |
| no-coal, on | 11.06 | 11.21 | 12.10 | 13.47 | 48.85 | 95.08 |
| coal's share, `coal_share_ew` | 0.588 | 0.770 | 0.914 | 0.952 | 0.855 | 0.104 |
| coal's share, generic, off and on | 0.48, 0.39 | 0.49, 0.31 | 0.69, 0.60 | 0.09, 0.05 | 0.01, 0.01 | 0.01, 0.01 |

The scant-forest world prints the generic endowment's numbers to the digit, off and on: no wood is burnt there in
either, so its scantness is never felt.

With the seven route switches on as well (`--set p.era.tasks=1 ... --set p.era.drilling=1`), coal's chain is dearer
(carting from the pit, the hand hours) and some wood is burnt: on the generic endowment 1750's energy as history
counts it is 14.44 GJ off and 11.93 on, coal's share 0.46 and 0.32, and wood's share of the fuel drawn 0.007 and
0.090 (0.37 GJ a head, on the open hearth and the grate).

Area 22 with the seven: 14.49 GJ off and 11.93 on in 1750, coal's share 0.46 and 0.30, wood's 0.012 and 0.13. No-coal
with the seven burns wood off and on (0.97 and 0.95 of the fuel drawn in 1750); warmth on draws 11.80 GJ a head against
14.65 off.

With farms on too (`p.era.farms`, which landed on main while this piece was built), 1750 is 14.44 GJ off and 11.93
on, wood's share 0.007 and 0.091; 1900 is 19.74 and 13.59. The farms switch barely touches warmth's numbers.

`mended --quick` now has warmth in its list (measured before farms joined it). Its "all off" prints main's "all off", and its "warmth off" main's "all on",
on every line of the list, on the generic endowment and on area 22. Warmth's own turn-off from all on, on the generic
endowment: energy as history counts it in 1750 11.93 GJ with warmth, 14.44 without; matter's own energy in 1900 2.47
against 5.29; steel a head in 1900 5.52 against 5.54; the ten works, the bridge and coal's chain in 1750 do not move
(coal's chain in 1900 5.08 hours a tonne with warmth, 5.21 without). Iron and steel within three times history's: 0 of
4 points with warmth, 1 without.

In 1750 the coal drawn falls from 7.0 GJ a head to 4.8. Off, 8 square metres kept at 18 C through 3,000
degree-days took heat at 200 C from a furnace at about half and a stove at 0.6; on, 4 square metres at 13 C through
1,357 degree-days take a grate's coal at 0.117. The second burns less: the level read is a third of the level stated,
and that outweighs the worse fire. 1750's coal on the hearths is 3.6 GJ a head; heat in rooms 0.42.

### The ends of the ranges

Warmth alone, generic endowment, every estimate at the end of its range that burns least fuel (`--set
p.era.warmth_end=-1`), at the value it is run at, and at the end that burns most (`=1`):

| | least | run | most |
|---|---|---|---|
| 1750, energy as history counts it, GJ a head | 9.19 | 12.27 | 22.62 |
| 1750, coal's share | 0.19 | 0.39 | 0.67 |
| 1750, hearths' fuel burnt, GJ a head | 0.51 | 3.58 | 13.92 |
| 1850, energy as history counts it | 17.38 | 18.88 | 23.66 |
| 2000, energy as history counts it | 91.81 | 95.58 | 99.53 |

None of the three was chosen after a run. The spread in 1750 is wide because almost every number of warmth's level
before 1970 is an estimate: the temperature inside (10 to 16 C), the free gains (0 to 3 K) and the share of the floor
warmed (0.3 to 0.6), and the hearth's efficiency.

### What rests on estimates

In 1750, all the heat in rooms comes from hearths whose efficiency is estimated (the grate); in 1850, 0.99 of it (the
stove; Rumford's fireplace, read, gives the rest). Warmth's level rests on estimates in full before 1970. Firewood's
hours rest on estimates in full.

### Warmth and cooking by hearth

On the generic endowment, heat in rooms, MJ a head: 1750 to 1800 the iron grate on coal (about 420); 1810 to 1840
Rumford's fireplace on coal (about 530); 1850 the cast-iron stove on coal (about 590); 1870 central heating on gas;
1890 and 1910 the gas fire on gas with central heating; from 1930 the electric fire (1,076 in 1930, 4,582 in 2010);
from 2010 the boiler of today on gas grows (2,030 in 2050). Area 22 runs the same to 1850, then the stove and central
heating on coal to 1910 and the electric fire after. On no-coal, 1750 is the open hearth and the grate on wood (280),
1850 the stove on wood.

No meat is cooked at home in any run: matter's food of animals is all milk, churned and pressed, which takes no
cooking, so the cooking hearths stand idle. That is a finding about the basket and the food rows, not about the
hearths.

Britain's own path was the open coal fire until the 1960s and gas central heating after. Matter takes up each better
hearth the decade its key arrives, since a hearth's own cost is small beside its fuel, and the electric fire wins from
1930 because matter's electricity is cheap against its gas. Both are findings: the hearth is chosen by fuel alone,
with nothing for the cost of changing one, and with no taste for the open fire.

### The woods

Wood cut a head is nothing on the generic endowment, on area 22 until 2000, and on scant-forest: coal is cheaper a
megajoule at the hours sources give and the crate states. On no-coal it is 0.19 tonnes (2.4 GJ) in 1750 and 0.11 (1.4
GJ) in 1850, and the forest is used to under a hundredth of its capacity, so it has no rent: the generic endowment's
forest is 30 per cent of 40,000 square kilometres, about 9 hectares a head in 1750. Timber stays at 8.6 hours a cubic
metre.

Played area 22 is the exception, and it is not warmth's: from 2000 its forest is cut past its yield with warmth off
already (37.7 times its capacity in 2010), and with warmth on the forest's rent runs away after 2000 (timber 4,924
hours a cubic metre in 2010; with the seven, coal's chain 325 hours a tonne in 2000 and wood 0.52 of the fuel drawn).
No wood is burnt on a hearth there; the overrun is the region's land and is named as a fault of its own.

`wood_share_fuels_us` (0.732 in 1870, 0.216 in 1900) is the United States', a country of forests and dear labour; it is
set here beside no-coal, the nearest matter has to a land where wood is the fuel at hand, and not beside England.
No-coal's wood share of the fuel drawn is 0.69 in 1750, 0.34 in 1850 and nothing from 1870, when gas takes over.

### The checks

On every run, off and on: atoms on every row not of nature to 2.8e-14 mole; the books to 1.0e-13; no row run with a
NaN price among its inputs; no unmet good in any decade. `mended --quick` prints the same checks on all four of its runs, in both regions. The
measure with the seven runs warmth on once on one thread and once on all: bit-identical. `history run` with warmth on
writes the same `run.csv`, less its time column, at `RAYON_NUM_THREADS=1` as on all threads. A run's processor time
(`history run`, the whole machine shared): main 19.1 s, this branch with warmth off 21.7 s, on 18.8 s, within the
machine's noise.

With warmth off, `history run`'s `run.csv` less its time column, `rulers` off and with the seven, `core_bridge`,
`core_card` and `mended --quick` before warmth joined its list print main's to the digit, but for times and the folder
written to. `tests/warmth.rs` holds main's menu (2,598 goods, 22,460 rows) and its warmth, wood and food rows to the
digit, pinned from main's own build.

## Sources, and the rulers' own

Every number of `data/warmth.toml` names its source and where in it, or is marked estimated with why and its range.
The sources, all open: the Met Office's HadCET; the government's Energy Trends article on long-term mean temperatures
(2022) and its housing energy fact file (2013); Rumford's essays on chimney fire-places and on the management of fire;
Franklin's account of his fire-places; two Farmers' Bulletins (Nos. 1889 and 1912); Graves's Woodsman's Handbook; Brown's
Forester; Wikipedia's pages on the kitchen stove, the fireplace, Neil Arnott, the Franklin stove, central heating and
the gas heater; and the Science Museum's record of the first Belling fire. The data was committed before any run read
it.

The rulers this piece is set beside are never targets, and no rate is taken from their own sources: Warde's
*Energy Consumption in England and Wales, 1560-2000* (`warde-2007`, behind `energy_gj_ew` and `coal_share_ew`) and the
Energy Information Administration's table of the United States' fuels, 1635 to 1945 (`eia-us-1635-1945`, behind
`wood_share_fuels_us`). Nor were Kander, Malanima and Warde's *Power to the
People*, Wrigley or Allen opened for a number. `tests/warmth.rs` checks that no source of `warmth.toml` is a source of
any ruler in `data/rulers.toml`. Davies's and Eden's household budgets were not read, so no ruler line of theirs (a
labourer's fuel a week) is written: a gap for later.

## What emerged

- **The level read is lower than the level stated.** A head kept warm on 4 square metres at 13 C takes about a third
  of what 8 at 18 C did, and that outweighs the open fire's waste. With the switch on, 1750's energy as history counts
  it falls, and moves further from England's 35.3.
- **The rest of 1750's gap has causes one can name**: the template's walls lose heat by conduction alone, with no air
  drawn through the room by an open chimney, which Rumford makes the open fire's whole loss (the envelope's physics
  is the template's, and not this piece's: the air's loss is added under a switch of its own, below, "The air"); the floor and the temperature inside before 1970 are estimates; industry's
  coal and its furnaces, hay left out, and the region as one place are the matter-energy-count page's.
- **No wood is burnt where there is coal**, because a megajoule of coal costs less than one of wood at the hours
  sources give and the crate states. Where there is no coal, wood warms the homes.
- **Hearths change too fast.** Each better hearth is taken up the decade it is known. Step 5 of the core's order (a
  plant keeps its fuel for life) would slow that.

## The air (`p.era.warmth_air`)

Added on 15 December 2026, behind a switch of its own, off by default; on, it turns warmth on. Off, matter prints
what it printed before, warmth on or off, to the digit.

### What was missing, and what the switch adds

A room loses heat two ways: through its walls, and in its air. The outdoor air that comes in to replace what leaves,
up the chimney or out through the cracks, must be warmed to the room's temperature. With warmth alone, matter's room
lost heat through its walls only (the template's envelope). An open fire draws a great deal of the room's air up its
chimney; a closed stove's flue far less; a boiler of today, sealed from the room, none.

The switch adds the air's loss to the heat a room needs: air's heat a cubic metre a degree (0.33 Wh, SAP's own
figure), times the room's air changes an hour while it is kept warm (by its hearth), times its volume (the floor kept
warm, as before, times the ceiling's height), times the hours of each degree-day. Warmth's level (the floor, the
temperature inside, the degree-days) is not touched.

| hearth | air changes an hour | where from | ceiling, m | air, MJ a m2 through 1,000 degree-days |
|---|---|---|---|---|
| open hearth, iron grate | 4.5 (2.06 to 4.5) | Warner (1940): a living room with a coal fire alight | 2.3 | 295 |
| Rumford's fireplace | 3.3 (2.06 to 4.5) | estimated: his narrowed throat draws less | 2.3 | 216 |
| cast-iron stove | 1.5 (1.0 to 2.0) | estimated: BRE's stove flue against an open chimney's | 2.3 | 98 |
| central heating, 1970's boiler | 0.75 (0.55 to 1.0) | estimated: Warner's closed rooms and SAP's boiler flue | 2.4 | 51 |
| central heating, a boiler of today | 0.5 (0.3 to 0.7) | estimated: SAP's worksheet, BRE's tested homes | 2.4 | 34 |
| gas fire | 1.9 (1.17 to 2.6) | estimated, two ways that agree: Warner's gas fire, BRE's flue | 2.6 | 141 |
| electric fire | 0.72 (0.55 to 0.88) | Warner: rooms with their flues closed, read | 2.6 | 53 |

What the sources said, in our own words:

- Warner measured the air changes of rooms in London flats and three provincial houses with a tracer gas (Journal
  of Hygiene, 1940). A living room with its windows and door shut changed its air 0.6 times an hour with the flue
  sealed, 1.6 with it open and no fire, and 4.5 with a coal fire alight (p. 138); rooms with ordinary fireplace
  flues open averaged 2.06 against 0.72 closed (p. 133). A gas fire burning in an old fireplace raised a room's air
  change to 3.25 times its closed value (p. 137).
- BRE's paper on chimneys for SAP 10 (2022) measured seventeen unlit chimneys at about 80 cubic metres an hour, and
  gives a model's flow for each appliance: at full firing an open chimney 245, a radiant gas fire's flue 83, a wood
  stove's 58 (p. 8). The stove's and the gas fire's air changes are laid on Warner's room by those ratios.
- SAP 10.2 gives a stove's flue 10 cubic metres an hour against an open chimney's 80, and none for an appliance
  sealed from the room (p. 13), and its worksheet counts a house's own leaks (p. 132).
- The ceiling: by 1880 most towns' byelaws asked 8 feet (2.4 m), lowered to 7 feet 6 inches in the model byelaws of
  1952 (Park, 2017, p. 17; Hansard, 8 December 1953); the space standard of 2015 asks 2.3 m (Park, p. 51). A house
  stood above the minimum, by how much was not read; 1750's ceiling (2.3 m, 2.0 to 2.7) is an estimate.

Air changes are taken while the room is kept warm, that is while its fire burns, since the degree-days count the
hours a room is held warm: the open fire at Warner's 4.5, its range down to his flue open with the fire out. Rumford's
own efficiency (the radiant heat that reaches the room) and the air's loss do not overlap: the heat the fire gives
the air it draws, above the room's temperature, is the flue's loss; warming the outdoor air that replaces it up to the
room's temperature is the room's loss, paid out of the radiant heat.

### How it is built

Matter's solver prices each good at its cheapest way of making it (with a logit over the near ones); it is not one
joint optimisation. A separate good for the air would be met by whichever hearth's air was cheapest, apart from the
hearth that warms the walls: an electric fire's air with a coal grate's walls. So each room's hearth gives heat of
its own (`prod:warmth:room:<hearth>`), and each wall and lining's row (14) is written again for each room's hearth (8):
112 rows, each taking its hearth's heat for the walls' loss and the air's together. The envelope's own row is made
unreachable. Because the rows are fixed for the run, the ceiling cannot follow the year: it follows the hearth, the
houses it mostly warmed (the open hearth and the grate those of 1750, the stove 1850, the gas and electric fires 1930,
central heating 1970, today's boiler 2005). The volume's other factor, the floor kept warm a head, follows the year as
before.

### What it does

Energy a head as history counts it, GJ, warmth off, warmth with walls alone (main), and with the air; the other
switches off unless said (`--example warmth_air`):

| | 1750 | 1800 | 1850 | 1900 | 1950 |
|---|---|---|---|---|---|
| England and Wales, `energy_gj_ew` | 35.3 | 50.8 | 91.3 | 151.7 | 140.4 |
| generic: off, walls, air | 14.54, 12.28, **26.51** | 16.05, 11.75, 17.84 | 24.28, 18.89, 20.99 | 18.44, 13.73, 14.77 | 48.79, 48.70, 51.28 |
| area 22: off, walls, air | 14.55, 12.29, **26.52** | 16.06, 11.77, 17.85 | 24.32, 18.93, 21.03 | 26.09, 22.97, 24.21 | 42.20, 39.48, 41.56 |
| no-coal: off, walls, air | 14.42, 11.07, **24.86** | 15.91, 11.22, 16.99 | 17.65, 12.10, 13.94 | 18.60, 13.50, 14.81 | 48.72, 48.66, 51.07 |
| generic, all on: off, walls, air | 14.43, 11.91, **25.40** | 16.11, 11.74, 17.71 | 26.15, 20.69, 22.60 | 19.68, 13.76, 13.87 | 49.46, 48.96, 50.23 |
| area 22, all on: off, walls, air | 14.46, 11.92, **25.42** | 16.19, 11.76, 17.76 | 25.44, 20.36, 22.23 | 21.89, 22.68, 22.24 | 41.17, 38.45, 39.85 |
| no-coal, all on: off, walls, air | 14.65, 11.81, **25.31** | 16.26, 11.70, 17.60 | 20.00, 14.94, 16.57 | 19.26, 14.82, 16.93 | 49.74, 48.34, 49.82 |

"All on" is the route's seven (`tasks`, `plant`, `carting`, `back`, `reach`, `drilling`, with `hand`) and `farms`.

Coal's share of it in 1750 (Warde 0.588): generic 0.485 off, 0.390 walls, 0.717 with the air; wood's (Warde 0.105)
nought in all three, since a megajoule of coal stays cheaper than one of wood. On the no-coal world wood is 0.654 of
1750's energy with the air (0.223 with walls alone); with all the switches on the generic endowment burns some wood
too, 0.178 of 1750's energy.

Heat in rooms a head in 1750 on the generic endowment: 419 MJ with walls alone; with the air 477 through the walls
and 1,602 in the air, on the iron grate. The coal the hearths burn rises from 3.6 GJ a head to 17.8.

1750 by carrier with the air (`--example energy_count -- --set p.era.warmth_air=1`): coal 19.0, fodder 3.7, food 3.7,
water 0.1 GJ a head. England and Wales by Warde's shares: coal 20.8, fodder 5.5, food 4.7, firewood 3.7, wind and
water 0.6. So with the air **matter's coal in 1750 is nine tenths of England's**, and what is left of the gap, 8.8 GJ,
is mostly not coal: firewood 3.7 (none burnt), fodder 1.7, food 1.1, wind and water 0.5, and coal 1.8.

Every estimate of warmth.toml at the end of its range that burns least fuel (`--set p.era.warmth_end=-1`), at the
value it is run at, and at the end that burns most (`=1`), generic endowment, others off. The ends move warmth's level
and the hearths' efficiencies as well as the air, all together, so the spread is the whole piece's:

| | least | run | most |
|---|---|---|---|
| 1750, walls alone, GJ a head | 9.20 | 12.28 | 22.63 |
| 1750, walls and air, GJ a head | 9.96 | 26.51 | 90.89 |
| 1750, the air's share of the room's heat | 0.58 | 0.77 | 0.80 |
| 1850, walls and air | 17.60 | 20.99 | 36.84 |
| 1950, walls and air | 48.63 | 51.28 | 59.62 |

At the least end the grate's room is 2 m high, at the air changes of a flue open with no fire (2.06), and the grate
gives 0.167 of its fuel to the room against 0.117; at the most end the room is 2.7 m high, at 4.5 air changes, kept
at 16 C with no free gains, by a grate giving 0.067. England's 35.3 lies inside the span; where in it rests on the estimates before 1970, which no run
chose.

### What emerged

- **The air is most of 1750's gap, not all of it.** It closes 14.2 of the 23.0 GJ between warmth with walls alone
  and England's 35.3. What remains is firewood that matter does not burn where coal is cheaper, horses' and people's
  food a little below Warde's, and some coal.
- **It does little after 1800.** Matter takes up Rumford's fireplace in 1800 (eff 0.225, fewer air changes) and the
  stove by 1850, so the air's loss falls to half and then a third of the room's heat; Britain kept its open coal
  fires into the 1950s. From 1800 the gap is the hearths' pace (no plant keeps its fuel for life yet) and industry,
  carriage and the basket, as before.
- **The walls move a little with the air**, by up to a seventh either way: in 1750 477 MJ against 419 on the generic
  endowment with the others off, 327 against 356 with them on. The logit shares among rows by their cost over the
  cheapest's; the air adds a cost common to every wall of a hearth, and so changes how the walls share. It is how the
  recursion shares, not a fault of the air.
- **The ceiling follows the hearth, not the year.** A room heated by an electric fire in 1950 has the ceiling of a
  house of 1930. The floor a head follows the year.

## The boundary of the count

The count is a home's space heating and the cooking of meat: the fuel the hearths burn, at its heating value, and the
heat they give. Not counted here: hot water and washing (the top layer's laundry), lighting (the lamps, already
counted), the bakers' ovens, and the cooking fire's heat in winter. The region is one place: no fuel is carried to the
hearth, and every region reads Central England's winter.

## For the core

Proposals for the compile, not code. Each names what it would replace.

1. **Each fuel's warmth a unit from its heating value.** In place of the hand-set `props` of `[services]` (timber 1.0,
   charcoal 1.8, coal 2.4, oil 3.5, gas 4.5, electricity 11) and of `[heat]`: a unit of a fuel gives its heating value
   (M2's `unit_t` times matter's heating value a kilogram) times the era's hearth efficiency for that fuel, over
   timber's in the same era. Light is taken out of gas's and electricity's numbers and left to light's own need.
2. **The bare warmth a head in physical terms, by climate.** In place of the bare living's 0.25 a head a month: the
   floor kept warm a head times the heating degree-days of the place, from the globe's monthly temperatures
   (`climate.rs`'s `temp_c`), at the era's temperature inside. The land file would then need to keep the months, not
   only their mean.
3. **Hearths as methods with dates, each keeping its fuel for life.** The grate, the stove, the boiler and the
   electric fire as methods of warmth, each from its year, each holding the fuel it was built for until it wears out.
   That is the core order's step 5 (capital), "each plant keeps its fuel for life", and it is what would slow matter's
   hearths to Britain's pace.
4. **Firewood's hours a tonne and the woods' yield a hectare a year for the woodland sector**, read when a source
   gives them, in place of the forestry sector's A and alpha for the fuel part of timber; the woods' stock and their
   regrowth (`forest_regrow`, managed woodland) stay the core's.
5. **Cooking's fuel as part of fuel and light**, a megajoule in the pot from the kitchen's hearth by era, inside the
   same need, since the same fire did both for most of the period.

## Commands

- `cargo run --profile work -p isostate-matter --example warmth -- [--world NAME] [--land FILE] [--set p.era.NAME=V
  ...] [--out DIR]`: warmth off and on, the level, energy against the rulers, the hearths, the woods, the checks; and
  pictures of energy a head by carrier with the ruler, and of heat by hearth.
- `... --example warmth -- --woods [--land FILE] [--out DIR]`: the forest's use over its capacity on the four.
- `... --example history -- run --set p.era.warmth=1`, `... --example mended -- --quick` (warmth now in its list).
- `... --example warmth_air -- [--world NAME] [--land FILE] [--set p.era.NAME=V ...] [--out DIR]`: warmth off, with
  walls alone and with the air, 1750 to 1950: energy a head as history counts it and coal's and wood's shares against
  Warde's, the room's heat split between walls and air, the hearths, the checks.
- Tests: `tests/warmth.rs`.
