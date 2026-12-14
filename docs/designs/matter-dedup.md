# Matter's menu holds every row: the dedup key, the map kept in step, and 1750's energy

Written on 14 December 2026, one of the mends of matter's route (`matter-route.md`). It serves the first of the
round's questions: is matter true where labour lives, by era? Man against horse against wheel against engine is
the first choice of labour's era, and until now the menu held only the man and the engine.

**Not asleep.** The key has no switch: it moves matter's numbers with every switch off, by design, as the route
allows for this piece. Nothing in the game moves; the game reads nothing of matter's yet.

## In short

- **What the key dropped.** `Menu::add_row` keeps one row for each key, and when a later row had the same key it
  dropped that row silently and gave back the kept row's index as if it were the new row's. The key read only the
  class, the inputs and outputs, the keys and the heat. So four rows that differ from another only in their hours
  and their sites never reached the menu, on Earth and on mithril alike, with every switch off and with every
  build switch on: **a horse's work, the water wheel and the windmill** (each kept as a man's work) and **the way
  on horseback** (kept as on foot). No test saw it, because the stage-3 list of ways still named on horseback,
  pointing at on foot's row.
- **What the menu now holds.** The key reads everything a solve reads: the class, inputs and outputs, labour,
  plant and sites (each to 1e-9), the keys, the heat, the engine, the depth and how the row is dug. It leaves out
  the name, the main output and the waste, which no solve reads. All four rows are in: 21,750 rows on Earth where
  there were 21,746. Nothing else was ever dropped, by either key, so no pair now kept is one process written twice.
- **The map kept in step.** A row changed in place after it was filed kept its old key, and a later row with that
  old key would have been given the changed row. Stage 1's burn rows are changed so in every build (their hours
  are set after `add_row`), and carting and drilling change mine, dressing and well rows the same way. `Menu::rekey`
  files every row again, and `principles::extend` calls it once, after `era::build` and before stage 3 adds its
  rows. With every switch off it files again 678 rows (the burn rows); with carting on 1,642 on Earth, with
  drilling 708, with the four build switches together 1,672. No two rows ever share a key.
- **What emerged.** In 1750 energy a head falls from **18.0 GJ to 3.5 GJ**: before, 14.6 GJ of it was coal's heat
  turned to work at one per cent in the atmospheric engine, because the wheel and the mill were missing. Travel's
  hours a head halve, from 56 to 28, because people ride. Food falls from 92.4 to 87.2 hours a head, because work
  is cheaper. **The water wheel now ploughs**, a fault of the model for matter-draught: work is one good with no
  place, so a wheel's work drives the plough and the carts. The horse is chosen in no decade.

## What was built

- `src/menu.rs`: `Menu::row_key`, the key in one function, which `add_row` and `rekey` both call; `Menu::rekey`,
  which rebuilds the map from the rows and returns the rows whose key moved, the entries that were stale and any
  pairs that share a key (it keeps the first and removes no row); `Menu::keyed`, the map's reader for tests.
- `src/principles.rs`: the one call of `rekey`, straight after `era::build`. Not inside `era::build`, which
  returns at its head when no build switch is on, while the burn rows need refiling with every switch off. The
  year's menu (`era::menu_at`), `history::scaled` and the spatial programme change copies that never take an
  `add_row` afterwards, so they need none.
- `tests/dedup.rs`: on Earth and on mithril, with every switch off and with carting, back, drilling and plant
  alone and together, the four rows are in the menu by name, every row is filed under its own key, every way
  points at its own row, and a second `rekey` moves nothing. `tests/carting.rs`' `no_row_twice` now asks the
  menu's own key in place of a copy of its old format.
- `examples/dedup.rs`: the history run before and after, and where the energy went.

## How it was measured

`cargo run --profile work -p isostate-matter --example dedup -- --out DIR`, on the generic endowment with every
switch off. The key has no switch, so "before" is the menu as it is now with the four rows taken out for the run
(their labour set to infinity in a copy, so that no price and no share takes them). It gives the run main gave
before this piece, to every digit its table prints (energy a head and the rounds of all 31 decades). The heat
of each use is traced from the burn rows down the bands' cascade (heat at a band serving the band below), and
the uses sum exactly to the heat `history::energy_by_source` counts.

## 1750's energy, before and now

MJ a head a year, before | after.

