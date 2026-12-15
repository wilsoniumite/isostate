# Matter's oil and gas by their dated ways, and the oil well at its census cost

Written on 15 December 2026, a piece of matter's route (`matter-route.md`, `matter-mended.md`). Everything here is
in `crates/isostate-matter`, which the game does not read. It is a mend of faults, not a rule of an era, so it has no
switch: with every switch off it moves matter's numbers on purpose, and every line that moved is listed below.

## In short

- **The fault.** Coal's share of energy as history counts it was 0.69 in 1850 and fell to 0.11 in 1860, and stayed
  near a tenth to 1950 (England and Wales: 0.91 in 1850, 0.94 in 1870, 0.95 in 1900). Gas took half of all energy
  from 1860, a generation before any region carried gas to its users; oil burnt raw from the decade the wells opened.
- **The three mends.** A liquid fuel, crude or refined, is burnt only through the atomising burner, from 1870. A gas
  well needs the gas main, from 1884, in place of the refinery's 1859. An oil well is cared for, pumped and gauged, at
  the Tenth Census's 6.12 hours a tonne of crude, and the cable tool drills and lasts as that census counts it.
- **What it does.** With every switch off, coal's share from 1860 to 1880 is now 0.64, 0.59 and 0.56 on the generic
  endowment, and 0.64, 0.59 and 0.55 on area 22, against 0.69 in 1850. Crude costs 0.151 hours a GJ, against 0.013
  before and coal's 0.054.
- **What it is not.** Coal is still far from 0.9, for causes one can name: gas from 1890 on a generic endowment that
  is a Pennsylvania, the lamps' crude counted as drawn, the all-on coal price, and energy a head a quarter of
  England's. Each is a piece of its own.

## The fault and how it was found

Five probes each tested one cause on its own branch, and their verdicts were weighed together.

**The burner** (confirmed, for 1860 to 1870). `rules::furnace_rows` wrote a burn row for every fuel `is_fuel`
accepts, keyed by nothing but the blast and the lining. So from the decade the wells opened, raw crude and well
methane took every band of heat from 200 to 1200 C, the ship's boiler and the stove alike. Liquid fuel was in fact
burnt as a spray from an atomising burner, first in regular, lasting service in 1870. The probe alone, generic, every
switch off, raised coal in 1860 from 0.109 to 0.559; from 1880 it fell back, because gas could burn from 1874.

**The gas** (refuted as the cause, but a real fault). `rules::mine_rows` keyed every well on `refinery` ("crude oil
distilled into its fractions", 1859), so gas wells opened on an oil invention. Alone, the fix moved nothing: oil took
what gas lost, one for one. It matters together with the burner.

**The cost** (confirmed, in part). Crude cost 0.013 hours a GJ with every switch off and 0.065 with every switch on,
a quarter of coal's. The care of oil wells was missing: `data/kinds.toml`'s "wells and brines" read only hauling and
clerking, both nought for a fluid, so the hand pass set a well's hours to nought. And the cable tool's rate and a
well's life were the Drake well's of 1859.

**The flow** (refuted). `mine_rows` already bounds a band's draw at 1 per cent of its stock a year. A sourced
depletion bound tightens that by a third and does not bind from 1860 to 1870.

**The demand** (refuted). Holding 1850's basket and keys leaves the collapse in place: coal loses every band and every
row in the same proportion. So the cause is the fuel's price at the furnace, not what heat is bought.

## The three mends, with their sources

### The atomising burner, `oil_burner`, 1870

Every burn row of crude oil and of the four refined liquids (C8H18, C12H26, C16H34, C30H62) needs the key
`oil_burner` (`capability::KEYS`, and the 1900 step of `principles::steps`).

- Hodgetts, *Liquid Fuel for Mechanical and Industrial Purposes* (1890), read whole: Lenz's slit-sprinkler "was first
  used in 1870" on the Caspian and lower Volga steamers (ch. IV), and Spakovski's first sprinkler worked in 1870 on
  the steamship *Ivan* (ch. VI). The earlier ones were trials, patents, or soon abandoned: Adams's pipe-sprinklers on
  American locomotives in 1863 (ch. V), Aydon's at South Lambeth in 1866 (ch. VI), Kamenski's at Baku in 1869
  (ch. II). Shpakovsky's atomiser, often dated 1866, is 1870 in this book.
- **Crude is burnt raw through the burner too.** Hodgetts ch. IX says that in the American trials the undistilled
  oil was always used, and Booth, *Liquid Fuel and its Combustion* (1903), ch. III, that crude oils "may be used in
  their crude form, but usually the superior value of the distillates leads to these being first separated".
  Whether refining pays better is for matter's prices to say, not a rule. (A draft barred raw crude altogether, on
  Booth's ch. II, where Pennsylvania's crudes "pay better to refine"; that ban is measured below as a sensitivity.)
