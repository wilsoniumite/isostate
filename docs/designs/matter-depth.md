# How deep matter digs, by era: the reach, drilling and one mining table

Written on 11 December 2026 and finished on 14 December, for the route's task margin (`matter-route.md`,
"The task margin", the list under "Also mended in the crate"). Two of the mends that list names are "how deep a
shaft or a well can go in each era" and "drilling by era". Both serve the first of the round's questions: is
matter true where labour lives, by era?

**Asleep.** Both land behind switches of matter's own, born off: `--set p.era.reach=1` and
`--set p.era.drilling=1` (`matter-era.md`). With both off, matter prints what main prints, to the digit (below,
"Off gives main"). The third piece, one mining table, is not behind a switch: it moves the spatial programme a
little, on purpose, and its moves are listed below.

## In short

- **Before**, the era never limited depth. Every band of ore was open in 1750, a well needed only the key
  `refinery` (1859) whatever its depth, nothing drilled it, and a gas well took no work at all, so gas flowed
  free. The spatial programme kept a mining table of its own beside the history run's, and the two drifted.
- **Now**, a shaft, a pit and a well each have a reach by year, read from sourced records of the deepest that
  was done (`data/reach.toml`); a row deeper than its reach is not allowed. A metre of well is a product made
  by the spring pole, the cable tool or the rotary rig, each with the hours, work, bits and casing of its time,
  and every well takes the metres its ore needs. The spatial programme calls the history run's table and adds
  only its own water and stripping.
- **What emerged.** With both switches on, oil and gas wait until 1880 on the generic endowment, and the 1870
  energy at its first conversion is coal 0.93 and wind 0.07, with no oil or gas; with everything off it is 0.79
  oil and gas. From 1880 to 1900 oil and gas are 0.11, nearly all of it gas. On played area 22, which has oil and
  no gas, oil waits for 1900 and is 0.08 of the energy then. **The 1870 line is met for a reason that is partly
  wrong**: oil waits for wells to reach 1,000 m, because `data/deposits.toml` starts oil fields at 500 m and the
  band's middle sets the row's depth, while the first wells of history drew oil from tens of metres. That is a
  finding about the data, for the piece that owns the deposits, not a success.

## What was built

### The reach (`src/reach.rs`, `p.era.reach`)

`data/reach.toml` holds records of the deepest shaft, open pit and well by year, each with its region, what the
figure is, and its source, or the reason it is estimated. It was written and committed before any code read it,
so the history of the repository shows the order. For each way of digging (a shaft, a pit, a well by each method
of drilling) the reach in a year is read so:

- the frontier is the records that went deeper than every one before them;
- between two frontier records the reach grows on a straight line in the year (the one estimate the reader
  makes, assuming steady growth between two dated records);
- after the last record the reach stays where it was, since no source gives the future: it is never
  extrapolated; before the first record it is the first record's depth;
- a well's reach is the deeper of a shaft's and the deepest any method of drilling known in the year reaches,
  since a well can always be sunk by hand as a shaft is (the water well at Woodingdean was dug by hand to
  390 m from 1858 to 1862; Wikipedia, "Woodingdean Water Well"). Without this a well's reach would fall in
  1806 from the shaft's 290 m or so to the spring pole's 18 m.

`history::capability_with` lays the year's reach on each decade's capability, and `era::step_capability` on each
of the six steps of `principles::steps()`, under the switch. `Capability::allows` reads it: a row whose
`Req.depth_m` lies deeper than the reach of its way (`Req.dug`) is not allowed.

The reach by decade, m, as `--example depth` prints it (spring pole, cable tool and rotary rig each alone,
nought before its first use):

| year | shaft | pit | well | spring pole | cable tool | rotary rig |
|---|---|---|---|---|---|---|
| 1750 | 102 | 139 | 102 | 0 | 0 | 0 |
| 1810 | 300 | 176 | 300 | 19 | 0 | 0 |
| 1850 | 628 | 201 | 628 | 53 | 0 | 0 |
| 1870 | 926 | 213 | 926 | 61 | 618 | 0 |
| 1890 | 1,108 | 225 | 1,918 | 61 | 1,918 | 0 |
| 1910 | 1,173 | 238 | 2,195 | 61 | 2,195 | 1,439 |
| 1930 | 1,244 | 357 | 3,866 | 61 | 2,251 | 3,866 |
| 1950 | 1,688 | 504 | 6,293 | 61 | 2,251 | 6,293 |
| 1990 | 3,172 | 797 | 12,262 | 61 | 2,251 | 12,262 |
| 2050 | 4,000 | 1,210 | 12,262 | 61 | 2,251 | 12,262 |

