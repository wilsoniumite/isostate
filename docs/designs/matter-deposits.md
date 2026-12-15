# Matter's deposits read from their sources

Written on 15 December 2026, a piece of matter's route (`matter-route.md`, `matter-mended.md`, "What remains",
item 3). This is the deposits' page. Its first half, here, reads oil and gas; the coals, the iron ores and the
types of the 1993 grade-tonnage data follow as a second half, which adds its sections below. Everything here is in
`crates/isostate-matter`, which the game does not read.

## In short

- **What was wrong.** `data/deposits.toml` put matter's shallowest oil at 500 m and its shallowest gas at 1,000 m,
  so the first band of oil any well could draw lay at 1,000 m. History's first oil came from a well of 70 feet.
  With the reach on (`p.era.reach`), matter drew no oil or gas at all in 1870: the line under the ruler was met,
  but only because the oil was out of reach ("right for a wrong reason", `matter-mended.md`, fault 3).
- **What was read.** Oil now starts at 21 m, the Drake well of 1859, and gas at 8 m, William Hart's well at
  Fredonia. Oil's share is the world's oil in place, 9 trillion barrels of conventional crude and condensate;
  gas's is the world's recoverable gas, 15,401 trillion cubic feet, since no open source gave gas in place. Both
  shares fall: oil's endowment to about a third of what it was, gas's to about a seventh.
- **The crust's constants** were taken twice on today's planets 1 to 8, now made on the game's own land (the
  lowland, arcshore): once before the table changed and once after. Between the two, only oil's and gas's moved.
- **What it says.** With every switch on, matter now burns oil for 0.43 of all its energy in 1870 on the generic
  endowment, and 0.40 on area 22 (0.26 and 0.38 with the farms' switch on too, since it landed), against England
  and Wales's 0.00037. The line misses by three orders, and the
  miss has a cause one can name (below). The reach hides no fault any more: every band of oil and gas within the
  wells' reach is in the table and drawn.

## What was read, and how each figure became matter's field

Before any source was opened, two rules were fixed. **The top of a range** is the shallowest depth from which a
source shows oil (or gas) drawn by a well or a pit sunk for it, in the 1850s and 1860s for oil and from 1821 for
gas. A spring or a seep at the surface does not count: its oil has already left the deposit, and no method of
matter's draws it. **The share** is oil in place, as the table's head defines it (the share of the element's
crust, within the range, that sits in deposits of the type); where a source gives only what can be recovered, it is
taken as given and said so, and scaled by a recovery factor only where a source gives one. Every line changed in the
table carries its source and arithmetic, and was committed before the run that used it.

| field | was | now | read from |
|---|---|---|---|
| oil field, `depth_m` | 500 to 4,000 m | 21 to 4,000 m | Carll's report of 1880 on the oil regions of Pennsylvania (pp. 421-425): the Drake well found oil "at a depth of 70 feet", before it reached the first oil sand |
| oil field, `share` | 1.0e-2 | 3.268e-3 | the EIA's International Energy Outlook 2008, "Defining the limits of oil production": conventional crude oil and lease condensate, about 9 trillion barrels initially in place |
| natural gas field, `depth_m` | 1,000 to 5,000 m | 8 to 5,000 m | Wikipedia, "Fredonia Gas Light Company": Hart's well of 1821, about 27 feet deep (an abstract of 2014 quotes the Fredonia Censor's same 27 feet, and dates the well 1825) |
| natural gas field, `share` | 5.0e-3 | 5.856e-4 | the USGS World Petroleum Assessment 2000, table ES-1: 15,401 trillion cubic feet, the world's total with the United States: produced, reserves, reserve growth and undiscovered |

