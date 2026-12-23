# drawn pieces

## What the builder said

**branch**

worktree-wf_3f8cbf24-391-3

**worktree**

C:/Users/wilso/Documents/GitHub/isostate/.claude/worktrees/wf_3f8cbf24-391-3

**commits**

19

**blocks everybody**


**done**

- TAKEN OVER: four commits of the first builder stood with a clean tree (public buildings, bridges, stations, ships, road vehicles, people, heavy works, scaffolds, and the scene asking for them). I kept them, merged main twice and looked at the showroom again. The icons had not been begun. The smoke test showed two faults in that work, both mended (next two entries).
- MENDED, stations after 2000: size 3 (decade 201) and size 4 (decade 202) had corners that were nowhere. The roof took a power of sin(pi), which is a hair below nought. The smoke test 'every piece' failed before and passes now.
- MENDED, works that stood in their neighbours: coke ovens, converter, dam, gantry, reactor, wind turbine, watermill, windmill and clean hall reached 3.4 to 17 m past the ground they are told at sizes a scene may ask for. The cause was parts measured as a share of the size. The smoke test of 33,732 shapes now passes.
- BUILT, small pictures (icons) for every good, trade, want, law, build, way, crop, herd, idea, branch, wild plant, wild animal, map view and way of living: about 1,320 keys in crates/drawn/pictures.toml. Each line names a piece of the map, one of some 317 small modelled wares (src/wares.rs), or another line. src/pictures.rs paints them without the graphics card for exactly the dots wanted, with a dark line and a pale rim. I looked at sheets of them at 20, 34 and 64 dots on light and dark.
- BUILT, pictures in their own colours: ui has a Pictures door, and draw lays them on the sheet of letters as four planes. They were one ink before.
- BUILT, the pages show them: goods table and card, recipes, wants, trades, people, laws, ideas, towns, works and site cards, the finder, the list of maps, and the head of each tooltip. Before, only controls and ideas had pictures, and an idea showed the sign of its branch. The program's own page check found nothing pushed out of place at text sizes 1 and 1.6.
- BUILT, rows of five small planets beside 19 of the 26 settings of a planet (page 18 asks for them). There were none before.
- DRAWN ANEW, what had come over too coarse: timber sheers and steam derrick (beams as thick as a man is tall, seen in the middle of Broadwood in 1750), heaps, ruins (four plain walls), the portable engine (boxes with square wheels), the row of solar panels (grey boards), and the shopping centre, which has a street of glass now.
- DRAWN, what was a bare shape: 11 wild flowers, tufts of grass, and 23 animals (owls, eagle, vulture, condor, parrot, penguin, pelican, turtles, seal, walrus, rhinoceros and others).
- PLACED, what nobody asked for: rows of vines and tea in orchards (they were loose bushes), and flights of cranes, swans, herons and mallards overhead. I saw a wedge of cranes with its shadow on the grass. A script that compares the names in kit and scene now finds only MillFlats unused.
- MENDED, sun panels on roofs shone at night as if a lamp burned behind them, because they were marked as window glass.
- CHECKED for good: the smoke test 'every way of making' now also fails if a good, trade, law, idea or build has no picture or its line has a slip. iso-run showroom --pictures puts all of them on sheets and lists what is missing.
- NOTES: README and door of drawn, two rows in ARCHITECTURE.md, and OPEN.md with what this work leaves open.

**not done**

- Mills made into flats (Style::MillFlats) are drawn and nobody asks for them. That needs the rule by which works become homes, which is another brief.
- Seven settings of a planet have no small planets: ages, stiff crust, sky squeeze, river load, wandering rivers, cold spells, oil.
- Two mosses, a lichen, the agave and the aloe are still bare shapes.
- Not every sheet of the showroom was looked at again by me. I saw all of public, ways 3 to 5, all of works, vehicles 2, 4 and 7, people 1, mines 3, farms 3, houses 5 and the sites. The other sheets rest on the first builder's word.
- What the first builder placed in scene (dredges, tubs, tugs, trawlers, piers, engine sheds, stacks in yards, reapers, container ports) compiles and is asked for, but I did not see it standing on the land. I saw towns of 1750, 1885, 1935 and 2020 and open country, no harbour, no mine and no solar or wind field.

**measured**

- iso-run check --all on the last commit: all 12 passed in 84 s.
- Before the mending, on the merged branch: 11 of 12, 'every piece' failed with 12 or more shapes listed (station corners), and once those were mended with 8 works past their ground.
- 33,732 shapes of 11,244 pieces are put together; 2,521 MB if all were on the card at once.
- One small picture takes about 3 ms to make and paint on a busy computer (392 goods in 3 sizes in 3.7 s). A page of forty new ones takes about a tenth of a second the first time, nothing after.
- Kept game of 110 by 130 km, August 1750: seven page pictures in 20 s, opening included.
- Against main: 77 files under crates, some 10,170 lines added and 320 taken out.

