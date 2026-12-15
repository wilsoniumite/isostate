# Coal's own preparation in matter

Written on 15 December 2026. `matter-coal-price.md` found that with the era's switches on, half of the furnace's coal
is its dressing: every tonne of coal is crushed to 10 mm and washed as a metal ore is, at a stamp battery's and a
buddle's crews, which never fall, and the wash keeps 0.85 of the coal where history kept about 0.96. This piece gives
coal its own way from the pit to its uses, from sources, behind a switch of its own, `p.era.coalprep`, born off. It
also mends the old wash's yield, which moves matter with every switch off.

Everything here is in `crates/isostate-matter`, which the game does not read. No island moves.

## In short

- **Coal is burnt as it comes from the pit.** Under the switch the furnaces, the boilers and a home's hearth burn the
  ore's coal, its stone and ash thrown out, with no crushing and no washing. History's boilers burnt run-of-mine coal
  or slack; as late as 1964 a third of America's bituminous coal "was handpicked and screened into various sizes at
  tipples where no mechanical cleaning facilities existed" (Minerals Yearbook 1964, vol. 2, p. 105).
- **Two uses ask more of it, and buy it as a service beside the coal.** A home's coal hearth takes coal screened and
  picked at the pit-head, kilogram for kilogram. The coke ovens, and with them the ovens' gas, take coal washed:
  "by far the larger portion of the washed coal produced is used in the manufacture of coke" (Lincoln, 1913, p. 8).
  Each way of giving a service has its crew's hours a tonne, its work, its recovery of the coal and its year.
- **The ways, by era.** Screening: by hand at the screens (from 1750, 0.5 hours a tonne), on shaking screens and
  picking belts (1890, 0.3). Cleaning for the oven: riddled and picked by hand (1750, 0.5), Lührig's piston jigs
  (1870, 0.53), a jig washery with elevators and conveyors (1894, 0.17), a dense medium (1938, 0.05), a dense medium
  with its fines floated (1946, 0.068). Price chooses among them each decade.
- **The furnace's coal falls to a third.** On the generic endowment, with mended's eight switches on, the furnace's
  coal costs 0.16 hours a GJ in 1900 and 0.14 in 1950 with coal's own preparation, against 0.44 and 0.41 without it.
  That puts it between Britain's pit (0.27 in 1914, 0.21 in 1950, at 28.8 MJ a kg) and America's (0.10 in 1900),
  where before it was twice Britain's.
- **Coal gains share, but oil still takes the heat after 1900.** With the eight on, coal's share of energy as history
  counts it goes from 0.12 to 0.34 in 1880 and from 0.11 to 0.19 in 1870; in 1900 from 0.10 to 0.12, and in 1950 it
  stays at 0.02. England and Wales burnt 0.95 coal in 1900 (Warde). Oil and gas, not coal's price, hold the mix
  from 1890.
- **The old wash keeps 0.96 of the coal, not 0.85.** The 0.85 was stated with no source; Lincoln's Illinois washeries
  of 1912 lost about 4 per cent of the coal in their refuse. This is a plain fault and is mended in every state:
  with every switch off the furnace's coal goes from 0.092 to 0.081 hours a GJ, and coal's share in 1870 from 0.588
  to 0.657.

## How it works

`src/coalprep.rs`, `data/coalprep.toml`, written at build time by `era::build` after warmth's hearths and before
plant's rows.

- For each coal ore of at least 0.7 coal (the rich and typical grades of bituminous coal, anthracite,
  sub-bituminous coal and lignite), the old crush row and its wash and hand-pick rows are put out of reach, and
  one row, "... as it comes from the pit", gives the ore's coal. The lean ores (about a third coal) keep the old
  path: no one burnt a rock of two-thirds shale.