- **The arithmetic.** For oil: 9e12 barrels × 0.158987 m³ × 0.86 t/m³ (crude oil's density in `minerals.csv`) is
  1.2306e12 t of crude, and its carbon (0.8501 of it, by crude oil's formula) 1.0462e12 t. The crust of the range
  over the earth's land is 1.49e8 km² × 1e6 m²/km² × 3,979 m × 2.7 t/m³ × 200 ppm of carbon: 3.2015e14 t. The share
  is the one over the other. For gas: the cubic feet at 60 °F and one atmosphere (the source states no conditions)
  are 1.8409e16 moles; in the type's own proportions by weight (methane 0.80, ethane 0.06, propane 0.03) a mole
  holds 1.0639 moles of carbon, 2.3523e11 t in all, over 4.0166e14 t of crust.
- **A check, not used.** The same USGS table gives 3,021 billion barrels of recoverable oil, and the same EIA page
  says petroleum engineers often cite a third as the world's ultimate recovery: three times 3,021 is 9.06 trillion,
  the in-place figure read.
- **The EIA as a witness.** The EIA publishes the historical series that gives one of the oil rulers. The outlook
  read here is a different work with nothing in it on 1870 or 1900; it is named on the line so that a reader can
  weigh it.
- **What found no figure.** No open source opened splits oil or gas by depth counting what was there before working
  (USGS Circular 1118's tables count only what was still undiscovered in 1995, which leaves out the shallow oil found
  first), so no type has a split and each spreads evenly over each metre of its range: the band 0 to 100 m gets
  0.0199 of oil's metal and 0.0184 of gas's. No source gave a part offshore, so none was taken out: both figures
  count the sea shelves, and matter's crust is land only. Carll says the first wells of a district "produce but little
  salt water with the oil", with no figure, so the grade (crude oil 0.3 of a well's fluid) stands. No source gave a
  typical field's size: `tonnage_mt` stands, and no rule reads it.
- **The marks.** Both rows are now `corrected`, read on 15 December, with the witnesses BOOK, EIA and USGS (oil) and
  WP and USGS (gas). Of the table's 64 types, `depth_m` and `share` are now read against a source on 2 (none before);
  `minerals` on 11, as before. `data/SOURCES.md` names each work.
- **What the table can hold now.** A type may carry `depth_share`, its metal split by band of depth where a source
  gives one (each band its range overlaps, the shares summing to 1). Only the generic endowment reads it; a played
  area's split is the globe's. No type has one yet: it is there for the coals, in the second half.

## The crust's constants, twice

The constants k (`data/crust.toml`) make planets 1 to 8, summed, hold the metal the table gives each type. They
were calibrated on 10 December, on planets the globe no longer makes: its maths moved to libm on 15 December, and
the game's land became the lowland. Matter's planets now take the game's land: `crust::game_land` lays the core's
six lowland settings on the globe's default, and `examples/crust_planets.rs` makes every planet with it (a test reads
the core's file to hold the two copies the same).

- **Commit A**, with the table unchanged: the planets' move alone. Every type's k moved, from 0.08 times (lignite)
  to 6.6 times (nickel laterite), the median 1.16; oil's 1.48 times, gas's 2.72. The generic endowment reads no k,
  and its runs printed the same to the last digit.
- **Commit C**, after the table: only oil's k (1.210835e-3 to 4.255794e-4) and gas's (1.321699e-2 to 1.920455e-3)
  moved. Every other type kept its k to the six printed digits.
- **Area 22 is another place.** On the game's land, planet 22's played area lies at 24.6° N 29.1° E, where the old
  land put it at 20.6° N 121.1° W. So "area 22" before and after A are two areas, and its numbers move for that
  reason before any of this piece's.

Command: `crust_planets --seeds 1-8 --out DIR --lands DIR --calibrate crates/isostate-matter/data/crust.toml`.

## Where the globe lays oil and gas

From the land files of the played areas of planets 1 to 8 and 22 (each only a part of its planet), made after C,
`examples/deposits.rs --lands DIR`:

- oil from the band 0 to 100 m on areas 1, 6, 8 and 22; from 100 to 500 m on 2, 4 and 5; from 500 m on 7; none on 3.
  Area 6 holds 0.15 of its oil rock in the top 100 m and 0.41 between 100 and 500 m. So the globe does lay oil near
  the surface, and the new range lets it in.
- gas only from 1,500 m, on areas 1 and 4; none elsewhere. The globe lays no shallow gas on any played area, so on a
  played area the gas's new top changes nothing: that is the globe's finding, and nothing in the globe was changed.

## The endowment by type and band

`examples/deposits.rs [--land FILE]` prints, for every type, the metal the region holds in each band (plain
arithmetic, no solve), and writes it as a CSV.

| region | oil, t of carbon | oil by band (0-100, 100-500, 500-1500, 1500-3000, 3000-6000 m) | gas, t | gas by band |
|---|---|---|---|---|
| generic, before | 7.56e8 | 0, 0, 0.286, 0.429, 0.286 | 4.32e8 | 0, 0, 0.125, 0.375, 0.500 |
| generic, after | 2.81e8 | 0.020, 0.101, 0.251, 0.377, 0.251 | 6.31e7 | 0.018, 0.080, 0.200, 0.301, 0.401 |
| area 22, before (the old land) | 4.36e7 | 0, 0, 0.721, 0.279, 0 | none | |
| area 22, after A | 3.75e8 | 0, 0, 0.845, 0.155, 0.0005 | none | |
| area 22, after C | 1.45e8 | 0.002, 0.091, 0.767, 0.140, 0.0005 | none | |

## Oil and gas from 1850 to 1920

`examples/deposits.rs --run [--set p.era.NAME=1 ...] [--land FILE]` runs the history and prints, each decade,
oil's and gas's share of all energy as history counts it (the measure the England and Wales ruler is set against),
oil's share of the fuels drawn (the United States ruler's), the band each is drawn from, and the rent on each band's
sites. "All on" is the six switches `mended` set when this was measured: tasks, plant, carting, back, reach and
drilling.

| region, 1870 | all off | all on | all on but reach |
|---|---|---|---|
| generic, before: oil, gas | 0.166, 0.519 | 0, 0 | 0.044, 0.733 |
| generic, after: oil, gas | 0.170, 0.516 | 0.430, 0.338 | 0.256, 0.518 |
| area 22, before: oil | 0.600 | 0 | 0.518 |
| area 22, after C: oil | 0.700 | 0.401 | 0.848 |

Beside the rulers (reported, never required): England and Wales's oil was 0.00037 of all energy in 1870; the United
States's petroleum 0.00278 of fuel and water power in 1870 and 0.0245 in 1900. Matter's oil of the fuels drawn, all
on: generic 0.539 in 1870 and 0.303 in 1900; area 22 0.463 and 0.849. Gas has no ruler.

- **The bands.** With every switch on, from 1860 to 1870 oil is drawn from the top two bands only (a quarter from the
  top 100 m, three quarters from 100 to 500 m), and so is gas; from 1880, with the cable tool's reach past 1,000 m,
  the band from 500 to 1,500 m joins. The shallow sites are full: oil's top band at its capacity with a rent of 0.9
  hours a tonne of ore, gas's two top bands at theirs with rents of 5 to 7.5 hours.
- **With the farms' switch too.** `p.era.farms` landed while this was measured, and `mended`'s "all on" now
  includes it. With all seven on, 1870's oil is 0.262 of all energy on the generic endowment (gas 0.307) and 0.379
  on area 22; with all seven but the reach, 0.233 and 0.714. The bands drawn are the same, and the reach's test below
  holds for these runs too.
- **Crude against coal, a GJ at the source.** Matter's crude oil over its bituminous coal as mined, by the crate's own
  heats: 0.22 with every switch off in 1870 and 1900; 0.57 (1870) and 0.48 (1900) with every switch on. The ruler
  `oil_over_coal_gj_us` is unchecked and holds no value.

### Why the oil line misses, from the run

Shallow oil made the 1870 line miss by more, as it was expected to. The causes, in the order the run shows them
(none is mended here):

1. **What matter burns oil for in 1870.** On the generic endowment, with every switch on, crude oil is burnt raw in
   furnaces for heat at 200 to 400 °C (0.8 of it at 200 °C); in 1900 the refinery takes a third and the rest is
   still burnt. History's crude of the 1860s went to the refinery for lamp oil; burning it for heat came decades later.
   On area 22, where the oil is scarcer, the refinery takes 0.96 of it in 1870, and oil is still 0.40 of energy as
   history counts it, because the count takes the crude drawn and the refinery's untaken joint products count as
   drawn.
2. **It is cheap at the well.** A GJ of crude costs a half to a quarter of a GJ of coal as mined, and even at a rent
   of 0.9 hours a tonne the shallow bands are full.
3. **The shallow bands' endowment.** The generic region holds the world's average oil in place a square kilometre,
   and the even spread gives the top 500 m 0.12 of it, drawn over 100 years (`deposit_years`): ample for a region of
   135,000 people.
4. **No well is ever dry**, and a well's lifetime output (`reach.toml`'s `[[output]]`) is an estimate that does not
   fall with the field.

