# History's rulers for matter, each read from its source

Written on 11 December 2026 for the first step of matter's route (`docs/designs/matter-route.md`):
the yardstick every mend of matter is measured against. It moves no number of matter's. The
rulers are rulers, never targets: a ratio of matter's figure to history's says how far apart the
two are, and no ratio on this page, or printed by the command it describes, is a pass of anything.

**Checked against sources on 11 December 2026.** Every line of the table
(`crates/isostate-matter/data/rulers.toml`) was read that day from a source opened on the web, or
is marked as not read. Of **33 lines, 26 are read, 3 estimated and 4 unchecked**, from 18 sources.
Of the 26 read lines, 18 are set beside one of matter's measures, 6 are lines of working time
(rulers of their own, which turn a source's days into hours), and 2 are prices that no measure of
matter's yet matches. An estimated line rests on something not read (the people of a year that is
not a census year, say) and is printed but never set beside matter; an unchecked line found no
open source and has no points. The table was committed before any command set matter beside it,
and each line added later was committed before the run that first printed it.

**What the check changed most.** The six lines of round figures the history run carried until
today ("the standard historical statistics", with no source opened) are gone. Coal's share of
energy is now Warde's for England and Wales: 0.59 in 1750 (the round figure was 0.6), 0.86 in 1950
(0.9) and 0.10 in 2000 (0.16). Charcoal's share of pig iron is King's 0.23 in 1788, where the
round figures had 0.9 in 1750 falling to 0.2 by 1790. Britain's iron and steel a head by decade,
and iron hulls' share of ships, found no open source and are unchecked; iron, steel, copper and
aluminium a head are now the United States' (the USGS's apparent consumption, 1900, 1950 and 2000)
and Britain's pig iron a head in 1852 (Scrivenor). The largest change is coal in the 1740s: the
route's page had it at 16 to 25 hours a tonne. Read from Clark and Jacks's cost shares and wages,
at the hewer's shift, it is **4.2 hours a tonne**, and that is a lower bound (below, "Coal").
Matter's 1.55 sits under even that.

## The table and the command

`data/rulers.toml` holds, for each line: a key and a plain name; the unit its points are in and the
unit they are compared in; the region; the definition as the source states it; the measure of
matter's it is set against and the difference between the two definitions; its points by year,
each with its source's id, the table or page, and the arithmetic from the source's numbers; and its
status. The sources (`[[source]]`) carry author, title, year, a public address and the date read.
A factor from one unit to another is by definition and says so (a long ton is 1,016.05 kg, a short
ton 907.185 kg, a barrel 0.158987 cubic metres). `src/rulers.rs` reads the table at compile time.

The one measuring command:

    cargo run --profile work -p isostate-matter --example rulers -- [--set p.NAME=V ...] [--world FILE] [--land FILE] [--out DIR]

It runs matter's history from 1750 to 2050 and prints, for every read line, history's points
beside matter's figure at the nearest decade and the ratio of matter's to history's; matter's whole
energy mix where history's is read; coal's hours a tonne by decade (the chosen row's own hours and
the whole chain's, rents in) and at the six steps from `principles::prices` (rents on farmland and
town land only); the lines of working time; and the lines not compared, with why. It writes
`rulers.csv`, `coal.csv` and four charts on log scales (coal, metals, energy a head, the mix) to
`--out`. It says in its own print that every ratio rests on matter's rows, which nobody has yet
read against a source, until matter-sources-apply lands.

`--set p.NAME=V` is read by `Settings::from_args` and reaches the menu. `--world FILE` is a world
file as `worlds::load` reads it (`data/worlds/others/earth.toml` by default); it is taken out of the
arguments first, since `from_args` reads `--world` as a file of the world's constants. The region is
the generic endowment over 40,000 km2 unless `--land` names a played area: area 22's land file is
made with `cargo run --profile work -p isostate-matter --example crust_planets -- --seeds 22 --lands DIR`
and passed as `--land DIR/land-22.bin`. The hooks' `worlds::setup_with` was not on main when this
was built, so the example carries its own copy of `worlds::setup` that passes the settings; it
gives way to `setup_with` once that lands.

The command takes 16.0 to 16.8 seconds of wall time for its run of 31 decades on the generic
endowment (three runs), and the whole command 16.2 to 17.1; the history example's own run took
18.6 seconds just after, timed the same way, on a machine other builds were sharing. On area 22 the
run took 105 to 126 seconds (two runs), six to eight times the generic endowment's.