- **No key for the home's band.** A domestic oil burner was considered and left out. In matter every steam engine
  takes its heat at 200 C, so the lowest band is the boiler's as much as the home's, and the boilers under the
  Caspian steamers are the use the 1870 date comes from. Heat of a band also serves the band below at no cost, so a
  key on the 200 C rows would only move oil to the 400 C rows at a lower efficiency. And no source read dates oil
  burnt to heat homes. With `p.era.warmth` on, homes burn paraffin through warmth's own central heating
  (`matter-warmth.md`), which is warmth's to date.

### The gas main, `gas_main`, 1884

A well whose first mineral is of class gas needs `gas_main` in place of `refinery`. Oil wells and native sulphur keep
`refinery`, and drilling's method keys stay on top of either.

- George Westinghouse's US patent 301,191, "System for conveying and utilizing gas under pressure", 1 July 1884:
  gas at high pressure leaks unseen, and mixed with air it is "highly explosive"; regulating valves let the main's
  pressure down to its users'.
- The Haymaker well near Pittsburgh, 1878, "with no way to cap the well and no pipeline", burnt for a year and a
  half; gas was piped into Pittsburgh about a year after 1883 (American Oil and Gas Historical Society,
  *Pennsylvania natural gas*). The EIA's series of 1635 to 1945 has no natural gas before 1885.
- Gas was burnt for heat at its own well earlier: a salt-block in the Kanawha Valley in 1842, and Rogers and
  Burchfield's rolling mill at Leechburg, Pennsylvania, in 1874 (*Popular Science Monthly* 38, 1890-91, p. 598).
  Those are a works on its own well; a well row of matter stands for a region's gas drawn for any user, so it waits
  for the main. No key `gas_fuel` (1874) is added for the burning of gas: with the main, no natural gas exists before
  1884, and such a key would also bar the coke oven's gas from heat, which has its own history. Measured below: it
  moves nothing.

### The oil well at the Tenth Census's cost

From Peckham, *Report on the Production, Technology, and Uses of Petroleum and its Products* (Tenth Census of the
United States, vol. 10, 1884), and McLaurin, *Sketches in Crude-Oil* (1896), read again on 15 December 2026:

| line of `data/reach.toml` | before | now | where it comes from |
|---|---|---|---|
| cable tool, metres a day | 0.914 (the Drake well) | 16.72 | Peckham pp. 143-144: 3,086 wells drilled to 2,000 feet in the census year by "a year's labor of 1,500 men", four men to a well, so 36.5 days a well |
| cable tool, hours a day | 12 (estimated) | 24 | p. 144: "two drillers and two tool-dressers", so two tours; p. 102, tours of twelve hours |
| cable tool, crew | 2 (estimated) | 2 | p. 144: a driller and a tool-dresser to each tour (now read) |
| cable tool, plant hours a labour hour | 0.5 (estimated) | 1.823 | pp. 143-145: a rig $362.50, engines and boilers $210 a well, a quarter of the $900 outfit worn a well, over the drillers' $437.46 a well (dollars into hours at the drillers' wage: estimated) |
| cable tool, an oil well's output | 1.10 t a day for 10 years (4,015 t) | 0.710 t a day for 3.365 years (872 t) | McLaurin ch. II: 593,232,488 barrels from 93,197 wells drilled, 1859 to 1896, dry holes among them: 6,365 barrels a well drilled |
| any method, the care of oil wells (new) | none | 6.12 h a tonne of crude | Peckham pp. 145-147: 2,000 men caring for wells at Bradford, 4,500 in the lower country, 120 at Franklin, 75 at Beaver, of 300 days of ten hours, over 23.9 million barrels: 0.839 h a barrel |

`rules::well_care` gives a well its care, `tend_oil_h_t` times the ore's share of crude, and `mine_rows` adds it to
every oil well's hours, drilled or not. The spatial programme (`sites_solve`), which prices every mine row afresh by
depth, calls the same function, so a well has the same care there. "Wells and brines" now reads its written hours as
tending (`tend_site`), so the hand pass keeps them.

## What moved

Measured with `examples/burner.rs` (every decade's shares, energy a head and the fuels' hours a GJ), `examples/rulers.rs`
and `examples/mended.rs --quick`, on the generic endowment and on area 22 (`land-22.bin` from `crust_planets --seeds 22`),
every switch off and mended's eight on (tasks, plant, carting, back, reach, drilling, farms, warmth):

    cargo run --profile work -p isostate-matter --example burner -- [--set p.era.NAME=1 ...] [--land FILE] --out DIR --tag T

Each cell is before / after. "Before" is main at 302a8c3c. Shares are of energy as history counts it
(`matter-energy-count.md`); hours a GJ are each fuel's price at the well or pit, so they leave out carting to the
furnace. A dash is a fuel not drawn.

**generic, every switch off** (before / after)

