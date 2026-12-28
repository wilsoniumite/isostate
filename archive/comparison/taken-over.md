# What was taken over from the lists of sourced numbers

Written on 23 December 2026, by whoever put them in. Each row of [numbers/goods.csv](../../comparison/numbers/goods.csv)
and [numbers/world.csv](../../comparison/numbers/world.csv) stands here once, by its number in the file (the first after
the heading is 1), with what became of it and why. "Had been taken before" are those that the first two
rounds had already put in. Every number taken carries `read_before` and its source where it stands; what
I had to work out from a reading says `worked_out`.

`iso-run matter --real` sets some of them, and thirty-two real things and sixteen prices, beside what the game makes of them.

**What I had to decide**

- *A row was only taken where both count the same thing.* Twenty of those meant to be changed were not, and
  the table says what each counts instead.
- *Where one of three numbers was read* (the ordinary richness of an ore), the other two moved by as much,
  or they would no longer have stood in order.
- *An open fire* keeps 0.117 of its heat. Nobody measured that: it is the middle between a sixth at the most
  (Franklin) and a fifteenth (Rumford). It halves what coal, wood and peat give a room.
- *What medicine did* is a total for each stretch of years. How it is divided among the ideas is nobody's
  reading; the old guesses were bent by one power until their product was right.
- *Twelve shillings an acre* and *a pound an acre* are from memory still, but they had been turned into hours
  at sixteen pence and at twenty-four pence a day. At the 12.89 that was read they are 276 hours a hectare
  (it was 200) and 460 (it was 200).

## numbers/goods.csv

