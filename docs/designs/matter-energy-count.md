# Matter's energy counted as history counts it

Written on 15 December 2026, a piece of matter's route (`matter-route.md`, `matter-mended.md`). It mends a measure
and nothing else: matter's energy a head is now counted the way the history it is set beside counts it. No row,
price or activity of matter moves. Everything here is in `crates/isostate-matter`, which the game does not read.

## In short

- **What was wrong.** Matter's energy a head (`energy_gj`) counts the heat each furnace delivers and the work men,
  horses, water and wind give. History counts every carrier at its energy content, and counts primary energy:
  the coal consumed whatever it is used for, the firewood, the food people eat, the feed working animals eat. And
  matter counted no fuel burnt outside a furnace: the lamps, the petrol and diesel engines, the cars, airliners,
  lorries, ships and the gas station of the top layer were nowhere in it.
- **What is counted now.** Every row that burns a fuel, at the fuel's heating value (`history::fuel_by_source`),
  apart from fuel taken as a material and fuel made into another fuel; and, set against history's rulers, energy
  as history counts it (`history::energy_as_history`): the primary fuels drawn from nature at their heating
  value, food and fodder at their heat, water and wind at their input, primary electricity.
- **What it says.** In 1750 matter's energy a head is 3.5 GJ by its own count and 14.5 GJ as history counts it,
  against England and Wales's 35.3. In 1900 it is 4.9 and 18.4 against 151.7; in 2000, 20 and 86 against 208. The
  gap left in 1750 has causes one can name: matter burns a third of England's coal a head and no firewood at all,
  and its people and horses eat less than England's did. Warmth is the next piece's.

## Why the old count was wrong

`history::energy_by_source` counts energy at its first conversion. A furnace row is counted by the heat it gives
out, not by the fuel it takes, so a fuel burnt in a better furnace weighs more, and about half of every fuel's
heat goes missing before the count begins. In 1750, with every switch off, the furnaces take 6.8 GJ of fuel a
head and deliver 3.3.

It named a source only for the furnaces' `burn ...` rows, the rows of work at a shaft and the top layer's
stations that burn nothing. So a fuel burnt anywhere else was not counted at all:

- the lamps (`machines::write_light`): tallow and beeswax candles, whale oil, paraffin, the gas flame and the
  mantle;
- the internal combustion engines (the rows that make `prod:work:ic` from petrol and diesel);
- the aeroplanes of matter's carriage, which take kerosene;
- the top layer's ways that take a fuel themselves: the motor bus and the cars, the airliners, the diesel lorry,
  the container ship and the combined-cycle gas station.

From about 1900, then, most oil and gas was missing from matter's energy a head.

`examples/mended.rs` had a "like for like" figure that took `energy_by_source`'s total less muscle's work and
added food and the horses' grain at their heat. It mended the muscle, not the furnaces or the missing rows.

## What history counts

The rulers are Paul Warde's *Energy Consumption in England & Wales, 1560-2000* (2007) and the US Energy
Information Administration's table of primary energy, 1635 to 1945. Both were opened on 15 December 2026 and
read for their definitions only: no rate or number in matter's count comes from either. Page numbers are the
sources' own; each definition is written into `data/rulers.toml` beside its ruler.

Warde counts:

- **only primary energy** (pp. 17-18): the firewood used to make charcoal, never the charcoal; no electricity
  made from coal or oil, since the coal and oil are counted;
- **the input, however well it is used** (p. 18): the calories people eat, the feed working animals eat, the
  water driving a wheel;
- **food** as the whole population's intake, working or not (pp. 23-24);
- **fodder** as the draught animals' daily intake, horses and oxen, of which a little over half is digested
  (pp. 44-45, note 59): feed eaten, not work done;
- **water** as its power in the mill race, not at the wheel's shaft (p. 55), and **wind** as the wind on
  windmills' sails and on ships' rigs (pp. 45-49), both by the direct method, never as the fuel a modern mill
  would have burnt (p. 22);
- **coal** as production less exports, whatever it is used for (p. 58), and **oil** as imports less exports,
  some of it not burnt (p. 61);
