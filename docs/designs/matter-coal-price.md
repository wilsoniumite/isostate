# Why coal is dear in matter with the era's switches on

Written on 15 December 2026. With the eight switches of `matter-mended.md` on (tasks, plant, carting, back, reach,
drilling, farms and warmth), matter's coal costs three to six times what it costs with every switch off: about
0.19 hours a GJ as mined in 1900 against 0.054, and about 0.5 hours a GJ as the furnaces burn it against 0.09.
With coal that dear, oil and gas take the heat. This page measures each switch's part in that, one at a time,
reads the terms the largest part charges against sources, mends the one plain fault it found, and says what is
left and which piece should take it.

Everything here is in `crates/isostate-matter`, which the game does not read. No island moves. With every
switch off, matter prints what it printed before, to the last digit.

## In short

- **One switch makes coal dear: the hand pass** (`p.era.hand`, which `tasks` turns on). Alone it takes the pit's
  hours from 1.55 to 6.6 a tonne and the furnace's coal from 0.09 to 0.57 hours a GJ. Plant takes a little off
  (0.4 hours a tonne at the pit, all on). Carting and the journey back add 0.05 and 0.03 hours a GJ in 1750 and
  nothing after 1800. Reach, drilling, farms and warmth add nothing to coal's price; they move coal's share
  through other goods.
- **Half of the furnace's coal is its dressing, not its mining.** Matter has no coal burnt as it comes from the
  pit: every tonne is crushed to 10 mm and washed, and the hand pass charges those two steps at the crews it
  gives a metal ore (a stamp battery's minder and a buddle's dresser). In 1900, all on, a tonne of washed coal
  costs 16.6 hours: 6.6 of mining, 4.8 of crushing and 5.0 of washing. Those 9.8 hours of dressing never fall
  from 1750 to 2050, because no machine reaches the dressing floor.
- **One plain fault, mended.** Hewing took a corf of about 1700 (4.5 cwt) to weigh a count of corves made in
  1826. The corf of the count's own years carried five or six hundredweight. Hewing is now 1.89 hours a tonne,
  not 2.31: the pit, all on, falls from 5.14 to 4.74 hours a tonne in 1900.
- **Against history, the pit is not the trouble before 1960.** Matter's pit, all on, is 4.7 hours a tonne in
  1900 and 4.1 in 1950. Britain's collieries needed 7.75 in 1914 and 6.1 in 1950 (Hansard's output a man-shift),
  the United States' 2.96 in 1900 and 1.4 in 1949. From 1970 matter's pit stays near 3.8 while Britain's fell to
  1.25 by 1992 and America's deep mines to 0.27 by 2000: the pit's ladder ends with the cutter.
- **Cheaper coal alone does not bring coal back.** With coal's dressing at its stated hours (a measure, not
  landed) the furnace's coal halves, to 0.21 hours a GJ in 1900, yet coal's share of energy rises only from
  0.105 to 0.126. Oil and gas, at main's 0.065 and 0.011 hours a GJ, beat it either way.

## What was measured, and how