| decade | coal | oil | gas | energy a head, GJ | crude, h a GJ | coal, h a GJ | methane, h a GJ |
|---|---|---|---|---|---|---|---|
| 1850 | 0.690 / 0.690 | 0.000 / 0.000 | 0.000 / 0.000 | 24.3 / 24.3 | - / - | 0.054 / 0.054 | - / - |
| 1860 | 0.109 / 0.642 | 0.192 / 0.217 | 0.499 / 0.000 | 19.6 / 27.9 | 0.013 / 0.151 | 0.054 / 0.054 | 0.011 / - |
| 1870 | 0.100 / 0.588 | 0.169 / 0.283 | 0.516 / 0.000 | 19.2 / 32.3 | 0.013 / 0.151 | 0.054 / 0.054 | 0.011 / - |
| 1880 | 0.082 / 0.558 | 0.197 / 0.310 | 0.508 / 0.000 | 20.0 / 33.3 | 0.013 / 0.151 | 0.054 / 0.054 | 0.011 / - |
| 1890 | 0.081 / 0.105 | 0.191 / 0.054 | 0.527 / 0.642 | 22.0 / 22.2 | 0.013 / 0.151 | 0.054 / 0.054 | 0.011 / 0.011 |
| 1900 | 0.086 / 0.109 | 0.207 / 0.051 | 0.464 / 0.601 | 18.4 / 18.8 | 0.013 / 0.151 | 0.054 / 0.054 | 0.011 / 0.011 |
| 1910 | 0.079 / 0.122 | 0.338 / 0.157 | 0.316 / 0.462 | 19.1 / 19.2 | 0.013 / 0.151 | 0.054 / 0.054 | 0.011 / 0.011 |
| 1920 | 0.070 / 0.113 | 0.362 / 0.184 | 0.281 / 0.415 | 22.0 / 21.5 | 0.013 / 0.151 | 0.054 / 0.054 | 0.011 / 0.011 |
| 1930 | 0.052 / 0.090 | 0.558 / 0.443 | 0.202 / 0.284 | 36.7 / 36.3 | 0.016 / 0.151 | 0.054 / 0.054 | 0.011 / 0.011 |
| 1940 | 0.036 / 0.070 | 0.642 / 0.575 | 0.123 / 0.163 | 34.6 / 34.0 | 0.022 / 0.151 | 0.054 / 0.054 | 0.011 / 0.011 |
| 1950 | 0.014 / 0.038 | 0.789 / 0.756 | 0.039 / 0.044 | 48.8 / 48.0 | 0.027 / 0.157 | 0.054 / 0.054 | 0.011 / 0.011 |
| 1960 | 0.016 / 0.075 | 0.694 / 0.673 | 0.033 / 0.040 | 45.0 / 43.7 | 0.025 / 0.151 | 0.054 / 0.054 | 0.011 / 0.011 |
| 1970 | 0.015 / 0.061 | 0.702 / 0.670 | 0.033 / 0.038 | 55.4 / 54.8 | 0.027 / 0.160 | 0.054 / 0.054 | 0.011 / 0.011 |
| 1980 | 0.015 / 0.051 | 0.710 / 0.684 | 0.032 / 0.038 | 68.3 / 67.1 | 0.027 / 0.164 | 0.054 / 0.054 | 0.011 / 0.011 |
| 1990 | 0.016 / 0.053 | 0.635 / 0.611 | 0.058 / 0.060 | 70.2 / 68.9 | 0.027 / 0.164 | 0.054 / 0.054 | 0.011 / 0.011 |
| 2000 | 0.013 / 0.048 | 0.649 / 0.626 | 0.062 / 0.062 | 83.9 / 84.2 | 0.057 / 0.168 | 0.054 / 0.054 | 0.011 / 0.011 |
| 2010 | 0.018 / 0.053 | 0.553 / 0.488 | 0.071 / 0.076 | 73.5 / 69.5 | 0.027 / 0.163 | 0.054 / 0.054 | 0.011 / 0.011 |
| 2020 | 0.013 / 0.051 | 0.547 / 0.486 | 0.072 / 0.075 | 73.7 / 71.1 | 0.042 / 0.164 | 0.054 / 0.054 | 0.011 / 0.011 |
| 2030 | 0.013 / 0.050 | 0.544 / 0.484 | 0.072 / 0.075 | 75.1 / 72.3 | 0.051 / 0.164 | 0.054 / 0.054 | 0.011 / 0.011 |
| 2040 | 0.014 / 0.051 | 0.529 / 0.432 | 0.070 / 0.079 | 78.7 / 70.6 | 0.054 / 0.163 | 0.054 / 0.054 | 0.011 / 0.011 |
| 2050 | 0.014 / 0.050 | 0.529 / 0.432 | 0.070 / 0.078 | 80.4 / 72.0 | 0.056 / 0.164 | 0.054 / 0.054 | 0.011 / 0.011 |

**generic, mended's eight on** (before / after)