**The spatial programme's deepest band** now reads the capability as well as the caller: the band kept is the
shallower of `Ask.deepest_band` and the deepest band any of the capability's reaches touches. A row in a kept band
but deeper than its own way's reach is left out by `allows`, as in the history run. `Ask`'s literal is unchanged,
so `examples/crust_sites.rs` and `tests/crust.rs` compile as they were. With the switch off the reach is infinite
and the programme's 300 m line between a pit and a shaft stays.

### Drilling (`src/drilling.rs`, `p.era.drilling`)

**The products.** `prod:drilling:spring_pole`, `prod:drilling:cable_tool` and `prod:drilling:rotary` are each a
metre of well by one method, keyed by the method's first use: the spring pole 1806, the cable tool 1859 and the
rotary rig 1901. The three keys sit at the end of `capability.rs`'s `KEYS` and at their steps in `steps()`. A
metre takes:

- the crew's hours over the metres the rig makes in its working day, and plant as a share of those hours;
- work, the rig's power times its load over those hours (a man's kick on the spring pole is work too), bought
  from muscle or engines by price, as every task physics sets by energy is;
- the bits worn in the bore's rock, as a share of `prod:drill_bits`;
- its casing: cast iron for the cable tool, steel for the rotary rig, none for the spring pole. The casing's
  atoms go to "built in" through `Ctx::row`.

| a metre of well by | labour h | plant h | work MJ | bits, m3 of rock | casing, kg |
|---|---|---|---|---|---|
| the spring pole (1806) | 308.6 | 30.9 | 83 | 0.0079 | 0 |
| the cable tool (1859) | 26.3 | 13.1 | 106 | 0.0177 | 20, cast iron |
| the rotary rig (1901) | 6.6 | 6.6 | 2,361 | 0.0314 | 60, steel |

**The well rows.** Every row that mines an ore of method `well` (oil, gas, and native sulphur in salt domes) or
`brine` (lithium) takes metres drilled for each kilogram of ore: the band's depth over the well's lifetime output
in the method's years, a well's tonnes of its fluid over that fluid's share of the ore at its typical grade. A
metre is a product, which carries no atoms, so a well stays nature's and the atoms balance. No well row is free of
drilling while the switch is on, so gas pays for its hole.

Metres a tonne of ore, typical grade, on the generic endowment (`--example depth`):

| ore and band | spring pole | cable tool | rotary rig |
|---|---|---|---|
| lithium brine, 50 m | 3.4e-4 | 3.4e-4 | 6.9e-5 |
| oil field, 1,000 m | none | 7.5e-2 | 1.9e-2 |
| oil field, 3,500 m | none | none | 6.8e-2 |
| natural gas field, 1,250 m | none | 7.7e-2 | 2.0e-2 |
| native sulphur in salt domes, 300 m | none | 1.9e-2 | 4.8e-3 |

### One mining table

Matter kept two. `rules.rs`'s `mining()` served the history run; `sites_solve.rs`'s `mining()` overwrote it in
the spatial programme alone, so every mend to mining had to be made twice. Now `sites_solve::mining` calls a new
`mining_to`, which takes the hours a tonne and the share of the depth lifted from `rules::mining` (made
`pub(crate)` for it, one line) and keeps only the spatial programme's own two terms:

- **water**: the water the rock lets in, tonnes a tonne of ore, is the rock's permeability times the rain in
  metres times the depth in hundreds of metres times two (a stated round number: a wet mine in limestone under
  1.5 m of rain pumps 9 t a tonne at 300 m, as the deep Cornish mines pumped ten and more). It takes the place
  of the history run's water of the deposit type, and is lifted the whole depth, in pits and shafts alike;