The refinery's date and cost were not read here.

### The reach

The test, fixed before the run: with the reach on, every band of oil and gas that the sources place within the era's
well reach is in the table, and every band the run with the reach off draws in addition lies deeper than the reach.

**The reach hides a fault: no**, because on both regions every band within reach is in the table and drawn with the
reach on, and every band added with the reach off lies beyond it: gas from 500 to 1,500 m (its middle at 1,000 m) in
1860 and 1870, when the wells reached 777 and 926 m, and gas or oil from 1,500 to 3,000 m (2,250 m) from 1880 to
1900, when they reached 1,400 to 2,050 m. Its effect is now honest: shutting out the deep gas raises oil's share of
1870 from 0.26 to 0.43 on the generic endowment. The proposal on defaults stands: the reach on. Coal in 1900, as it
stands, is nought of energy at its first conversion with every switch on, reach on or off; the second half reads it
again after the coals.

## What moved with every switch off

This piece moves matter's numbers with every switch off on purpose. On the generic endowment (`mended --quick`):

- the menu gains 12 goods and 30 rows: the new ores of oil and gas in the top two bands at three grades, and their rows;
- 1870's oil and gas at the first conversion move from 0.300 and 0.534 to 0.307 and 0.529; 1900's energy by source
  from coal 0.129, gas 0.515, oil 0.290 to 0.128, 0.510 and 0.296;
- iron and steel a head in 2000 from 50.26 to 50.30 kg, a water wheel's power in 1860 from 76.7 to 75.5 MJ a head:
  prices move a little everywhere with the smaller gas endowment;
- the balance's shortfall from 3.6e-3 to 3.7e-3, the same small goods.

On area 22 everything moves, first with the game's land (another place) and then with the table.

## The checks