| decade | coal | oil | gas | energy a head, GJ | crude, h a GJ | coal, h a GJ | methane, h a GJ |
|---|---|---|---|---|---|---|---|
| 1850 | 0.604 / 0.602 | 0.000 / 0.000 | 0.000 / 0.000 | 20.7 / 20.6 | - / - | 0.239 / 0.239 | - / - |
| 1860 | 0.074 / 0.249 | 0.165 / 0.400 | 0.268 / 0.000 | 17.0 / 24.0 | 0.065 / 0.287 | 0.238 / 0.238 | 0.083 / - |
| 1870 | 0.085 / 0.086 | 0.140 / 0.597 | 0.264 / 0.000 | 17.8 / 29.2 | 0.065 / 0.448 | 0.212 / 0.213 | 0.091 / - |
| 1880 | 0.082 / 0.123 | 0.264 / 0.372 | 0.324 / 0.000 | 18.3 / 12.9 | 0.066 / 0.222 | 0.204 / 0.203 | 0.082 / - |
| 1890 | 0.072 / 0.068 | 0.224 / 0.098 | 0.381 / 0.512 | 19.2 / 19.2 | 0.071 / 0.221 | 0.197 / 0.195 | 0.084 / 0.061 |
| 1900 | 0.101 / 0.084 | 0.193 / 0.095 | 0.232 / 0.381 | 13.8 / 14.9 | 0.065 / 0.221 | 0.188 / 0.187 | 0.073 / 0.039 |
| 1910 | 0.119 / 0.127 | 0.262 / 0.219 | 0.140 / 0.168 | 14.8 / 14.5 | 0.042 / 0.185 | 0.178 / 0.178 | 0.024 / 0.026 |
| 1920 | 0.064 / 0.057 | 0.387 / 0.349 | 0.100 / 0.122 | 15.3 / 14.1 | 0.045 / 0.185 | 0.161 / 0.160 | 0.023 / 0.025 |
| 1930 | 0.045 / 0.029 | 0.618 / 0.607 | 0.076 / 0.084 | 28.7 / 26.8 | 0.064 / 0.204 | 0.158 / 0.159 | 0.025 / 0.026 |
| 1940 | 0.035 / 0.027 | 0.662 / 0.647 | 0.087 / 0.092 | 32.1 / 30.3 | 0.071 / 0.212 | 0.158 / 0.159 | 0.028 / 0.028 |
| 1950 | 0.024 / 0.021 | 0.768 / 0.761 | 0.049 / 0.051 | 49.0 / 46.6 | 0.117 / 0.244 | 0.157 / 0.158 | 0.027 / 0.028 |
| 1960 | 0.033 / 0.032 | 0.673 / 0.661 | 0.043 / 0.043 | 46.3 / 45.2 | 0.092 / 0.236 | 0.154 / 0.154 | 0.025 / 0.026 |
| 1970 | 0.024 / 0.021 | 0.676 / 0.652 | 0.043 / 0.041 | 56.5 / 55.6 | 0.118 / 0.253 | 0.144 / 0.145 | 0.027 / 0.027 |
| 1980 | 0.021 / 0.018 | 0.666 / 0.629 | 0.041 / 0.038 | 70.7 / 71.6 | 0.134 / 0.274 | 0.143 / 0.143 | 0.028 / 0.029 |
| 1990 | 0.020 / 0.023 | 0.579 / 0.567 | 0.052 / 0.049 | 76.1 / 75.1 | 0.129 / 0.274 | 0.143 / 0.143 | 0.028 / 0.029 |
| 2000 | 0.020 / 0.005 | 0.615 / 0.584 | 0.057 / 0.051 | 88.7 / 91.0 | 0.151 / 0.294 | 0.142 / 0.143 | 0.033 / 0.032 |
| 2010 | 0.023 / 0.025 | 0.546 / 0.499 | 0.058 / 0.057 | 83.0 / 85.2 | 0.143 / 0.273 | 0.142 / 0.144 | 0.033 / 0.034 |
| 2020 | 0.024 / 0.025 | 0.523 / 0.455 | 0.058 / 0.064 | 84.9 / 82.4 | 0.147 / 0.273 | 0.142 / 0.143 | 0.034 / 0.036 |
| 2030 | 0.022 / 0.022 | 0.457 / 0.376 | 0.053 / 0.055 | 96.2 / 97.1 | 0.148 / 0.267 | 0.136 / 0.136 | 0.035 / 0.036 |
| 2040 | 0.023 / 0.024 | 0.393 / 0.326 | 0.057 / 0.061 | 94.3 / 89.6 | 0.137 / 0.254 | 0.135 / 0.135 | 0.035 / 0.037 |
| 2050 | 0.023 / 0.024 | 0.387 / 0.336 | 0.057 / 0.061 | 97.1 / 91.0 | 0.140 / 0.260 | 0.134 / 0.134 | 0.036 / 0.037 |

**area 22, every switch off** (before / after)

