# Work has a place: draught for what moves, power at a shaft for what stands

Written on 14 December 2026, one of the mends of matter's route (`matter-route.md`), after the wider dedup key
(`matter-dedup.md`). It serves the first of the round's questions: is matter true where labour lives, by era? In
1750 labour lived in the field, behind the plough and beside the horse, and the horse's fodder took a share of
the land. Until now matter could not say so.

**Not asleep.** The piece has no switch: it moves matter's numbers with every switch off, by design, as the route
allows for it. Nothing in the game moves; the game reads nothing of matter's yet.

The two ways machines come are the matter session's decision of 11 December, which the designer may overrule.
Draught and power at a shaft are the energy way, bought from muscle or engines by price; the ploughman's own time
is a person's task, the tasks rule's.

## In short

- **What was wrong.** Matter's work was one good, `work`, with no place: every row that took work took it from
  whichever row made it cheapest. Once the dedup key let the water wheel into the menu, the water wheel ploughed
  the field, drew the carts and pulled the wagonway (`matter-dedup.md`), and the horse was chosen in no decade.
- **What each mover now does.** `work` is power at a shaft, for what stands: the mill, the bellows, the pumps,
  the winding drums. A new good, **draught**, is work given by what walks or rides along, for what moves or works
  the field: the plough and the reaper, the cart and the wagonway, earth carried. It is made by **a man pulling**,
  **a horse in harness** and, from 1859, **the steam traction engine**. Engines that move carry their steam:
  **steam aboard**, heat into work at each steam engine's efficiency, which the train, the steamship, the steam
  shovel and the traction engine take. The tractor's method, the lorry and the excavator take their own engine's
  work (`prod:work:ic`), as the lorry already did. A horse's work at a shaft is now the **horse gin**.
- **What emerged** (the generic endowment, every switch off, `examples/draught.rs`):
  - **1750:** draught 91.7 MJ a head, all of it a horse's: 67.1 for the plough and sickle, 24.5 for the horse and
    cart. Power at a shaft 48.5 MJ a head: the water wheel 47.6, the windmill 0.9; the mill and bake row takes
    38.6 of it. **The plough is drawn by the horse, and the wheel grinds.**
  - **The land that feeds the horses:** 28 per cent of the farmland the run uses in 1750, 31 in 1800, 33 in 1850
    (2.9 ha a horse-year). The ruler: American farm draught animals ate the output of about 22 per cent of all
    cropland over 1880 to 1920, and town and mine animals another 5 (Olmstead and Rhode 2001).
  - **1860:** the traction engine takes all the draught, 105 of 105 MJ a head; the horse falls to 0.1. This is
    not history. Steam ploughing in Britain peaked at a little over 600 pairs of engines. The cause: a set wanted
    2,000 to 3,000 acres a year to pay, and matter has no farm, no size of field and no lumpy machine. So a
    traction engine at its full year's use is cheaper a MJ than a horse fed and kept, which is what the 1872 report
    claimed. It is a finding, not mended here.
  - **The tractor overtakes in 1920**, the first decade the `tractor` key allows: 131.7 MJ a head of its own work
    in the field against the traction engine's 0.1 and the horse's 0.0. The ruler: American horses and mules
    peaked in 1918 and work stock in 1923; tractors reached about a million in 1929 and passed 4.5 million by 1960,
    when draught animals were below 3 million.
  - **Muscle's share of energy** (`history::energy_by_source`, which counts work given) is 0.026 in 1750, 0.028 in
    1800 and 0.018 in 1850; it was 0.0000 in every decade before. In 1870 it is 0.0000, since the traction engine
    has taken over. The ruler, England and Wales in 1870, is 0.0497. Its own `difference` line says why matter must
    be lower: the ruler counts the food and fodder eaten, matter the work given.
  - **Food's hours a head in 1750** rise from 87.2 to 109.3: the grain now pays for the horse's keep and its fodder.

## What was built

- `crates/isostate-matter/data/draught.toml`: every number with its source, committed before the run that used it.
  Rankine's *Manual of the Steam Engine and Other Prime Movers* (1859) gives the movers' work over a working day;
  USDA Bulletin 560 (1917) a farm horse's year; a report of 1872, *Steam Cultivation in England*, the traction
  engine's crew, price and days. The rulers' sources give no number to any rate.
- `src/draught.rs`: the reader, the makers of draught and steam aboard, and `movers`, the list of the rows that
  move, which the test reads. `src/rules.rs`: the goods `draught` and `steam_aboard` beside `work`, and the horse
  gin's and the man's numbers. `src/capability.rs` and `src/principles.rs`: the key `traction_engine` (1859) and
  its step.