Every run, every switch off and on, on both regions: atoms 2.8e-14 mole, the books 1.1e-13 or better, no NaN price,
nothing unmet. The history run on the generic endowment with every switch on took 54 and 59 s of processor time,
against main's 45 and 52 s. `open_check`'s compared cells did not move (oil and gas have no type in the 1993 data);
only its counts of marks did. `cargo test --profile work -p isostate-matter` passes, `tests/deposits.rs` new among
them (every ore within its range; a split by depth well formed, keeping its type's total; the crust's land the
game's).

**Area 22's decades of 2000 and 2050**, which were Infeasible since the solver's piece (`matter-solver.md`): on the
game's land, 2000 is Optimal (after A and after C alike) and 2050 is still Infeasible. The move is the land's, not
oil's: area 22 is another place on the new planet, whose deposits answer 2000's basket.

## What is left

- For the second half: the coals, the iron ores and the 1993 data's types, with `depth_share` where a source splits
  a coal by depth, and coal in 1900 read again.
- A source for oil and gas by depth before working, for gas in place, and for a typical field.
- Matter burns crude raw for heat in 1870: the refinery's date, cost and what crude was for are a piece of their own.
- `crust::in_bands` keeps a bed lying wholly above a type's range at its own thickness (meant for placers), so a land
  file made with a deep range holds slivers of oil above it; the run drops them.

# The second half: the coals, the iron ores and the types of the 1993 data

Written on 15 December 2026, on the first half's machinery (`depth_share`, `examples/deposits.rs`,
`tests/deposits.rs`). The coals came first, since coal is what matter's run stands on from 1750 to 1900; then the four
iron ores; then a second reading of the sixteen types the 1993 grade-tonnage data cover.

## In short

- **What was read.** The coals' ranges, a split by depth, their shares and the coal's share of the rock, from three
  USGS works: Averitt's *Coal resources of the United States* (Bulletin 1412, 1975), with its world table, and an
  analysis of coal by rank from 1976. The iron ores from Bulletin 1082-C (1955) and Bulletin 1693's descriptive models.
  The sixteen types' typical tonnage and chief grade from the 1993 data and, for two, from Bulletin 1693's own figures.
- **What changed.** The coals hold 2.1 times the carbon they held, and more of it lies shallow: bituminous coal's top
  100 m held 0.08 of its carbon and now holds 0.29. Lignite and sub-bituminous coal reach to 500 m, anthracite to 1,200.
  Banded iron is now the taconite, at 27 per cent iron where it was 36.5; fourteen types' grades or tonnages moved.
- **What it does.** Very little to coal's lines. With every switch on, coal's hours a tonne along the chain in 1900 fall
  from 5.61 to 5.17 (the United States's bituminous coal took 2.96), and the deepest coal worked from 1750 to 1800 is now
  the top band, not 125 m. Coal's share of energy is untouched, and that is the finding: from 1860 matter burns oil
  and gas for nearly all its heat, coal 0.03 of energy in 1870 and 1900 against England and Wales's 0.94 and 0.95. The
  cause is oil's and gas's, found in the first half, not coal's.
- **The reach hides no fault in 1900**: every coal band drawn lies within the shafts of the time. Before 1860 part of
  the reach's effect is the bands' coarseness, not the era's.

## The coals

### What was read, and the rules fixed before

Before any run, four rules were written on the table's lines and here:

1. **The range** runs from the surface to the deepest coal the share's resource counts, so that the share is not spread
   over crust its source did not count. Averitt's world figure rests on the World Power Conference's survey, which
   counts hard coal to 1,200 m and "lignite and brown coal" to 500 m. Bituminous coal and anthracite are hard coal:
   0 to 1,200 m. Lignite and sub-bituminous coal: 0 to 500 m. No source opened says whether that survey counted
   sub-bituminous coal as brown coal; it goes with lignite because Averitt pairs the two low ranks against the other
   two, and the line says it is a judgement.
2. **The split by depth** comes from Averitt's United States coal by thickness of overburden. Of the coal he could
   classify, 91 per cent lies under less than 1,000 ft, 7.7 per cent under 1,000 to 2,000 ft and 1.3 per cent under
   2,000 to 3,000 ft; this is applied to all his coal to 3,000 ft (3,580 billion short tons), with his 388 billion at
   3,000 to 6,000 ft beside it. Each of his categories is spread evenly over its metres, the bands of `DEPTHS` take what
   falls in them, and the shares are scaled to sum to one. He gives no split by rank, so all four ranks take the same
   shape. His counts are of what remained in 1974; the 2 per cent mined before came from the shallow beds. And he warns
   that "less attention has been given to coal more than 1,000 feet below the surface": the split leans shallow by what
   was not yet known.
3. **The share** is the world's original coal in the ground, 16,620 billion short tons (Bulletin 1412, table 9), split
   by rank as the United States's (43.1 per cent bituminous, 28.1 sub-bituminous, 27.7 lignite, 1.1 anthracite):
   estimated, because the split is one country's. A rank's carbon is its tonnes times its heat as Averitt counts it (his
   Btu a pound) over the heat of matter's own dry, ash-free coal (by Dulong's formula on its atoms, as matter's furnaces
   reckon it), times that coal's carbon. The share is that carbon over the crust of the range (1.49e8 km² × the range's
   thickness × 2.7 t/m³ × 200 ppm of carbon). It counts coal in place; Averitt reckons about half of it recoverable.