- Each rank has two products with no atoms: `prod:coal:screened:<rank>` and `prod:coal:washed:<rank>`. Each way of
  the file is a row for each rank, taking the coal its refuse carries away (1 over its recovery, less 1), its work
  (MJ) and its crew's hours, with plant hours at 0.35 of the crew's (Lincoln's capital cost a ton-hour, p. 64).
- The coke rows (`coke` and the blast furnace's lump coke) take the washed product with each kilogram of coal, and
  a home's coal hearth (warmth's rows, under `p.era.warmth`) the screened one. A furnace takes neither.
- The rows' kind, "coal preparation", is keyed: the ways are its hand and machine variants, so the hand pass keeps
  their crews' hours and the tasks rule leaves them alone. Coal lost in a way's refuse is counted as drawn and
  then as "coal lost in the refuse of its preparation" (`history::material_use`).
- `examples/coal_price.rs` takes `--on all,coalprep`, and prints oil's and gas's shares, and the shares of the coal
  washed and screened, and the way that washes it. `tools/coal_prep.py BEFORE AFTER [--svg FILE]` makes the tables
  and the picture.

## The ways and their sources

| way | service | year | crew, h/t | work, MJ/t | recovery | source |
|---|---|---|---|---|---|---|
| by hand at the screens | screened | 1750 | 0.5 | 0 | 0.99 | estimated: Britain's surface workers a fifth of the mines' (Hansard, HC Deb 5 March 1919, c381) of 7.75 h a tonne in 1914, a third of them at the screens, 0.52; Pennsylvania's 18,000 breaker boys of 1900 (Wikipedia, "Coal breaker"), ten hours a day, 0.51 (output and days from memory); Danvers 1872, p. 18, on the Northumberland screens |
| on shaking screens and picking belts | screened | 1890 | 0.3 | 2 | 0.99 | estimated: Wilson 1921, pp. 61-64, the belts carry the coal past "men, women, and boys"; the year before the Houser slate picker of 1893 |
| riddled and picked by hand for the oven | washed | 1750 | 0.5 | 0 | 0.99 | estimated, as the hand screens; Wilson 1921, p. 66 |
| washed in piston jigs | washed | 1870 | 0.53 | 5 | 0.96 | Fraser 1921, p. 64 (Lührig's system, 1870; Meynier 1854, Bérard 1863); Danvers 1872, p. 103 (3d to 4d a ton) at an estimated 3s a day |
| washed in a jig washery with conveyors | washed | 1894 | 0.17 | 9 | 0.96 | Lincoln 1913, p. 10 (Illinois's third period of washery building, from 1894) and p. 64 (3 to 18 cents a ton, about 10.5) at an estimated 31 cents an hour, half to the crew |
| washed in a dense medium | washed | 1938 | 0.05 | 14 | 0.98 | Minerals Yearbook 1953, vol. 2, table 44 (counted apart from 1938, 7.0 per cent of the coal cleaned; 15.2 in 1953); crew and recovery estimated |
| the same, its fines floated | washed | 1946 | 0.068 | 19 | 0.99 | Information Circular 7614 (1951), p. 1 (about one British plant a year 1925-45, eighteen in 1946) and p. 15 (11 t an hour, 13.9 hp a ton-hour) |

The recovery of the jigs: Lincoln (1913), p. 8, Illinois's washeries made 12.8 per cent of refuse on the raw coal in
1912, and the refuse ran 70 to 74 per cent ash, so a little under 4 per cent of the coal went with it: 0.96. The
whole of every term, and the reasons for each estimate, are in `data/coalprep.toml`.

Not opened in this sitting: Church, *History of the British Coal Industry*, vol. 3; Ashworth, vol. 5, for the
National Coal Board's washeries; the Royal Commissions on coal of 1871 and 1919 themselves; Galloway on screening;
Mitchell's *Coal Preparation* (1950), which the Internet Archive only lends; the Minerals Yearbook's pages at the
University of Wisconsin's collection, whose gate refused the browser.

## What it does, by decade

`coal_price --on SWITCHES [--land FILE] --out DIR` for each run, generic endowment and area 22 (the land of
`matter-rulers.md`); "main" is main's build at 3fdc42dc, the others this piece's. Every one of the twenty runs
balances its atoms to 2.8e-14 mol and its books to 1.1e-13, and nothing demanded goes unmet.

The furnace's coal, hours a GJ, generic endowment:

| run | 1750 | 1800 | 1850 | 1870 | 1900 | 1920 | 1950 | 1970 | 2000 |
|---|---|---|---|---|---|---|---|---|---|
| main, every switch off | 0.092 | 0.092 | 0.092 | 0.092 | 0.092 | 0.091 | 0.091 | 0.091 | 0.091 |
| every switch off, the wash mended | 0.081 | 0.081 | 0.081 | 0.081 | 0.081 | 0.081 | 0.081 | 0.081 | 0.081 |
| coalprep alone | 0.051 | 0.051 | 0.051 | 0.051 | 0.051 | 0.051 | 0.051 | 0.051 | 0.051 |
| main, the eight | 0.610 | 0.562 | 0.546 | 0.519 | 0.491 | 0.463 | 0.460 | 0.447 | 0.449 |
| the eight, the wash mended | 0.540 | 0.498 | 0.484 | 0.459 | 0.435 | 0.410 | 0.408 | 0.396 | 0.399 |
| the eight and coalprep | 0.257 | 0.222 | 0.208 | 0.185 | 0.162 | 0.139 | 0.137 | 0.126 | 0.126 |

Area 22 is the same to the second place until 2010 (the eight and coalprep: 0.257, 0.222, 0.208, 0.184, 0.161, 0.145,
0.143, 0.126, 0.131). History at the pit, over 28.8 MJ a kg: Britain 0.27 in 1914, 0.21 in 1950, 0.12 in 1970
(Hansard's output a man-shift, as `matter-coal-price.md` reads it); the United States 0.10 in 1900 and 0.048 in 1949.
The pit row's own hours a tonne do not move (4.70 in 1900 and 4.10 in 1950 with the eight and coalprep, 4.73 and 4.13
without): this piece is the way from the pit, not the pit.

Coal's, oil's and gas's shares of energy as history counts it, and energy a head, generic endowment:

| run | measure | 1750 | 1800 | 1850 | 1870 | 1880 | 1900 | 1920 | 1950 | 2000 |
|---|---|---|---|---|---|---|---|---|---|---|
| main, off | coal | 0.485 | 0.494 | 0.690 | 0.588 | 0.558 | 0.109 | 0.113 | 0.038 | 0.048 |
| off, mended | coal | 0.485 | 0.494 | 0.690 | 0.657 | 0.634 | 0.135 | 0.137 | 0.042 | 0.061 |
| coalprep alone | coal | 0.489 | 0.498 | 0.693 | 0.750 | 0.740 | 0.327 | 0.317 | 0.060 | 0.079 |
| coalprep alone | oil | 0 | 0 | 0 | 0.128 | 0.144 | 0.051 | 0.189 | 0.757 | 0.612 |
| coalprep alone | gas | 0 | 0 | 0 | 0 | 0 | 0.379 | 0.200 | 0.022 | 0.060 |
| main, the eight | coal | 0.321 | 0.277 | 0.603 | 0.092 | 0.123 | 0.091 | 0.058 | 0.018 | 0.004 |
| the eight, mended | coal | 0.345 | 0.281 | 0.607 | 0.112 | 0.124 | 0.104 | 0.062 | 0.022 | 0.005 |
| the eight and coalprep | coal | 0.361 | 0.290 | 0.622 | 0.188 | 0.335 | 0.117 | 0.070 | 0.023 | 0.006 |
| the eight and coalprep | oil | 0 | 0 | 0 | 0.506 | 0.173 | 0.095 | 0.332 | 0.755 | 0.593 |
| the eight and coalprep | gas | 0 | 0 | 0 | 0 | 0 | 0.345 | 0.103 | 0.050 | 0.056 |
| the eight and coalprep | GJ a head | 12.2 | 11.9 | 21.5 | 30.0 | 13.3 | 14.8 | 14.9 | 46.9 | 89.6 |
| England and Wales (Warde 2007) | coal | 0.588 | 0.770 | 0.914 | 0.939 | | 0.952 | | 0.855 | 0.104 |

Area 22, the eight and coalprep, coal's share: 0.363 (1750), 0.619 (1850), 0.424 (1870, against 0.255 without),
0.362 (1880, against 0.130), 0.300 (1900, against 0.216), 0.115 (1920), 0.169 (1950, against 0.062).

How the coal is prepared, the eight and coalprep, generic endowment: the oven's coal is riddled by hand until the
jig washery is chosen in 1900 (the first decade after its year), a dense medium from 1940 and the dense medium with
its fines floated from 1950; Lührig's jigs of 1870 are never chosen, since at 0.53 hours a tonne they cost more than
the hand riddle and lose 3 per cent more coal. Of the bituminous coal made, the share washed for the ovens is 0.07
in 1750, 0.78 in 1850, 0.53 in 1900 and 0.99 in 1950; the share screened for a home's hearth 0.58 in 1750, 0.02 in
1850 and 0.44 in 1900. America washed 4.4 per cent of its bituminous coal in 1912 (Lincoln, p. 8), and cleaned
mechanically 5.3 per cent in 1927, 22.2 in 1940, 38.5 in 1950 and 65.7 in 1960 (Minerals Yearbook 1964, vol. 2,
table 46). Matter's share is high because matter cokes most of its bituminous coal: coke is the cheaper fuel of
its furnaces, which is a fault of its own, listed below.

## The old wash's yield, mended in every state

`rules::concentrate_rows`' "wash coal" kept 0.85 of the coal, a stated number with no source; Lincoln's refuse
gives 0.96. With every switch off it moves, on the generic endowment: the furnace's coal from 0.092 to 0.081 hours
a GJ in every decade; coal's share 1860 0.642 to 0.693, 1870 0.588 to 0.657, 1880 0.558 to 0.634, 1900 0.109 to
0.135, 1920 0.113 to 0.137; oil's share 1870 0.283 to 0.216, 1880 0.310 to 0.240; gas's 1900 0.601 to 0.574;
energy a head 1880 33.3 to 34.6 GJ. The pit row does not move. Area 22 moves alike (coal's share 1870 0.593 to
0.657, 1890 0.542 to 0.623). With the eight on, the furnace's coal falls by a ninth in every decade (1900: 0.491
to 0.435). The complete list is in the piece's notes.

## What is left

1. **Matter cokes most of its coal.** From 1850 most bituminous coal goes through the coke ovens (0.78 to 0.99 of it
   with the eight and coalprep), and coke is burnt for heat. Britain coked perhaps a sixth of its coal around 1900
   (from memory, not read).
   So the oven's washing weighs on coal's price far more than it did in history.
2. **Oil and gas take the heat from 1890 whatever coal costs.** With the furnace's coal at a third of its price,
   coal's share in 1900 moves from 0.10 to 0.12 with the eight on. The mix after 1890 is held by oil's and gas's
   prices, not coal's.
3. **No quality.** Washing paid in history by taking ash and sulphur out of coke and by selling large coal dear;
   matter has neither ash in a fuel nor sizes, so the jigs of 1870 are never chosen and screening is bought only
   where a hearth must have it. The ash leaves at the pit-head and its carriage to the fire, and the stoker's
   shovelling of it, are left out (about 0.3 hours a tonne of coal at the Titanic's rate).
4. **Many crews are estimates.** The hand screens rest on two estimated anchors that agree; the picking belt's crew
   and year, the dense medium's crew and every work input are estimated. Church, Ashworth and the Royal Commissions
   would settle them.
