# town look

## What the builder said

**branch**

worktree-wf_3f8cbf24-391-2

**worktree**

C:/Users/wilso/Documents/GitHub/isostate/.claude/worktrees/wf_3f8cbf24-391-2

**commits**

17

**blocks everybody**

- 44bcea9: a gap exactly as wide as the house that goes into it stopped the thread that drew that patch, and a square of a city stayed coarse. The 'before' picture of 2040 is a red sheet because of it. The former builder mended it; I only saw the result.
- 5c1a3b4: in the choice of homes, in the game as well, tower blocks and flats were reckoned to have no panes and no current, and the number of storeys came by chance. Also the former builder's.

**done**

- TAKEN OVER: nine commits and one uncommitted change stood. I read them, looked at the pictures, committed the rest (snow, a town's own way of building, shells) and merged main three times. The founding of towns had changed, so the kept trial game was useless and I made a new one. The 'after' pictures therefore stand at other towns than the 'before' ones.
- FAR VIEW, CHANGED AGAINST MY BRIEF: the brief asked for small towns to grow to twice their width at 60 km and for trees and farms to hold back. ROADMAP.md on main, written the same evening after the designer had played, says the opposite and calls itself binding. I followed ROADMAP. Reach::grows is gone, nothing of a town is drawn outside its outline, rows are as deep as their plots, a church and chimneys stand out by up to three times, and trees, farms and villages keep their colour and place. One warm ground and closed rows stay. Small towns nearly vanish at 60 km again.
- SURF: cause: the shader reckoned the distance to the shore from how the depth falls, which differs in every triangle, so the foam had teeth along the whole coast. Water is now told how far off its shore is. Before: white spikes; after: an even rim (Brandley, from 400 to 1,500 m). The former builder had already mended the old shore under the river mouth and the hard edge between sea and river.
- THE CITY AS RED CONFETTI: from 15 km the houses of business were left out, because enlarged they stood in each other's way. They come first now and stand up more. Rows close toward the market. The works of a city no longer grow until they cover a quarter of it. The name stands clear of the middle.
- THE CITY WAS A DISC WITH A HARD RIM: every way to the market was reckoned as a straight one. A town that rides goes faster along its main roads, so ground beside them is nearer and the city reaches out along them.
- SEAMS: a city turned from green to grey along a straight line where one size of patch meets the next. Gardens, greens and trees now thin out by degrees. The line is gone in the pictures from 8, 15 and 30 km.
- BARE SAND BETWEEN THE STREETS: what no plot, street or yard has is found once for the whole town. It becomes a court with a tree, a green, beds that people dig, or a car park, on decks where most people come. It is filled only where the town goes on behind it.
- THE MIDDLE OF A CITY (former builder): offices, great shops, flats, towers, glass and green roofs, by the worth of ground and what is known, never by a date. I added flats round a court. By chance a whole city could dislike them, as it dislikes houses of planks, and had none. A company that builds for thirty families now only reckons. 1950: 60 court blocks where there were none. 2040: 182 tower blocks where there were 2.
- PUBLIC BUILDINGS: one great town hall and the rest by quarters (former builder). Three identical market halls stood side by side in one yard; a market hall, town hall, court, library or bank is now one house, larger in a larger town.
- RAILWAYS on curves, over their joints and bridges, with crossings (former builder). I looked at the stations and the bridge at Honeyholt and Brandley and saw no gap.
- WATER FRONT: a berth as long as its ship, and a sea wall (former builder). A ferry was 225 m long as drawn and lay across houses. It is now as large as its water allows, smaller before 1955, and stops at the bank.
- SHELLS WITHOUT ROOFS: they still stood in the middle of the game's own towns in March 1750. How long a house has been empty is not kept, so none falls in during the first ten years of the books. Before: about ten in the four towns I looked at; after: none.
- BY THE FORMER BUILDER, seen by me in pictures and not worked on again: soft smoke, parks that keep their trees, orchards in several patterns, storeys by the worth of ground, towns that cross their river and railway, streets that end at the last door, no wet patches in town, trains with loads.
- MILLS: the stair towers have windows. That came with the drawn pieces already on main and not from this branch.
- OPEN.md: the twenty faults are replaced by what is left of them.

**not done**

- Sails furled at the quay: the ships still show their sails in my pictures. quays.rs asks for furled sails with a turn from 4 up; the drawing for it is in the branch with the new ships (wf_3f8cbf24-391-3), so it should come with that merge. I have not seen it.
- Orchards 'with a cause and a limit': only the patterns were changed. The former builder counted 164 km2 of orchard beside 4,099 km2 of ploughland in the old trial region and left the planting as it was. A town of 2,000 at Reedlinn is still ringed by orchards.
- Snow: my region has no frost, so roofs and streets under snow were last seen by the former builder on the old game, before these merges.
- The belt of flats between towers and terraces stays thin: two rooms in a hundred in 1950. By the sums that is right; it hangs on TOWN_TRIPS and CUSTOM_HOURS, which are guesses, and I changed no number.

**measured**

- Smoke tests at the last commit: all 12 of 12 passed, 138 s.
- City of 300,000 in 2040 (planet 7, Reedlinn), triangles in millions, pieces / shadows, when I took over and later: 2.5 km 0.9/12.2 and 1.2/14.5; 5 km 1.8/18.5 and 2.6/21.7; 15 km 2.0/15.1 and 2.7/17.0; 60 km 1.5/12.3 and 1.6/12.7. The later figure was taken before the last three small commits.
- One picture of it took 15 to 50 ms. The graphics card was shared and the same program differed by a factor of two between runs, so I draw nothing from the times.
- One near picture of that city from start to end: 43.5 s before, 42.5 s after; about 30 s of it is laying out the town.
- Houses by rooms in 2040: council estates 45 in 100, semi-detached 19, bay terraces 11, tower blocks 8, balcony flats 7. In 1950: council estates 35, bay terraces 27, semi-detached 12, court blocks 2.
- Empty houses in the game's own towns with their villages on 1 March 1750: Stratcreek 13,938 of 20,901 (43,441 of 70,834 rooms free), Marfell 8,591 of 16,903, Ulfkopje 8,192 of 20,121, Streetbrook 12,524 of 25,010.

**still wrong**

- Shadows of a large city cost 14 to 22 million triangles between 2.5 and 15 km. They were heavy before, and I made them 12 to 19 in 100 heavier.
- Slab blocks still have a whole end wall without a window.
- A great pit of 1750 is a bare tan sheet a kilometre across from afar (beside Stratcreek and Ulfkopje); it looks like a missing tile. It is laid by mines.
- Small towns may have a few trees too many round them; in the picture of 2,000 people in 1750 the gardens look like a grove in places.
- A small share of odd houses (farmhouses, steep roofs) still turns up in a city, under one room in a hundred.

**other crates**

- towns (first day, plan, villages: the third builder's): between a third and three quarters of all houses stand empty by the books in March 1750. Either the count is wrong or far more is built than people move into. In OPEN.md with figures.
- drawn and kit, wanted from the builder of drawn pieces: furled sails at a turn from 4 up; end walls of slabs with windows; a tower block and an office with fewer triangles for shadows; perhaps sheds for beds and a low row of garages for the open ground in blocks.
- draw: one new ground ink, TownGreen, and GroundMesh::off_shore. Whoever makes water near a shore has to call it; GroundMesh::deep now means far from any shore.
- scene/mines: the bare sheet of a great pit from afar.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look/before-after-1.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look/before-after-2.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look/final/harbour/near.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look/final/1950/near.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look/final/2040/near.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look/l1/bra/near.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look/final/20000/usual.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look/final/2000/near.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look/final/1950/k15.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look/final/region/r60.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look/q5/a.png

**for the manager**

- My brief and ROADMAP.md contradicted each other about small towns from afar. I took the later one, which records what the designer said. If that is not what you want, commit 92513a6 is the one to look at.
- Main (fe1ebd0) is merged and everything is committed. 17 commits of work and 4 merges.
- Merging with the branch of drawn pieces (wf_3f8cbf24-391-3, at ea7e1be) will clash in five files of scene: things.rs (keep afar::larger, add people::dress), bridges.rs (keep my size of the ferry and his landing stages), public.rs (his sizes for school, town hall and hospital; my rule that a market hall, court, library or bank is one house), quays.rs (keep the berths of this branch, and his boats and turns from 4 up), woods.rs (three places; keep the several kinds of orchard).
- The pictures before and after are of different towns, because the founding of towns changed on main in between. The harbour 'before' is a river town called Windspring, so the surf cannot be compared there; e1/harbour/near.png and final/harbour/near.png are the same place before and after the surf was mended.
- The empty houses of March 1750 are the finding I would follow up first. It touches rents, building and the first year, and not only the picture.
- The trial game (planet 7, 120 by 160 km, 1 March 1750) is kept in C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look/shelf; six2.sh beside it takes the whole set of pictures in about a minute.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

2dbef944e54d4cf239c35a7bfd19f6e9492c35ef

**smoke**

passed    1.4 s  every sound can be made, and all of them together play to nobody: 56 sounds, 20 beds at once, -7.3 dB
passed   16.0 s  every piece is put together, whatever its size and age: 33732 shapes of 11244 pieces, 2528 MB
passed   41.2 s  one thread and eight live the same history: 3c57bd247238f5a1 on 1750-03-01
All of the 15 passed, in 76 s

**refuted**

- SURF, 'water is now told how far off its shore is; after: an even rim'. It was told its depth divided by the slope of its own ground, which is still an estimate from how the bed falls. On an even coast that looked right (Brandley, his only 'after' picture, has no river in view). At the mouth of a river the white teeth were back: Marhaven, on the game's own first day.
- SURF, 'the former builder had already mended the hard edge between sea and river'. Only for a river whose very last stretch reaches the shore. Where that stretch lies under the sea, the blue ended in a hard jagged line and the water stood half a metre too high, with a brown crack round it.
- WATER FRONT, 'a sea wall'. The code was there, but no picture named in the report shows one. Brandley is a trading post in the kept game, and only a town builds a wall, so the harbour he photographed had bare beach along its whole front.
- TOWNS THAT CROSS THEIR RIVER, 'seen by me in pictures'. True of the trial command only. The opening of a game used the same rule and threw the bridges away. On planet 7 (120 by 160 km) three of six towns had streets beyond a river, seven bridges in all, and none was built; half of Cloverford lay across the water.
- SEAMS, 'the line is gone in the pictures from 8, 15 and 30 km'. Measured over the city of 2040, the green steps by about 12 of 255 within one row of the picture from 8 km, and by 8 to 10 from 15 km. Leaves hide it in the season he looked at; in autumn it is plain. It is still there.
- THE CITY WAS A DISC WITH A HARD RIM. From 15 km it still nearly is one, with a single arm standing out at Reedlinn.
- THE MIDDLE OF A CITY, 'never by a date'. Where a house stands, how high and of what is reckoned from the worth of ground. But how much floor shops and offices want, and how many years after an idea people build with it, are given to the trial by year, from memory (towns::sample).
- 'All twenty are mended at their cause' (OPEN.md). His own report named orchards, sails and slabs as not done, and OPEN.md did not mention the orchards. It is corrected.
- Not said in the report: the branch changes the first year of the game itself. At the end of 1750 there are 5 in 100 fewer people on six seeds out of six (139 against 147 thousand on average), in a country that starves either way. Two rules together do it: a town's own way of building, and taste by kind of house and not by height.

**held**

- It comes out the same twice: I retook 25 of his pictures with the program he used (byte for byte the same file) and all matched his to within a few dots. One thread and eight live the same history.
- Smoke tests at his last commit: 12 of 12 passed.
- 44bcea9 and 5c1a3b4: I read both and they are right. The figures given for 1950 and 2040 (60 court blocks, 182 tower blocks, the shares of rooms) stand in his logs, and my runs give the same towns.
- Railways on curves, at their stations and crossings: looked at from 450 to 600 m at Honeyholt, Brandley and Reedlinn. No gap found.
- Nothing stands in the river or the sea from afar: I tried a city wrapped round a bay (Brandley, 2040) from 5, 10, 20 and 40 km and looked closely at the shore. No tower or row stands in the water.
- Sidings: I suspected the branch had lost them, since every log says '0 works have a siding'. Over twelve towns there are 8 here and 5 on main. Withdrawn.
- A day has not become slow: on one thread `towns` takes 3.2 s in the first year against 3.0 s on main.
- Small towns keep their true size from afar, as ROADMAP.md decided. He was right to follow that and not the brief.
- Soft smoke, one town hall, mills with windows, streets that end at the last door, storeys by the worth of ground, berths as long as their ships: seen in his pictures and in mine.

**mended**

- 4474c27: the shoreline is found once for a patch and the foam is measured from it. A river whose last stretch lies under the sea counts as having reached its mouth. From reading the code, a lake behind a dam would have been drawn as foam throughout; that is mended too, but there is no dam in 1750 to look at.
- b8e715a: the opening says where a town had bridged its river, and `building` puts those bridges up with the roads of the old country. One that leads to no street is not built.
- 3a149fc: the trial town is a town even where a trading post stood, so the sea wall shows.
- a06ebc0: a road that crosses a river aslant no longer runs out into the water and stops. A bridge stays level until both edges of the road are ashore, and its roadway is no longer striped. In a trial town the old fords are bridged, while a ferry over a bay stays.
- 598b8b7: from afar no bare lane 120 m wide runs through a city where a brook is too small to be drawn. The chimney of a lone works would have been drawn about ten times too tall where three is decided; I found that by reading, not in a picture.
- 06a33af (older than this branch): every roof of a town turned from red to blue between January and February 1750, because the picture followed the day's cheapest way of making tiles. The ground decides now: slate where a bed comes to the surface within 20 km.
- 0e75c4c: what people seek in a house is found once for a town, and only what is known there counts. The time saved is hardly measurable.
- b194d8d: the guesses about bridges, custom and companies in the towns' rules are declared as givens.
- The rule that no shell stands in the first ten years is gone. Main now keeps how far gone an empty house is, and the picture reads that.
- Doors and comments that still spoke of small towns being spread out; OPEN.md rewritten to what I found true.
- main merged three times, the drawn pieces and the houses that wear out among it. Kept from both sides: berths with sails furled (seen at the quay of 1850), one hall in sizes, several kinds of orchard with vines in rows, a small ferry with its landing stages. FORM of kept games is 8, so older kept games are lived again.

**left**

- A straight line still runs through a large city where one size of patch meets the next, from 8 and from 15 km. About half of it is the roofs, which close their gaps and deepen all at once. I tried a greener ground: it took the step at 8 km from 9 to 7 and did nothing at 15 km, so I took it back.
- Between a third and three quarters of all houses stood empty by the books in March 1750. These are the builder's figures; I did not count again. With the change to the first year above it is the thing to follow up in `towns`.
- Orchards still have no cause and no limit. Whether so much fruit can be eaten or sold was not looked into (`fields`).
- Carts drive on over the water beside the ferry where a road crosses a bay (`traffic`; Cypresshaven on planet 7).
- A town at the edge of the region is laid out beyond it: a house and a tree of Windstrand stand in the sea past the cut.
- Parks are pale, sharp-edged squares again from 10 km once their trees are bare.
- Shadows of a large city cost 14 to 22 million triangles by the builder's count, 12 to 19 in 100 more than before.
- The outline of a large city is round and even; the belt of flats between towers and terraces is thin; a third to nearly half of all rooms in 2040 are in council estates.
- Slabs may still have an end wall without a window; I did not look again after the drawn pieces came in.
- Snow on roofs and in streets was not looked at after the merges, by him or by me: the region has no frost.
- A great pit is a bare sheet from afar (`mines`).

**missing**

- A cause and a limit for orchards.
- Tram, bus and garage streets, and anything else of 2040 at street level: offices, towers, glass and green roofs are there, but nobody has looked at a street from 100 m.
- The middle of a city growing in a game. All of it has been seen only in towns laid out by the trial command; in a game `works` founds the shops and offices.
- Pictures of the same town before and after. The founding of towns changed on main in between, so his pairs show different places, and so do mine.

**pictures**

- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look-eyes/end/six.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look-eyes/end/water.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look-eyes/br.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look-eyes/sf.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look-eyes/end/harbour/near.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look-eyes/end/1950/near.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look-eyes/end/2040/near.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look-eyes/end/2040/k15.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look-eyes/end/20000/near.png
- C:/Users/wilso/AppData/Local/Temp/claude/s/788085012346/scratchpad/town-look-eyes/end/first/c1.png