4. **The coal's share of the rock** (`minerals`, on a dry basis) is one less the ash over one less the moisture, from the
   USGS's average analyses by rank of 1976 (Open-File Report 76-468, table 4A), the ash taken as the rock that is not coal.

| type | range, m | split by band (0-100, 100-500, 500-1,500) | share | the coal's share of the rock |
|---|---|---|---|---|
| lignite field | 0-150 → 0-500 | 0.311, 0.689 | 2.0e-2 → 4.218e-2 | 0.75 (read 0.750) |
| sub-bituminous coal field | 0-300 → 0-500 | 0.311, 0.689 | 2.0e-2 → 5.713e-2 | 0.82 → 0.892 |
| bituminous coal field | 0-1,200 (read, the same) | 0.289, 0.639, 0.072 | 3.0e-2 → 4.911e-2 | 0.80 → 0.877 |
| anthracite field | 0-1,500 → 0-1,200 | 0.289, 0.639, 0.072 | 0.5e-2 → 1.347e-3 | 0.85 (read 0.872, within 5 per cent) |

The world's carbon in coal by the table goes from 4.2e12 t to 8.9e12 t. The 1976 analysis says its lignites' ash is
"about 20 to 25 percent too high", most of them from Alabama and Mississippi; it is taken as given, and so agrees with
matter's 0.75. No open source gave a typical coal field's size: `tonnage_mt` stands, and no rule reads it. The UK's
Royal Commissions on coal of 1871 and 1905 were not opened: a world figure needs no scaling by land.

### The endowment by band

`examples/deposits.rs` (plain arithmetic, no solve), t of carbon in each band, the generic endowment (40,000 km²):

| type | before | after | after, by band |
|---|---|---|---|
| lignite field | 6.48e7 (0.67, 0.33 in the top two) | 4.56e8 | 0.311, 0.689 |
| sub-bituminous coal field | 1.30e8 (0.33, 0.67) | 6.17e8 | 0.311, 0.689 |
| bituminous coal field | 7.78e8 (0.083, 0.333, 0.583) | 1.27e9 | 0.289, 0.639, 0.072 |
| anthracite field | 1.62e8 (0.067, 0.267, 0.667) | 3.49e7 | 0.289, 0.639, 0.072 |

So the cheapest coal now lies higher: the top 100 m holds 3.7e8 t of bituminous carbon where it held 6.5e7.

### Coal from 1750 to 2050

`examples/deposits.rs --run [--set p.era.NAME=1 ...] [--land FILE]` now prints, every decade, coal's hours a tonne along
the whole chain (`coal_hours_chain`, bituminous coal as mined from its shallowest band, the price with its rents), coal's
share of all energy as history counts it and of the fuels drawn, iron and steel a head, the coal drawn from each band
with the deepest in use, and each rank's share by band, beside the read rulers at their years; it writes `coal-TAG.csv`.
"All on" is the seven switches `mended` sets (tasks, plant, carting, back, reach, drilling and farms).

The generic endowment, before and after the whole table (`TAG` before / after):

| year | coal h/t, all on | the same, all on but reach | the ruler | coal of all energy, all on | England and Wales | coal of fuels drawn, all on | the United States |
|---|---|---|---|---|---|---|---|
| 1750 | 7.92 / 7.92 | 7.92 / 7.92 | 4.18 (1745) | 0.458 / 0.458 | 0.588 | 0.993 / 0.993 | |
| 1800 | 6.77 / 6.56 | 7.82 / 6.91 | 4.55 (1805) | 0.474 / 0.474 | 0.770 | 0.998 / 0.997 | |
| 1850 | 6.48 / 6.47 | 6.54 / 6.47 | 3.84 (1855) | 0.687 / 0.687 | 0.914 | 0.998 / 0.998 | |
| 1870 | 5.79 / 5.73 | 5.85 / 5.76 | | 0.027 / 0.027 | 0.939 | 0.045 / 0.045 | 0.265 |
| 1900 | 5.61 / 5.17 | 5.61 / 5.17 | 2.96 | 0.028 / 0.028 | 0.952 | 0.042 / 0.041 | 0.732 |
| 1950 | 4.30 / 4.14 | 4.28 / 4.17 | 1.37 to 1.62 (1949) | 0.021 / 0.026 | 0.855 | 0.025 / 0.031 | |
| 2000 | 3.75 / 3.70 | 3.72 / 3.70 | 0.16 to 0.27 | 0.023 / 0.026 | 0.104 | 0.033 / 0.036 | |

With every switch off, coal's hours stay at 1.55 a tonne in every decade, before and after, and coal's share of energy
moves in the fourth place: the coals' table moves nothing with every switch off (a run of the coals' commit alone
prints the same as before to the last digit). The run's lines move only where the era's passes make depth cost
something.

- **Coal's hours.** The shallower coal lowers the chain's hours by 3 per cent in 1800 and 8 per cent in 1900 with every
  switch on, and by 12 per cent in 1800 with the reach off. Matter stays above every read coal line from 1745 to 2000,
  by 1.7 times in 1900 and 14 to 23 times in 2000; the coals' depths are not what keeps it there.