- **primary electricity**, hydro, wind and nuclear, as the electricity, with no turbine efficiency reckoned
  (p. 62);
- **not** lamp oil and candle wax, as negligible (p. 21), nor peat (p. 22).

The text does not say whether fuels are at their gross or their net heating value, nor how nuclear electricity is
counted. Both are marked unchecked.

The EIA counts coal as apparent consumption, production plus imports less exports (p. 3); hydroelectricity at
3,412 Btu a kilowatt-hour, which is the electricity itself (p. 2); and fuelwood alone, from cords at 20 million
Btu a cord (p. 2 and note a). It too does not say gross or net.

Both, then, count **primary supply**: what is drawn from nature, at its content, whatever becomes of it.

## The count

### Fuel burnt, row by row

`history::fuel_by_source` reads a decade's activities. For every row that takes a fuel good it counts the row's
activity times what it takes, times the good's heating value, in one of three ways:

- **burnt** (`history::burner`), by kind of row: the furnaces' `burn ...` rows; the lamps (a row of class `light`
  whose first input is not electricity); the engines that make `prod:work:ic`; carriage that takes a fuel (the
  aeroplanes); and the ways of the top layer whose good is carriage, travel, a journey or electricity. A later
  maker of rows that burn joins its list here;
- **made into another fuel**: a row that makes a fuel good from one, or a row of class `fuel` (the charcoal kiln,
  the coke oven, lump charcoal and lump coke, the refinery, purifying the gases, water gas, steam reforming);
- **taken as a material** (`history::material_use`), by class: carbon and hydrogen reducing ores and oxides, the
  materials (iron and the blast furnace, steel, plastics, carbon block, silicon), chemicals, dyes and explosives,
  tar for roads, the making of inventions, soap for laundry and the filaments of electric lamps.

The blast furnace burns the part of its charcoal or coke beyond the iron's own carbon. It is counted whole as a
material: that is the burnt count's boundary, and the measure set against history does not hang on it.

A fuel good is whatever a furnace burns (the goods `rules::is_fuel` names), a lamp's flame's fuel, and the lumps
of charcoal and coke. The primary fuels are the fuel minerals: wood, peat, the coals, kerogen, crude oil,
methane, ethane and propane. Fuels are still named by a part of their good's name, as `energy_by_source` names
them (`history::fuel_source`, which also names ethane, propane, beeswax and lump charcoal).

Every heating value is `energy::burn`'s lower value, as `rules::furnace_rows` reckons it for the furnaces. The
lamps and the engines write their own; the two lie within 3 per cent of each other, but for beeswax:

| fuel | the count's, MJ a kg | the row's own | the row's over the count's |
|---|---|---|---|
| tallow | 39.24 | 38 | -3.2 per cent |
| beeswax | 43.48 | 39 | -10.3 per cent |
| paraffin wax (C30H62) | 43.82 | 43 | -1.9 per cent |
| whale oil | 39.24 | 39 | -0.6 per cent |
| paraffin (C12H26) | 44.12 | 43 | -2.5 per cent |
| gas (CH4) | 50.01 | 50 | 0.0 per cent |
| petrol (C8H18) | 44.42 | 44 | -1.0 per cent |
| diesel (C16H34) | 43.94 | 44 | +0.1 per cent |

### Energy as history counts it

`history::energy_as_history` counts, a year:

- **the primary fuels drawn**, at their heating value: coal, wood and peat, oil, gas. So the coal taken for coke
  or iron, and the wood made into charcoal, are counted once, as drawn;
- **food** made for people, at its own unit, the megacalorie;
- **fodder**: the horses' grain at matter's wheat's 3.4 Mcal a kilogram, and their hay at 4,433 kcal a
  kilogram, meadow hay's gross energy in H. P. Armsby's *The Nutrition of Farm Animals* (1917, Table 25, p. 228).
  The table does not say whether its kilogram is of dry matter or of hay as fed; it is taken as matter's kilogram
  of hay as made;
