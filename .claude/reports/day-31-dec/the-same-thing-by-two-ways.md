# The same thing by two ways, and work with bare hands: three readers, 31 December 2026

Stella saw in her game of 1883 that 81 in 100 of all tools were of stone and wood. Three readers then went through every good and every kind of work. What they say they looked up is marked; nearly all history figures are from memory. The briefs that came of it: `.claude/briefs/what_a_thing_is_worth.md` and `.claude/briefs/the_kit_of_hands_and_beasts.md`.

---

# Hard goods: machines, metals, stone, wood, vehicles, builds, helpers

READ ONLY: nothing changed, compiled or run long. I made about 450 one-second `tl.exe matter --facts facts` calls.
Costs are hours of common work in one measure at 1750/1800/1850/1880/1900/1950; "-" means not known yet. All "should count as" values are from memory unless a facts note is quoted. Every way below stands at `makes = 1`.

## A. Worst: the lesser way is cheapest (or tied) long after history left it

**1. rails.cast and rails.iron** (metal.toml:3308, 3325; steel 3344)
- Their own notes: cast rails "break under an engine"; steel rails "lie five to ten times as long as iron ones".
- The only users are `track_metre` (ways.toml:130, knows steam_railway, `years = 28` whatever the rail) and `tram_metre` (ways.toml:152, electric trams). Both carry engines or motors, so cast rails do for neither.
- Cost:
  - cast 125/123/84/85/51/46
  - iron -/-/146/104/51/45
  - steel -/-/-/78/32/28
  - 1840: cast 94, iron 155. 1860: cast 79, steel 91, iron 118. 1870 and 1875: cast 79, steel 83.
- By the sum, every railway is laid in cast iron from the first one until some time between 1875 and 1880.
- Should count, steel = 1: iron 0.3 (0.15-0.4), fairly sure. Cast 0.05-0.1, or better barred from track; sure.
- Missing: puddled iron and rolling mills 1820-58 (rails took very roughly a fifth to a third of British iron in the 1840s, from memory) and Bessemer steel 1858-80. I would expect this to starve steel at least as much as tools does; not measured in a game.
- Caution: `makes = 0.3` would triple the iron in the first laying and make early railways far too dear. What differs is life, not work done (see E).

**2. tools**: see C.

**3. pottery.home beside pottery.bottle_oven** (stone.toml:1434, 1449)
- Home 511/511/497/495/496/495; bottle oven 984/980/943/936/919/906. The oven never wins before the tunnel kiln (36 in 1900).
- The hours of both are sourced, so the hours are not the fault. The ware differs: the home hours come from an American redware kiln (thick, porous, soft), the oven's from glazed ware fired twice.
- `serves` counts pieces per tonne (2,500); thin glazed ware gives about twice as many and chips less.
- Home should count 0.4-0.5; fairly sure of the direction, middling on the number. At 0.45 home costs 1,100 and the oven wins narrowly.
- Missing: the whole pottery trade 1750-1890, with about 2 t of coal a tonne, lead glaze, flint and fireclay.