`examples/coal_price.rs` runs matter's history once with the switches given and reads each decade again on the
menu the decade was solved on (the year's menu, with each switched-on pass applied). For bituminous coal as
mined (the ore the rulers read, the shallowest typical ore of the bituminous coal field) it prints the chosen
row's own hours a tonne, which is what the rulers compare, the price a tonne, and the price cut into what the
row pays for. For the coal the furnaces burn (the mineral, dry and free of ash, after crushing and washing) it
prints the price a tonne and a GJ and its parts, and the cheapest heat at 200 C and at 1,200 C from it.
`tools/coal_ablation.py` makes the tables and the picture from the runs.

    cargo run --profile work -p isostate-matter --example coal_price -- --on all --rows --out DIR
    cargo run --profile work -p isostate-matter --example coal_price -- --on hand --land FILE --out DIR
    python crates/isostate-matter/tools/coal_ablation.py DIR --svg FILE

Twenty runs on each of two regions, the generic endowment over 40,000 km2 and played area 22 (`FILE`, as
`matter-rulers.md` makes it): every switch off; each switch on alone (hand and the eight); all on; all on with
each switch off in turn; and all on with tasks off but hand on. In all forty runs the atoms balance to 2.8e-14
mol, the books to 1e-13, and nothing demanded goes unmet. Area 22 prints the same as the generic endowment to the
third place until 2010; after 2020 its rents run away, as `matter-mended.md` found for the closed region.

## The ablation

The pit row's own hours a tonne, generic endowment, with hewing mended:

| run | 1750 | 1850 | 1870 | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|---|---|---|
| every switch off | 1.55 | 1.55 | 1.55 | 1.55 | 1.55 | 1.55 | 1.55 |
| hand alone | 6.64 | 6.64 | 6.64 | 6.64 | 6.64 | 6.64 | 6.64 |
| tasks alone (hand with it) | 6.64 | 6.64 | 5.79 | 5.05 | 4.53 | 4.21 | 3.94 |
| plant alone | 1.29 | 703,264 | 10.3 | 4.26 | 4.99 | 15.7 | 176 |
| carting, back, reach, drilling, farms or warmth alone | 1.55 | 1.55 | 1.55 | 1.55 | 1.55 | 1.55 | 1.55 |
| all on | 6.38 | 6.26 | 5.45 | 4.74 | 4.12 | 3.76 | 3.47 |
| all on, tasks off but hand on | 6.38 | 6.26 | 6.30 | 6.40 | 6.27 | 6.20 | 6.18 |

Plant alone swings because the ore the rulers read is not the one the furnaces use: nobody mines it, so plant's
least size spreads a whole works over almost no output. The coal actually burnt is cheaper under plant alone
(0.074 hours a GJ against 0.092). That is a fault of the measure, listed below, not of coal's price.

The furnace's coal, hours a GJ, generic endowment:

| run | 1750 | 1850 | 1870 | 1900 | 1950 | 2000 | 2050 |
|---|---|---|---|---|---|---|---|
| every switch off | 0.092 | 0.092 | 0.092 | 0.092 | 0.091 | 0.091 | 0.091 |
| hand alone | 0.565 | 0.565 | 0.565 | 0.565 | 0.565 | 0.565 | 0.565 |
| tasks alone | 0.565 | 0.565 | 0.537 | 0.511 | 0.485 | 0.471 | 0.456 |
| all on | 0.610 | 0.546 | 0.517 | 0.492 | 0.461 | 0.445 | 0.430 |

What each switch adds to all on (all on, less all on with it off), the furnace's coal in hours a GJ:

| switch | 1750 | 1800 | 1850 | 1900 | 1950 | 2000 |
|---|---|---|---|---|---|---|
| tasks (and hand with it) | +0.472 | +0.436 | +0.458 | +0.404 | +0.376 | +0.361 |
| hand, within tasks | +0.472 | +0.436 | +0.458 | +0.461 | +0.458 | +0.456 |
| plant | -0.008 | -0.005 | -0.020 | -0.020 | -0.025 | -0.026 |
| carting | +0.053 | +0.003 | +0.002 | 0.000 | +0.001 | 0.000 |
| back | +0.029 | +0.001 | +0.001 | 0.000 | 0.000 | 0.000 |
| reach | 0.000 | -0.020 | 0.000 | 0.000 | 0.000 | 0.000 |
| drilling | 0.000 | -0.001 | 0.000 | -0.001 | 0.000 | 0.000 |
| farms | +0.001 | 0.000 | 0.000 | 0.000 | +0.001 | 0.000 |
| warmth | 0.000 | +0.006 | 0.000 | -0.005 | 0.000 | 0.000 |

So the hand pass is the whole of coal's dearness, and the machines of the tasks rule (hand's hours less what they
take) bring it down by a tenth of that from 1870. Coal's share of energy as history counts it moves under other
switches: warmth takes 0.09 to 0.18 off it alone in 1750 to 1850, through the household's own fuel, and drilling
alone adds 0.23 in 1870 and 1900, by keeping oil out until it can be drilled.

`coal_ablation.py --svg FILE --extra DIR2` draws the pit and the furnace by decade for the main runs, with
history's points beside them and, dashed, the measure below; the picture is not kept in the repository.