- **water and wind** at their input: the tonne-metres falling on the wheels and turbines and the square metres
  of sail swept, at their energy (`energy::hydro_mj_per_unit`, `energy::wind_mj_per_m2_year`);
- **primary electricity**: hydro, wind and solar stations' electricity, and nuclear at three times it, the heat
  it took, as `energy_by_source` counts it (how Warde counts nuclear is unchecked);
- and never muscle's work, since the food and fodder behind it are counted.

The new measures sit beside the old ones in `rulers::Measures`, whose old measures all stay under their names
with their values:

- `energy_hist_gj`: energy as history counts it, GJ a head;
- `coal_share_hist`, `wood_share_hist`, `oil_share_hist`, `gas_share_hist`, `food_share_hist`,
  `fodder_share_hist`, `muscle_share_hist` (food and fodder), `water_share_hist`, `wind_share_hist`,
  `elec_share_hist`: each carrier's share of it;
- `fuel_drawn_gj` and `coal_share_of_drawn`, `wood_share_of_drawn`, `oil_share_of_drawn`, `gas_share_of_drawn`:
  the primary fuels drawn, GJ a head, and each one's share;
- `fuel_burnt_gj` and `coal_share_of_burnt`, `wood_share_of_burnt`, `oil_share_of_burnt`, `gas_share_of_burnt`:
  the fuel burnt, GJ a head, and each source's share;
- `hay_kg`: the horses' hay, kilograms a head.

The rulers set against them: `energy_gj_ew` against `energy_hist_gj`; Warde's `coal_share_ew`, `oil_share_ew`
and `muscle_share_ew_1870` against the shares of that total; the EIA's `coal_share_fuels_us`,
`wood_share_fuels_us` and `oil_share_fuels_us` against the shares of fuel drawn (the EIA counts primary supply,
so drawn, not burnt). Five lines are new, read from Warde's Appendix I, part 2: in 1750 food was 0.134 of England
and Wales's energy, fodder 0.155, firewood 0.105, wind 0.011 and water 0.006 (coal's 0.588 was there already).

`examples/mended.rs`'s like for like now calls `history::energy_as_history`, so the arithmetic exists once, and
its line keeps matter's own figure beside the new one.

### The boundary

- **Inside**: the primary fuels as drawn, whatever becomes of them; food and the horses' fodder as eaten; water
  and wind as they meet the wheel and the sail; primary electricity.
- **Outside**: muscle's work (its food and fodder stand for it); fuels made from fuels (counted once, as drawn);
  tallow, beeswax and whale oil (Warde leaves out lamp oil and wax); hydrogen made by electrolysis and carbon
  from graphite, which come from electricity and a mineral no one burns; the wind on a ship's rig, since matter's
  sailing ships take no wind; oxen, colts and every animal that is not a horse at the shaft or in the field.
- **Read on the menu as built**, as every measure of `rulers::measures` is: with a pass of the year's menu on,
  the year's inputs differ a little.

## What it says

`cargo run --profile work -p isostate-matter --example energy_count -- [--set p.era.NAME=1 ...] [--land FILE]`
prints all of it. "All on" is `--set p.era.tasks=1 --set p.era.plant=1 --set p.era.carting=1 --set
p.era.back=1 --set p.era.reach=1 --set p.era.drilling=1`. Area 22 is the played area of seed 22
(`crust_planets --seeds 22 --lands DIR`, `--land DIR/land-22.bin`).

### Energy a head by decade, GJ: matter's own and as history counts it

Each cell is matter's own figure / as history counts it, GJ a head a year.