- **The deepest band in use** (`examples/depth.rs`, reach and drilling on): coal's deepest band was 125 m from 1750 to
  1800 (lignite's second band, 100 to 150 m), 300 m from 1810, 850 m in 1870 and 1,000 m from 1880 (anthracite's band
  to 1,500 m). It is now 50 m from 1750 to 1800, 300 m from 1810 and 850 m from 1870: the top band carries the
  eighteenth century, as the sources' shallow coal says it should.
- **Coal's share of energy** does not move, and that is the finding of this half. From 1860, with every switch on,
  matter burns oil and gas for nine tenths of its fuel and coal falls to 0.03 of all energy, where England and Wales
  burnt coal for 0.94 of theirs in 1870 and the United States for 0.27 of its fuel. It falls with every switch off
  too, to 0.10. The cause is the first half's: oil and gas from the top two bands at a half to a quarter of coal's
  cost a GJ, with no well ever dry and nothing to say what crude was for in 1870. Coal is not short: the coal drawn
  in 1870 is a twentieth of 1850's.
- **Iron and steel a head**, beside the United States's line (`iron_steel_kg_us`) and Britain's pig iron of 1852: with
  every switch on, 8.27 / 8.25 kg in 1850 (130 kg in Britain), 8.76 / 8.69 in 1900 (171), 24.8 / 23.0 in 1950 (394)
  and 67.9 / 67.0 in 2000 (188); with every switch off 11.53 / 11.49 in 1900 and 50.30 / 50.19 in 2000. The coals do
  not move it; banded iron's leaner grade moves it a little, the rest is the same faults as before.
- **Oil and gas in 1870 and 1900 again**, with every switch on: oil 0.262 / 0.260 of all energy in 1870 and 0.206 /
  0.205 in 1900; gas 0.307 / 0.308 and 0.434 / 0.436. A run of the coals' commit alone gives oil 0.260 and 0.203 and
  gas 0.308 and 0.449: so the 1870 move is the coals', a shift of 0.002 from oil to gas, and in 1900 the coals'
  move (oil -0.004, gas +0.015) is mostly undone by the other types' grades. With the reach off, oil 0.233 /
  0.236 in 1870. With every switch off nothing moves past the third place.

### The reach for coal

The test, fixed before the run: a coal band's ore lies at the middle of its overlap with the range, and is within an
era's reach if that depth is no deeper than the reach of its way of digging (a pit's for lignite and sub-bituminous
coal, a shaft's for the others). The reach hides no fault if (a) every band the sources place within the reach has
ores in the table, (b) with the reach on, coal is drawn only from bands within it, and every band the run with the
reach off adds lies beyond it, and (c), added for coal, no band whose top is within the reach but whose middle lies
beyond holds coal that the run with the reach off draws; where one does, part of the reach's effect is the bands'
coarseness and not the era's.

**The reach hides a fault in 1900: no**, because both runs draw bituminous coal only, from the same three bands
(middles 50, 300 and 850 m) within the shafts' 1,140 m, and no low-rank coal at all. Before 1860 test (c) bites: with
the reach off, lignite and sub-bituminous coal come from their band of 100 to 500 m too (in 1750, 0.03 and 0.11 of
the coal drawn), whose middle at 300 m lies beyond the pits' 139 to 201 m though its top does not. So from 1750 to
1850 part of the reach's effect on coal is the bands', a slice of 40 to 100 m of shallow low-rank coal shut out with
the rest of its band. The bituminous and anthracite bands the reach shuts out then (middles 300 and 850 m, against
shafts of 102 to 628 m) lie honestly beyond it. The proposal on defaults stands: the reach on.

## The iron ores

Read from USGS Bulletin 1082-C (*Iron-ore resources of the United States*, 1955) and Bulletin 1693's descriptive models
(HTML edition). Every decision was written on the line before the value changed.

- **Banded iron formation** is the iron-formation itself, the taconite: matter's type has the chert for its gangue and is
  worked in open pits, as Bulletin 1693's model 34a ("banded iron-rich sedimentary rock ... chert beds interlayered with
  iron-rich beds") and Bulletin 1082-C's "taconite or unenriched iron-formation" describe it, and not the high-grade ore
  that weathering makes of it. Bulletin 1082-C: "The taconite averages 27 percent iron". Its minerals were scaled
  together from 36.5 to 27 per cent iron, their proportions kept. The 1993 data's 53 per cent is the median of recorded
  deposits, the worked ore; matter's rich grade, at twice the typical, is now 54, by the grades' rule and not by a
  reading. Its typical tonnage is the 1993 data's 173 Mt (a transcription; no rule reads it). No source gave the
  taconite's depth as a type (the Lake Superior ranges' shafts to 3,500 ft worked the enriched ore), and the *Mineral
  Commodity Summaries*' world resources were not read for a share.
- **Ironstone of the coal measures**: its 30 per cent iron (siderite 0.69, read on 14 December) agrees with Bulletin
  1082-C's siderite of Ohio and the Appalachians, 29 to 35 per cent. No depth or tonnage found.