- **stripping**: a pit moves a tonne of waste for each 50 m of depth on top of one, lifted with the ore, where
  the history run lifts half the depth. The history run's hours a tonne are a pit's at the surface, where ore
  and its one tonne of waste are two tonnes moved, so they are scaled by the tonnes moved over two.

Pits are worked open to 300 m with the reach off, and to the era's pits with it on.

**What the one table moved.** The history run reads `rules.rs`'s table, which did not change, so it does not
move; `crust_lp` never read either table and does not move. The spatial programme moves where the two tables
differed: a pit's plant falls from 0.03 to 0.025 h a tonne moved, and a quarry's labour from 0.05 to 0.04 h and
its plant from 0.03 to 0.02 h, the history run's figures; every other figure, the work among them, was already
the same. On areas 22 and 6 (`--example crust_sites`, 60 sites, the chemical step's know-how, the default
basket), area 22's hours fall from 1.8168e6 to 1.8159e6, iron is made at 34 sites, not 35, and its own
concentrate's share falls from 0.52 to 0.51; area 6's hours fall from 3.4188e6 to 3.4169e6, and zinc is made at
45 sites, not 47. The area as one place is 0.06 to 0.25 per cent cheaper, whole and with each family taken away.
`tests/crust.rs` passes as it was.

## Two choices, with their reasons

**An open-pit band deeper than its era's pits is not worked at all.** The other choice was to work it as a shaft,
as history mostly did before the great pits. Matter's rows carry the costs of the way they are written: a pit
row's hours are a pit's. Working a deep pit band as a shaft would need a second row with a shaft's costs for each
such band, written at build time, which the reach (with no build part of its own) has no place for. And the
deposits that history worked by shaft are already the underground types of `data/deposits.toml`. `Capability`
gained one field for it, `deepest_pit_m`, infinite in every literal as the hooks' two were: `allows` sees only the
capability, so the pit's reach has to be on it.

**One variant of each well row for each method.** The row that `rules::mine_rows` wrote becomes the first method's
that reaches its depth, changed in place (its inputs and keys only, so indices hold), and the others are added
after it. A variant is written only for a depth its method ever reached (the spring pole 61 m, the cable tool
3,397 m, the rotary rig without bound), and is allowed in a year when its key is known and its depth lies within
the year's well reach. The other way, one product made by rows by method as `rock_blasted` is, would let a deep
well buy the spring pole's metres; the variant carries each method's own lifetime output, which differs by era,
with no pass of the year's menu. A variant differs from its sister only in its input, so the menu's key keeps both.
The row changed in place keeps its old entry in the menu's map; nothing written after it writes a drilled well row.

**An approximation the choice leaves.** The capability carries one well reach, not one for each method, so a
cable-tool variant is allowed wherever the year's well reach allows its depth, even where only the shaft reached
so deep. From 1859 to about 1875 the shaft's reach is deeper than the cable tool's, and in those years a well of
the shaft's depth is priced as a cable-tool well: native sulphur at 750 m is drilled from 1860 on area 22. From
1901 to the 1930s the rotary rig is let to depths only the cable tool then reached.

**Two ways machines come.** Drilling's methods are its hand and machine variants, keyed, so the tasks rule leaves
them alone and their work is energy bought by price: this rests on the matter session's decision of 11 December on
two ways machines come, which the designer may overrule.

## The sources, and the share resting on estimates

Every line of `data/reach.toml` gives its source (title, page, the date it was read, its address) or says
"estimated, because ...". Sources opened on 11 December 2026:

- **Shafts.** Wikipedia, "Dolcoath mine" (91 m in 1746, 180 m in 1778, 660 m in 1882); Czech Wikipedia, "Důl
  Vojtěch", its table of depths at Příbram (284 m in 1800, 1,001 m in 1875, the first shaft past a kilometre,
  1,263 m in 1935); Wikipedia, "TauTona Mine" (about 2 km in 1961, 3.9 km in 2008) and "Mponeng Gold Mine" (over
  4 km).