**4. steamship.paddles beside steamship.iron** (vehicle.toml:462, 478)
- Paddles 837k in 1845 and 1850; iron 1,198k in 1850 (1.43 times as dear). Steel is 652k in 1860 and 639k in 1880.
- The carriers in ways.toml credit the gain to the idea, not the ship: `paddle_steamer` carries 420 t, `steamship` 1,250 t and `tramp_steamer` 4,200 t, all on the good `steamship`. Once iron_screw_steamer is known, whoever buys the wooden paddler gets the screw steamer's cargo.
- Should count: 0.35-0.5 (420 against 1,250 t is the facts' own figure; a wooden hull under engines also lives 10-15 years, not 25). Fairly sure.
- Missing: 1,040 t of wrought iron a ship against 160, and 1,450 t of timber asked for wrongly. Lasts 1843-58, longer where cheap steel comes late.

**5. sailing_ship.oak beside sailing_ship.iron** (vehicle.toml:208, 223)
- Oak 243k/120k/102k/100k/95k/84k; iron -/-/135k/127k/114k/106k. Iron is 1.2-1.35 times as dear, so it is never built.
- Iron hulls lived 30-40 years or more against the good's 22, and stowed 15-20% more.
- Should count: iron 1.6-1.8, or oak 0.6. Fairly sure.
- Missing: 185 t of wrought iron a ship against 13, from 1843 on.

**6. pipes.wood** (metal.toml:3605)
- Its own note: "they rot in some twenty years". But `water_main_metre` gives any pipe 80 years (ways.toml:733), the gas main 70, the heat main 45.
- Wood 127/127/127/127/127/123, by hired hands 128/112/109/109/107/102; cast 154/151/110/111/78/72. 1820: wood 112, cast 151. 1870: cast 105, wood 109. A tie to about 1880, and home hours tip it to wood.
- A metre weighs about the same in elm as in iron, so only life, pressure and leaking differ.
- Should count 0.25 (0.2-0.35), fairly sure.
- It also does for steam, oil, gas, boreholes, refineries and cold stores (`pipes` is one good), where elm cannot serve at all.
- Missing: foundry iron for water and gas mains 1810-80.

**7. plough.wood beside iron and steel** (machine.toml:868, 882, 897)
- Wood 104/61/60/59/40/40; iron 104/65/54/53/40/39; steel -/-/-/29/18/17.
- Wood and iron tie from 1750 on, and wood is `at_home`, so it wins in practice until steel.
- All three do the same hours in `horse_team` and `ox_team` (herds.toml:282, 237).
- Should count: wood 0.5-0.6 (mouldboard gone in a few years, heavier draught); steel 1.2-1.3. Middling sure.
- `makes` catches only wear. The larger gain, fewer beasts and hours for a hectare, needs the helper.
- Missing: about 85 kg of iron a plough against 30, and foundry work in every district.

**8. furniture.home beside joiner** (wood.toml:372, 384)
- Home 1,202 throughout, by hired hands 886 in 1800 and 869 in 1850; joiner 1,634/1,202/1,201/1,184/1,152/1,150; factory -/805/563/522/433/383.
- Stools made with axe and knife serve as much as a chest of drawers, so the joiner never beats home furniture made by hired hands.
- Home should count 0.6 (0.5-0.7), middling.
- Missing: the joiner's trade 1750-1800 (sawn boards, nails, glue); less factory furniture after that.

**9. printing_press.wooden beside iron** (machine.toml:1872, 1886)
- Wooden 4,250/2,853/2,790/2,770/1,928/1,836; iron -/3,688/3,586/3,520/2,458/2,350. Iron never wins.
- One pull for the whole forme instead of two: iron should count about 1.4. Middling. Small tonnage.

**10. water_wheel.oak** (machine.toml:45, 58, 73)
- Oak 2,715/1,791/1,780/1,761/1,270/1,259; iron 2,848/1,735/1,605/1,549/1,039/1,021; turbine -/-/1,690/1,528/1,046/952.
- Within 1-20%, and oak is `at_home`. All give 8 kW for 30 years.
- Should count: oak 0.6-0.7 (life 15-20 years, less of the fall used), turbine 1.2-1.3. Middling.
- Missing: cast wheels and shafts, turbine works.
- Windmill has the same shape but weaker: `millwright` against `iron_gears` costs 1.17 times as much; it should count about 0.75.

**11. machinery.shop beside machinery.millwright** (machine.toml:1610, 1597)
- Shop -/1,502/1,446/1,400; millwright 2,026/1,287/1,247/1,220. Shop-made machinery is never bought until steel (787 in 1880).
- Turned and cut parts run faster and last longer: shop about 1.3. Unsure.
- Missing: lathe edges, 0.72 t of cast iron against 0.5, engine works before 1858.

## B. The better way gets no credit

| Good, way | Cost beside its rival | Should count | Sure | Effect |
|---|---|---|---|---|
| roof_tiles.split_slate (stone.toml:752) | 57/53/44/40/31/27; hand tile 31/31/26/25/23/22 | 1.9 by the good's own note (30 m2 a tonne against 16) | sure | slate quarries dead until machine tiles (5 h from 1859); half the weight to carry also lost |
| steam_engine.high_pressure (machine.toml:237) | cheapest from 1858 | choice is right; `uses = 0.05` for every engine 1784-1950, though the good's note says later ones "did three times as well" | sure | factory coal 2-3 times too high after about 1870; `makes` cannot say it, needs own good or `uses` by recipe |
| pumping_engine.high_pressure (machine.toml:175) | cheapest from 1812 | same: 1 in 100 for all, note says Cornish engines did ten times better | sure | softened, since a 5% steam engine can pump |
| pipes.plastic (metal.toml:3740) | 1950: 56, spun 21, seam-welded 27. 1980: 29 against 8-10 | 4-5, its own note | sure | plastic pipe never laid |
| drainpipes.plastic (stone.toml:836) | 1950: 55, pressed clay 5, concrete 3. 1980: 33 against 2 | 10, its own note | sure | never laid; even at 10 only a near tie |
| pipes.copper (metal.toml:3722) | 1950: 210. 1980: 44 against 8-12 | 3-4 (thin wall) | fair | no copper plumbing |
| magnet_steel.alnico (metal.toml:1853) | 1950: 621, chromium steel 69 | about 10, its own note | sure | no alnico, no cobalt for it |
| magnet_steel.carbon (metal.toml:1818) | 395 in 1880, tungsten 727 | 0.5 ("weak, and it fades") | fair | tungsten steel late; tiny tonnage |
| baths_basins.pressed (stone.toml:1566) | 58, cast 57 | 2.5-3, its own note | sure | baths about 3 times too dear after 1930 |
| pipes.spun (metal.toml:3647) | already cheapest | 1.5-2 ("half the wall") | fair | too much iron in mains |
| tools.powered | see C | | | |

Reverse case, small: furniture.board (wood.toml:415) lives 8-12 years, so it should count about 0.4, not 1. Barely matters, since steel tube is cheaper by 1980 anyway.
Weak, I would leave them: cart.tyred (about 1.5), plywood.chipboard (weaker), barrels_boxes.crates beside casks (a crate holds no liquid, but the note covers machine-made casks too), fishing_boat.motor (its note says it catches several times as much; trawlers are own recipes).

## C. Hand tools, smith's tool with laid steel edge = 1 (life 12 years, machine.toml:1478)

Cost:
- stone_and_wood 3,636/2,379/2,377/2,376/1,621/1,617
- hearth 3,063/1,783/1,749/1,717/1,155/1,148
- smith 3,183/1,868/1,600/1,547/1,194/1,186
- forged 283 in 1870, 279 in 1880, 177 in 1900
- powered 455 in 1950

| Way | Lasts | An hour does | Counts as | Sure |
|---|---|---|---|---|
| stone_and_wood | 1/4-1/3 | 0.3-0.5 (stone axe 1/5 or less on hard wood; mallet nearly equal; no saw or file at all) | 0.2 (0.1-0.33); its own note gives 0.33 | sure it is 0.33 or less |
| hearth, no steel | 0.5-0.7 | 0.8-0.9 (edge soon dull; hammers and forks equal) | 0.6 (0.5-0.7) | middling |
| smith | 1 | 1 | 1 | base |
| forged | 1.2 | 1.0-1.1 | 1-1.2, leave at 1 | fair |
| powered | 0.5-0.7 | 3-10 for drilling and sawing, 1 for the rest | 2-3 | unsure; 1980 is 138 against forged 72, so it needs about 2 there and 2.7 in 1950 |

- At 0.6 the hearth costs about 2,600 in 1850 and the smithy with tool steel wins. Mending only stone_and_wood hands the trade to `hearth`, which asks for no steel (hearth by hired hands 1,570, smith 1,600 in 1850). **Mend both together.**
- **By the plain sum forged steel is already 8 times cheaper than stone in 1870.** So 81% stone in 1881 cannot come from `makes` alone: look also at whether that land knew cheap_steel and steam_hammer, could buy steel, and how shop and home hours are priced.
- `tools` is only worn (`wears`), so a bad tool never costs its user more hours. `makes` can carry wear only. Power tools belong as a helper to carpenter, mason and fitter.
- Edges: no good or build asks for farm, knife, axe, pick, shear, die or file (0 hits each); lathe is asked 32 times, saw 5, drill 3. Natural askers: tools.smith and tools.hearth (axe, pick), ploughs and reapers (farm), wire and tubes (die).

## D. Helpers and builds

- **Second form of the same fault: helpers and carriers of a later kind accept the good made in the old way.** They hang on an idea, not on the recipe. Cases: the steamship (A4); `numbered_tools` runs on automatic_tools.cams (1,970 against 2,263 numbered in 1980, so a cam lathe does the computer lathe's 26 hours and nobody asks for its chips); `tractor_diesel` runs on tractor.petrol (579 against 1,238 for diesel on natural rubber in 1950; 293 a tie with synthetic rubber in 1980).
- Harmless because the newer make is cheaper anyway: self_binder on reaper.iron, self_acting_loom on power_loom.iron, robot_run_by_computer on industrial_robot.first.
- Builds are sound: homes carry years, rooms and leaks_warmth; bridges carry years and span; field_ditch and field_drains are told apart in crates/fields/src/lay.rs (I did not check by how much). Their weak spot is that a part's `years` does not know which kind of good went in (rails, pipes).

## E. General pattern, in five lines

1. `makes` is one number for three things: work done, life, and stuff per use. It is right for work done (machinery.wooden 0.45, pumps.elm 0.3), but where only life differs (rails, pipes, ships) it overcharges the first purchase. I would add a life to the recipe (`lasts`, as a share of the good's) and let a part's `years` be scaled by it.
2. Goods counted by the tonne but used by the metre, square metre or piece lose every lighter way: slate, plastic, copper, pressed baths, glazed ware. The facts' own notes admit it at least five times ("which the tonne does not show").
3. What a thing does for its user's hours or fuel (plough, tools, engines) needs a helper, `turns` or an own good; no `makes` can hold it.
4. Scale the lesser way down, not the better one up: `rails` is fixed as pure iron in nature/stuffs.toml, so a `makes` above 1 there gives more iron than goes in. Check others with `--made-of`.
5. Order by effect on iron and steel: rails, tools (stone and hearth together), ships, pipes, ploughs. For trades and coal: pottery, engine efficiency.

**Fine, and why:** by property (boilers, shafts, ropes, springs, beams, walls, windows): `ask`. By own good: cast_iron_clean, tool_steel, high_speed_steel, sett, gravel and paved ways, cars, combines. By `makes`: machinery.wooden, pumps.elm. Same stuff whatever the way: smelted metals, lime, bricks, cement, glass. Better way already far cheaper: nails, wire, sheet, steel_beams, locomotives, wagons, barges, reapers, threshers, lathes, motors, bottles, paper.

**Not got through:** ore digging and minor metals in metal.toml (only skimmed; I took them as same stuff); batteries, solar, jet and wind only read, not costed; public and home builds read in part. No game was run, so what a country really buys (home hours, stocks, what it knows) is inferred from the sums. Saltpetre and explosives skipped.

---

# Soft goods: chemicals, cloth, food, fuel, house, messages, services

READ: every good and recipe in chemical, cloth, food, fuel, house, message, service, keeping. Not read: the `[[build]]` entries in those files. Costs come from `tl.exe matter --good`, about 63 goods at 1750, 1800, 1850, 1900 and 1950, some also at 2000, in hours of common work. "+hired" is the bench variant. No history was looked up: "own note" means the entry's own `source` says it, everything else is from memory. Nothing in the repository was changed, nothing compiled. I did not run the game, so "what goes wrong" is inferred from cost and from who takes the good.

## WORST FIRST

**1. paint: `paint.limewash`** (chemical.toml:990, makes 1.0; own note "washes off sooner")
- Good (:947): one tonne covers 6,000 m² once.
- Should be: about 0.1 on a wall (several coats, renewed yearly), and nothing at all on iron, ships or outdoor wood. Sure that it is far less; the 0.1 is a guess.
- Cost, limewash / next: 1750 25/561 (white lead), 1800 25/486, 1850 21/598, 1900 17/402 (zinc), 1950 15/17.5 (titanium), 2000 5.4 (+hired)/8.9.
- Goes wrong: ships, locomotives, cars and joinery all take `paint`, and it is whitewash. No lead, linseed oil, zinc or ilmenite is asked for as paint.
- A number does not mend it: at 0.1 it still costs 211 against 598 in 1850. It needs a good of its own that serves home_things only.

**2. fertiliser: one name for N, P and K** (good chemical.toml:756; read as 80 N / 40 P / 80 K a tonne whatever the way, crates/fields/src/given.rs:151-155)
- `superphosphate` (:800) is rock and acid, `potash` (:855) is only sylvite, `oven_ammonia` (:839) is only nitrogen. Each feeds all three, so 80 kg of nitrogen comes out of rock.
- Cost: 1850 superphosphate 20.8, ammonia 21.9, potash 27.5; 1900 8.2 ammonia, 11.9 super; 1950 mixed 5.5, potash 6.8; 2000 mixed 3.4, ammonia 4.0, super 4.5, potash 4.8.
- Goes wrong: nitrogen is never what a field lacks, so little pull towards ammonia. Whichever nutrient lies nearest does for all.
- Very sure. Mend: a recipe says what it holds of each, or three goods.

**3. fertiliser: `ground_rock`** (chemical.toml:789, makes 1.0, at home, no `knows`; own note "works slowly, and best on sour soil")
- The 0.85 t of rock against 0.6 gives it only a small part of that. Should count about 0.2, as phosphorus only. Sure of the direction, the number is a guess.
- Cost 29.5 in 1750, 27.9 in 1850, against superphosphate 20.8 (from 1842).
- Goes wrong: any country with phosphorite can have full fertiliser, nitrogen included, from 1750, 92 years early. 1.2 t of manure holds some 7 kg of nitrogen (manure's own note) and 80 come out. At 0.2 it costs about 140 and loses.

**4. medicines: `medicines.herbs`** (chemical.toml:1474, makes 1.0; "some of it helped")
- Serum, insulin, sulfa, the birth pill, modern and aimed medicines all act `of = "medicines"` (ideas/health.toml), whichever way it was made.
- Cost, herbs / tar / modern: 1900 1559/2159/-; 1950 1521/2068/-; 2000 754 (+hired)/1284/1033.
- Goes wrong: garden herbs carry insulin and sulfa. No coal tar, acid, glass or chemist is asked for by medicine. Very sure.
- A number cannot carry it. Mend: `physic` as its own good, as was done with `doctors_visit`.

**5. vaccines: `vaccines.calf`** (chemical.toml:1525, makes 1.0, at home)
- `childhood_vaccines` (1923: diphtheria, polio, measles) acts `of = "vaccines"`. Calf lymph is against smallpox only.
- Cost, calf / works: 1950 5024/8348; 2000 4988/4654.
- Goes wrong: polio is prevented by cowpox and the vaccine works is not built until about 2000. Very sure. Own good.

**6. rope: `rope.straw`** (cloth.toml:1428). `makes` is RIGHT (four tonnes counted as one). The leak is elsewhere.
- `craft = "spinner"` lets the spinning machines (helpers at machine.toml:3345-3404) do its 1,700 hours at a hired bench.
- Cost, straw+hired / best other: 1750 2145/2267; 1800 222/1349; 1850 139/319 (wire); 1900 51/188; 1950 71/62 (polyethylene).
- Goes wrong: ships are rigged with straw from about 1800. Hemp, tar and later wire rope lose their buyers. That the helpers are the cause is my reading of the numbers (at home without them it stays 1,775).
- Mend: another craft for it, or a mark that no spinning helper applies.
- **Look for the same leak in your files:** a helper of a trade speeds every hand recipe of that craft. Also seen in `linen_yarn.hemp`+hired (1950: 2049, below the ring frame's 2463) and `surgical_tools.hand`+hired (1850: 10,094 against 16,253).

**7. linen_yarn: hemp ways** (`hemp` cloth.toml:389, `mill_hemp` :421, both 1.0). Own note at :389: "The game does not tell it from flax, which will make hemp look better than it was."
- Should count about 0.6 for linen and shirts (coarser, so more weight for each metre) and 1.0 for canvas and sacking. Fairly sure; the number is a guess.
- Cost, hemp / flax mill: 1800 3134/5494; 1850 2927/5464; 1900 2833/2941 (ring).
- Goes wrong: nobody spins flax by machine. Best mend is a coarse yarn of its own (hemp, tow, jute) that canvas and twine take.

**8. xray_scanner: `ring`** (chemical.toml:1641, makes 1.0), a modern way without credit
- Same good as `tube` (:1626), a 1900 tube and table. Cost in 2000: tube 928, ring 10,818.
- Goes wrong: nobody ever makes a CT scanner, and the `scanner` idea works through `ward_care` anyway. Its chips and computer are not asked for.
- Very sure. It would have to count as 12, so own good.

**9. schooling: `dame`** (service.toml:387, makes 1.0; "She could read and often no more")
- Should count about 0.4. The direction is sure by its own note, but the note also says it is meant to give readers without a school.
- Cost, dame / class: 1750-1850 9.1/18-19 (without books), 1900 9.1/14.1, 1950 9.1/13.8.
- Goes wrong: a kitchen beats the school in every year, so teachers, books and paper are not asked for by whoever pays himself. I did not trace how far town councils pay for classes regardless.

**10. pots_cutlery: `pressed`** (house.toml:691, stainless and aluminium, makes 1.0), a modern way without credit
- `plain_steel` (:707) is meant for "where chromium is lacking", yet it wins everywhere: 1950 89/162, 2000 35/55.
- Enamel chips and rusts, stainless lasts two or three times as long. Should count about 2; fairly sure. That flips it: 81 against 89.
- Goes wrong: kitchens never ask for stainless steel or aluminium.

**11. stove: `tiled`** (house.toml:122, makes 1.0)
- A small clay stove with an iron door, equal to a cast range that cooks on top and bakes. Should count about 0.5; middling sure.
- Cost, tiled / cast: 1750 54/62; 1800 49/57; 1850 48/34; 1900 20.7/20.8 (works); 1950 14.7/15.7. Thirty of its hours are home hours.
- Goes wrong: 0.155 t of cast iron a home is not asked for. Room heating is fine (`tiled_stove` and `room_stove` are own goods).

**12. soap: `home`** (chemical.toml:438, makes 1.0 from 0.45 t of tallow; hard soap takes 0.667; own note "less fat in a tonne than hard soap has")
- Should count 0.65, by the facts' own fat. Very sure.
- Cost, home / steam kettle: 1800 156/132; 1850 144/114; 1900 123/84; 1950 107/62. Within a half, with 65 home hours.
- Goes wrong: soap works and their soda lose buyers.

**13. petrol: `spirit`** (fuel.toml:719, 1.02 t of spirits makes 1.0). Two faults:
- Own note: it drives "three fifths as far by weight, which is not counted here".
- `spirits` is at 40 in 100 (food.toml:2004), about a third alcohol by weight. So 1.02 t is worth about 0.2 t of petrol. Very sure.
- Cost 1900 238 against 47, 1950 171 against 7. It matters only in a land without oil, where cars run on a fifth of the grain they should.
- The same weak spirit is taken as pure in `ethylene.spirit` (chemical.toml:1278: 1.8 t, where theory asks 1.64 t of pure alcohol, about 5 t of this good) and `synthetic_rubber.spirit` (:1173: 2.4, should be about 7).

**14. candles: `stearin`** (fuel.toml:828), `paraffin` (:846), modern ways without credit
- Brighter and need no snuffing; a tallow candle left alone soon loses more than half its light. Should count about 1.3; middling sure.
- Cost, stearin / tallow moulded: 1800 293/246; 1850 251/224; 1900 216/178, when paraffin at 45 wins on its own.
- Goes wrong: stearin works and their acid do not come in the 1830s. At 1.3 they do.

**15. coal: `brown_briquettes`** (fuel.toml:1574, makes 1.0; own note "a quarter less heat ... which the tonne does not show")
- Should be 0.74. They also inherit coal's 1,500 °C and carbon, where brown coal reaches 1,100.
- Cost about twice black coal (1850 15.2/7.0; 1950 9.0/4.1), so it matters only where brown coal is all there is: such a land melts glass and steel with it.

**16. ward_care: `surgery`** (service.toml:613, counts 2.4, a guess)
- 1900 2.04 against `ward` 1.72; 1950 1.99/1.67. The effect goes by the good, so a ward of nurses gives what surgery promises. Weak: a small gap, resting on a guess.

## ONE NAME FOR THINGS TOO UNLIKE
- `fertiliser`, `medicines`, `vaccines`, `xray_scanner`, `paint`, `linen_yarn`: as above.
- `coke`: gas coke and the coke of `lamp_oil.from_coal` are too soft for a blast furnace, and any `coal` gives them, so a land without coking coal gets furnace coke. Strength is a threshold, not an amount. From memory, fairly sure.
- `coal_tar`: pine tar (chemical.toml:969) feeds dyes, nylon and fever powders, but has no benzene or anthracene in it. Matters in a land without coal.
- `pesticides`: the only user is the weedkiller sprayer of 1946 (herds.toml). Tobacco water and copper-lime do not kill weeds. No harm while chlorinated is cheapest (1950: 19 against 40 and 302).

## LOOKED AT, NOT WORTH A PIECE
- Lesser way is dearer anyway: `lubricating_oil.fat`, `lamp_oil.train_oil` after 1850, `carbon_electrodes.charcoal`.
- Better way wins anyway: wire and nylon rope, polyester canvas, `yarn.nylon`, television with chips.
- `leather.plastic` (cloth.toml:1400) should be about 0.4 and takes all leather by 2000 (58 against 169); at 0.4 it still wins, narrowly.
- `jewellery.stamped` (plated): mostly taste.
- `doors_windows.plastic` takes 0.5 t of glass although the good says its panes are asked for separately: glass counted twice.
- Do not trust the cost of `lamp_oil.from_coal` (0.15-13 h). The tool credits its tar at the price of wood tar (314-575 h); in a market that would fall.

## PATTERN
1. In 1, 3, 7, 9, 12, 13 and 15 the note admits the difference and the number does not. A search of `source` for "sooner", "coarser", "weaker", "less", "poor", "not counted", "does not show" finds most of them.
2. Two mends. If the lesser thing does LESS of the same, use `makes` (3, 9-15). If it cannot do the job at all, no number helps and it needs its own good (1, 4, 5, 8). Test: does it still win at the honest number?
3. Ideas that act `of` a good are the worst leak: the effect is earned by the good and delivered by its cheapest way.
4. Modern ways without credit are fewer, because machine ways are mostly cheaper as well.
5. Fine, and why: `makes` (straw rope, saucer lamp, carried water, wards, shops, laundry); hours (clogs); more stuff taken (barley flour, chrome leather); own goods (lamps, doctors, telegrams, televisions, dyes, soap and detergent); `tells` for letters; `asks` by property (clock springs, crane rope); `serves` with `at_most` (leathers, shoes, fats). Food and `keeping.toml` are clean: how long it keeps is worked out, and bread grains differ only in taste.

## NOT DONE
- Costs at 2000 only for a part. Not costed: about a dozen goods of message.toml and most small services, judged from the entries alone.
- Saltpetre and explosives skipped as told.

---

# Work that uses up no tools: hands and beasts

READ ONLY: nothing run, nothing changed. Counts come from my own script over facts/**/*.toml. History figures are FROM MEMORY unless marked; I looked nothing up.

## SHORT ANSWER
- The suspicion is right, and farms are the big hole. No hour on the land, and no builder's or navvy's hour, wears a hand tool.
- The TOTAL made (about 1 kg a head a year) is only some 1.5 to 2 times too low. What is wrong is who buys it and what it is made of.
- Do not spread 5 g/h over all work. That gives about 6 kg a head, more than half of all iron used per head in 1750.
- More demand alone brings no steel: by my sum `tools.stone_and_wood` undercuts iron until wages are about £0.015 to 0.02 an hour (finding 2).

## FINDINGS, WORST FIRST

**1. Farms never need, buy or wear a spade. Proven in code.**
- crates/fields/src/town.rs, day's work (about 540-655): `hand = need - done + minds` only uses up hours. `used` gets feed, fuel and `tool_goods[h.good]`, i.e. only the wear of a HELPER.
- `tool_goods` is filled only from helpers (fields/src/tools.rs, `learn`). No helper in the facts has the good `tools`; for farms they are plough, seed_drill, reaper, tractor and so on.
- I found ten places that push a `Want` in fields: dairy 116, seed 215, week 640, 692, 713, 730, 764, 822, yards 245 (town 296 is the struct). None is for hand tools. yards 245 buys only what a yard's own recipe wears.
- Opening stores (open.rs ~1090-1127): ploughs, beasts, feed, timber, nets. No hand tools.
- New ground: breaks.rs and town.rs (`tf.broke`) take hours only. A settler clears 420 h/ha of forest (cost/given.rs:226) with nothing.
- Only trickle: the farmyard part "gates, troughs and hand tools", 0.25 t per 40 ha (food.toml ~2600). It is bought when a yard is BUILT and never renewed: owners.rs:383 lets the whole yard fade over BARN_YEARS = 55. That is about 0.1 kg/ha/yr, bought by builders, which fits your "builders 0.08, farms nothing".

**2. `tools.stone_and_wood` is nearly as good as iron in the facts (machine.toml:1491).**
- 1 m3 timber + 0.5 t stone + 2,400 h gives 1 t of the SAME good, same 12 years, same worth. Its source says "three to a proper one", but nothing in the yield shows that beyond 2,400 h against 1,516.
- My sum in £/t (fuel, timber and iron prices assumed):

| wage £/h | iron £/t | stone and wood | hearth | smith | forged |
|---|---|---|---|---|---|
| 0.008 | 20 | 20 | 34 | 35 | 25 |
| 0.012 | 15 | 30 | 35 | 37 | 21 |
| 0.02 | 8 | 49 | 39 | 42 | 16 |

- `forged` needs steam_hammer + cheap_steel. This is Stella's 81% in 1883.
- Mend this BEFORE or WITH the demand, or all new demand goes to sticks and stones. Smallest mend: let a run make 0.3 t instead of 1 t. It stays the way out for a place without iron.

**3. Building, navvies and mending wear nothing.**
- Everything built goes through `Heap::settle` (cost/bill.rs:249) and `Crew::set` (cost/hands.rs). Only helpers push wear there; `mix.left` (bare hands) pushes nothing. That covers houses, roads, canals, rails, bridges, quays, drains and earth (`ground.rs::ready`).
- Exceptions: borehole_metre 2.5 kg a metre, well_shaft 5 kg (ground.toml:166, 185).
- Upkeep takes another path, `building/bill.rs:305 wear()`, also hours without tools.

**4. Mines by hand are the reverse: about ten times too much.**
- 0.2 to 0.4 kg per tonne of rock (lodes.rs `BLUNT`, stone.toml, fuel.toml:1382 on). Per hour: median about 50 g, up to 113 for sluicing, 200 for sand_gravel.pit, 296 for building_stone.sawn.
- A pitman at 50 g/h uses up 125 kg a year. In life perhaps 10 to 20 (4 to 8 g/h; sure within 2 to 3 times).
- At £35/t that is about a fifth of a £0.008 wage. Harmless only while few shafts work.

**5. Recipes: 785 of 1,111 wear no tools** (at home 176 of 222, else 609 of 889). Median g/h where written: carpenter 5.0, fitter 4.9, smith 6.0, machine_hand 4.9, founder 19, cook 1.8, tailor 0.4, servant 0.6.
- Of the 176 at home, SHOULD wear some:
  - 41 miner ways (outcrop, gravel);
  - digging: clay, peat, sand, quartz_sand, fireclay, limestone.gathered, slate_stone.gathered;
  - 19 smith ways: the bloomeries, nails_screws.first, steel.hearth, copper, brass, sheet_tinplate and so on;
  - about 11 founder ways, charcoal.clamp among them;
  - 5 mason ways (stoves, hearths), pipes.wood, slide_rule, bricks.clamp, roof_tiles.home, lime.clamp, leather.home.
- A little (0.3 to 1 g/h): bread, butter, beer, meat.poultry_yard, soap, candles, laundry, knitting.
- Rightly none: spinning and weaving (they wear spinning_wheel or hand_loom), querns (stone), dame school, clerks, doctor, midwife, coach, post, nurse, theatre, anything by wire.
- Must stay bare: `tools.stone_and_wood` and `building_stone.gathered`, or the first tool can never be made.
- Hired without tools though known in 1750: brickworks (4 ways), lime kilns (2), furnaces, tannery, soap, paper, salt, breweries, fish. Their plants mostly carry their own gear; brick, lime and furnace hands need shovels, bars and rakes.

**6. Services.** Laundry, school, inn, shop: none, and small in life. Doctor and midwife: none; `surgical_tools` wears only in ward_care.infirmary (1e-6 an hour). Not worth work now.

**No double count, except:**
- helper `upkeep_share` covers the gear behind a team, not the hand tools beside it;
- plant parts (smithy 0.2 t/20 yr, workshop 0.15 t/15 yr, shipyard 12 t/20 yr) are the shop's standing kit. A smithy's comes to 2 g/h on top of the recipe's 5 to 6; leave it;
- the farmyard's 0.25 t must go when farms buy their own.

## WHAT IT OUGHT TO BE (from memory; net loss of tool weight, handles included)

| who | about 1750 | about 1850 | g/h | sure |
|---|---|---|---|---|
| farm hand, hand tools | 2 kg/yr | 3 | about 1 | within 2x |
| carpenter | 1.5 to 3 | 3 to 5 | 1 to 2 | within 2x |
| smith, fitter (files, chisels) | 8 to 12 | 10 to 15 | 4 to 5 | fair, as the facts have it |
| navvy (shovel, pick, bars) | 6 to 8 | 8 to 10 | 3 | within 2x |
| hewer | 10 to 15 | 10 to 20 | 4 to 8 | weak |

So 5 g/h is right for metal fitting and 3 to 5 times too high for a carpenter.

**Hand tools for a million people about 1800** (my sum): farms 300,000 hands × 2,200 h × 1 g = 660 t; crafts 400; building and earth 225; mines 150; homes and gardens 150. Together about 1,600 t (1,100 to 2,500).
- The game: 63 t for 67,000 = 0.94 kg a head (1801); 1,000 t for 906,000 = 1.10 (1883).
- "£121 of households" also holds what home benches wear. I could not split it from home_things by reading. £121 a month over 63 t a year is £23/t, which is the stone-and-wood cost; so I take your figure to be by the month. Please check.

**All iron, kg a head a year in life**

| | 1750 | 1800 | 1850 | 1880 |
|---|---|---|---|---|
| Britain | 6 to 8 | 15 to 20 | 60 to 70 | 110 to 130 |
| United States | - | 7 to 9 | about 40 | about 95 |
| France | 4 to 5 | - | 12 to 15 | about 50 |

What the facts lead to about 1800, very rough and not measured: 2 to 3.5 kg a head (nails in houses 0.2 to 0.6, carts 0.5, pots 0.5 to 1, ploughs about 0.2, hoops 0.2, mills and ships about 0.5), with tools of wood adding nought.

**Uses of iron asked for by NOBODY:**
- **Horseshoes and shoeing: nothing in any file** (only a remark in metal.toml:1334). About 12 to 20 kg net per working horse a year; at 0.1 to 0.19 horses a head that is 1.2 to 3 kg a head, a tenth or more of all iron about 1800, and it feeds every village smith. The largest single gap I found.
- Hand tools of farms and builders: 1 to 1.5 kg a head once they are of iron.
- Fence wire: fences are hours only (`HEDGE_HOURS`, `CLEAR_GRASS`). Great in new lands from the 1870s.
- Harrows, rollers, waggon gear, chains. The plough itself is light: 30 kg of iron over about 5,600 hours is about 0.23 kg/ha/yr; in life 0.5 to 1.
- Farm carts between building and scrap (tyres renewed).

**Already asked for:** nails (houses, tiles, boards), tyres in new carts, hoops (barrels_boxes.cooper 70 kg/t; the home way has none), stoves, pots, rails 90 kg/m, bridges, pipes, locks, docks, engines, ships, gasworks. After 1850 the list is good; the hole is before it.

## 3. IS `home_things = 300` RIGHT?
- No. 300 × 12 years = 3,600 unit-years a tonne. At £23/t that is £0.006 a unit: dearer than home furniture or pottery, cheaper than smith's pots (about £0.010) and cloth. So it takes a steady share (`unit ^ -swaps`, swaps 1.5; people/shelf.rs:8).
- Crowding out is small in money: £23 × 0.94 kg = £0.02 a head a year, about 0.2% of a £10 income. The harm is that it HIDES the gap and follows taste, not work.
- A home needs perhaps 0.1 to 0.2 kg a head. Holding all else still, tonnes go with units^1.5, so about 90 instead of 300. Lower it in the SAME step as the kit goes in, or the tool trade collapses first.

## 4. PROPOSAL: one number per trade, read at three doors
**The number.** `kit_g_h` in facts/people/trades.toml (28 rows): grams of `tools` for an hour of hauling or tending. Start: farmhand 1, labourer 3, carpenter 1.5, mason 3, smith and fitter 5, miner 6, founder 2, machine_hand 1, cook, servant and tailor 0.3 to 0.5; clerk, teacher, doctor, nurse, spinner, weaver, seaman, driver, artist 0.

**Door A, recipes: fill `wears.tools` once when the facts load,** as Σ hours × kit, where a recipe names no tools.
- NOT in cost/run.rs. That sum is written twice (run.rs:61 and whole.rs:314), and closing.rs:419, people/making.rs (`one_run`, `planned`), works' shelves and matter/lacking.rs read `r.wears` themselves. At load all of them agree and no rule is added.
- Keep the 326 written by hand; correct the miners' and quarries' rates; exempt the two recipes above.

**Door B, bills:** in `Heap::settle` after `Crew::set`, add hands' hours × kit; the same in `building/bill.rs::wear`. It lands in `Stage.wear`, so it never holds up a wall.

**Door C, farms:** in fields/town.rs add hand hours done (× `got`, and `tf.broke`) × kit to `used`; one `Want` a week in week.rs to keep about a quarter's worth; the families' share to `small.owes`. Drop the farmyard's 0.25 t.

**Why not recipe by recipe:** 785 entries to guess, and it still misses the fields and all building, which are most of the hours.

**Shoeing goes by the same thought, separately:** let what a working horse wears by the hour include iron, in the `burns` of teams and carriers (about 10 g an hour).

**Cost to people:** 1 g/h at £35/t is about 0.4% of a wage, about £0.06 a head a year. It should not shake prices.

**Speed (guess, not measured):** farms, one more good a day and one bid a week per town, nothing. Works and benches, one more shelf, bid and booking each for up to 785 ways; low single per cents. If it shows, buy by the quarter.

**What can go wrong:**
1. **Machines switched off by missing spades.** building/project.rs:617-634 sets `lacks` from the scarcest thing in `stage.wear`; no tools in town would mean lacks = 1 and every steam shovel idle. The kit must be left out of that fold, and out of the `(1 - lacks)` at stages.rs:133 and project.rs:903. Easiest to miss.
2. **A town where tools can be had at no price:** run.rs:61 and whole.rs:314 return None for a wear that cannot be had, so EVERY recipe there would have no cost. Let kit that cannot be had cost nothing, as people/making.rs already does ("eked out until somebody does").
3. **Tool famine:** works/week.rs:323 halves a works' runs (`BLUNT` 0.5) once 26 weeks are owed. With kit in nearly all recipes one short good could halve a country. For filled-in kit use a far milder loss (say 0.9), or none in the first version.
4. **First day:** a settler can still dig, since farms take only what is there; add no stop. Give each grown farmer about 10 kg at the opening and to those who go out to claim. The plan of the first day (matter/closing.rs:929, crops and herds as runs of hours) needs the same term, or the opening has no smiths for this demand and the first year is short.
5. **Town without a smith:** homes make stone and wood tools anywhere with timber and stone, so nothing locks, provided the two exempt recipes stay bare.

**Order:** (1) yield of stone_and_wood and mine rates, facts only; (2) doors A and C with home_things down to about 90; (3) door B; (4) shoeing. Judge by who buys tools, the share made of iron, and smiths per 1,000 people (in life about 3 to 5 in 1800, from memory).

**The general question for the rest of the matter system:** for every hour worked and every animal or thing in use, who replaces what it wears? The code asks this well for MACHINES and plants and nowhere for HANDS and BEASTS.

## NOT DONE
- No run, so no measured split of household buying (want against bench), no share by recipe, no timing.
- Skimmed or not read: first_day, trade carriers' wear, state road gangs, works' buying in full, dairy hours.
- The 1800 iron-per-head sum of the facts rests on guessed stocks of houses, carts and ploughs.
- Saltpetre and explosives entries skipped as asked.