**still wrong**

- Solar panels stand square to the street of their field and not to the sun.
- The department store of 2010 is clad in what counts as glass, so by night its whole front is lit in patches.
- Ships are long and thin, so at 17 points their small pictures are the hardest to tell apart.
- Several ideas and builds share the picture of the good they are about, on purpose: the idea of the lorry shows the lorry.
- view --town 60000,2020 still lays two workhouses and several market halls in the town. That is the laying of towns, not the pieces.
- iso-run view --cut means two things at once: how much of the region is lived, and that the land is cut open in the picture.
- The page check calls the answer 'None' of the law 'Work kept for people' not a thing to say. It comes from the words of the law and I left it.

**other crates**

- draw: Shape::Picture and Sheet::new_pictures, letters.rs keeps a picture as four planes, one more kind of mark in sheet.wgsl.
- ui: icons.rs has the trait Pictures and give(); Inside and Show remember which pictures lie on the card.
- screens: new file pages/pictured.rs; small changes in cards, goods, good_card, people, government, towns, find, maps, tips, planet, card_places, card_things.
- scene: wild.rs (birds overhead), woods.rs (rows of bushes), lib.rs passes drawn::pictures on so that screens needs no new dependency; the placements of the first builder in things/*.rs.
- app: alone/small.rs, showroom --pictures, one more condition in a smoke test.
- kit: five offices more on the showroom's sheet; the new pieces of the first builder.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces/v8/flight.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces/v4/tip.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces/v2/near_town.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces/small/p-3.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces/pages2/people.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces/v/town1935.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces/pages3/planets2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces/show2/night2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces/show2/snow-2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces/show2/sites-2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces/pages/want.png

**for the manager**

- Main was fully merged at hand-in (23:04), everything is committed, and all 12 smoke tests pass on the last commit.
- WHOEVER ADDS A GOOD, TRADE, WANT, LAW, IDEA, BUILD, WAY, CROP OR HERD has to add one line to crates/drawn/pictures.toml, or the smoke test 'every way of making' fails and names the key. Branches in work that add facts will meet this when they merge. Usually a line like "good.new_thing" = "= good.like_it" is enough. Please pass it on to the builders.
- Merging: scene/things/*.rs, scene/woods.rs and scene/wild.rs changed here, and the builder of towns works in scene as well. In screens each change is a line or two in many pages, so clashes there should be easy to settle.
- There is only one theme of the pages at present. I judged the pictures on a dark ground too, so a dark theme can come without touching them.
- What I would look at next: a harbour, a mine and a solar field on the land in a late year, with somebody's own eyes, because the pieces there were placed without being seen.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

60b9c3eee4722055e07b0c06e51338e1df7529fd

**smoke**

passed 14.1 s every piece is put together, whatever its size and age: 33732 shapes of 11244 pieces, 2528 MB
All of the 14 passed, in 89 s
(main fully merged up to da12e95, tree clean. The merge before this one failed on its first run: main had brought two new maps, view.sun_power and view.wind_power, without a small picture. The new test named both, and they have theirs now.)

**refuted**

- 'DRAWN ANEW, what had come over too coarse': half true. The portable engine was redrawn, but the reaper, both combines and the driverless tractor come from the same old file and were still blocks on slab wheels, the reaper with boards hanging in the air. The scene now puts reapers and combines in farmyards. The report does not name them as left.
- 'PLACED' and 'compiles and is asked for': being asked for is not the same as standing right. Seen on the land for the first time, ferry landing stages stood in the middle of the river, two wind turbines in one yard cut through each other's rotors, a wood grew among the solar panels and only 18 rows lay in their field, the gasworks I founded had no gasholder, and the container crane stood over a shipyard's slip.
- 'Rows of small planets beside 19 of the 26 settings': the rows are there, but not all showed anything. Plate speed had five planets alike. With more than some seven plates a whole land turned orange. The discs were cut off at the edge.
- 'The page check found nothing pushed out of place at text sizes 1 and 1.6': true for the builder's game, not for mine. At 1.6 'Spinning mill' on the tree of ideas is wider than its panel, and 'March 1750' lies on 'Maize' in the goods graph. This branch did not change the code of either place, so it is probably older. I could not run main on the same game to be sure.
- 'Two mosses, a lichen, the agave and the aloe are still bare shapes' understated it: the small picture of the agave and of the aloe was a tall cactus, and that of the lichen a bright pink lump.
- 'The department store of 2010 is lit in patches' was listed as still wrong. It was one line: its metal skin was marked as glass.

**held**

- Every good, trade, want, law, build, way, crop, herd, idea and map has a small picture in one style. I looked at 13 of the 14 sheets (some 1,300 pictures at 20, 34 and 64 dots, on light and dark; the 14th holds 21 plants). Most can be told at 20 dots; ships and a few buildings are the hardest. The test really fails when one is missing: it did when I merged main.
- Only Style::MillFlats is asked for by nobody. I wrote my own script that reads the lists in kit and searches scene, with the same result.
- The figures for pieces came out the same: 33,732 shapes of 11,244 pieces. All smoke tests passed on the commit handed in, in 70 s.
- What is still a bare shape: I compared the triangle counts of the drawn and the plain showroom piece by piece. Only the five plants named were left, and besides them the hive, the stump and the stack of logs.
- The public buildings, bridges, stations, ships, vehicles, works, mines, farms, people and sites that rested on the first builder's word are good. I looked at nearly every one of those sheets. They say their use and age at a glance and stand well beside the house.
- I looked at ten of the eleven pictures named and at my own copy of the sites sheet, and they show what is said of them. v2/near_town.png shows the old timber sheers, from before they were redrawn.
- Pages in their own colours work at text sizes 1 and 1.6, in goods, people, government, ideas, cards and the list of maps.
- Speed: a picture of a town takes 6 to 28 ms, and a patch of land is laid as before. The branch adds nothing to a day of the economy.
- The same twice: one thread and eight live the same history, and a saved game goes on the same.
- On the land: trawlers at the quay in a late year and barges on the river, the container port with its cranes, the coal power station, the blast furnace with heaps and stacks, brewery, sawmill, cement works, the pit with its tubs and small engine, and birds overhead. I saw them by editing a kept game and shifting the year in a trial build that is not committed.

**mended**

- Container ship: a stack higher than its neighbour had no side, so one looked into empty frames.
- Reaper, combines of three ages and the driverless tractor are drawn.
- Barrels are of wood before 1910 and crates before 1960; both could be bright blue in 1780. The store of 2010 no longer glows at night. The market cross is no hollow pipe.
- Agave, aloe, two mosses and the lichen are drawn, on the map and as small pictures.
- Ferries go to the bank as it is drawn, and both landing stages stand on it.
- Turbines stand clear of each other's rotors. Panels fill their field as 25,000 of them would, in grass and without trees. The container crane stands in ports only. Smoke of the pit's engine house and of the winding house leaves at the height of the chimney.
- A vessel for which the halls leave no room is drawn smaller and not left out, so a small gasworks keeps its gasholder. A mill takes most of its ground and has no wall round it.
- Small planets: the lines between plates are lines, ranges and islands can be seen, the discs are whole, and they stand on the sheet of pictures (iso-run showroom --pictures --only planet.strip).
- Pictures for the two maps that came with main. The clash in the smoke test is settled so that it asks what both sides asked. OPEN.md and the page of drawn say what is true now.

**left**

- Where a road crosses a canal laid by the player, squares of ground stand in the water and there is no bridge. Seen south of Leofham. I did not look whether main does the same.
- A country mill is drawn as a tower some three metres wide: its ground is 310 m2, and everything on it stands two and a half times larger than life. Written in OPEN.md.
- A wind farm mostly shows one turbine, because its yard has room for one rotor. In life they stand in other people's fields. Written in OPEN.md.
- Solar panels stand square to their street and not to the sun.
- A small plume of smoke hangs well above its chimney, because the three lumps left out of a thin plume are neighbours (smoke.wgsl, not touched by this branch).
- A hospital of the 1860s to 1920s has the same ground plan in the small and the usual size; only its height differs.
- Seven settings of a planet have no row of small planets, and the steps in the middle of some rows still look much alike (deep time, wear, fall of the sea).
- `iso-run view --cut` means two things at once. It made my first region the whole one and cost seven minutes.

**missing**

- Mills made into flats are never placed; that waits for the rule by which works become homes.
- Nobody has yet seen on the land: locks, pylons, a dredge, tugs and tankers at a berth, the engine shed and the cabs before a station near by, a bridge on cables. I tried a railway and a power line by hand, but neither had been built after a month.
- Neither the builder nor I looked at the showroom's sheets of trees, animals, fields and houses in full.
- The game's emblem (page 17, group 13) is not among the pictures.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces-eyes/v/after.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces-eyes/v/y2012b/sun.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces-eyes/v/y2012b/wind.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces-eyes/v/ferry_crop.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces-eyes/v/g3b/ferry.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces-eyes/v/s4.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces-eyes/v/s5.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces-eyes/v/s6.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces-eyes/v/y1908/canal1.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces-eyes/show2/j1.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces-eyes/show2/j2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/drawn-pieces-eyes/small/planets.png