- **Pits.** Wikipedia, "Falun Mine" (over 100 m by 1687), "Kimberley Mine" (240 m by hand, 1871 to 1914),
  "Chuquicamata" (over 900 m, citing Codelco's annual report of 2004) and "Bingham Canyon Mine" (over 1,210 m).
- **Wells.** Wikipedia, "Drake Well" (69.5 ft, 21.2 m, in 1859; three feet a day once in rock; a 6 hp engine;
  12 to 20 barrels a day; cast iron pipe); Wikipedia, "Spindletop" (347 m, 1901); German Wikipedia,
  "Tiefbohrung" (1,338 m in 1878, 1,748 m in 1884, 2,003 m in 1893, 2,240 m in 1914); the American Oil and Gas
  Historical Society's pages (single facts only: the Goff well, 2,251 m by cable tools in 1918; the cable tools'
  record of 11,145 ft; Bertha Rogers No. 1, about 60 ft a day to 31,441 ft in 1974); Rasoul Sorkhabi, "The deepest
  and longest wells ever drilled", AAPG Explorer (6,657 m in 1953); Wikipedia, "Kola Superdeep Borehole" (12,262 m
  in 1989); the Petroleum History Institute, "Cable-tool drilling" (the Ruffners' salt well of 1806 to 1808, 58 ft;
  spring-pole wells often stopping near 200 ft; Oil Creek wells of 400 to 550 ft); and the US Energy Information
  Administration's Annual Energy Review 2011, tables 5.2 and 6.4 (an oil well's 12.4 barrels a day in 1954, a gas
  well's 326.7 thousand cubic feet a day in 1960).