The history run's report (`examples/history.rs`, `run`) now prints these same read lines in place
of the round figures, each with its key, region and source ids, and checks at every decade that the
measures `src/rulers.rs` works out equal its own: they are a copy of its arithmetic, unchanged.
`history::rulers()` returns the read lines of the table (its signature changed, since only the
history example called it).

![Coal's hours a tonne: matter's row and chain by decade beside history's rulers, on a log scale](../shots/matter-rulers-coal.png)

## The sources

These give rulers. By the route's rule, no mend reads a rate or a bill from any of them.

- **Clark and Jacks (2006)**, "Coal and the Industrial Revolution, 1700-1869", UC Davis working
  paper 06-16, the open version of their 2007 article in the *European Review of Economic History*.
  Table 1, pithead prices in the north-east (s./ton, by decade); Table 6, the composition of costs
  (mining labour 40.7 per cent in 1717-59, 45.4 in 1800-30, 51.0 for Britain in 1830-60); Table 7,
  hewers' day wages predicted from farm wages (17.5d. in the 1740s, 36.7d. in the 1800s, 52.5d. in
  the 1850s). It gives costs and wages, not hours.
- **Galloway (1898)**, *Annals of Coal Mining and the Coal Trade*, public domain on the Internet
  Archive. Page 283, the engineer Jars's visit of 1765: at Walker Colliery the hewers worked six or
  seven hours and dug twenty to twenty-five baskets of 6 hundredweight; the boys stayed from two in
  the morning to past four in the afternoon. Page 468, the coalowners' committee of 1832: two thirds
  of the hewers earned their day in six hours, one third in seven, and eight hours "had always been
  considered as the customary day's work for a hewer".
- **The National Mining Association's table** of the Bureau of Mines' series, "Growth of the
  Bituminous Coal Mining Industry in the United States, 1900-1971": 2.98 net tons a man-day and 234
  days in 1900; 6.43 and 157 days in 1949.
- **The EIA's Annual Coal Report, Table ES2**, short tons an employee-hour, 1949 to 2024: 0.72 in
  1949 and 6.99 in 2000 for all mines, 0.68 and 4.15 for deep mines east of the Mississippi. Its
  note 1 says figures to 1973 were reported a day and turned into hours at eight hours.
- **Wikipedia, "United Mine Workers"**: the eight-hour day won in 1898.
- **The UK government's historical coal data**, output and employment from 1853 (Open Government
  Licence): 207 million tonnes and 692 thousand people a year in 1893-1902.
- **Voth (2001)**, "The longest years", *Journal of Economic History*: a man's working year in
  England from witnesses' accounts, 2,576 hours in 1760, 3,328 in 1800, 3,356 in 1830 (Table 5).
- **Huberman and Minns (2007)**, "The times they are not changin'", *Explorations in Economic
  History*: hours a week (Table 1) and a year (Table 3) of full-time workers in the United Kingdom
  and the United States, 1870 to 2000, and the days a week they take as full time (note 4).
- **Warde (2007)**, *Energy Consumption in England & Wales, 1560-2000*: energy a head in GJ and each
  carrier's share, year by year (Appendix I; Tables 4, 5 and 7).
- **The EIA's estimates of primary energy in the United States, 1635-1945**: coal, petroleum, gas,
  hydroelectricity and wood in 1870 and 1900.
- **The USGS's Data Series 140** (public domain): apparent consumption of steel, pig iron, copper and
  aluminium in the United States; and **Wikipedia, "United States census"**, for the people.
- **King (2003)**, *The Iron Trade in England and Wales 1500-1815*, a thesis kept open by the
  Archaeology Data Service: 14,200 tons of charcoal pig and 48,200 of coke pig in 1788.
- **Scrivenor (1854)**, *History of the Iron Trade*, public domain on the Internet Archive: Britain's
  pig iron from 1740 to 1830 (pages 136-137) and in 1852 (page 302); and **Wikipedia, "1851 United
  Kingdom census"**, for Britain's people in 1851.
- **Our World in Data, from the Energy Institute**: crude oil's price since 1861.

Opened and not used: Ashton and Sykes's *The Coal Industry of the Eighteenth Century* is on the
Internet Archive only as a lending copy; the EHS's page for King's data has no open files; the
USDA's bulletin of hours a unit of field crops could not be fetched; and Mitchell's *British
Historical Statistics* is not open.