| Row | What | Draft | Source | What became of it |
|---|---|---|---|---|
| 1 | `ALONG` value | 0.005 | 0.0128 | had been taken before: `ALONG` in matter |
| 2 | `CARRY_HOURS` value | 1.0 | 2.2 | taken: 2.2 at 1.7 t a cubic metre, `land::WHEEL_HOURS`, once for `land` and `cost`. After a stage of 33.5 m the horse and cart of world row 71 takes over, so a hundred metres come to 1.02 hours, which is what stood there |
| 3 | `HORSE_KW` value | 0.5 | 0.407 | had been taken before: `turns` of the horse in food.toml, 0.407 |
| 4 | `FIRST_WAGE` value | 0.0067 | 0.0054 | had been taken before: 0.0054; its mark said "read" and now says "read before" |
| 5 | `black_coal.shaft` hours of all hands (written, moves and … | 17.8 | 4.2 (1745); 7.75 (1914) | not taken: a check of a whole recipe and no field. The lift is bought as power now, and `iso-run matter --real` sets the 8.3 hours beside the 4.2 and 7.75 |
| 6 | `coking_coal.shaft` hours of all hands (written, moves and … | 17.8 | 4.2 (1745); 7.75 (1914) | not taken: as the row above |
| 7 | `coal_cutter` weight_kg | 3000 | 1067 | taken: 1,067 kg, and everything in the recipe by the same weight |
| 8 | `crude_oil.well` hours (sum) | 1.55 | 6.12 | had been taken before: 6.12 with the crew of the well: 3.9 written, 2.2 of crew, since a well gives less now |
| 9 | `crude_oil.well` runs_a_year | 1500 | 259 (1880); 620 (1954) | taken: 259 of 1880, the year the hours are from; 620 of 1954 stands in the source line |
| 10 | `BORE` value | 15.0 | 309 (spring pole, 1808); 2.87 (cable tool, 1880) | had been taken before: both numbers, by whether anybody knows deep boring |
| 11 | `charcoal.clamp` hours of all hands (written and moves … | 34.5 | 77 | taken: 77 with what is carried: 57.4 tending, 14.0 hauling |
| 12 | `charcoal.clamp` takes.firewood | 5.6 | 7 (usual); 4 (best); 12 (worst) | not taken: 5.6 lies between the best (4) and the usual (7), as the row says |
| 13 | `coke.beehive` takes.coking_coal | 1.6 | 1.89 | taken: 1.89 |
| 14 | `cast_iron.hot_blast_hematite` runs_a_year | 10000 | 3270 | taken: 3,270 in all six recipes; the fifty weeks are assumed |
| 15 | `wrought_iron.pit_bloomery` takes.charcoal | 9.0 | 14.6 | taken: 14.6 in all four |
| 16 | `wrought_iron.pit_bloomery` takes.limonite | 6.0 | 12.3 | not taken: the essay does not say which ore, and 12.3 t would leave three quarters of the iron in the slag |
| 17 | `wrought_iron.pit_bloomery` hours of all hands | 1864 | 15200 | worked out: 4,000: the entry's own note is two men, two days and 10 kg, and that is 4,000 and not 1,864. The 15,200 are of people who had never done it, with a crew that is assumed; they stand in the source line |
| 18 | `tools.smith` hours (sum) | 820 | 1516 (axes); 4042 (mattocks) | taken: 1,516, the axe, in the smithy and at the hearth in the yard; a hearth then makes 3.3 t a year |
| 19 | `tools.forged` hours (sum) | 334 | 219 | taken: 219 |
| 20 | `wool_yarn.wheel` hours.tending | 30000 | 38600 | had been taken before: 38,600 |
| 21 | `cotton_yarn.wheel` hours.tending | 70000 | 114600 | taken: 114,600 |
| 22 | `pottery.home` hours of all hands | 184 | 455 | had been taken before: 455 |
| 23 | `pottery.bottle_oven` hours of all hands | 123 | 619 | had been taken before: 619 |
| 24 | `porcelain.hard` hours of all hands | 324 | 2160 | had been taken before: 2,160 |
| 25 | `glass.forest` hours of all hands | 163 | 1333 | taken: 1,333 with what is carried |
| 26 | `gravel_metre` hours.hauling | 3.6 | 7.0 for the breaking alone | taken: 7.0 for the breaking and 1.1 for laying it with the shovel (Rankine, 0.43 h a tonne) |
| 27 | `fish.boats` hours of all hands | 86 | 200 | not taken: a reckoning of 1614 to raise money for deep-sea busses; the recipe is a day boat |
| 28 | `office_computer.transistors` takes.transistor | 60000 | 4315 | taken: 10,500: 4,315 transistors and 6,213 diodes, which are bought as transistors |
| 29 | `helper office_computer` power_kwh | 25 | 2.9 | not taken: the source leaves out tapes and cooling, and the entry has them in |
| 30 | `helper typewriter` does_hours | 2.6 | 3.3 | not taken: today's speeds on today's keyboards; the entry is a trained typist of about 1890 |
| 31 | `cassiterite / collision_granite` grade[1] | 0.0083 | 0.0174 | taken: 0.0174; the rich and the lean moved by as much |
| 32 | `pentlandite / dark_melt_body` grade[1] | 0.055 | 0.04 | taken: 0.04; the rich and the lean moved by as much |
| 33 | `chromite / sea_floor_on_land` grade[1] | 0.5 | 0.75 | taken: 0.75; the rich part set between that and pure |
| 34 | `bauxite / tropical_soil` grade[1] | 0.78 | 0.93 | taken: 0.93; the rich part set between that and pure |
| 35 | `argentite / vein` grade[1] | 0.0006 | 0.00021 | taken: 0.00021; the rich and the lean moved by as much |
| 36 | `native_gold / hot_spring` grade[1] | 4e-06 | 8.3e-06 | taken: 0.0000083; the rich and the lean moved by as much |
| 37 | `sphalerite / sea_floor_vent` grade[1] | 0.1 | 0.053 | taken: 0.053; the rich and the lean moved by as much |
| 38 | `phosphorite / upwelling_sea` grade[1] | 0.67 | 0.83 | taken: 0.83; the rich part set between that and pure |

## numbers/world.csv, what was to be changed and what agrees

| Row | What | Draft | Source | What became of it |
|---|---|---|---|---|
| 1 | health.toml: deaths.young: all ideas of 1851 to 1931 multiplied | 0.585 | 0.477 | taken: the product of the ideas of these years is this now; each idea has its part of it (head of facts/ideas/health.toml). The page reading/deaths.md, which came in the same evening, has a fit to the three dangers of the game itself and is the better ground for whoever works on dying next |
| 2 | health.toml: deaths.grown: all ideas of 1851 to 1931 multiplied | 0.858 | 0.651 | taken: the product of the ideas of these years is this now; each idea has its part of it (head of facts/ideas/health.toml). The page reading/deaths.md, which came in the same evening, has a fit to the three dangers of the game itself and is the better ground for whoever works on dying next |
| 3 | health.toml: deaths.old: all ideas of 1851 to 1931 multiplied | 0.951 | 0.861 | taken: the product of the ideas of these years is this now; each idea has its part of it (head of facts/ideas/health.toml). The page reading/deaths.md, which came in the same evening, has a fit to the three dangers of the game itself and is the better ground for whoever works on dying next |
| 4 | health.toml: deaths.young: all ideas of 1932 to 1951 multiplied | 0.598 | 0.353 | taken: the product of the ideas of these years is this now; each idea has its part of it (head of facts/ideas/health.toml). The page reading/deaths.md, which came in the same evening, has a fit to the three dangers of the game itself and is the better ground for whoever works on dying next |
| 5 | health.toml: deaths.young: all ideas of 1952 to 2018 multiplied | 0.495 | 0.129 | taken: the product of the ideas of these years is this now; each idea has its part of it (head of facts/ideas/health.toml). The page reading/deaths.md, which came in the same evening, has a fit to the three dangers of the game itself and is the better ground for whoever works on dying next |
| 6 | health.toml: deaths.grown: all ideas of 1952 to 2018 multiplied | 0.664 | 0.364 | taken: the product of the ideas of these years is this now; each idea has its part of it (head of facts/ideas/health.toml). The page reading/deaths.md, which came in the same evening, has a fit to the three dangers of the game itself and is the better ground for whoever works on dying next |
| 7 | health.toml: deaths.old: all ideas of 1952 to 2018 multiplied | 0.594 | 0.512 | taken: the product of the ideas of these years is this now; each idea has its part of it (head of facts/ideas/health.toml). The page reading/deaths.md, which came in the same evening, has a fit to the three dangers of the game itself and is the better ground for whoever works on dying next |
| 8 | cost: FIRST_WAGE | 0.0067 (unchecked) | 0.0054 | had been taken before: one number for everybody, `cost::FIRST_WAGE` |
| 9 | people: FIRST_WAGE | 0.0067 (unchecked) | 0.0054 | had been taken before: one number for everybody, `cost::FIRST_WAGE` |
| 10 | works: FIRST_WAGE | 0.0067 (unchecked) | 0.0054 | had been taken before: one number for everybody, `cost::FIRST_WAGE` |
| 11 | trade: FIRST_WAGE | 0.01 (unchecked) | 0.0054 | had been taken before: one number for everybody, `cost::FIRST_WAGE` |
| 12 | cost: LEARNING | 0.06 (unchecked) | 0.11 | taken: 0.11, once, in `facts::LEARNING` |
| 13 | state: LEARNING_PAYS | 0.08 (unchecked) | 0.11 | taken: 0.11, once, in `facts::LEARNING` |
| 14 | matter: LEARNING | 0.06 (unchecked) | 0.11 | taken: 0.11, once, in `facts::LEARNING` |
| 15 | cost: AT_WORK | 3000.0 (chosen) | 2576 | had been taken before: 2,576; stood twice, in `cost` and `matter`, and stands once now, in `facts::YEAR_HOURS` |
| 16 | matter: AT_WORK | 3000.0 (chosen) | 2576 | had been taken before: 2,576; stood twice, in `cost` and `matter`, and stands once now, in `facts::YEAR_HOURS` |
| 17 | fields: YEAR_OF_WORK_H | 2800.0 (unchecked) | 2576 | had been taken before: gone: they ask for the one working year. `people::LONG_DAY` was the 10.5 of `cost::WORKED_DAY` a second time and is gone too |
| 18 | people: DAY_HOURS | 10.5 (unchecked) | 8.6 | had been taken before: gone: they ask for the one working year. `people::LONG_DAY` was the 10.5 of `cost::WORKED_DAY` a second time and is gone too |
| 19 | state: DAY_HOURS | 10.0 (unchecked) | 8.2 | had been taken before: gone: they ask for the one working year. `people::LONG_DAY` was the 10.5 of `cost::WORKED_DAY` a second time and is gone too |
| 20 | people: HOUSE_HOURS | 7.5 (unchecked) | 3.0 | not taken: hours of a woman in London, where bread, beer and water were bought; the number here is of a home. The row itself asks for a second source |
| 21 | people: FIRST_ON_LAND | 0.78 (unchecked) | 0.47 | taken: 0.42: 36.8 in 100 of all who worked, over the 88 in 100 who live in the country now (it was 78 when the row was written) |
| 22 | state: HOUSEHOLD | 4.5 (unchecked) | 4.8 | taken: 4.8 |
| 23 | fields: PLOUGH_HA_HEAD | 0.5 (unchecked) | 0.75 | had been taken before: the number is gone: the ground says how much is ploughed |
| 24 | trades.toml: farmhand.work_years | 0.5 (unchecked) | 0.02 to 0.08 | not taken: a helper at one crop in America; the farmhand here ploughs, reaps, milks and carts |
| 25 | trades.toml: fitter.work_years | 6.0 (unchecked) | 2 to 4 | taken: 4, the upper end |
| 26 | trades.toml: shop_hand.work_years | 0.5 (unchecked) | 0.08 to 0.25 | taken: 0.2, two months and a half |
| 27 | trades.toml: nurse.work_years | 1.5 (unchecked) | 2 to 4 | taken: 3 |
| 28 | trades.toml: teacher.work_years | 1.0 (unchecked) | 2 to 4 | taken: 3 |
| 29 | trades.toml: servant.work_years | 0.5 (unchecked) | 0.08 to 0.25 | taken: 0.2, two months and a half |
| 30 | trades.toml: carter.work_years | 0.5 (unchecked) | 0.08 to 0.25 | taken: 0.2, two months and a half |
| 31 | trades.toml: programmer.work_years | 2.0 (unchecked) | 4 to 10 | taken: 4, the lower end |
| 32 | wants.toml: food and drink, 1750, of a labourer's purse | 55 | 74.8 and 82.6 | not taken: a share of the purse is no field: to get it the weights would have to be fitted, which is tuning. The shares stand at the head of facts/people/wants.toml for whoever does it |
| 33 | wants.toml: food, 1900, of a labourer's purse | 20 (the file says itself … | 63 | not taken: a share of the purse is no field: to get it the weights would have to be fitted, which is tuning. The shares stand at the head of facts/people/wants.toml for whoever does it |
| 34 | wants.toml: room, 1750 | 12 | 6.8 and 4.9 | not taken: a share of the purse is no field: to get it the weights would have to be fitted, which is tuning. The shares stand at the head of facts/people/wants.toml for whoever does it |
| 35 | wants.toml: room, 2050 (aimed at) | 31 | 17 in 2001-02 | not taken: a share of the purse is no field: to get it the weights would have to be fitted, which is tuning. The shares stand at the head of facts/people/wants.toml for whoever does it |
| 36 | wants.toml: clothes, 2050 (aimed at) | 2 | 5.7 in 2001-02 | not taken: a share of the purse is no field: to get it the weights would have to be fitted, which is tuning. The shares stand at the head of facts/people/wants.toml for whoever does it |
| 37 | wants.toml: warmth.least | 1.5 (chosen) | 0.37 | taken: 0.37 |
| 38 | fuel.toml: coal.serves.warmth | 6 (unchecked), 0.22 of its … | 3.2 | taken: 3.2, and by the same 0.117 coking coal 3.4, brown coal 1.5, peat 1.6 |
| 39 | wood.toml: firewood.serves.warmth | 3.0 (unchecked), 0.20 | 1.8 | taken: 1.8; an hour in the woods warms less by as much (`towns::given::FETCHED_HOURS`, 20 hours a gigajoule and not 12) |
| 40 | fuel.toml: natural_gas.serves.warmth before about 1980 | 28 (unchecked), 0.78 | 17.6 | not taken: one number has to do from 1950 to 2050, and 0.78 lies between the 0.49 of 1970 and the 0.825 of 2011; said in the source line |
| 41 | crops.toml: clover.seed | 0.004 (unchecked) | 0.0028 | taken: 11.2 kg a hectare, over the 4.5 t of row 99: 0.0025 |
| 42 | crops.toml: wheat.hours.plough, by spade | 340.0 (unchecked) | 408 (264 to 494) | not taken: 340 lies inside what was read, 264 to 494, and every team and tractor is counted in hours of the spade: all of them would have to move with it |
| 43 | herds.toml: horse_team: hours a farm horse works in a year | 2200 (unchecked) | 1020 | taken: in all seven helpers that horses pull; the 1,020 hours are in the horses worn out by the hour |
| 44 | herds.toml: horse_team.burns.hay | 0.0027 (unchecked) | 0.0058 | taken: in all seven helpers that horses pull; the 1,020 hours are in the horses worn out by the hour |
| 45 | herds.toml: horse_team.burns.oats | 0.0014 (unchecked) | 0.0024 | taken: in all seven helpers that horses pull; the 1,020 hours are in the horses worn out by the hour |
| 46 | cost: HORSE_KW | 0.5 (unchecked) | 0.41 | had been taken before: as goods row 3 |
| 47 | cost: HAND_KW | 0.07 (unchecked) | 0.061 | taken: 0.061, `facts::HAND_KW` |
| 48 | fields: FISH_SEA_T | 8.0 (unchecked) | 48 | taken: both together, as the row asks |
| 49 | fields: FISH_GROWS | 0.8 (unchecked) | 0.51 | taken: both together, as the row asks |
| 50 | fields: CORD_HOURS | 8.0 (unchecked) | 5.5 | taken: 5.5 |
| 51 | crops.toml: wheat.limits.rain_mm | 300 to 1300 (unchecked) | 300 to 1600, best 750 to 900 | taken: the rain; the warmth of the season is another measure than the coldest and warmest month here and stands in the source line |
| 52 | crops.toml: barley.limits.rain_mm | 230 to 1100 (unchecked) | 200 to 2000, best 500 to 1000 | taken: the rain; the warmth of the season is another measure than the coldest and warmest month here and stands in the source line |
| 53 | crops.toml: oats.limits.rain_mm | 380 to 1900 (unchecked) | 250 to 1500, best 600 to 1000 | taken: the rain; the warmth of the season is another measure than the coldest and warmest month here and stands in the source line |
| 54 | crops.toml: rye.limits.rain_mm | 300 to 1200 (unchecked) | 400 to 2000, best 600 to 1000 | taken: the rain; the warmth of the season is another measure than the coldest and warmest month here and stands in the source line |
| 55 | crops.toml: maize.limits.rain_mm | 450 to 2500 (unchecked) | 400 to 1800, best 600 to 1200 | taken: the rain; the warmth of the season is another measure than the coldest and warmest month here and stands in the source line |
| 56 | crops.toml: rice.limits.rain_mm | 850 to 6000 (unchecked) | 1000 to 4000, best 1500 to 2000 | taken: the rain; the warmth of the season is another measure than the coldest and warmest month here and stands in the source line |
| 57 | crops.toml: millet.limits.rain_mm | 230 to 1100 (unchecked) | 200 to 1700, best 400 to 900 | taken: the rain; the warmth of the season is another measure than the coldest and warmest month here and stands in the source line |
| 58 | crops.toml: flax.limits.rain_mm | 430 to 1500 (unchecked) | 250 to 1300, best 500 to 800 | taken: the rain; the warmth of the season is another measure than the coldest and warmest month here and stands in the source line |
| 59 | crops.toml: hemp.limits.rain_mm | 500 to 1600 (unchecked) | 350 to 4000, best 600 to 1200 | taken: the rain; the warmth of the season is another measure than the coldest and warmest month here and stands in the source line |
| 60 | works: ROYALTY | 0.06 (unchecked) | 0.022 | taken: 0.022 for the four coals, `royalty` in facts/nature/ores.toml |
| 61 | knowing: ROYALTY | 0.1 (unchecked) | 0.022 | had been taken before: `knowing` asks `cost` now |
| 62 | works: ROYALTY for ironstone, Cleveland 1920s | 0.06 for every ore (unchecked) | 0.059 | taken: 0.059 for siderite and limonite, and 0.06 for every ore without a custom of its own |
| 63 | works: ROYALTY for iron ore, United States 1909 | 0.06 for every ore (unchecked) | 0.17 | taken: 0.17 for hematite and magnetite |
| 64 | works: ROYALTY for lead and zinc, United States 1909 | 0.06 for every ore (unchecked) | 0.1 | taken: 0.10 for galena and sphalerite |
| 65 | works: ROYALTY for copper, United States 1909 | 0.06 for every ore (unchecked) | 0.02 | taken: 0.02 for the two copper ores |
| 66 | works: ROYALTY for limestone, United States 1909 | 0.06 for every ore (unchecked) | 0.02 | taken: 0.02 |
| 67 | works: ROYALTY for clay, United States 1909 | 0.06 for every ore (unchecked) | 0.03 | taken: 0.03 for clay and fireclay |
| 68 | knowing: HAND_BORER_M | 70.0 (unchecked) | 183 | not taken: the deepest of 1765, and the number is of a usual hole; said in the source line |
| 69 | ways: BEACH | 2.5 (chosen) | 1.05 | not taken: the beach stands here for all that a harbour saves, and the source says that most of that is larger ships and tides. With 1.05 nobody would ever build a quay. Whoever gives harbours their larger ships can put it in |
| 70 | ways.toml: motor_ship.load_hours_t | 4.5 (unchecked) | 2.3 | taken: 2.3; the docker's wage in it is from memory |
| 71 | cost: CARRY_HOURS | 1.0 (unchecked) | 2.3 by barrow; 0.43 by horse and wagon | taken: both: 2.2 by barrow for a stage of 33.5 m, 0.43 by cart beyond it, `land::carry_hours` |
| 72 | land: CARRY_HOURS | 1.0 (unchecked) | 2.3 by barrow; 0.43 by horse and wagon | taken: both: 2.2 by barrow for a stage of 33.5 m, 0.43 by cart beyond it, `land::carry_hours` |
| 73 | ways.toml: tunnel_metre, two tracks: everything in it | 844 hours and a brick ring … | 4600 | not taken: a whole bill in money. `iso-run matter --real` adds the tunnel up: 0.29 of the price turned into hours, which is where wheat stands too |
| 74 | ways.toml: lock: everything in it | 7,920 hours, 450 m3 of … | 127000 | not taken: the same: with walls that stand by their own weight the lock comes to 0.28 |
| 75 | health.toml: antiseptic_surgery.year | 1867 (chosen) | 1865 | taken: 1865 |
| 76 | metal.toml: cheap_steel.year | 1856 (unchecked) | 1858 | taken: 1858 |
| 77 | health.toml: deaths.grown: all ideas of 1932 to 1951 multiplied | 0.704 | 0.712 | taken: the product of the ideas of these years is this now; each idea has its part of it (head of facts/ideas/health.toml). The page reading/deaths.md, which came in the same evening, has a fit to the three dangers of the game itself and is the better ground for whoever works on dying next |
| 78 | health.toml: deaths.old: all ideas of 1932 to 1951 multiplied | 0.864 | 0.923 | taken: the product of the ideas of these years is this now; each idea has its part of it (head of facts/ideas/health.toml). The page reading/deaths.md, which came in the same evening, has a fit to the three dangers of the game itself and is the better ground for whoever works on dying next |
| 79 | fields: FIRST_WAGE | 0.0055 (unchecked) | 0.0054 | had been taken before: one number for everybody |
| 80 | people: WEAKER | 0.55 (unchecked) | 0.60 of a man's pay (here 1 - 0.55 x … | taken: 0.5: (1 - 0.60) over the labourer's strength of 0.8 |
| 81 | towns: HAND_HOURS | 2500.0 (unchecked) | 2576 | had been taken before: gone: it asks for the one working year |
| 82 | trades.toml: weaver.work_years | 1.5 (unchecked) | 1 to 2 | agrees: source and mark |
| 83 | trades.toml: miner.work_years | 2.0 (unchecked) | 1 to 2 | agrees: source and mark |
| 84 | trades.toml: machine_hand.work_years | 0.3 (unchecked) | 0.25 to 0.5 | agrees: source and mark |
| 85 | trades.toml: clerk.work_years | 1.0 (unchecked) | 0.3 to 2 | agrees: source and mark |
| 86 | trades.toml: doctor.work_years | 4.0 (unchecked) | 4 to 10 | agrees: source and mark |
| 87 | trades.toml: engineer.work_years | 5.0 (unchecked) | 4 to 10 | agrees: source and mark |
| 88 | trades.toml: manager.work_years | 7.0 (unchecked) | 2 to 10 | agrees: source and mark |
| 89 | trades.toml: tailor.work_years | 3.0 (unchecked) | 2 to 4 | agrees: source and mark |
| 90 | trades.toml: printer.work_years | 4.0 (unchecked) | 4 to 10 | agrees: source and mark |
| 91 | wants.toml: warmth, 1750 | 7 | 5.8 and 1.8 | not taken: as rows 32 to 36: at the head of facts/people/wants.toml |
| 92 | wants.toml: clothes, 1750 | 8 | 6.9 and 5.1 | not taken: as rows 32 to 36: at the head of facts/people/wants.toml |
| 93 | wants.toml: food, 2050 (aimed at) | 9 | 10.5 (and drink 2.9) in 2001-02 | not taken: as rows 32 to 36: at the head of facts/people/wants.toml |
| 94 | wants.toml: warmth, 2050 (aimed at) | 2 | 3 in 2001-02 | not taken: as rows 32 to 36: at the head of facts/people/wants.toml |
| 95 | wants.toml: things, 2050 (aimed at) | 7 | 7.7 in 2001-02 | not taken: as rows 32 to 36: at the head of facts/people/wants.toml |
| 96 | wants.toml: food.least | 0.75 (chosen) | 0.708 | taken: 0.71 |
| 97 | crops.toml: wheat.yields_t_ha | 1.4 (unchecked) | 1.28 in 1700; 1.40 in 1768-71 | agrees: source and mark |
| 98 | crops.toml: barley.yields_t_ha | 1.6 (unchecked) | 1.56 | agrees: source and mark |
| 99 | crops.toml: clover.yields_t_ha | 4.0 (unchecked) | 4.5 | taken: 4.5; the weight of a load of hay in it is from memory |
| 100 | fields: SOURS_YEARS | 20.0 (read) | 14, 14 to 20, about 20, 25 | agrees: source and mark: the mark said "read" of a design page |
| 101 | fields: MARL_HOURS | 400.0 (unchecked) | 340 to 560 | agrees: source and mark |
| 102 | herds.toml: horses.hours_a_year | 140 (unchecked) | 127 | taken: 127 |
| 103 | fields: BARN_HA | 40.0 (read) | 44.7 | agrees: source and mark: the number is what the farmyard of food.toml is written for, so it is marked as worked out |
| 104 | crops.toml: cotton.limits.rain_mm | 450 to 1600 (unchecked) | 450 to 1500, best 750 to 1200 | taken: 450 to 1,500 |
| 105 | ways.toml: on or off at a wharf, 1830 | 13.2 | 13.9 | agrees: source and mark: at the head of facts/ways.toml, where they are held against what the hours come to |
| 106 | ways.toml: on or off in a harbour, 1830 | 22 | 22.9 | agrees: source and mark: at the head of facts/ways.toml, where they are held against what the hours come to |
| 107 | ways.toml: on_foot.km_an_hour on a made road | 4.8 (unchecked) | 4.94 | agrees: source and mark: on made roads |
| 108 | ways.toml: railway.steepest | 0.025 (unchecked) | 0.0265; main lines 0.010 | agrees: source and mark |
| 109 | ways.toml: railway.tightest_m | 250 (unchecked) | 264 | agrees: source and mark |
| 110 | ways.toml: lock: rise of one | 2.5 (unchecked) | 2.49 | agrees: source and mark |
| 111 | cost: PIERS_GROW | 1.9 (workedout) | 1.9 | agrees: source and mark |
| 112 | ways: DIG_HOURS | 4.0 (read) | 3.85 | agrees: source and mark: the mark said "read" of a design page |
| 113 | works: SEEN_FROM | 20.0 (chosen) | 16 | agrees: source and mark: 20 is Stella's; the 16 stand in its source line |
| 114 | knowing: COMES | 0.2 (chosen) | 0.18 | taken: 0.18 |
| 115 | reckoning.toml: ai_models.year | 2022 (chosen) | 2022 | agrees: source and mark |
| 116 | ways.toml: air_tyres.year | 1917 (unchecked) | 1917 | agrees: source and mark |
| 117 | chemistry.toml: alkali_works.year | 1791 (unchecked) | 1791 | agrees: source and mark |
| 118 | chemistry.toml: ammonia_soda.year | 1865 (unchecked) | 1865 | agrees: source and mark |
| 119 | fields.toml: bred_seed.year | 1925 (chosen) | 1925 | agrees: source and mark |
| 120 | glass_stone.toml: cement.year | 1825 (unchecked) | 1825 | agrees: source and mark |
| 121 | fields.toml: clover_turnips.year | 1645 (chosen) | 1645 | agrees: source and mark |
| 122 | mines.toml: coal_cutter.year | 1887 (unchecked) | 1887 | agrees: source and mark |
| 123 | metal.toml: coke_iron.year | 1709 (unchecked) | 1709 | agrees: source and mark |
| 124 | making.toml: computer_works.year | 1979 (unchecked) | 1979 | agrees: source and mark |
| 125 | ways.toml: container.year | 1956 (unchecked) | 1956 | agrees: source and mark |
| 126 | metal.toml: crucible_steel.year | 1740 (unchecked) | 1740 | agrees: source and mark |
| 127 | mines.toml: deep_boring.year | 1841 (chosen) | 1841 | agrees: source and mark |
| 128 | organising.toml: department_store.year | 1846 (unchecked) | 1846 | agrees: source and mark |
| 129 | ways.toml: diesel_lorry.year | 1924 (unchecked) | 1924 | agrees: source and mark |
| 130 | mines.toml: face_conveyor.year | 1905 (unchecked) | 1905 | agrees: source and mark |
| 131 | organising.toml: forklift_pallet.year | 1920 (chosen) | 1920 | agrees: source and mark |
| 132 | chemistry.toml: gasworks.year | 1813 (unchecked) | 1813 | agrees: source and mark |
| 133 | health.toml: germ_theory.year | 1865 (chosen) | 1865 | agrees: source and mark |
| 134 | metal.toml: hot_blast.year | 1829 (unchecked) | 1829 | agrees: source and mark |
| 135 | making.toml: industrial_robot.year | 1961 (unchecked) | 1961 | agrees: source and mark |
| 136 | organising.toml: just_in_time.year | 1962 (chosen) | 1962 | agrees: source and mark |
| 137 | making.toml: machine_shop.year | 1798 (unchecked) | 1798 | agrees: source and mark |
| 138 | ways.toml: motor_vehicle.year | 1886 (unchecked) | 1886 | agrees: source and mark |
| 139 | making.toml: moving_line.year | 1913 (unchecked) | 1913 | agrees: source and mark |
| 140 | chemistry.toml: oil_from_coal.year | 1927 (unchecked) | 1927 | agrees: source and mark |
| 141 | glass_stone.toml: paper_machine.year | 1803 (unchecked) | 1803 | agrees: source and mark |
| 142 | mines.toml: powered_supports.year | 1958 (unchecked) | 1958 | agrees: source and mark |
| 143 | power.toml: pumping_engine.year | 1712 (unchecked) | 1712 | agrees: source and mark |
| 144 | reckoning.toml: rented_computing.year | 2006 (unchecked) | 2006 | agrees: source and mark |
| 145 | glass_stone.toml: ring_kiln.year | 1858 (unchecked) | 1859 | taken: 1859: first use, which is what a year means here |
| 146 | metal.toml: rolling_mill.year | 1820 (unchecked) | 1820 | agrees: source and mark |
| 147 | organising.toml: routed_lorries.year | 1983 (unchecked) | 1983 | agrees: source and mark |
| 148 | fields.toml: satellite_steering.year | 1999 (unchecked) | 1999 | agrees: source and mark |
| 149 | glass_stone.toml: sheet_glass.year | 1832 (unchecked) | 1832 | agrees: source and mark |
| 150 | cloth.toml: spinning_mill.year | 1771 (unchecked) | 1771 | agrees: source and mark |
| 151 | ways.toml: steam_railway.year | 1812 (unchecked) | 1812 | agrees: source and mark |
| 152 | mines.toml: steam_winder.year | 1763 (unchecked) | 1763 | agrees: source and mark |
| 153 | building.toml: steel_frame.year | 1890 (unchecked) | 1890 | agrees: source and mark |
| 154 | health.toml: sulfa_drugs.year | 1935 (chosen) | 1935 | agrees: source and mark |
| 155 | fields.toml: tractor.year | 1889 (unchecked) | 1889 | agrees: source and mark |
| 156 | messages.toml: web.year | 1995 (chosen) | 1995 | agrees: source and mark |
| 157 | power.toml: high_pressure_engine.year | 1800 (unchecked) | 1800 | agrees: source and mark |
| 158 | ways.toml: electric_tram.year | 1881 (unchecked) | 1881 | agrees: source and mark |
| 159 | messages.toml: sea_cable.year | 1851 (unchecked) | 1851 | agrees: source and mark |
| 160 | messages.toml: telephone.year | 1876 (unchecked) | 1877 | taken: 1877, the first line in use |
| 161 | messages.toml: broadcasting.year | 1920 (chosen) | 1920 | agrees: source and mark |
| 162 | reckoning.toml: ai_accelerator.year | 2011 (unchecked) | 2011 | agrees: source and mark |
| 163 | reckoning.toml: valve_computer.year | 1945 (unchecked) | 1945 | agrees: source and mark |
| 164 | house.toml: air_conditioner.year | 1932 (unchecked) | 1932 | agrees: source and mark |
| 165 | fields.toml: reaper.year | 1828 (unchecked) | 1828 | agrees: source and mark |
| 166 | health.toml: xrays.year | 1896 (chosen) | 1896 | agrees: source and mark |
| 167 | health.toml: antibiotics.year | 1942 (chosen) | 1941 | taken: 1941 |
| 168 | power.toml: nuclear_power.year | 1956 (unchecked) | 1956 | agrees: source and mark |
| 169 | laws.toml: voice.ratepayers.year | 1832 (unchecked) | 1832 | agrees: source and mark |
| 170 | laws.toml: voice.householders.year | 1884 (unchecked) | 1884 | agrees: source and mark |
| 171 | laws.toml: working_day.ten_hours.year | 1847 (unchecked) | 1847 | agrees: source and mark |
| 172 | laws.toml: old_age.pension_at_seventy.year | 1909 (unchecked) | act of 1908 | agrees: source and mark |

## numbers/world.csv, rulers

None of these is in the facts, because they are what a run is held against and never what steers it. Those
marked *shown* are printed by `iso-run matter --real`, those marked *named* stand in the source line of the
number they bear on.

| Row | What | The ruler | |
|---|---|---|---|
| 173 | life at birth, best fed, uncrowded, no medicine | 49.0 years |  |
| 174 | life at birth about 2000, best fed, uncrowded, all ideas to 1998 | 81.3 years |  |
| 175 | life at birth 1931 | 60.3 years |  |
| 176 | life at birth 1951 | 68.5 years |  |
| 177 | life at birth 1681 | 32 years |  |
| 178 | children a woman that hold a people still at life 32 | 4.15 children |  |
| 179 | rise of births 1681 to the 1810s | 1.4 times |  |
| 180 | building labourer's day 1800 | 19.98 pence a day |  |
| 181 | building labourer's day 1850 | 29.13 pence a day |  |
| 182 | building labourer's day 1900 | 57.18 pence a day |  |
| 183 | craftsman's pay over his labourer's, 1750s | 1.57 times | taken, in `facts::LEARNING` |
| 184 | craftsman's pay over his labourer's, 1790s | 1.5 times | taken, in `facts::LEARNING` |
| 185 | craftsman's pay over his labourer's, 1850s | 1.52 times |  |
| 186 | craftsman's pay over his labourer's, 1880 | 1.56 times |  |
| 187 | craftsman's pay over his labourer's, 1900 | 1.5 times |  |
| 188 | craftsman's pay over his labourer's, 1920 | 1.23 times |  |
| 189 | craftsman's pay over his labourer's, 1950 | 1.19 times | named, in `facts::LEARNING` |
| 190 | woman's day over a man's, unskilled, 1780s | 0.5 share |  |
| 191 | woman's day over a man's, unskilled, 1800s | 0.43 share |  |
| 192 | woman's day over a man's, unskilled, 1820s | 0.4 share |  |
| 193 | woman's day over a man's, unskilled, 1840s | 0.38 share |  |
| 194 | woman hired by the year over a man, unskilled, 1750s | 0.73 share |  |
| 195 | woman hired by the year over a man, unskilled, 1840s | 0.86 share |  |
| 196 | woman's full week over a man's, 1970 | 0.54 share |  |
| 197 | woman's full week over a man's, 2000 | 0.74 share |  |
| 198 | hours a full worker works in a year, 1800 | 3328 hours | named, in `facts::YEAR_HOURS` |
| 199 | hours a full worker works in a year, 1830 | 3356 hours | named, in `facts::YEAR_HOURS` |
| 200 | hours a full worker works in a year, 1870 | 2755 hours |  |
| 201 | hours a full worker works in a year, 1900 | 2656 hours |  |
| 202 | hours a full worker works in a year, 1950 | 2112 hours |  |
| 203 | hours a full worker works in a year, 2000 | 1653 hours |  |
| 204 | hours in a working day, 1870 | 9.483 hours |  |
| 205 | hours in a working day, 1900 | 9.333 hours |  |
| 206 | hours in a working day, 1950 | 8.309 hours |  |
| 207 | hours in a working day, 2000 | 8.4 hours |  |
| 208 | most hours a person could sell in a year | 5103 hours |  |
| 209 | boys 10 to 14 at work, 1851, outside London | 0.416 share |  |
| 210 | girls 10 to 14 at work, 1851, outside London | 0.242 share |  |
| 211 | boys 5 to 9 at work, 1851, outside London | 0.026 share |  |
| 212 | girls 5 to 9 at work, 1851, outside London | 0.019 share |  |
| 213 | age at starting work, boys born to 1790 | 11.5 years |  |
| 214 | age at starting work, boys born 1821 to 1850 | 10.0 years |  |
| 215 | age at starting work, boys born 1851 to 1874 | 11.4 years |  |
| 216 | age at starting work, girls born 1821 to 1850 | 9.6 years |  |
| 217 | mean age at leaving home, boys 1851 | 18.9 years |  |
| 218 | mean age at leaving home, girls 1851 | 17.7 years |  |
| 219 | mean age at leaving home, boys 1911 | 21.2 years |  |
| 220 | mean age at leaving home, girls 1911 | 19.7 years |  |
| 221 | people to a household 1911 | 4.3 people |  |
| 222 | people to a household 2011 | 2.4 people |  |
| 223 | people to a km2 in the old country, 1751 | 45.4 people a km2 |  |
| 224 | professional work, share of all, 1911 | 0.041 share |  |
| 225 | professional work, share of all, 1951 | 0.066 share |  |
| 226 | professional work, share of all, 1971 | 0.111 share |  |
| 227 | professional work, share of all, 2021 | 0.202 share |  |
| 228 | what the richest tenth own, 1750 | 0.86 share |  |
| 229 | what the richest tenth own, 1905 | 0.93 share |  |
| 230 | what the richest tenth own, 1960 | 0.72 share |  |
| 231 | what the richest tenth own, 1980 | 0.53 share |  |
| 232 | share of a year's children who enter a university, 1900 | 0.012 share |  |
| 233 | share of a year's children who enter a university, 1938 | 0.027 share |  |
| 234 | share of a year's children who enter a university, 1954 | 0.058 share |  |
| 235 | share of a year's children who enter a university, 1962 | 0.085 share |  |
| 236 | share of a year's children who enter a university, 1970 | 0.14 share |  |
| 237 | share of a year's children who enter a university, 1980 | 0.13 share |  |
| 238 | share of a year's children who enter a university, 1990 | 0.19 share |  |
| 239 | share of a year's children who enter a university, 2000 | 0.33 share |  |
| 240 | share of a year's children who enter a university, 2010 | 0.45 share |  |
| 241 | years of school, United Kingdom, 1900 | 2.55 years |  |
| 242 | years of school, United Kingdom, 1950 | 6.5 years |  |
| 243 | years of school, United Kingdom, 2010 | 12.5 years |  |
| 244 | pay lost for a year away from routine work | 0 to 0.01 share |  |
| 245 | pay lost for a year away from work of some depth | 0.02 to 0.07 share |  |
| 246 | food and drink, 1957, every household | 33.4 and about 3 in 100 | named, at the head of wants.toml |
| 247 | rent, 1957, every household | 8.7 in 100 | named, at the head of wants.toml |
| 248 | fuel, 1957, every household | 6.1 in 100 | named, at the head of wants.toml |
| 249 | clothes, 1957, every household | 10.2 in 100 | named, at the head of wants.toml |
| 250 | linen in the bare-bones basket | 3 metres a year |  |
| 251 | candles and lamp oil in the bare-bones basket | 2.5 kg a year |  |
| 252 | rent in the bare-bones basket | 0.05 share of the other costs |  |
| 253 | food available a head a day, 1750 | 2327 kcal |  |
| 254 | food available a head a day, 1800 | 2472 kcal |  |
| 255 | food available a head a day, 1850 | 2504 kcal |  |
| 256 | food available a head a day, 1911 | 2977 kcal |  |
| 257 | WELL_FED | 1.45 ratio |  |
| 258 | Rumford's fireplace, heat to the room | 0.225 share | named, at coal |
| 259 | air changes an hour, open coal fire alight | 4.5 an hour |  |
| 260 | air changes an hour, electric fire, flue closed | 0.72 an hour |  |
| 261 | mean warmth inside in winter, 1970, centrally heated | 13.7 degrees C |  |
| 262 | mean warmth inside in winter, 2011, centrally heated | 17.7 degrees C |  |
| 263 | heating degree days, Britain 1991-2020 | 2061 degree days below 15.5 |  |
| 264 | clover_turnips: what the rotation adds to the wheat and barley after … | 0.34 wheat, 0.27 barley t a ha |  |
| 265 | field_drains: what drains add on heavy clay | 1.25 times |  |
| 266 | all farm work to a ha of arable, 1750 | 331 hours a ha | shown |
| 267 | days worked an arable acre, 1700 | 11.1 days |  |
| 268 | days worked an arable acre, 1800 | 15.1 days |  |
| 269 | days worked an arable acre, 1850 | 16.0 days |  |
| 270 | all farm work to a tonne of wheat or its worth, 1750 | 535 hours | shown |
| 271 | one ploughing with a steel plough and two horses, 1913 | 13.2 hours a ha |  |
| 272 | one harrowing with two horses, 1913 | 2.5 hours a ha |  |
| 273 | the standing tree's part of the price of a log | 0.24 share |  |
| 274 | wheat, England 1750-69 | 8.2 pounds a t | shown |
| 275 | barley, England 1750-69 | 5.4 pounds a t | shown |
| 276 | oats, England 1750-69 | 4.9 pounds a t | shown |
| 277 | rye, England 1750-69 | 6.0 pounds a t | shown |
| 278 | coal at the pit, 1750s | 2.6 shillings a ton | shown |
| 279 | coal at the pit, 1800s | 4.87 shillings a ton |  |
| 280 | coal at the pit, 1850s | 5.29 shillings a ton |  |
| 281 | coal at the pit, 1900 | 10.8 shillings a ton |  |
| 282 | all work to a tonne of coal at the pit, north-east England 1745 to … | 5 to 6 hours | shown |
| 283 | all work to a tonne of coal, Britain about 1900 | 8.9 at most hours |  |
| 284 | deep_boring: find.depth_m | 548 m |  |
| 285 | rotary_drilling: find.depth_m | 347 in 1901; 6,657 in 1953 m |  |
| 286 | deepest shaft, 1746 | 91 m |  |
| 287 | deepest shaft, 1778 | 180 m |  |
| 288 | deepest shaft, 1800 | 283.6 m |  |
| 289 | deepest shaft, 1840 | 478.4 m |  |
| 290 | deepest shaft, 1875 | 1000.9 m |  |
| 291 | deepest shaft, 1920 | 1206.3 m |  |
| 292 | deepest shaft, 1961 | 2000 m |  |
| 293 | deepest shaft, 2008 | 3900 m |  |
| 294 | wagon on a turnpike, 1830 | 7.5 pence a ton-mile |  |
| 295 | river or canal, tolls paid, 1830 | 2.0 pence a ton-mile |  |
| 296 | coasting ship, 1830 | 0.168 pence a ton-mile |  |
| 297 | wagon on a poor road, 1680 | 11.2 pence a ton-mile |  |
| 298 | a turnpike's cost beside a poor road's | 0.35 ratio |  |
| 299 | feed's part of what road carriage cost | 0.75 share |  |
| 300 | railway goods rate beside the wagon's of 1830, about 1845 | 0.24 ratio |  |
| 301 | railway goods rate beside the wagon's of 1830, about 1865 | 0.16 ratio |  |
| 302 | hay about 1830 | 4.2 pounds a t |  |
| 303 | oats about 1830 | 8.1 pounds a t |  |
| 304 | modern_car.km_an_hour on a paved road | 38.8 km an hour |  |
| 305 | part of the way run empty, lorries, Britain 2025 | 0.31 share |  |
| 306 | part of the way run empty, goods wagons, United States 1929 | 0.37 share |  |
| 307 | part of the way run empty, coal, by wagonway or collier | 0.5 share |  |
| 308 | BEND_M | 127 m of level line a … m |  |
| 309 | masonry in a metre of viaduct 29.3 m high (Ouse Valley) | 47 m3 a metre | shown |
| 310 | masonry in a metre of viaduct 30 m high (Digswell) | 53 m3 a metre |  |
| 311 | masonry in a metre of viaduct 33.9 m high (Stockport) | 39 m3 a metre |  |
| 312 | masonry in a metre of viaduct 52 m high (Chaumont) | 100 m3 a metre | shown |
| 313 | masonry in a metre of viaduct 62 m high (Morlaix) | 225 m3 a metre |  |
| 314 | masonry in a metre of viaduct 68 m high (Elster) | 189 m3 a metre |  |
| 315 | masonry in a metre of viaduct 78 m high (Goltzsch) | 236 m3 a metre | shown |
| 316 | filling a tonne by shovel | 0.43 hours a t | taken: the laying of road stone in `gravel_metre` |
| 317 | Blechingley tunnel, 1840 | 4488 hours of common work a … |  |
| 318 | Saltwood tunnel, 1842 | 7942 hours of common work a … |  |
| 319 | Kilsby tunnel, 1835 | 8250 hours of common work a … |  |
| 320 | Woodhead 1, twice, 1838 | 4730 hours of common work a … |  |
| 321 | Standedge 1848, twice, 1846 | 3300 hours of common work a … |  |
| 322 | Blea Moor tunnel, 1872 | 1738 hours of common work a … |  |
| 323 | viaduct_metre at 20, 40 and 80 m, everything in it | 3,300; 9,200; 33,000 hours of common work a … | shown, at 40 m |
| 324 | canal without its locks | 174 hours of common work a … |  |
| 325 | earth cut for canals in the 1790s | 2.5 hours a m3 |  |
| 326 | locks to a kilometre of England's canals and rivers | 0.48 a km |  |
| 327 | dock of four hectares: everything in it | 8600000 hours of common work |  |
| 328 | keeping a kilometre of railway for a year: everything in it | 11700 hours of common work |  |
| 329 | the bridge at Pontypridd 1756, whole | 154000 hours of common work |  |
| 330 | the bridge at Coldstream 1766, whole | 800800 hours of common work |  |
| 331 | the bridge at Perth 1771, whole | 3542000 hours of common work |  |
| 332 | the bridge at Dolauhirion 1773, whole | 106700 hours of common work |  |
| 333 | the bridge at Montford 1792, whole | 774400 hours of common work |  |
| 334 | the bridge at Bewdley 1798, whole | 1199000 hours of common work |  |
| 335 | the bridge at Kelso 1803, whole | 2039400 hours of common work |  |
| 336 | the bridge at Dunkeld 1809, whole | 4532000 hours of common work |  |
| 337 | the bridge at Craigellachie 1814, whole | 1093400 hours of common work |  |
| 338 | what British industry earned on its capital, late 1700s | 0.1 a year |  |
| 339 | what British industry earned on its capital, early 1800s | 0.15 a year |  |
| 340 | what British industry earned on its capital, about 1850 | 0.2 a year |  |
| 341 | capital beside a year's income, Britain 1760 to 1860 | 2.0 to 2.3 years |  |
| 342 | what railways earned on what was paid in, 1878 and 1900 | 0.0425 and 0.0341 a year |  |
| 343 | a labourer's year over his family's bare baskets, 1750 | 1.9 to 4.0 times |  |
| 344 | energy a head, England and Wales 1750 | 35.3 GJ a year |  |
| 345 | energy a head, England and Wales 1800 | 50.8 GJ a year |  |
| 346 | energy a head, England and Wales 1850 | 91.3 GJ a year |  |
| 347 | energy a head, England and Wales 1900 | 151.7 GJ a year |  |
| 348 | energy a head, England and Wales 1950 | 140.4 GJ a year |  |
| 349 | energy a head, England and Wales 2000 | 208.0 GJ a year |  |
| 350 | coal's share of it, 1750 | 0.588 share |  |
| 351 | coal's share of it, 1800 | 0.77 share |  |
| 352 | coal's share of it, 1850 | 0.914 share |  |
| 353 | coal's share of it, 1900 | 0.952 share |  |
| 354 | coal's share of it, 1970 | 0.47 share |  |
| 355 | coal's share of it, 2000 | 0.104 share |  |
| 356 | desk_computer.year | 1979 year |  |
| 357 | modern_medicine.year | 1962 year |  |
| 358 | office_machines.year | 1870 year |  |
| 359 | power_station.year | 1879 year |  |
| 360 | punched_cards.year | 1890 year |  |
| 361 | trained_nursing.year | 1836 year |  |
| 362 | grown men with a vote after the act: ratepayers, 1832 | 1 in 7 share |  |
| 363 | grown men with a vote after the act: town householders, 1867 | 2 in 7 share |  |
| 364 | grown men with a vote after the act: householders, 1884 | 2 in 3 share |  |
| 365 | years from the first bill to the act | 1, 3 and 8 years |  |

## numbers/world.csv, what was fitted by hand

Rows 366 to 400 stay behind, all 35: none was read, and each was picked so that the earlier version came out
well. One line each, so that nobody has to look whether it was forgotten.

- 366: money.growth (new money a year)
- 367: carriage.hands
- 368: carriage.hay, carriage.grain (branch carriage-sourced)
- 369: opening.toml, all of it
- 370: abroad.toml, all years
- 371: the finding thresholds of data/content.toml
- 372: trade_k, trade_cap, merchant_spread
- 373: price_speed, price_flow, MAX_STEP
- 374: price ceiling and floor
- 375: expect_rate, labor_adjust_ex, labor_adjust_firm
- 376: cons_income, cons_wealth, lord_share
- 377: forest_capacity, forest_regrow, clearing_timber
- 378: mines: sink, open_at, reserve, CELL_LIMIT and the rest
- 379: rail_hurdle, rail_induced
- 380: found_saving, found_cells, found_people, T_max
- 381: road_thresholds
- 382: migration_rate, arrivals_max
- 383: town_deaths, clean_from, clean_span, dearth
- 384: island_sd, district_sd, foreseen
- 385: discovery spread: diffusion_rate, diffusion_dist
- 386: d_new, d_old, tau, beta, dens_rate
- 387: found, grow, shrink and close of a works
- 388: invest_frac_lord, firm_div_rate, buffers
- 389: PROFILE, 17 steps of danger by age
- 390: y_still, food_full
- 391: TFR_LOW, RAMP, LINE, frontier.births
- 392: ends of warmth, shelter, clothing, wares
- 393: hours.rest
- 394: pay.bend, follow_years
- 395: the spread of tasks from easy to hard
- 396: care.per_old, over80, cap
- 397: fish: RIVER_T_KM2, BOAT_REACH, LEAST_STOCK
- 398: quarry, pump and wagonway boosts
- 399: history_ranges.toml: eight of its eleven ranges
- 400: Wharf, quay and dock charges after 1850