## Where the hand pass's hours sit

A tonne of each row's main good, all on, generic endowment (`coal_price --rows`):

| row | kind | haul | tend | clerk | judge | presence | hand in all | in 2000 |
|---|---|---|---|---|---|---|---|---|
| mine the ore, 50 m | underground mines | 4.69 (hew 1.89, put 2.06, fill 0.43, wheel 0.31) | 0.86 | 0.09 | 0.31 | 0.18 | 6.14 | 3.72 |
| crush it to 10 mm | crushing | 1.49 | 2.00 | 0.19 | | | 3.67 | 3.67 |
| wash it (a tonne of washed coal) | gravity and washing | 1.94 | 2.61 | 0.21 | 0.24 | | 5.01 | 5.01 |
| burn it at 1,200 C (a GJ of heat) | firing | 0.16 | 0.50 | 0.02 | | | 0.68 | 0.54 |

A tonne of washed coal takes 1.31 tonnes of ore. The mine's tend and judge are not read but follow from what is
read by the shares of Britain's colliery wage-earners in 1949; presence is the deputies' and the winders'. The
crushing's tend is a stamp battery's (one man to twelve tonnes a day, estimated for metal ore); the washing's is
a buddle's or a jig's (one dresser to five tonnes a ten-hour day, estimated), and its judge an assay of every lot
by fusion. Only the mine's hours fall: the cutter takes part of its haul from 1861. At the dressing floor (the
place `ironmine`, where matter's kinds put crushing and washing) no machine of `data/machines.toml` works, so
those 8.7 hours a tonne of ore are the same in 2050 as in 1750.

## The terms read against sources

| term | value | source read | verdict |
|---|---|---|---|
| hewing | 2.31 h/t | Holland, *Fossil Fuel* (1835), p. 300, the pitmen's Appeal of 1826: twelve corves a day; Galloway, *Annals* (1898), p. 178: a corf of about 4.5 cwt on the Tyne about 1700; Galloway, *History of Coal Mining* (1882), ch. XIX, p. 211: before the cages the corves "commonly carried five or six cwts." | **a fault**, mended: the corf was a century older than the count. 1.89 h/t |
| putting | 16.9 h a tonne-km over 122 m | Bald, *Coal Trade of Scotland* (1812), pp. 133-137 | as sourced, but it is the bearers of the east of Scotland, carrying on their backs, while the Tyne put on trams (Holland 1835, about p. 207). Not a plain fault; it never falls (below) |
| the mine's tend and judge | 0.14 and 0.05 of its hours | Hansard, HC Deb 5 March 1951, vol 485, c14W, wage-earners by group on 10 December 1949 | as sourced, though the split is a mechanised pit's laid on a hand pit. The shaft's winding enginemen are counted here and again in the engine row whose work the pit buys: a double count of about 0.2 h/t, too small to mend apart from banksmen and onsetters, whom the same group holds |
| crushing coal | 3.67 h a tonne of ore | none: a stamp battery's crew, estimated | coal was not stamped. Peele, *Mining Engineers' Handbook* (1918), on bituminous coal's preparation: early in the industry the only preparation was of run-of-mine coal as it was loaded (read through a poor, two-column text) |
| washing coal | 5.01 h a tonne of coal | none: a buddle's crew, estimated | coal washing began with machine jigs (Prochaska, *Coal Washing*, 1921, pp. 35-41: Bérard's continuous jig of 1848); in Illinois in 1912 a washery took 25 to 280 tonnes an hour, and its power, labour, supplies and repairs came to 3 to 18 cents a ton of raw coal, about 10.5 (Lincoln, *Coal Washing in Illinois*, University of Illinois Engineering Experiment Station Bulletin 69, 1913, p. 64) |
| washing's yield | 0.85 of the coal | `rules.rs`, stated | Lincoln (1913), p. 8: Illinois made 12.8 per cent of refuse on its raw coal (the United States 11.6), and its refuse ran 70 to 74 per cent ash; so about 3 to 4 per cent of the coal went with it, not 15. A rule of the menu, read with every switch off, so not mended here |
| the plant's charge and life | interest at 6 per cent | `matter-plant.md` | plant lowers coal's price, all on; its least size makes the unmined ore's row swing (a fault of the measure) |
| carting's haul | 4.8 tonne-km a tonne to the works or water | `matter-carting.md` | adds 1.4 h/t in 1750 and almost nothing once canals and rails come: no fault found |
| the stoker | 2.33 h a tonne of fuel | the *Titanic*'s firemen (kinds.toml) | as sourced; the same for every solid fuel |