- **Oolitic ironstone** now reaches 500 m, where it reached 200: Bulletin 1693's model 34f gives the overburden "from 0 to
  500 m in recently active mines". Its grade was not read: Bulletin 1082-C gives one district, Birmingham's oolitic
  hematite at 35 to 39 per cent, of the older, hematite kind, where matter's type is the goethite of the younger
  minettes, and the model's medians are in figures the HTML edition does not hold. Its `share` is unread and is a share
  of the crust within the range, so the wider range holds 2.5 times the iron (6.3e7 t on the generic endowment, was
  2.5e7): a consequence to read again with a source for the share.
- **Titaniferous magnetite**, worked for vanadium: no depth or share found; its grade and tonnage were read on 14
  December and stand.

## The types of the 1993 data, read again

The rule, fixed before the run: a matched type's `tonnage_mt` is its set's median tonnage, and the chief element's
grade its set's median grade (an oxide's turned into the element's by the snapshot's factor), made by scaling together
the valuable minerals that hold the chief element as a major one (a tenth of a mole or more in a formula unit), every
other mineral unchanged. A cell within 5 per cent of its source stays. Each match was decided from Bulletin 1693's
description of the type and written on the line before the value:

- **Porphyry copper**: matter's type is the world's porphyry copper with molybdenum and gold, so Bulletin 1693's general
  model ("all porphyry copper deposits with available grades and tonnages", 269 deposits): its figures give 140 Mt and
  0.54 per cent copper. The snapshot holds only the set of Alaska and British Columbia (116 Mt, 0.37), against which
  `open_check` still sets it.
- **Podiform chromite**: the major set, model 8b, which Bulletin 1693 gives "as an alternative to the podiform chromite
  model, number 8a, based on California and Oregon deposits because of the significant difference in tonnage"; 8a's
  deposits are all Californian and Oregonian, mostly shipping grades from small mines. Matter's type is the world's
  chromite of ophiolites, and 8b lists Turkey, Cuba, New Caledonia and Iran. Its figures give 0.02 Mt and 46 per cent
  Cr₂O₃ (31.5 per cent chromium). The snapshot's pooling of the two is matter-sources-script's and stays, since
  `data/open/` is not this piece's: `open_check` still sets the cell against the pooled 0.000325 Mt.
- **Volcanogenic massive sulfide** stays Kuroko (worked for zinc with copper, lead and silver); **magmatic nickel
  sulfide**, **molybdenum porphyry**, **bauxite** and **phosphorite** keep their pooled sets, since matter has one type
  where Bulletin 1693 has two or three; **nickel laterite**, **sediment-hosted copper**, **sedimentary exhalative**,
  **unconformity uranium** and **carbonatite** are the same types by name; **silver vein** stays Creede, **epithermal
  gold and silver** Comstock and **lode tin** the tin veins. These cells were written from the snapshot.

Twenty cells were so written from the snapshot, and `open_check` (which is not edited) then sets each against itself:
they are transcriptions, counted apart and never as agreement. `open_check -- --out DIR`, before and after:

| the deposits' 31 compared cells | within 1 per cent | within 5 per cent | beyond |
|---|---|---|---|
| before, all | 1 | 6 | 25 |
| after, all | 21 | 27 | 4 |
| after, the 20 transcriptions (beyond 5 per cent before, every one) | 20 | 20 | 0 |
| after, the 11 cells not transcribed | 1 | 7 | 4 |
| before, those 11 | 1 | 6 | 5 |

The four still beyond, each with its reason: banded iron's grade (27 per cent, the taconite, against the worked ore's
53), porphyry copper's tonnage and grade (the world model's 140 Mt and 0.54 against Alaska's and British Columbia's 116
and 0.37), and podiform chromite's tonnage (the major set's 0.02 Mt against the pooled 0.000325). Podiform chromite's
grade (31.5 per cent against the pooled 30.1) now falls within 5 per cent.

The grades move the run, since they set how many tonnes of ore give a tonne of metal; the tonnages move nothing.
Unconformity uranium's grade falls to a fifth (1.57 to 0.35 per cent), molybdenum porphyry's to a half, banded iron's by
a quarter; podiform chromite's rises by 0.69, phosphorite's by 0.28.

## What moved with every switch off, the second half

This half moves matter's numbers with every switch off on purpose. On the generic endowment (`mended --quick`, before
and after; a run of the coals' commit alone, `deposits --run`, prints the same as before to the last digit with every
switch off, so every move below is the iron ores' and the 1993 types'):

- **the menu**: 2,463 goods and 22,274 rows become 2,467 and 22,250 (all on, 2,495 and 22,379 become 2,499 and
  22,355): the same ores at new compositions; why four goods more and 24 rows fewer was not traced;
- **iron and steel a head**: 11.53 to 11.49 kg in 1900, 50.30 to 50.19 in 2000, 56.14 to 56.00 in 2050: banded iron's
  leaner grade, more rock for each tonne of iron;
- **energy as history counts it**: 18.41 to 18.44 GJ a head in 1900; a water wheel's power 47.7 to 48.0 MJ a head in
  1750; the ten works' median against their list 0.615 to 0.616: prices move a little everywhere as the metals'
  grades move;