| decade | generic, all off | generic, all on | area 22, all off | area 22, all on | `energy_gj_ew` |
|---|---|---|---|---|---|
| 1750 | 3.5 / 14.5 | 3.4 / 14.4 | 3.5 / 14.6 | 3.4 / 14.5 | 35.3 |
| 1760 | 3.6 / 14.8 | 3.4 / 14.8 | 3.6 / 14.9 | 3.4 / 14.8 |  |
| 1770 | 3.7 / 15.2 | 3.5 / 15.2 | 3.7 / 15.2 | 3.5 / 15.2 |  |
| 1780 | 3.7 / 15.5 | 3.6 / 15.5 | 3.7 / 15.5 | 3.6 / 15.5 |  |
| 1790 | 3.8 / 15.7 | 3.7 / 15.8 | 3.8 / 15.8 | 3.7 / 15.9 |  |
| 1800 | 3.9 / 16.0 | 3.8 / 16.1 | 3.9 / 16.1 | 3.8 / 16.2 | 50.8 |
| 1810 | 4.2 / 20.0 | 4.2 / 20.1 | 4.2 / 20.0 | 4.2 / 20.2 |  |
| 1820 | 4.5 / 21.9 | 4.5 / 22.3 | 4.5 / 21.9 | 4.5 / 22.4 |  |
| 1830 | 4.8 / 22.5 | 4.8 / 22.8 | 4.8 / 22.5 | 4.8 / 22.9 |  |
| 1840 | 5.1 / 25.0 | 4.9 / 25.8 | 5.1 / 25.1 | 5.2 / 26.4 |  |
| 1850 | 4.9 / 24.3 | 5.4 / 26.2 | 4.9 / 24.4 | 5.3 / 26.0 | 91.3 |
| 1860 | 6.1 / 19.6 | 7.0 / 30.8 | 6.5 / 27.4 | 7.3 / 31.5 |  |
| 1870 | 5.4 / 19.2 | 6.5 / 35.8 | 5.8 / 31.1 | 6.6 / 35.8 | 122.4 |
| 1880 | 4.7 / 20.1 | 5.3 / 22.6 | 5.2 / 35.0 | 5.5 / 17.1 |  |
| 1890 | 5.0 / 22.0 | 5.6 / 24.5 | 5.6 / 40.8 | 5.9 / 17.8 |  |
| 1900 | 4.9 / 18.4 | 5.3 / 18.6 | 5.2 / 20.3 | 5.3 / 15.8 | 151.7 |
| 1910 | 6.0 / 19.1 | 6.2 / 20.6 | 6.0 / 18.2 | 6.2 / 18.0 |  |
| 1920 | 7.1 / 22.0 | 6.6 / 23.1 | 7.1 / 21.1 | 6.8 / 21.7 |  |
| 1930 | 8.4 / 36.7 | 7.8 / 37.6 | 7.7 / 35.4 | 7.4 / 34.9 |  |
| 1940 | 5.2 / 34.7 | 4.7 / 35.7 | 5.2 / 36.1 | 5.0 / 34.4 |  |
| 1950 | 3.9 / 49.0 | 4.3 / 50.8 | 5.9 / 41.7 | 5.8 / 39.4 | 140.4 |
| 1960 | 7.8 / 45.5 | 8.3 / 47.7 | 19.8 / 50.8 | 21.4 / 50.2 |  |
| 1970 | 10.3 / 56.1 | 10.7 / 57.7 | 27.2 / 57.7 | 34.9 / 63.1 |  |
| 1980 | 13.3 / 69.0 | 13.8 / 70.5 | 36.1 / 62.7 | 196.1 / 231.8 |  |
| 1990 | 17.2 / 71.3 | 17.5 / 72.5 | 46.3 / 72.5 | 155.6 / 205.1 |  |
| 2000 | 20.3 / 86.4 | 21.0 / 87.9 | 93.6 / 123.4 | 109.8 / 171.9 | 208.0 |
| 2010 | 23.5 / 75.6 | 22.8 / 81.2 | runs off | runs off |  |
| 2020 | 24.5 / 77.1 | 24.0 / 82.2 | runs off | runs off |  |
| 2030 | 25.1 / 78.4 | 44.9 / 103.4 | runs off | runs off |  |
| 2040 | 27.7 / 82.1 | 46.5 / 99.1 | runs off | runs off |  |
| 2050 | 28.4 / 84.0 | 45.9 / 99.8 | runs off | runs off |  |

On area 22 the run stops settling (150 rounds in every decade from 2010, the closed region's rents running away,
as `matter-mended.md` found), and every count of it runs off, matter's own among them: past 2000 with every switch
off, and from 1980 with all on, where 2000's point is read against a run already off. These are matter's run's,
not the count's.