Not opened in this sitting: Church, *History of the British Coal Industry*, vol. 3 (not open); the EIA's annual
coal table ES2 and the National Mining Association's table of bituminous coal, whose files would not open as
text here (their points in `data/rulers.toml` stand as the rulers' piece read them on 11 December 2026); the
Minerals Yearbook; the Coal Mines Acts' shift lengths, which are used below only to turn tonnes a man-shift into
hours, and are marked so.

## The mend: hewing's corf

`data/handwork.toml`'s `hew_coal_h_t` goes from 2.31 to 1.89 hours a tonne: twelve corves of 5.5 hundredweight,
3.35 tonnes, in six and a third hours. It is read only by the hand pass, so with every switch off nothing
moves (the run's CSV is the same to the digit on both regions).

| generic endowment | before | after |
|---|---|---|
| the pit, hand alone, every decade | 7.18 h/t | 6.64 |
| the pit, all on, 1750 / 1900 / 1950 / 2000 | 6.92 / 5.14 / 4.45 / 4.07 | 6.38 / 4.74 / 4.12 / 3.76 |
| the furnace's coal, all on, 1750 / 1900 / 2000 | 0.631 / 0.508 / 0.458 h/GJ | 0.610 / 0.492 / 0.445 |
| coal's share of energy, all on, 1750 / 1900 | 0.309 / 0.101 | 0.321 / 0.105 |

Area 22 moves alike: the pit, all on, in 1900 from 5.12 to 4.72.

## A measure, not landed: coal's dressing at its stated hours

To see how much the dressing matters, a run with the hand pass leaving coal's crushing and washing rows at their
stated hours (a temporary change, measured and taken out again):

| generic endowment, all on | 1750 | 1870 | 1900 | 2000 |
|---|---|---|---|---|
| the furnace's coal, h/GJ: as landed | 0.610 | 0.517 | 0.492 | 0.445 |
| the same, dressing at its stated hours | 0.334 | 0.242 | 0.214 | 0.169 |
| coal's share of energy: as landed | 0.321 | 0.082 | 0.105 | 0.019 |
| the same, dressing at its stated hours | 0.358 | 0.097 | 0.126 | 0.024 |

On area 22 in 1900 coal's share goes from 0.129 to 0.162. Halving coal's price at the furnace moves its share by
two or three points: in these decades oil and gas are cheaper still.

## Coal against history, by decade

All on, generic endowment, hewing mended. Britain's figures are Hansard's output a man-shift of all workers at
the coal mines, in hours a tonne at the underground shift of the time (eight hours in 1914 and 1928, seven in
1920 and 1924, seven and a half from 1932; the shift lengths are estimated, the Acts not having been opened).
The other rulers are `data/rulers.toml`'s, as `examples/rulers.rs` compares them.

| decade | matter's pit, h/t | the furnace's coal, h/GJ | history, h/t |
|---|---|---|---|
| 1750 | 6.38 | 0.610 | north-east England 1745, 4.18, a floor (Clark and Jacks) |
| 1800 | 6.49 | 0.562 | north-east England 1805, 4.55, a floor |
| 1850 | 6.26 | 0.546 | Britain 1855, 3.84, a floor |
| 1900 | 4.74 | 0.492 | the United States, bituminous, 2.96; the United Kingdom, all employment, 8.88 (estimated, high) |
| 1910 | 4.50 | 0.481 | Britain, June 1914: 20.32 cwt a shift, 7.75 |
| 1920 | 4.19 | 0.463 | Britain 1920, 9.48; 1924, 7.83 |
| 1930 | 4.13 | 0.461 | Britain 1928, 7.40; 1932, 6.72 |
| 1940 | 4.12 | 0.461 | Britain 1938, 6.42 |
| 1950 | 4.12 | 0.461 | Britain 1950, 6.10; the United States 1949, 1.37 (bituminous), 1.62 (deep mines in the east) |
| 1960 | 4.06 | 0.457 | Britain 1960, 5.27 |
| 1970 | 3.82 | 0.447 | Britain 1970, 3.35 |
| 1980 | 3.77 | 0.445 | Britain 1976, 3.37 |
| 1990 | 3.76 | 0.445 | Britain's deep mines 1990, 1.66; 1992, 1.25 |
| 2000 | 3.76 | 0.445 | the United States 2000, 0.27 (deep mines in the east), 0.16 (all mines) |

Britain's sources: HC Deb 16 February 1933, vol 274, cc1189-90W (June 1914 to 1932); HC Deb 20 May 1965, vol 712,
c292W (1938); HC Deb 22 February 1977, vol 926, c567W (1947 to 1976); HC Deb 11 March 1993, vol 220, c635W (British
Coal's deep mines, 1985 to 1992). An hour a GJ of coal at the pit is a tonne's hours over 28.8 GJ: Britain's 6.1
hours a tonne in 1950 is 0.21 hours a GJ, the United States' 2.96 in 1900 is 0.10. Matter's furnace pays 0.46 to
0.49 in those years.

Earlier pieces set matter's 5.17 hours a tonne in 1900 against "Britain's 2.96". That ruler is the United States'
(the National Mining Association's bituminous mines). Britain's collieries took more hours a tonne than matter's
pit until about 1965.

## What is left, and which piece should take it

In the order of their weight in coal's price at the furnace:

1. **Coal's own way to the furnace** (a missing rule). Matter burns coal only as the ash-free mineral after
   crushing and washing at a metal ore's crews; history burnt run-of-mine and screened coal, washed it from the
   1840s with machine jigs, and lost 3 or 4 per cent of the coal in the refuse, not 15. Half of the furnace's coal
   is this dressing. A piece of its own, "coal's preparation", should give coal a kind for its screening and
   washing with sourced crews (the colliery's surface was about 20 of every 100 wage-earners in 1949), and a way
   to burn coal with its ash in it; the washing's yield is a rule of the menu with every switch off, so it goes
   with that piece.
2. **No machine at the dressing floor** (a missing rule). Crushing and washing keep their 1750 hours to 2050. It
   belongs with the same piece, or with the tasks rule's uses (`labour.rs`, `data/machines.toml`).
3. **The pit's ladder ends with the cutter** (a missing rule). Putting stays the bearers' 2.06 hours a tonne,
   shrunk only by the cutter's share; no tram, pony, rope haulage, conveyor or power loader comes. From 1970 matter's
   pit stays near 3.8 hours a tonne against Britain's 1.25 in 1992 and America's 0.27 in 2000. The pit-machines
   rungs (`p.era.rungs`) are the place; as built they lengthen coal's hours, not shorten them (`pit-machines.md`).
4. **The energy mix** is held by oil and gas, not by coal's price alone: with coal's dressing halved, coal gains
   two or three points of share in 1870 to 1900. The burner, the gas main and the well's care
   (`matter-fuels-1860.md`, when it lands) and the gas on the generic endowment are the pieces for it.

## Faults seen and not mended

- The rulers' coal ore (the shallowest typical ore) is not the ore the furnaces burn (the rich one at the same
  depth). Under plant alone its row prints 703,264 hours a tonne in 1850 and 176 in 2050, plant's least size on a
  row nobody runs; all on but tasks, 7,413 in 1900 and 112,058 in 1980.
- The shaft's winding enginemen are counted in the mine's tend and again in the engine whose work it buys.
- Every row weighs, enters and pays for each lot it takes in and each lot it gives out, so a tonne of coal is
  clerked six times between the face and the furnace.
- The washing row grinds coal from 10 mm to 2 mm by Bond's law before washing it.
- Firing's stated hours (1e-4 an MJ of fuel, labour and plant alike) make heat at 1,200 C cost four times the coal
  in it with every switch off; they are the same for every fuel.