- **coal's share of all energy in 1870**: 0.0995 to 0.0998; coal's hours a tonne: 1.55, unmoved;
- **the balance's shortfall** keeps its size (3.7e-3); 2030's small shortfall in unconformity uranium's typical ore at
  350 m is gone with that ore's new grade, and 2050's in rare-metal pegmatite stays;
- **the swings**: oil's share in 2010 swings from 0.004 to 0.010 and back, where it swung to 0.009.

## The crust a third time, and area 22

`crust_planets --seeds 1-8 --calibrate` on the table above moved the k of exactly the five types whose `depth_m` or
`share` changed: lignite 8.88e-3 to 6.19e-2, sub-bituminous coal 2.83e-3 to 1.02e-2, bituminous coal 1.35e-3 to
2.22e-3, anthracite 2.37e-3 to 5.80e-4, oolitic ironstone 7.84e-4 to 9.10e-4. Every other type's k held to its six
printed figures, the grades' changes included. Area 22's land file was made again with it (main's merge moved
nothing of the globe's).

A played area reads no `depth_share`: its split by band is the globe's, so on area 22 bituminous coal keeps its
split (0.07, 0.42, 0.51) and only the coals' sums, and the low ranks' deeper ranges, move. Area 22, before / after:

- **the endowment**, t of carbon: lignite 1.5e8 / 1.3e9, sub-bituminous 1.5e8 / 6.7e8, bituminous 4.3e8 / 7.1e8,
  anthracite 1.7e8 / 4.1e7; oolitic ironstone's iron 2.0e7 / 4.8e7; banded iron's and the coal measures' ironstone's
  iron unchanged;
- **coal's hours a tonne along the chain**, every switch on: 6.79 / 6.54 in 1800, 5.30 / 5.11 in 1900, 4.44 / 4.34 in
  1950; the deepest coal worked is the top band from 1750 to 1800 (was 125 m) and 850 m from 1880 (was 1,000);
- **coal's share of all energy**, every switch on: 0.348 / 0.347 in 1870 and 0.087 / 0.088 in 1900 (England and
  Wales 0.94 and 0.95); every switch off, 0.295 / 0.298 in 1900. Area 22 lays no gas within reach, and oil alone takes
  0.38 of energy in 1870 and 0.60 in 1900, before and after alike; the coals move it not at all;
- **iron and steel a head**, every switch on: 9.00 / 9.01 kg in 1900, 27.7 / 25.4 in 1950, 277 / 282 in 2000;
- **2050 is Infeasible** in the check's programme before and after (`history lp`, every switch off), and the run's
  2050 is broken in both, coal's chain hours above 1e15 with every switch off. This half does not move it: the
  shortfall is not in coal or iron.
- with every switch off, `mended --quick`: the balance's shortfall 7.6e-4 / 4.5e-5; iron and steel a head in 2000
  72.6 / 71.9; energy as history counts it in 1900 26.35 / 26.09 GJ a head; the rest in the third figure or less.

## Checks, with every switch on

On both regions, after: atoms to 2.8e-14 mol, books to 1.1e-13, no price NaN, no good unmet, as before. The rounds
still reach their cap of 150 in some decades from 1870, as before. With every switch on the balance now falls short
by a whole unit in one decade on each region (Li₂O in 1980 on the generic endowment, in 2030 on area 22, a good
nobody asks for); before, the same kind of shortfall stood with the reach off in 1960. The history run with every
switch on takes 27 to 53 s of processor time before and 30 to 45 s after, three runs each on a busy machine: no change
that the noise lets through.

`cargo test --profile work -p isostate-matter` passes. `tests/bench.rs` pins the old market rule's numbers on the
table's first four types, three of which took new grades: the menu it builds fell from 302 goods to 281, so its
numbers were pinned again, as they were for chalcopyrite's selenium on 14 December. The rule's code did not change.

## Left for later

- **Coal's share of energy from 1860** is oil's and gas's, not coal's: matter's cheapest fuel from 1860 is oil and
  gas from the top bands, burnt raw for heat. The refinery, and what crude was for in 1870, is the piece that would
  move it; a source for oil and gas by depth before working is the other.
- **Coal's hours** stay 1.7 times the United States's in 1900 and many times it after 1950, with every switch on; the
  coals' depths are not the cause.
- **Oolitic ironstone's share** is unread and is taken as a share of the crust within its range, so its wider range
  holds 2.5 times the iron. A source for the minette's resource would settle it.
- The coals' split by rank is the United States's, applied to the world's coal; the lignites' ash in the 1976
  analysis is, by its own note, too high.
- The world's coal resources (Averitt's table 9) count coal in place in 1974, the deep coal least known; a later world
  survey (the World Energy Council's) was not read.
- `open_check` sets porphyry copper and podiform chromite against sets other than those read, and counts the
  transcriptions as agreement; telling it which set a type reads, and marking cells written from the snapshot, is
  `open_check`'s own piece.