| decade | coal | oil | gas | energy a head, GJ | crude, h a GJ | coal, h a GJ | methane, h a GJ |
|---|---|---|---|---|---|---|---|
| 1850 | 0.690 / 0.690 | 0.000 / 0.000 | 0.000 / 0.000 | 24.3 / 24.3 | - / - | 0.054 / 0.054 | - / - |
| 1860 | 0.162 / 0.643 | 0.692 / 0.216 | 0.000 / 0.000 | 27.0 / 28.0 | 0.014 / 0.151 | 0.054 / 0.054 | - / - |
| 1870 | 0.165 / 0.593 | 0.700 / 0.279 | 0.000 / 0.000 | 30.8 / 32.4 | 0.023 / 0.151 | 0.054 / 0.054 | - / - |
| 1880 | 0.140 / 0.553 | 0.736 / 0.314 | 0.000 / 0.000 | 34.7 / 33.1 | 0.026 / 0.151 | 0.054 / 0.054 | - / - |
| 1890 | 0.135 / 0.542 | 0.756 / 0.336 | 0.000 / 0.000 | 40.7 / 37.2 | 0.028 / 0.151 | 0.054 / 0.054 | - / - |
| 1900 | 0.298 / 0.730 | 0.529 / 0.049 | 0.000 / 0.000 | 26.1 / 20.6 | 0.021 / 0.151 | 0.054 / 0.054 | - / - |
| 1910 | 0.174 / 0.548 | 0.546 / 0.170 | 0.000 / 0.000 | 18.3 / 17.8 | 0.013 / 0.151 | 0.054 / 0.054 | - / - |
| 1920 | 0.164 / 0.481 | 0.524 / 0.198 | 0.000 / 0.000 | 21.4 / 20.3 | 0.016 / 0.151 | 0.054 / 0.054 | - / - |
| 1930 | 0.165 / 0.349 | 0.642 / 0.455 | 0.000 / 0.000 | 35.8 / 35.5 | 0.027 / 0.151 | 0.054 / 0.054 | - / - |
| 1940 | 0.121 / 0.235 | 0.677 / 0.559 | 0.000 / 0.000 | 35.6 / 35.0 | 0.027 / 0.155 | 0.054 / 0.054 | - / - |
| 1950 | 0.154 / 0.266 | 0.670 / 0.556 | 0.000 / 0.000 | 42.2 / 42.0 | 0.036 / 0.166 | 0.054 / 0.054 | - / - |
| 1960 | 0.030 / 0.086 | 0.547 / 0.502 | 0.000 / 0.000 | 56.2 / 58.0 | 0.053 / 0.164 | 0.054 / 0.054 | - / - |
| 1970 | 0.030 / 0.078 | 0.532 / 0.527 | 0.000 / 0.000 | 71.8 / 69.1 | 0.060 / 0.180 | 0.054 / 0.054 | - / - |
| 1980 | 0.031 / 0.072 | 0.529 / 0.525 | 0.000 / 0.000 | 89.9 / 86.7 | 0.066 / 0.199 | 0.054 / 0.054 | - / - |
| 1990 | 0.030 / 0.067 | 0.526 / 0.521 | 0.000 / 0.000 | 113.2 / 109.5 | 0.067 / 0.204 | 0.054 / 0.054 | - / - |
| 2000 | 0.068 / 0.067 | 0.428 / 0.423 | 0.000 / 0.000 | 162.1 / 160.7 | 0.470 / 0.610 | 0.054 / 0.054 | - / - |
| 2010 | 0.096 / 0.095 | 0.227 / 0.229 | 0.000 / 0.000 | 260.9 / 258.2 | 1.274 / 1.276 | 0.054 / 0.054 | - / - |
| 2020 | 0.681 / 0.694 | 0.064 / 0.055 | 0.000 / 0.000 | 856.9 / 991.1 | 1.509 / 1.495 | 0.215 / 0.226 | - / - |
| 2030 | 0.935 / 0.653 | 0.011 / 0.124 | 0.000 / 0.000 | 2719 / 2691 | 1.6e+03 / 874 | 1.69e+03 / 1.13e+03 | - / - |
| 2040 | 0.857 / 0.807 | 0.021 / 0.057 | 0.000 / 0.000 | 2017 / 235.3 | 4.73e+03 / 3.44e+03 | 2.2e+07 / 2.03e+04 | - / - |
| 2050 | 0.982 / 0.090 | 0.003 / 0.897 | 0.000 / 0.000 | 5738 / 2691 | 1.55e+04 / 9.3e+05 | 2.57e+14 / 9.57e+06 | - / - |

**area 22, mended's eight on** (before / after)