- One line at each use that moves (`living.rs`, `carriage.rs`, `templates.rs`), saying why.
- `examples/draught.rs`: draught, power at a shaft, steam aboard and the internal combustion engine's work, by maker
  and by use, at 1750, 1800, 1850, 1900, 1950 and 2000; the land fed to draught animals; the tractor's decade; and
  the picture, draught and power by maker from 1750 to 2050.
- `tests/draught.rs`, on Earth and on mithril, every switch off and the build switches on: every maker in the menu by
  name; no row that moves takes `work`; draught served from 1750 by muscle; the new rows' atoms; the books; the same
  build and prices at 1, 4 and 16 threads.

## The movers and their numbers

| maker | good | from | hours a MJ (labour, plant) | other |
|---|---|---|---|---|
| a man's draught | draught | Rankine line 7, pulling: 71.9 W | 3.87, 0 | |
| a horse's draught | draught | Rankine line 2: 585.7 W, 2.11 MJ an hour | 0.224, 0.127 | 1.35e-3 ha of farmland |
| a traction engine's draught | draught | steam aboard, key `traction_engine` 1859 | 0.115, 0.076 | |
| steam aboard (5 engines) | steam aboard | heat at 200 C over each engine's efficiency | 0.002, 0.002 | keys of the engine and `high_pressure` |
| a man's work | work | kept at 75 W (Rankine: capstan 71.9 W, crank 61 W) | 3.70, 0 | |
| a horse's work, the gin | work | Rankine line 3: 406.7 W | 0.268, 0.151 | 1.61e-3 ha |

- **The horse's year** (Bulletin 560, the New York farms): 1,020 hours worked, 127.3 hours of a man's care, 2,691 lb
  of grain and 3.28 short tons of hay; stabling, equipment, shoeing, depreciation and sundries, $37.04, read as
  hours of man labour at 16.4 cents. Interest is left to `r` (under `p.era.plant`), and the manure's credit is left
  out. Every MJ carries the idle days too, as the farmer's books did.
- **No task counted twice.** The crops' hours a hectare hold the ploughman, and carriage's hours a tonne-km hold
  the carter, so the horse's draught counts no driver. The old horse row counted a driver's third of an hour for
  each hour of the horse, and the use counted him again. The man's own draught is his pulling, not the steering, so
  it keeps his hours.
- **The traction engine**: a set of 13 nominal horse-power, £1,600 with its implements, worked by four men besides
  boys, for about 100 days of 12 hours a year (the 1872 report). Two numbers are estimated. Its power is taken at
  the nominal rating, the cautious side, since the same report puts a nominal 20 at about 130 in a trial. Its life
  is taken at 15 years. The pound is read at the gold par, $4.8665, so that its price reads as hours, as the
  horse's costs do.
- **No ox.** Rankine gives the ox a fraction of the horse's speed and work that cannot be read in either scan. An
  ox also ends as beef, a joint product whose atoms a row of work cannot give without breaking the books.

## Where the horse's fodder sits

The horse eats from farmland of its own. Its oats are grown as matter's wheat by plough and sickle at a tonne a
hectare, with that method's hours (120 a hectare and 30 a tonne). Its hay is meadow's, 2.5 tonnes a hectare, mown
and made at 30 hours a tonne and never ploughed. Its oats' field takes draught, 300 MJ a hectare, and the horse
draws that plough itself: 0.17 MJ of every MJ it gives goes to growing its own oats, so each MJ it gives to others
carries 1 / (1 - 0.17) of its keep. The yields and hours are estimated: they are the middle and low end of
`living.rs`'s own table, of the size matter's crops reach before 1800. So the land a horse needs does not fall
as yields rise. The 2.9 ha a horse-year stays at 1750's yields; the American ruler's 1.2 ha is at the yields of
about 1900.

Feeding the horse through matter's own crop rows was tried first, and set aside for two named reasons:

- **The history run.** With grain and hay from the crop rows, 1850's solve with `p.era.reach` and `p.era.drilling`
  on did not settle in the 150 rounds `tests/depth.rs` allows. From cold it took 270 rounds. The hay at 12 t a
  hectare wanted potash, which came from lithium brine wells drilled by the spring pole, and the rents of the
  three like brine sites crept up slowly.
- **The linear programme.** With grain from the crop rows and hay from meadow, `tests/plant.rs`' programme (1900,
  test bills, an ironworks' plant wanted) met its limit of 40,000 pivots.

With the horse on its own land both settle as before: 1850 in 76 rounds from cold, and the programme in seconds.
The loop through the crop rows is the truer model, since a horse's oats would then follow each year's yields and
fertiliser. It is left for matter-mended to try again once the solvers can bear it.

## The uses, placed

**Moves, takes draught:**
- crops (wheat, hay, flax, hemp, cotton) by plough and sickle, and by reaper and thresher: the field is worked by
  what walks over it (`living.rs`);