### 1750 by carrier

Each carrier's share of energy as history counts it, in 1750 (`rulers` prints them against Warde's Appendix I,
part 2), and GJ a head on the generic endowment with every switch off beside England and Wales's (part 1's PJ over
the 6.14 million people that its total of 216.6 PJ and its 35.3 GJ a head imply):

| carrier | England and Wales, share | matter, generic, all off | all on | area 22, all off | all on | England and Wales, GJ a head | matter, generic, all off, GJ a head |
|---|---|---|---|---|---|---|---|
| coal | 0.588 | 0.484 | 0.457 | 0.486 | 0.457 | 20.8 | 7.04 |
| food | 0.134 | 0.253 | 0.255 | 0.253 | 0.254 | 4.7 | 3.68 |
| fodder | 0.155 | 0.256 | 0.279 | 0.256 | 0.277 | 5.5 | 3.73 (hay 153 kg) |
| firewood | 0.105 | 0.000 | 0.003 | 0.000 | 0.006 | 3.7 | 0 |
| wind | 0.011 | 0.0002 | 0.0002 | 0.0002 | 0.0002 | 0.41 | 0.003 |
| water | 0.006 | 0.0055 | 0.0053 | 0.0054 | 0.0053 | 0.21 | 0.08 |

Water's share alone sits where history has it (its GJ a head, like everything else, is lower). Matter's food and fodder are a larger share only because the rest is so
small.

### Fuel burnt outside the furnaces

Fuel burnt at its heating value by kind of row, GJ a head (`energy_count`; the furnaces for comparison):

| region, switches | year | furnaces | lamps | engines | carriage | ways |
|---|---|---|---|---|---|---|
| generic, all off | 1900 | 9.15 | 2.22 | 0.38 | 0 | 0 |
| | 1950 | 2.15 | 0 | 1.57 | 0.00 | 8.81 |
| | 2000 | 3.23 | 0 | 2.67 | 0.10 | 17.92 |
| generic, all on | 1900 | 9.79 | 1.00 | 0.43 | 0 | 0 |
| | 1950 | 3.05 | 0 | 2.37 | 0.00 | 8.83 |
| | 2000 | 3.25 | 0 | 3.87 | 0.10 | 17.62 |
| area 22, all off | 1900 | 10.19 | 0.76 | 0.37 | 0 | 0 |
| | 1950 | 7.83 | 0.00 | 1.47 | 0.00 | 5.43 |
| | 2000 | 9.37 | 0 | 2.07 | 0.10 | 5.36 |
| area 22, all on | 1900 | 8.48 | 0.00 | 0.36 | 0 | 0 |
| | 1950 | 6.06 | 0 | 2.06 | 0.00 | 5.04 |
| | 2000 | 10.43 | 0 | 2.61 | 0.10 | 5.48 |

From 1950 the fuel burnt outside the furnaces is more than the furnaces' on the generic endowment (10.4 GJ a head
against 2.2 in 1950, 20.7 against 3.2 in 2000), and none of it was in matter's own count. The cars, buses,
airliners, lorry, container ship and gas station of the top layer burn most of it.

### What the count finds

- **The gap in 1750 is warmth's.** Matter draws 7.0 GJ of coal a head and no firewood; England and Wales burnt
  20.8 GJ of coal a head and 3.7 of firewood (Appendix I, part 1, over its people). Matter's food, 3.7 GJ a head
  (2,400 kcal a day), and its horses' fodder, 3.7, sit below England's 4.7 and 5.5. Warmth's level, the open
  fire against the stove and the firewood no run burns are the next piece's (`matter-warmth`).
- **Matter throws away joint products.** The refinery and the coke oven make every fraction at once, and matter
  takes only what it needs: what is made and taken by no row (no fuel is in final demand) is 0.01 GJ a head in 1750,
  4.4 in 1850 and 25 in 1950 on the generic endowment, nearly two thirds of the crude oil drawn that year. History's oil is all oil consumed, so the measure counts what
  is drawn; but a world that used its fractions would draw less crude for the same petrol. A finding for the
  probe of joint products.