| decade | coal | oil | gas | energy a head, GJ | crude, h a GJ | coal, h a GJ | methane, h a GJ |
|---|---|---|---|---|---|---|---|
| 1850 | 0.603 / 0.603 | 0.000 / 0.000 | 0.000 / 0.000 | 20.4 / 20.4 | - / - | 0.239 / 0.239 | - / - |
| 1860 | 0.063 / 0.247 | 0.595 / 0.409 | 0.000 / 0.000 | 24.6 / 24.5 | 0.344 / 0.510 | 0.238 / 0.238 | - / - |
| 1870 | 0.242 / 0.248 | 0.442 / 0.438 | 0.000 / 0.000 | 29.5 / 29.6 | 0.702 / 0.709 | 0.215 / 0.213 | - / - |
| 1880 | 0.068 / 0.124 | 0.666 / 0.371 | 0.000 / 0.000 | 24.0 / 13.2 | 0.148 / 0.292 | 0.202 / 0.202 | - / - |
| 1890 | 0.071 / 0.119 | 0.637 / 0.377 | 0.000 / 0.000 | 22.8 / 13.7 | 0.152 / 0.295 | 0.195 / 0.196 | - / - |
| 1900 | 0.130 / 0.226 | 0.569 / 0.264 | 0.000 / 0.000 | 22.7 / 13.8 | 0.147 / 0.291 | 0.188 / 0.189 | - / - |
| 1910 | 0.158 / 0.172 | 0.354 / 0.239 | 0.000 / 0.000 | 14.4 / 13.4 | 0.045 / 0.196 | 0.176 / 0.176 | - / - |
| 1920 | 0.055 / 0.066 | 0.481 / 0.438 | 0.000 / 0.000 | 15.0 / 14.2 | 0.045 / 0.196 | 0.165 / 0.166 | - / - |
| 1930 | 0.051 / 0.056 | 0.699 / 0.679 | 0.000 / 0.000 | 27.7 / 26.2 | 0.088 / 0.230 | 0.165 / 0.166 | - / - |
| 1940 | 0.049 / 0.055 | 0.728 / 0.709 | 0.000 / 0.000 | 32.6 / 30.7 | 0.090 / 0.245 | 0.165 / 0.166 | - / - |
| 1950 | 0.065 / 0.068 | 0.729 / 0.717 | 0.000 / 0.000 | 38.5 / 37.0 | 0.127 / 0.253 | 0.164 / 0.164 | - / - |
| 1960 | 0.031 / 0.031 | 0.561 / 0.536 | 0.000 / 0.000 | 54.8 / 53.8 | 0.141 / 0.260 | 0.153 / 0.153 | - / - |
| 1970 | 0.029 / 0.032 | 0.522 / 0.514 | 0.000 / 0.000 | 70.7 / 68.6 | 0.201 / 0.339 | 0.144 / 0.144 | - / - |
| 1980 | 0.029 / 0.028 | 0.521 / 0.495 | 0.000 / 0.000 | 88.6 / 88.2 | 0.217 / 0.376 | 0.143 / 0.143 | - / - |
| 1990 | 0.030 / 0.031 | 0.489 / 0.473 | 0.000 / 0.000 | 118.0 / 115.6 | 0.216 / 0.377 | 0.143 / 0.143 | - / - |
| 2000 | 0.123 / 0.128 | 0.283 / 0.283 | 0.000 / 0.000 | 227.6 / 226.9 | 0.626 / 0.621 | 0.170 / 0.172 | - / - |
| 2010 | 0.307 / 0.369 | 0.121 / 0.121 | 0.000 / 0.000 | 494.5 / 489.3 | 1.250 / 1.542 | 0.965 / 1.345 | - / - |
| 2020 | 0.691 / 0.597 | 0.063 / 0.081 | 0.000 / 0.000 | 1036 / 1006 | 16.475 / 13.365 | 17.288 / 14.308 | - / - |
| 2030 | 0.114 / 0.385 | 0.002 / 0.043 | 0.000 / 0.000 | 16046 / 5106 | 1.38e+03 / 1.07e+03 | 1.9e+03 / 1.42e+03 | - / - |
| 2040 | 0.709 / 0.306 | 0.109 / 0.560 | 0.000 / 0.000 | 144.8 / 17557 | 1.11e+04 / 5.89e+03 | 1.05e+05 / 2.71e+06 | - / - |
| 2050 | 0.938 / 0.555 | 0.007 / 0.435 | 0.000 / 0.000 | 11655 / 902.9 | 1.09e+18 / 3.51e+18 | 2.02e+15 / 3.16e+16 | - / - |


Atoms (2.8e-14 mole) and books (1.0e-13) close in every run, no good is unmet in any decade of any run, no price is
NaN, and no run went Infeasible. Matter's menu keeps its 2,616 goods and 22,468 rows: the mends add keys and hours to
rows that already were, so no test's pinned count moved.

### Why each run moved

- **Every switch off, 1860 to 1880.** Gas is gone until the main, and the furnaces burn coal again: coal 0.64, 0.59
  and 0.56 on both regions. Oil's share rises a little on the generic endowment (0.19 to 0.22 in 1860). Almost no crude is burnt in 1860; it goes to the refinery for the lamp, the wax candle and
  dyes, and `oil_share_hist` counts the whole crude drawn, joint products nobody takes among them. Energy a head rises
  from about 20 GJ to 28 and 33, above 1850's 24. Not traced here; the likely cause is that coal, part of it drawn
  through coke and burnt with more loss, needs more energy drawn for the same heat than the well methane it replaces.
- **Every switch off, from 1890, generic.** The main opens and gas takes 0.64 of energy, since the generic endowment
  holds the world's mean gas on every square kilometre and methane costs 0.011 hours a GJ against coal's 0.054.
  Coal's share is two to four times what it was after 1900 (0.050 against 0.014 in 2050), because crude now costs
  0.15 to 0.16 hours a GJ, not 0.01 to 0.06.
