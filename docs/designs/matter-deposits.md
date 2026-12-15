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