- **Oil and gas.** From 1860 on the generic endowment the gas wells and the oil field carry most of matter's
  energy, where England burnt coal: the generic endowment's deposits, not the count.

## What moved

No row, price or activity moved. With every switch off and with all seven on, `history -- run`'s `run.csv`
less its time column is main's to the bit, and so are `core_bridge`'s `bridge.csv` and printed lines and
`core_card`'s printed lines, but for their timings.

What moved, on purpose, are lines of measure: the energy rulers in `rulers` (on both regions) and in
`history -- run`'s ruler lines, and `mended`'s energy line. Each ruler line, matter's figure before and after:

| ruler | year | history | generic, all off | generic, all on | area 22, all off | area 22, all on |
|---|---|---|---|---|---|---|
| `coal_share_ew` | 1750 | 0.588 | 0.96 to 0.484 | 0.95 to 0.457 | 0.96 to 0.486 | 0.945 to 0.457 |
| `coal_share_ew` | 1800 | 0.77 | 0.959 to 0.493 | 0.954 to 0.473 | 0.959 to 0.494 | 0.945 to 0.473 |
| `coal_share_ew` | 1850 | 0.914 | 0.966 to 0.689 | 0.962 to 0.685 | 0.965 to 0.688 | 0.947 to 0.675 |
| `coal_share_ew` | 1870 | 0.939 | 0.134 to 0.1 | 0.951 to 0.877 | 0.673 to 0.265 | 0.833 to 0.829 |
| `coal_share_ew` | 1900 | 0.952 | 0.129 to 0.0865 | 1.1e-08 to 0.0313 | 0.361 to 0.42 | 0.172 to 0.149 |
| `coal_share_ew` | 1950 | 0.855 | 0.0327 to 0.0128 | 4.9e-13 to 0.0222 | 0.564 to 0.244 | 0.35 to 0.172 |
| `coal_share_ew` | 1970 | 0.47 | 0.0124 to 0.0134 | 4.04e-13 to 0.0224 | 0.0215 to 0.0875 | 4.69e-09 to 0.0342 |
| `coal_share_ew` | 2000 | 0.104 | 0.0107 to 0.0141 | 3.05e-13 to 0.0216 | 0.051 to 0.0834 | 0.0168 to 0.167 |
| `coal_share_fuels_us` | 1870 | 0.265 | 0.139 to 0.128 | 0.998 to 0.999 | 0.696 to 0.306 | 0.887 to 0.949 |
| `coal_share_fuels_us` | 1900 | 0.732 | 0.138 to 0.114 | 1.2e-08 to 0.0418 | 0.387 to 0.541 | 0.212 to 0.226 |
| `energy_gj_ew` | 1750 | 35.3 | 3.49 to 14.5 | 3.37 to 14.4 | 3.49 to 14.6 | 3.37 to 14.5 |
| `energy_gj_ew` | 1800 | 50.8 | 3.88 to 16 | 3.78 to 16.1 | 3.88 to 16.1 | 3.78 to 16.2 |
| `energy_gj_ew` | 1850 | 91.3 | 4.94 to 24.3 | 5.42 to 26.2 | 4.95 to 24.4 | 5.33 to 26 |
| `energy_gj_ew` | 1870 | 122 | 5.37 to 19.2 | 6.49 to 35.8 | 5.77 to 31.1 | 6.65 to 35.8 |
| `energy_gj_ew` | 1900 | 152 | 4.9 to 18.4 | 5.29 to 18.6 | 5.18 to 20.3 | 5.3 to 15.8 |
| `energy_gj_ew` | 1950 | 140 | 3.88 to 49 | 4.28 to 50.8 | 5.87 to 41.7 | 5.76 to 39.4 |
| `energy_gj_ew` | 2000 | 208 | 20.3 to 86.4 | 21 to 87.9 | 93.6 to 123 | 110 to 172 |
| `fodder_share_ew_1750` | 1750 | 0.155 | new to 0.256 | new to 0.279 | new to 0.256 | new to 0.277 |
| `food_share_ew_1750` | 1750 | 0.134 | new to 0.253 | new to 0.255 | new to 0.253 | new to 0.254 |
| `muscle_share_ew_1870` | 1870 | 0.0497 | 1.08e-05 to 0.2 | 2.77e-05 to 0.108 | 1.14e-05 to 0.124 | 4.55e-05 to 0.108 |
| `oil_share_ew` | 1870 | 0.00037 | 0.3 to 0.166 | 0 to 0 | 0.293 to 0.6 | 0 to 0 |
| `oil_share_ew` | 1950 | 0.116 | 0.0787 to 0.796 | 0.0161 to 0.761 | 0.0035 to 0.554 | 0.117 to 0.574 |
| `oil_share_ew` | 1970 | 0.461 | 0.0299 to 0.703 | 0.00456 to 0.682 | 0 to 0.364 | 0 to 0.333 |
| `oil_share_ew` | 2000 | 0.42 | 0.0156 to 0.645 | 0.00158 to 0.637 | 0 to 0.156 | 0 to 0.131 |
| `oil_share_fuels_us` | 1870 | 0.00278 | 0.31 to 0.211 | 0 to 0 | 0.304 to 0.694 | 0 to 0 |
| `oil_share_fuels_us` | 1900 | 0.0245 | 0.31 to 0.27 | 0.0772 to 0.155 | 0.613 to 0.459 | 0.788 to 0.773 |
| `water_share_ew_1750` | 1750 | 0.006 | new to 0.00547 | new to 0.00533 | new to 0.00539 | new to 0.00531 |
| `wind_share_ew_1750` | 1750 | 0.011 | new to 0.0002 | new to 0.000195 | new to 0.000197 | new to 0.000194 |
| `wood_share_ew_1750` | 1750 | 0.105 | new to 3.38e-14 | new to 0.00311 | new to 3.54e-14 | new to 0.00559 |
| `wood_share_fuels_us` | 1870 | 0.732 | 0 to 0 | 0.00208 to 0.000942 | 1.49e-12 to 6.03e-13 | 0.113 to 0.051 |
| `wood_share_fuels_us` | 1900 | 0.216 | 0 to 0 | 0 to 3.62e-06 | 2.29e-14 to 1.49e-14 | 0.000112 to 0.000494 |