- **Every switch off, area 22**, which has no gas: coal keeps more than half to 1910 (0.73 in 1900) and a quarter to
  1950. After 2000 area 22's run is unsettled before and after alike (coal priced at thousands of hours a GJ, energy
  a head in thousands of GJ): a fault of the played area's last decades, not this piece's, and its moves there mean
  nothing.
- **Mended's eight on.** 1860's coal rises from 0.07 to 0.25 on both regions. From 1870 crude is burnt raw through the
  burner, at 0.2 to 0.45 hours a GJ at the well against coal's 0.21 at the pit and about 0.5 at the furnace
  (the carting of a solid; crude, a fluid, is not carted, `hauling.rs`): oil takes 0.60 of the generic run in 1870 and coal falls to 0.09. In 1880 to
  1900, with gas held out to 1884 and the oil dearer, energy a head falls from 18 to 24 GJ to 13 to 15: matter's demand
  for heat answers to its price, and the all-on coal price is high (below).

### Every ruler line that moved (more than half a per cent)

Generic, every switch off (matter before -> after; history's ruler):

- `coal_share_ew`: 1870 0.100 -> 0.588 (0.939); 1900 0.086 -> 0.109 (0.952); 1950 0.014 -> 0.038 (0.855); 1970 0.015
  -> 0.061 (0.47); 2000 0.013 -> 0.048 (0.104). The burner and the main in 1870; dearer crude after.
- `oil_share_ew`: 1870 0.169 -> 0.283 (0.00037); 1950 0.789 -> 0.756; 1970 0.702 -> 0.670; 2000 0.649 -> 0.626. Lamps
  in 1870; dearer crude after.
- `energy_gj_ew`: 1870 19.2 -> 32.3 (122.4); 1900 18.4 -> 18.8; 1950 48.8 -> 48.0. Coal and crude drawn where gas was.
- `muscle_share_ew_1870`: 0.200 -> 0.119 (0.050): the same muscle over more energy.
- `coal_share_fuels_us`: 1870 0.127 -> 0.675 (0.265); 1900 0.113 -> 0.144 (0.732). `oil_share_fuels_us`: 1870 0.216 ->
  0.325 (0.0028); 1900 0.274 -> 0.067 (0.0245). As above.
- `steel_kg_us`, `iron_steel_kg_us` 2000 up 1 per cent; `aluminium_kg_us` 1900 0.0026 -> 0.0032 and 2000 6.50 -> 6.65:
  knock-on moves of the fuels' prices through the metals' costs, not traced one by one (so for the metals below too).

Generic, mended's eight on:

- `coal_share_ew`: 1870 0.085 -> 0.086; 1900 0.101 -> 0.084; 1950 0.024 -> 0.021; 2000 0.020 -> 0.005. Raw crude
  through the burner from 1870 at the all-on coal price.
- `oil_share_ew`: 1870 0.140 -> 0.597; 1950 0.768 -> 0.761; 1970 0.676 -> 0.652; 2000 0.615 -> 0.584.
- `energy_gj_ew`: 1870 17.8 -> 29.2; 1900 13.8 -> 14.9; 1950 49.0 -> 46.6; 2000 88.7 -> 91.0.
- `muscle_share_ew_1870`: 0.494 -> 0.302. `coal_share_fuels_us`: 1870 0.173 -> 0.127; 1900 0.192 -> 0.150.
  `oil_share_fuels_us`: 1870 0.286 -> 0.874; 1900 0.367 -> 0.169.
- Metals: `steel_kg_us` 1900 5.39 -> 5.44, 1950 16.4 -> 17.0, 2000 53.2 -> 55.1;
  `iron_steel_kg_us` 1900 8.37 -> 8.60, 1950 21.4 -> 24.0, 2000 62.4 -> 66.7; `copper_kg_us` 2000 1.04 -> 2.54;
  `aluminium_kg_us` 1900 0.0007 -> 0.0014, 1950 1.79 -> 1.03, 2000 5.68 -> 5.39.

Area 22, every switch off:

- `coal_share_ew`: 1870 0.165 -> 0.593; 1900 0.298 -> 0.730; 1950 0.154 -> 0.266; 1970 0.030 -> 0.078.
- `oil_share_ew`: 1870 0.700 -> 0.279; 1950 0.670 -> 0.556; 1970 0.532 -> 0.527; 2000 0.428 -> 0.424.
- `energy_gj_ew`: 1870 30.8 -> 32.4; 1900 26.1 -> 20.6; 2000 162.1 -> 160.7.
- `muscle_share_ew_1870` 0.125 -> 0.119; `coal_share_fuels_us` 1870 0.191 -> 0.680, 1900 0.361 -> 0.937;
  `oil_share_fuels_us` 1870 0.809 -> 0.320, 1900 0.639 -> 0.063. Crude, burnt raw before, now dearer and burnt only
  through the burner.
- Metals: `copper_kg_us` 1900 0.170 -> 0.132; `aluminium_kg_us` 1900 0.0026 -> 0.0031, 1950 2.29 -> 2.27;
  `steel_kg_us` 2000 61.4 -> 61.0; `iron_steel_kg_us` 1900 11.5 -> 11.5, 2000 71.9 -> 71.4.

Area 22, mended's eight on:

- `coal_share_ew`: 1870 0.243 -> 0.248; 1900 0.130 -> 0.226; 1950 0.065 -> 0.068; 1970 0.029 -> 0.032; 2000 0.123 -> 0.128.
- `oil_share_ew`: 1870 0.442 -> 0.438; 1950 0.729 -> 0.718; 1970 0.522 -> 0.514.
- `energy_gj_ew`: 1900 22.7 -> 13.8; 1950 38.5 -> 37.0. As on the generic endowment, at the all-on coal price.
- `coal_share_fuels_us` 1870 0.354 -> 0.361, 1900 0.186 -> 0.462; `oil_share_fuels_us` 1870 0.646 -> 0.638, 1900
  0.814 -> 0.538.
- Metals: `steel_kg_us` 1900 5.46 -> 5.53, 1950 17.4 -> 17.3, 2000 233 -> 245; `iron_steel_kg_us` 1900 8.99 -> 8.79,
  1950 23.9 -> 23.7, 2000 285 -> 330 (in area 22's unsettled years); `copper_kg_us` 1900 0.164 -> 0.106;
  `aluminium_kg_us` 1900 0.00041 -> 0.00036, 1950 0.43 -> 0.35, 2000 1.86 -> 2.08.

`examples/mended.rs --quick`'s lines that moved (all off / all on / reach off / warmth off):

- Generic: oil and gas share of energy burnt in 1870 0.836 / 0.623 / 0.630 / 0.931 -> 0.006 / 0.455 / 0.619 / 0.538
  (no gas before the main, and crude burnt only through the burner); energy GJ a head 1900, all on 2.22 -> 2.54;
  coal h/t (chain) 1900, all on 5.43 -> 5.39; steel kg a head 1900, all on 5.39 -> 5.44; iron and steel points within
  three times, all on 0 -> 1.
- Area 22: oil and gas share 1870, all off 0.560 -> 0.006, all on 0.036 -> 0.031; energy GJ a head 1900 5.43 / 2.53 /
  2.49 / 5.25 -> 5.33 / 2.33 / 2.29 / 5.08; coal h/t (chain) 2000, warmth off 4.68 -> 5.64 (in the unsettled years).

### Set against history, reported and never required

- Oil's share in 1870: 0.283 every switch off and 0.597 all on (generic), 0.279 and 0.438 (area 22), against
  `oil_share_ew`'s 0.00037. Off, it is the lamps' crude counted as drawn; on, crude burnt raw at the all-on coal price.
- Gas's share: nought to 1880 on every run, as the EIA's series has it; 0.642 off and 0.512 on in 1890 on the generic
  endowment, against the United States's 0.037. Area 22 has none.
- Energy a head: 32.3 GJ in 1870 every switch off, against England and Wales's 122.4.

### Three sensitivities, measured and not landed

- **Raw crude barred** (the draft's ban): every switch off moves at most 0.0023. All on, coal comes back to 0.345 in
  1880 on the generic endowment and to 0.347, 0.336 and 0.358 in 1880 to 1900 on area 22. So the all-on result after
  1880 hangs on whether crude may burn, and that turns on the all-on coal price, not on the burner.
- **`gas_fuel` (1874) on the natural gases**: every share the same to four places on all four runs.
- **No liquid fuel in the 200 C band at all**, the most a domestic key could do: at most 0.0017 to 1950 every switch
  off; all on, coal in 1870 0.086 -> 0.105, in 1880 to 1900 within 0.02.

## What is left, each a piece of its own

1. **Gas from 1884 on a generic endowment that is a Pennsylvania.** It holds the world's mean gas on every square
   kilometre, at 0.011 hours a GJ, so from 1890 gas takes 0.64 of energy every switch off. Its evenness, its price,
   and a cost of distance before welded lines are a brief.
2. **The lamps' crude and the refinery's cut.** In 1860 to 1880 all crude goes to the refinery for lamp oil; the cut
   gives kerosene an eighth of the carbon, and the count takes the whole crude drawn, untaken joint products among
   them. The cut by era (Peckham's table H) and whether untaken joint products count as drawn are two briefs.
3. **The all-on coal price**: 0.20 to 0.24 hours a GJ at the pit and about 0.5 at the furnace, against about 0.11
   from the United States's 2.96 hours a tonne. With it, crude burnt raw undercuts coal from 1870.
4. **Energy a head**, a quarter of England's (24 GJ against 91.3 in 1850), so food and fodder weigh four times as much
   in the count, and 1850's coal share of 0.69 is the ceiling this piece can reach.

Also for later: a rotary-era rate of the well's care (the census's is the cable tool's); kerogen, still burnt raw with
no date; the flow bound with a stock carried down; and warmth's central heating burning paraffin from 1859.