- horses on a wagonway, and a horse and cart on every road: what pulls goes with the load (`carriage.rs`);
- earth moved by hand: carried 500 m in barrows and carts (`templates.rs`).

**Moves, takes steam aboard:**
- steam on rails, at every axle load above 2 t: the locomotive (`carriage.rs`);
- the ship under steam, at every length: the ship carries its engine;
- earth moved by steam shovel: the shovel and its temporary rails carry their boilers.

**Moves, takes its own engine (`prod:work:ic`):**
- crops by tractor and combine;
- earth moved by excavator and lorry;
- the lorry and diesel traction already did so; electric traction keeps the motor's work it took.

**Stands, keeps power at a shaft (`work`):**
- the mill and bake row; cloth; wire drawing; the blast furnace's blowing; the Bessemer blast and every
  material's process work; the named industry rows and air separation;
- the dynamo and the generator;
- the mines' hoisting and pumping; crushing; grinding;
- the rock drills, worked by air from a fixed compressor;
- the passenger lift; the locks' pumping back; the pipelines' pumps (carting); the wells (drilling);
- the forest's mill-saw. Its 100 MJ is the saw's; the felling is in the row's hours, so the row is not split;
- the lift of earth onto a bank or out of a cutting. Barrows were drawn up the runs by a horse gin or a fixed
  engine's rope, and the row does not know which earth-mover brought them.

**Open:** the tunnels' haul of spoil along the heading moves, but `write_tunnels` is matter-cover's and keeps its
air and hoisting as power at a shaft. It is listed for matter-mended.

## What moved, with every switch off

Measured against this branch's base, matter-dedup's last commit, by the six outputs, the history run with each
switch alone and all on, and matter-rulers' command. matter-timber's wall and matter-sources-apply's corrections
were on main before that base. matter-cover had not landed.

- **The menu's counts.** Stage 1 is unchanged (5,170 rows): draught is born in stage 2. Stage 2 has 2,265 goods and
  21,542 rows, where it had 2,263 and 21,534. Stage 3 has 21,758 rows, where it had 21,750. The eight new rows are
  the two makers of draught by muscle, the traction engine and five engines of steam aboard. The templates' counts
  of allowed materials move by one (carriage 9 to 10, light 5 to 6).
- **The history run.** 42 of run.csv's 56 columns move in some decade. Food's hours a head in 1750 go from 87.2 to
  109.3. Energy a head is 3.485 GJ in 1750 both before and after. In 1850 it goes from 4.669 to 4.940, in 1870
  from 4.055 to 5.366, in 1900 from 4.593 to 4.900, and in 2000 from 20.630 to 20.306. 1750's energy shares were
  coal 0.959, water 0.040 and wind 0.001; they are now coal 0.960, muscle 0.026 and water 0.014. Rounds in all fall
  from 1,463 to 1,400.
- **Each switch alone and all on.** Every case moves the same way: food in 1750 rises by about 22 hours a head,
  and energy in 1850 by about 0.3 GJ. With all seven on, rounds go from 1,892 to 1,926.
- **The bridge** (1750's goods, hours a kg). Grain goes from 4.672 to 6.838, wool from 43.3 to 50.2, and cloth
  from 145.1 to 146.0; at the later step grain goes from 1.570 to 1.986. A year's output a head moves with them.
- **The card.** In 1750 and 1800 a bank costs more than twice what it did: 10 m from 0.84 to 1.95 hand-months a
  metre, 50 m from 20.71 to 47.71. Earth carried by hand now takes a horse's draught, fed and kept, not a wheel's
  work. A viaduct now pays from 1 m, where it paid from 2. Later steps move by a few per cent. The settled railway
  to 1850 costs 2,243 to 4,742 hand-months a km, where it cost 2,224 to 4,723.
- **The bench** (s2, 300 rounds): 2,265 goods and 21,542 rows; every result of the line is unchanged.
- **The rulers.** Energy a head against England and Wales: 1850's ratio goes from 0.0511 to 0.0541, and 1870's
  from 0.0331 to 0.0438. Coal's share in 1850 goes from 0.953 to 0.966. Muscle's share in 1870 goes from 0 to
  1.1e-5, so it is now the ruler farthest from matter. Oil's share in 1870 goes from 768.6 to 808.2 times
  history's.

## What it means for the compile

A row's work now says where it is done, so the compile can hand the core a plough drawn by a horse, a mill turned
by a wheel and a train that burns its own coal. The horse's keep comes as its fodder land, its care and its
costs. The tractor's method takes its own engine. matter-labour can now set the ploughman, the horse and the
tractor against one another on one menu. What it should read with care is the traction engine's sweep from 1860,
which comes from the missing size of a farm, not from the prices of the time.