**The region** is the frontier of what was done anywhere in Europe and the Americas, and in South Africa where its
gold mines led, since matter's keys follow the same first uses. Older and deeper Chinese salt wells are noted and
not used. The 1750 line (Dolcoath's 91 m) is low: the mines of the Harz and Bohemia were deeper, but no source
opened dated them.

**What rests on estimates** (counts printed by `--example depth`):

- the reach: 6 of its 30 records. Two are the Oil Creek wells of the 1860s, 61 m by the spring pole and 168 m by
  the cable tool, whose source gives the depths and no year (taken as 1860 and 1865). Four are the deep German
  and Silesian borings of 1878 to 1914, whose source gives the depth and not the method: drilling by percussion
  is put on the cable tool's line, since the rotary rig came after 1901. Those four set when oil and gas come
  within reach, so the first decades of oil rest on them;
- drilling's numbers: 18 of 25. In every method the metres a day are sourced and the crew and the working day are
  estimated, so **all of drilling's hours rest in part on estimates**, through the crew and the day, while their
  rate rests on a source; the rotary rig's power, every bore, the casing's mass and every plant share are
  estimated;
- a well's lifetime output: all 9 lines rest on an estimate, at least as to the years a well lasts, though the
  oil and gas wells' daily outputs are sourced.

## What was measured

Each command is run from the repository's root, with `--set p.era.reach=1` and `--set p.era.drilling=1` given
alone, together, or not at all:

```
cargo run --profile work -p isostate-matter --example depth -- [--set p.era.reach=1] [--set p.era.drilling=1] [--land FILE]
cargo run --profile work -p isostate-matter --example rulers -- [--set ...] [--land FILE]
cargo test --profile work -p isostate-matter
```

`--land` takes played area 22 of the gate's planets, a `land-22.bin` written by `crust_planets --lands DIR`;
without it the region is the generic endowment.

### Off gives main

With both switches off, the merged branch was compared with main at the commit merged, run from a checkout of
that commit: `--example menu` (55 lines), `--example principles -- menu` (64), `--example core_card` (81) and
`--example history -- run` (192) are the same to the digit, once the seconds are taken out; `--example crust_lp`
differs only in its two columns of seconds. `tests/depth.rs` holds the same: with both off the menu, the decades'
capabilities and the steps are main's, and the three new keys join each decade's capability with their years
while no row asks for them.

### The energy at its first conversion

Shares of the energy at its first conversion, from the history run (`--example depth`):

| region, switches | 1860 | 1870 | 1880 | 1900 |
|---|---|---|---|---|
| generic endowment, all off | oil and gas 0.87 | oil and gas 0.79 (gas 0.51, oil 0.28) | 0.80 | 0.79 |
| generic, the reach alone | 0 | 0 (coal 0.93, wind 0.07) | 0.80 | 0.79 |
| generic, drilling alone | 0.13 | 0.11 (gas 0.10, oil 0.01) | 0.11 | 0.11 |
| generic, both | 0 | 0 (coal 0.93, wind 0.07) | 0.11 (gas 0.10, oil 0.01) | 0.11 |
| area 22, all off | oil 0.47 | oil 0.24 | oil 0.21 | oil 0.54 |
| area 22, the reach alone | 0 | 0 | oil 0.20 | oil 0.54 |
| area 22, drilling alone | oil 0.01 | 0 | 0 | oil 0.08 |
| area 22, both | 0 | 0 (coal 0.92, wind 0.08) | 0 | oil 0.08 |

Area 22 has no gas field within its bands. The reach alone delays oil and gas by two decades and then lets them
in at the same share; drilling alone prices them so that they stay small; with both, they come late and small.

### Against history's rulers

matter-rulers' command (`--example rulers`) sets matter beside history's read rulers of the energy mix. It builds
its menu with the settings given, so drilling reaches it, but it runs the decades with the era's options at their
defaults, so the reach does not: with `p.era.reach=1` it prints what it prints with every switch off. The lines
below are therefore all off and drilling alone; the table above has the reach.

| oil's share in 1870 | history | matter, all off | matter, drilling alone |
|---|---|---|---|
| of all energy, England and Wales (Warde 2007) | 0.00037 | 0.28 (generic), 0.24 (area 22) | 0.013 (generic), 0.0014 (area 22) |
| of fuel and water power, the United States (the EIA's series 1635 to 1945) | 0.0028 | 0.31 (generic), 0.26 (area 22) | 0.014 (generic), 0.0015 (area 22) |

In 1900 the United States' share was 0.025; matter with drilling alone gives 0.014 on the generic endowment and
0.084 on area 22. The rulers give no line for gas. History's figures are rulers, never targets.

### The deepest band in use, m (the band's middle)

| decade | coal, off | coal, both | iron ore, off | iron ore, both | oil, off | oil, both | gas, off | gas, both |
|---|---|---|---|---|---|---|---|---|
| 1750 | 300 | 125 | 550 | 50 | none | none | none | none |
| 1800 | 1,000 | 125 | 550 | 150 | none | none | none | none |
| 1850 | 1,000 | 300 | 550 | 550 | none | none | none | none |
| 1870 | 1,000 | 850 | 550 | 550 | 3,500 | none | 4,000 | none |
| 1880 | 1,000 | 1,000 | 550 | 550 | 3,500 | 1,000 | 4,000 | 1,250 |
| 1920 | 1,000 | 1,000 | 550 | 550 | 3,500 | 2,250 | 4,000 | 2,250 |
| 1930 | 1,000 | 1,000 | 550 | 550 | 3,500 | 3,500 | 4,000 | 2,250 |
| 1950 | 1,000 | 1,000 | 550 | 550 | 3,500 | 3,500 | 4,000 | 4,000 |

On the generic endowment. With every switch off, coal is drawn from the 1,000 m band from 1800 and oil from
3,500 m as soon as it is known; with both on, the deepest band follows the reach down, decade by decade.

### A tonne of oil and of gas by depth

Hours a tonne of oil, and of gas, drawn from each band at the typical grade, at the decade's prices and rents, on
the generic endowment:

| | 1870 | 1900 | 1950 |
|---|---|---|---|
| oil, all off | 0.95 h at 1,000 m, 1.23 h at 3,500 m | 0.92 to 1.12 h | 0.86 to 0.92 h |
| gas, all off | 0.27 h at every depth | 0.27 h | 0.27 h |
| oil, drilling alone | 11.0 h at 1,000 m, 23.7 h at 2,250 m | 10.9 h, 23.6 h | 1.9 h at 1,000 m, 3.2 h at 2,250 m, 4.6 h at 3,500 m |
| gas, drilling alone | 3.7 h at 1,250 m, 6.4 h at 2,250 m | 3.7 h, 6.4 h | 0.63 h at 1,250 m, 0.91 h at 2,250 m, 1.41 h at 4,000 m |
| oil, both | none within reach | 10.9 h at 1,000 m | as drilling alone |

With drilling off a gas well's price is the same at every depth, because nothing drilled it. With drilling on a
well's price rises with its depth in every year, and falls about sixfold between 1900 and 1950 as the rotary rig
takes over from the cable tool. `tests/depth.rs` holds that a well's price rises with its depth.

### What binds, unmet needs, and the run's time

- **What binds** hardly moves on the generic endowment: in every case the five largest rents are mostly lithium
  brines and the salt pans, with a rich shallow coal band among them in 1870 when the reach is on (the bituminous
  coal at 50 m), since the deeper coal is closed. On area 22 the reach puts the bituminous coal at 50 m and 300 m
  among the five in 1870, where with it off an oil band is there.
- **Unmet needs**: none, in any decade, under any of the four settings, on either region.
- **The books**: with both on, 1850 and 1950 settle in fewer than 150 rounds with the books balanced to 1e-9, and
  every ore mined in every decade lies within its reach (`tests/depth.rs`).
- **The run's time**, 31 decades of `--example history -- run`, by processor time on a shared machine: on the
  generic endowment 17.1 and 17.4 s with all off (main's), 14.9 and 16.5 s with both on; on area 22, 136.6 s with
  all off and 133.2 s with both on. The switches cost no time; area 22's run is eight times the generic one's
  with or without them. (Wall times on the shared machine ran from the same to three times as long.)

### With the other mends of its wave

Plant, carting and carriage's journey back were built beside this piece and were not yet on main when it was
measured, so they were merged with it for one run, with all five switches on (`--set p.era.plant=1 --set
p.era.carting=1 --set p.era.back=1 --set p.era.reach=1 --set p.era.drilling=1`). On the generic endowment the run
solves every decade, the atoms balance to 3e-14 mol and no need is unmet; oil and gas are none in 1870 and 0.06
of the energy from 1880 to 1900, almost all of it gas. The rents need more rounds (2,137 summed over the 31
decades, against 1,373 with all off), and the recursion's books are out by up to 1.0 where they otherwise close
to 1e-13. Both come with plant's switch, not with the reach or drilling, which together leave the books to 1e-13
and the rounds at 1,571. The run took 40 and 42 s of processor time, against 16 and 26 s with all off.

## What emerged, and what it means for the compile

**The 1870 line.** History's few per cent of energy from oil and gas in 1870 is matter's ruler there. With both
switches on matter gives none in 1870 and 0.11 from 1880 on the generic endowment, and none until 1900 on area 22.
The reason is plain and partly wrong. The reach lets oil in only when wells reach the 1,000 m at which matter's
shallowest oil ore sits, because the deposits start oil fields at 500 m and the band's middle sets a row's depth;
history's first oil came from wells of 20 to 170 m. Gas sits at 1,250 m for the same reason. Matter waits for the
deep German borings of the late 1870s, taken as cable-tool wells by an estimate. So the ruler is met
in 1870 for a cause in the data: matter has no shallow oil. That is a finding for the piece
that owns `data/deposits.toml`, which may give oil and gas a shallow band, or for the bands themselves. No band and
no range was moved here.

**Drilling makes oil and gas dear before the rotary rig.** A cable-tool well's metres, at 26 hours of labour and
13 of plant a metre, make a tonne of oil cost about 11 hours from 1,000 m, more than ten times the free well's.
This is what keeps oil and gas at a tenth of the energy from 1880 to 1900, where the reach alone gives four fifths.
How much of it is true rests on estimates: the crew, the working day and a well's life.

**For the compile.** When matter writes the game's content, each world's wells take their metres by method from
this table, and the depth of the first oil is set by the deposits' bands, not by the reach. The reach decides
which deposits bind early: on the generic endowment it closes deep coal and deep iron until the mid-nineteenth
century, and on area 22 it makes the shallow coal bands bind in 1870. The compile should carry the reach as a
limit on each world's mines by era; it needs no new mechanism in the core beyond a depth on each mine.

## What is left, and for whom

- **The wells' key.** Every well row needs the key `refinery` (1859), whatever it draws. So gas wells and the
  Frasch process's sulphur wells are keyed to 1859, where the Frasch process came in the 1890s. This is the hooks'
  line, left as it is and reported.
- **Shallow oil.** Above: matter has no oil or gas shallower than 1,000 m and 1,250 m.
- **The per-method reach.** One well reach on the capability lets a method work depths only another reached in the
  same year (above). A reach for each method would need a field on `Capability` for each.