The crate's two older ruler tables, `data/history.csv` (the years elements were first got) and
`data/prices.csv` (five metals' prices), are matter-sources-apply's, and are left as they are.

## Conversions, and the working day each used

- **North-east England, all mining labour** (`coal_hours_ne_england`): labour's share of costs times
  the pithead price over the hewer's day wage gives the days of labour a ton paid for, at a hewer's
  wage: 0.653 in the 1740s, 0.723 in the 1800s, 0.617 in the 1850s. Days become hours at the hewer's
  shift (`day_hewer_ne_england`: 6.5 hours in 1765, 6.33 in 1832, by straight line between): 4.18,
  4.55 and 3.84 hours a tonne. The ton is taken as the long ton, since the paper writes s./ton. This
  is a **lower bound**: every day is priced at the hewer's wage, the highest at the pit, and timed at
  his shift, the shortest. Had every day been a boy's fourteen hours, at the same wage, the 1740s
  would read 9.0 hours a tonne; the share of each is not in the source.
- **Walker Colliery, hewing alone** (`coal_hewing_walker_1765`): 6.5 hours over 22.5 baskets of 6
  hundredweight, 0.95 hours a tonne. No working-day line: the source gives the shift with the work.
- **United States, bituminous** (`coal_hours_us_bituminous`): one over net tons a man-day, at the
  eight-hour day (`day_us_coal`, 1898): 2.96 hours a tonne in 1900, 1.37 in 1949.
- **United States, Table ES2** (`coal_hours_us_all`, `coal_hours_us_east_underground`): already
  hours, the EIA's own conversion at eight hours to 1973: 1.53 and 1.62 hours a tonne in 1949, 0.16
  and 0.27 in 2000.
- **United Kingdom, 1900** (`coal_hours_uk_1900`, estimated): 299 tonnes a person a year at the full
  year of all workers (`year_uk`, 2,656 hours) gives 8.9 hours a tonne; no open source read gives the
  miner's year, which was shorter, so the line is printed and not compared.
- **Britain's working month**, for matter-labour: `rulers::working_month_britain(year)` reads
  `year_england` (Voth) to 1830 and `year_uk` (Huberman and Minns) from 1870, by straight line
  between: 215 hours in 1750, 277 in 1800, 255 in 1850, 221 in 1900, 176 in 1950 and 138 in 2000.
  Matter's own month is 208 hours. `rulers::hours_on(key, year)` reads any line of working time.

## Matter beside history

Matter's figure is at the nearest decade; the ratio is matter's over history's. Both regions run
under main's rules with every switch off. Printed by

    cargo run --profile work -p isostate-matter --example rulers -- --out DIR
    cargo run --profile work -p isostate-matter --example rulers -- --land DIR/land-22.bin --out DIR

| ruler | year | history | matter, generic endowment | ratio | matter, area 22 | ratio |
|---|---|---|---|---|---|---|
| coal_hours_ne_england | 1745 | 4.18 h/t | 1.55 (1750) | 0.371 | 1.55 | 0.371 |
| coal_hours_ne_england | 1805 | 4.55 h/t | 1.55 (1800) | 0.340 | 1.55 | 0.340 |
| coal_hours_ne_england | 1855 | 3.84 h/t | 1.55 (1850) | 0.403 | 1.55 | 0.403 |
| coal_hewing_walker_1765 | 1765 | 0.948 h/t | 1.55 (1760) | 1.64 | 1.55 | 1.64 |
| coal_hours_us_bituminous | 1900 | 2.96 h/t | 1.55 (1900) | 0.524 | 1.55 | 0.524 |
| coal_hours_us_bituminous | 1949 | 1.37 h/t | 1.55 (1950) | 1.13 | 1.55 | 1.13 |
| coal_hours_us_all | 1949 | 1.53 h/t | 1.55 (1950) | 1.01 | 1.55 | 1.01 |
| coal_hours_us_all | 2000 | 0.158 h/t | 1.55 (2000) | 9.83 | 1.55 | 9.83 |
| coal_hours_us_east_underground | 1949 | 1.62 h/t | 1.55 (1950) | 0.956 | 1.55 | 0.956 |
| coal_hours_us_east_underground | 2000 | 0.266 h/t | 1.55 (2000) | 5.84 | 1.55 | 5.84 |
| steel_kg_us | 1900 | 124 kg a head | 9.16 (1900) | 0.074 | 9.11 | 0.073 |
| steel_kg_us | 1950 | 477 kg a head | 16.8 (1950) | 0.035 | 17.8 | 0.037 |
| steel_kg_us | 2000 | 426 kg a head | 45.1 (2000) | 0.106 | 45.4 | 0.107 |
| iron_steel_kg_us | 1900 | 171 kg a head | 11.5 (1900) | 0.068 | 11.6 | 0.068 |
| iron_steel_kg_us | 1950 | 394 kg a head | 20.7 (1950) | 0.053 | 22.1 | 0.056 |
| iron_steel_kg_us | 2000 | 188 kg a head | 50.2 (2000) | 0.267 | 52.4 | 0.279 |
| pig_iron_kg_gb_1852 | 1852 | 130 kg a head | 8.19 (1850) | 0.063 | 8.33 | 0.064 |
| copper_kg_us | 1900 | 2.18 kg a head | 0.242 (1900) | 0.111 | 0.150 | 0.069 |
| copper_kg_us | 1950 | 8.89 kg a head | 0.520 (1950) | 0.058 | 0.300 | 0.034 |
| copper_kg_us | 2000 | 11.0 kg a head | 1.35 (2000) | 0.123 | 3.90 | 0.355 |
| aluminium_kg_us | 1900 | 0.030 kg a head | 0.0025 (1900) | 0.082 | 0.0025 | 0.082 |
| aluminium_kg_us | 1950 | 5.78 kg a head | 2.76 (1950) | 0.477 | 1.53 | 0.265 |
| aluminium_kg_us | 2000 | 24.5 kg a head | 6.40 (2000) | 0.261 | 1.86 | 0.076 |
| charcoal_iron_share_ew | 1788 | 0.228 | 0 (1790) | 0 | 0 | 0 |
| energy_gj_ew | 1750 | 35.3 GJ a head | 18.0 (1750) | 0.509 | 18.2 | 0.514 |
| energy_gj_ew | 1800 | 50.8 GJ a head | 8.98 (1800) | 0.177 | 8.98 | 0.177 |
| energy_gj_ew | 1850 | 91.3 GJ a head | 7.12 (1850) | 0.078 | 7.39 | 0.081 |
| energy_gj_ew | 1870 | 122 GJ a head | 4.06 (1870) | 0.033 | 4.45 | 0.036 |
| energy_gj_ew | 1900 | 152 GJ a head | 4.59 (1900) | 0.030 | 4.89 | 0.032 |
| energy_gj_ew | 1950 | 140 GJ a head | 3.91 (1950) | 0.028 | 7.20 | 0.051 |
| energy_gj_ew | 2000 | 208 GJ a head | 20.7 (2000) | 0.099 | 86.6 | 0.416 |
| coal_share_ew | 1750 | 0.588 | 1.000 (1750) | 1.70 | 1.000 | 1.70 |
| coal_share_ew | 1800 | 0.770 | 1.000 (1800) | 1.30 | 1.000 | 1.30 |
| coal_share_ew | 1850 | 0.914 | 1.000 (1850) | 1.09 | 1.000 | 1.09 |
| coal_share_ew | 1870 | 0.939 | 0.130 (1870) | 0.138 | 0.683 | 0.727 |
| coal_share_ew | 1900 | 0.952 | 0.130 (1900) | 0.137 | 0.371 | 0.390 |
| coal_share_ew | 1950 | 0.855 | 0.033 (1950) | 0.039 | 0.668 | 0.781 |
| coal_share_ew | 1970 | 0.470 | 0.012 (1970) | 0.026 | 0.022 | 0.046 |
| coal_share_ew | 2000 | 0.104 | 0.011 (2000) | 0.103 | 0.057 | 0.544 |
| oil_share_ew | 1870 | 0.00037 | 0.282 (1870) | 762 | 0.236 | 638 |
| oil_share_ew | 1950 | 0.116 | 0.077 (1950) | 0.668 | 0.0087 | 0.075 |
| oil_share_ew | 1970 | 0.461 | 0.029 (1970) | 0.062 | 0 | 0 |
| oil_share_ew | 2000 | 0.420 | 0.015 (2000) | 0.036 | 0 | 0 |
| muscle_share_ew_1870 | 1870 | 0.050 | 0 (1870) | 0 | 0 | 0 |
| coal_share_fuels_us | 1870 | 0.265 | 0.141 (1870) | 0.531 | 0.743 | 2.80 |
| coal_share_fuels_us | 1900 | 0.732 | 0.142 (1900) | 0.194 | 0.406 | 0.555 |
| wood_share_fuels_us | 1870 | 0.732 | 0 (1870) | 0 | 0 | 0 |
| wood_share_fuels_us | 1900 | 0.216 | 0 (1900) | 0 | 0 | 0 |
| oil_share_fuels_us | 1870 | 0.0028 | 0.306 (1870) | 110 | 0.257 | 92 |
| oil_share_fuels_us | 1900 | 0.025 | 0.309 (1900) | 12.6 | 0.594 | 24 |

(A share printed as 0 for area 22 may be a trace below a billionth: the charcoal share in 1790 is
2e-13 and the wood share in 1870 6e-13.)

Matter's whole energy mix in 1870, at its first conversion: on the generic endowment coal 0.13, gas
0.51, oil 0.28 and wind 0.08 (4.1 GJ a head); on area 22, coal 0.68, oil 0.24 and wind 0.08, with
no gas (4.5 GJ a head). The matter verdict's "60 per cent of energy" from oil and gas in 1870 named
no region; on these two it is 79 per cent and 24 per cent. History's 1870 has oil at 0.04 per cent
of England and Wales's energy and 0.3 per cent of the United States' fuel.

## What it shows

- **Coal is one pit of about 1950 at every date.** The chosen row is the same (mine bituminous coal
  field ore, typical, 50 m) from 1750 to 2050 and on both regions, at 1.55 hours a tonne; the whole
  chain adds 0.05 hours in 1750 and almost nothing after. Against history that is at least 2.5 times
  too cheap in the north-east in the eighteenth century (the bound is a lower one, so the gap is
  larger), half the United States' hours in 1900, right for the United States in 1949, and six to ten
  times too dear by 2000. The route's fault, labour that never changes with the era, is what this
  shows; the hewing at Walker in 1765 (0.95 hours a tonne for the hewer alone) says the gap in 1750 is
  in everything around the face, not the face itself.
- **Energy a head falls while history's rises.** Matter's falls from 18 GJ a head in 1750 to 4 in
  1870, and stays near 4 to 1950, while England and Wales's rose from 35 to 122 and 152. From 1870 to
  1950 matter is three to five per cent of history; in 1750 it is half.
- **The mix has no muscle and no wood.** Matter's energy is all coal until 1860, where England and
  Wales's had 41 per cent of other carriers in 1750, food, fodder and firewood most of it; and the
  United States' fuel was 73 per cent wood in 1870, where matter's is none. Then oil and gas arrive in
  1870 at a quarter to four fifths of matter's energy, a hundred to a thousand times history's share.
- **Metals a head are a thirtieth to a half of history's.** Steel is 3 to 11 per cent of the
  United States' use, iron and steel 5 to 28 per cent, Britain's pig iron of 1852 six per cent,
  copper 3 to 36 per cent and aluminium 8 to 48 per cent. Much of the gap is definition: history
  counts all metal used, the capital stock, machines and exports among it, where matter counts metal
  built into the region's basket and services.
- **Charcoal iron is gone by 1790.** Matter's charcoal share is nothing, where 23 per cent of the
  pig iron of 1788 was still charcoal pig.

None of this is a fault of the rulers to be closed by a rule. Each is a measure for the mends of the
route, which run this command after merging main, with their switch on and with all off.

## Definitions that could not be matched

- **Energy a head and every share of it**: Warde counts the food and fodder that people and horses
  eat; matter counts the work they give, a few per cent of it. Matter's figure is bound to be lower
  where muscle matters, and its muscle share near nothing; the lines are compared with the
  difference said on each.
- **The United States' mix** counts coal, gas, petroleum, hydroelectricity and fuelwood, with no
  muscle, wind or water mills; it is set beside matter's share of heat from burning (coal, wood and
  peat, oil, gas).