| | before | after |
|---|---|---|
| **by use** | | |
| the atmospheric engine's heat, turned to work | 14,631 | 0 |
| warmth (97 per cent on a stove, brick or timber walls with 5 cm of softwood) | 2,896 | 2,908 |
| baking (the mill and bake row) | 280 | 280 |
| laundry by hand | 100 | 100 |
| the furnaces (steel, smelting, iron, coke and the rest) | 70 | 56 |
| **by source, as delivered** | | |
| coal's heat | 17,977 | 3,344 |
| water's work | 0 | 139 |
| wind's work | 0 | 2.5 |
| muscle's work, wood and peat | 0 | 0 |
| **total** (the run's energy a head) | 17,977 | 3,485 |
| coal at its heating value, burnt and taken as a material | 35,606 | 7,018 |
| **work, by what takes it** | | |
| the plough (crops by plough and sickle) | 68 | 68 |
| the mill | 39 | 39 |
| horse-and-cart rows of carriage | 25 | 25 |
| dressing ore (crushing, washing) | 12 | 3 |
| the blast furnace's blowing | 0 | 5 |
| **work, by what makes it** | the atmospheric engine, 146 | the water wheel 139, the windmill 2.5 |

So the reading the hooks made from their trial holds on main. Before, almost all of 1750's energy was the
atmospheric engine burning coal at one per cent to make 146 MJ of work a head, most of it for the plough and
the mill. After, what is left is warmth on a stove, then baking and laundry, with the furnaces' heat least, and
the work comes from the wheel. At 1800 the same holds with the condensing engine (8.98 GJ becomes 3.88) and at
1850 with the compound engine (7.11 GJ becomes 4.67). From 1870 on the two runs' energy a head agrees to a few
parts in a thousand; travel agrees from 1890, when people stop riding.

**Against the ruler.** England and Wales used 35.3 GJ a head in 1750 (Warde 2007, in `data/rulers.toml`), 59 per
cent of it coal, so about 20.8 GJ of coal. Before, matter's 18 GJ looked half the ruler for a wrong reason: an
engine burning coal at one per cent where a wheel should have stood, so that its coal at heating value (35.6 GJ)
was 1.7 times history's. After, matter's 3.5 GJ is a tenth of the ruler, and its coal 0.34 of history's. That is
not a fault of this piece. The ruler counts the food and fodder that muscle burns, which matter never counts;
matter burns no wood or peat in any decade, where history's firewood was large; and matter warms 8 square
metres a head on a stove, where an open fire would need 8 GJ or more. Those three are for matter-mended, which
reports energy a head; this piece does not chase the ruler.

## What moved, with every switch off

Every number below moved because the four rows are now in the menu; nothing else changed. The full list, file by
file, is in the piece's report.

- **The menu's counts.** Stage 1: 5,167 rows become 5,170 (work rows 3 become 6). With stage 2: 21,531 become
  21,534. With stage 3: 21,746 become 21,750. Goods unchanged.
- **Prices and steps.** The step prices settle in 10 sweeps where they took 11 to 15. Cheaper work makes most
  goods a little cheaper: on the bridge's 1750 list grain 4.874 h a kg becomes 4.672 and the cheapest iron
  becomes the coke blast furnace with cold blast, where it was remelting in a cupola (the furnace's blowing is
  work). The card's viaducts, banks and tunnels fall by one to fifteen per cent of their hours.
- **The history run.** Energy a head as above; travel 56 to 28 hours a head in 1750; food 92.4 to 87.2; 40 of
  the 56 columns of its run.csv move in some decade, nearly all before 1900. Its rounds rise from 1,374 to 1,463
  over the 31 decades (1760 takes 76 where it took 24), and its processor time did not grow beyond the machine's
  noise (about 14 to 19 s either way). With any one era switch on, or all of them, the run moves the same way.
- **The bench** (s2, 300 rounds): its programme has three columns more and every result the same; the old rule's
  pinned count at s1-4types (`tests/bench.rs`) moves from 390 to 393, its trace and prices within their bounds.
- **The rulers.** Coal's share of energy in 1750 falls from 1.00 to 0.96, and coal's hours a tonne along the whole
  chain from 1.602 to 1.552, as the work the chain takes comes cheaper.

**Which row moved what** (each taken out again alone): the horse moves nothing, since it is never chosen; the
water wheel and the windmill each alone bring the whole fall in energy and food (without the wheel the windmill
takes its place); the way on horseback alone halves travel and moves nothing else.

## What it means for the compile

Every later piece now measures man, horse, wheel, mill and engine on one menu that holds every row the rules
write. Two faults are left in plain sight, both of the model and neither of the key: the wheel ploughs, because
work has no place (matter-draught gives it one), and the horse is never cheaper than the wheel or the engine's
work at any price the run reaches, so muscle stays nought.