`wood_share_fuels_us` moves on area 22 and with every switch on, and stays at nothing on the generic endowment with
every switch off, where matter burns no firewood. `mended --quick`'s energy line: "like for like" (7.97, 8.50,
9.46 and 8.92 GJ a head in 1750, 1800, 1850 and 1900, all off on the generic endowment; 7.91, 8.47, 10.08 and 9.30
all on) becomes "as history counts it" (14.53, 16.04, 24.27 and 18.42; 14.44, 16.12, 26.20 and 18.60), and its
list's line "food-and-fodder GJ 1750" (7.97, 7.91, 7.92) becomes "as history counts it, GJ 1750" (14.53, 14.44,
14.46). On area 22 the same line goes from 7.97 to 14.57 (all off) and 7.91 to 14.49 (all on). Matter's own
`energy_gj` and every other line `mended`, `rulers` and `history` print are as they were.

## Commands

- `cargo run --profile work -p isostate-matter --example energy_count -- [--set p.era.NAME=1 ...] [--land FILE]
  [--out DIR]`: the count by decade, every row that takes a fuel by how it is counted, and the heating values;
  it writes `energy-count.csv` and `energy-count.png`.
- `cargo run --profile work -p isostate-matter --example rulers -- [--land FILE]`: every ruler beside its
  measure, the new lines among them.
- `cargo run --profile work -p isostate-matter --example mended -- --quick [--land FILE]`: the list, its energy
  line now as history counts it.
- `cargo test --profile work -p isostate-matter --test energy_count`: on a menu made by hand, a fuel is counted
  where it is burnt and not where it is a material; on Earth's menu, every switch off and all seven on, every
  row that takes a fuel is counted one way and none is in none, and every furnace's heating value is the
  count's; every new measure is named and given.