- **Coal's hours**: the north-east's figure is a bound; Walker's is hewing alone; the United States'
  2000 is mostly surface mining of western coal, which matter's deposits do not hold. Matter's figure
  is the chosen row's own hours, which leave out the capital and supplies Clark and Jacks also count.
- **Oil against coal at the source, a GJ**: both prices are read (crude 3.86 dollars a barrel in 1870
  and 1.19 in 1900; bituminous coal 1.04 dollars a short ton at the mine in 1900), but no open source
  read gave the heat of a barrel or a ton in those years, or coal's price in 1870. The line is
  unchecked.
- **The bridge's goods**: of the sixteen goods the bridge maps (less services, which has no
  counterpart), coal alone found an open source of hours a unit. Grain, wool, timber, stone, clay,
  iron ore, charcoal, iron, steel, tools, cloth, bricks, machinery and rails are unchecked. M2 was
  on main when this was finished, so the bridge (`examples/core_bridge.rs`) now has history's column,
  read by `rulers::bridge_hours` from the two coal lines marked `bridge_good = "coal"`: in the
  content's unit of coal (29 kg), 0.121 hours in 1750 (north-east England, 1745) and 0.086 in 1900
  (the United States' bituminous mines), beside matter's 0.046 and 0.045. The other goods show none.
- **Iron and steel's share of ships built** is unchecked.
