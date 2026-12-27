# ways rest

## What the builder said

**branch**

piece/ways-rest

**worktree**

D:/WS/isostate-work/copies/ways-rest

**commits**

28

**blocks everybody**


**done**

- (7) Boring. Cause: nobody remembered a hole that met nothing, and people bored for beds that show at the surface. Change: knowing/below.rs keeps each hole with its depth and what it met. The chance of a bed is what is left once the places and depths ruled out by dry holes are taken away. Beds that begin above land::SHOWS_TO_M are not bored for. Before and after, small region of planet 7 to 1753, one run each: main sank 152 dry holes for peat and 7 for cassiterite, and found 6 showing beds by bore; mine 0, 4 and 0. That a dry hole lowers the next chance is in the sum but was not watched on its own.
- (1) Roads round a town (building/round.rs). `ways` knows which stretches lie among houses (Link::among), and wheels get on there at 20 km/h (cost::STREET_KMH, from memory, marked Unchecked). A town weighs a road round it by what it saves loads and travellers who only pass through (Board::travels, traffic pairs), against bettering the road through the town. Seen in openings: a paved road round Greyclearing in 1950 (387 t a day), and roads round Stenwood, Lowfield, Wulfcote and Margarth in 1931. The first version laid some that then lay empty; weighing them against the road through the town removed part of these.
- (2) Branches into a yard. Causes: rails did not join rails, tolls and kilometres over other people's rails were not counted, stations stood without a road, and an unused line put its toll to nought or up in turns. All mended in promote.rs, links.rs, joins.rs and ways/act.rs. In four railway trials, on four successive builds, a branch opened: 1.3 km to Hollowthorpe (1754), 3.0 and 3.9 km to Wainwick (1756), 1.7 km to Selford (1759). The last carried 126, 125, 139, 130 and 44 t a day in its first five years; the first 0.5 t a day, because its works had come to rest.
- (3) Wagons on a rope (ways/line/ropes.rs, PieceWhat::Rope, build rope_incline). The line finder takes a rope at one end of a railway when that is cheaper than going round or through, and the engine house stands at its head. Seen: a rope of 500 m, 34 m up, in a railway to a hill that I had raised by hand (edits `shape`, then `way`), with a picture; and a new small landscape in `iso-run lines`, 8.9 km with a rope against 13.2 km for the old railway slope landscape without one.
- (4) A dead line becomes a path: WayAct::Leave keeps the bed of a railway or canal as a path, and a made road falls back to a dirt road. Seen in the opening of 1950 (picture) and in a twelfth small landscape: given up, walked on for ten years, grown over in ten more without walkers, and laid again on the old bed.
- (5) A line is judged and closed as a whole. Seen live: a canal closed 1763-08-26 (tolls £0 a year, repairs £1,179) and a railway of 97 km closed 1761-11-08 (tolls £23, repairs £1,525). Neither had ever had real traffic: the canal's quay had no road, since mended.
- (6) Motorways and airfields in a later year. Motorways lie in openings of 1950 and 1990, up to 1,608 t and about 1,400 people a day in the 200 by 240 km region of 1990. Airfields were never laid before: nobody asked for them in since.rs, and the search stayed too near the town. Now 3 airways, 336 km, lie in the opening of 1990. The first picture showed a dirt road across the runway; plots crossed by a way are now refused and others looked for, and the last picture is clean.
- (c) Lines laid before a later first day now ask tolls, change them and are given up with the right dates (since.rs). Before: no line closed before the first day. After, in 1950: canals of 1760 closed in 1840 and 1910, railways of 1830 to 1840 mostly closed in 1940, one electric railway still carrying 1,123 t a day.
- (c) Stations and quays of the years before stood without a road, for three separate reasons, all mended. None was found in the last openings looked through (1850, 1900, 1950, 1990 on the small region).
- (c) Dirt roads through a later town are drawn with the paving of that town's streets (scene/things/ways.rs). Picture of Greyclearing in 1990.
- Busy worse stretches between two better roads are bettered before a later first day, for example from the end of a motorway into the town.
- A canal plan that crosses itself is thrown away. I saw one in the 1950 opening that went round in rings to make room for locks and dived under itself.
- iso-run ways says why and where each line was laid, whose yard a branch runs into, where a rope is, and can look at the longest way of a kind (--at way:canal, --at end:airway). iso-run lines has twelve landscapes instead of ten.

**not done**

- No motorway, airfield or road round a town was watched being laid in a live year. All were seen in openings only, and no ring made of several bypasses has been seen.
- No company chose a rope by itself in a region. The one in a region was put there by hand, by the player's edit, which costs nothing.
- No live line that once had good traffic was seen to lose it and close. The two that closed live never had any; the rest closed in the years before a later first day.
- Why hardly anybody uses the airways was not looked into.
- ROADMAP.md row G still says `being built`; I left it to whoever merges.

**measured**

- Smoke tests: iso-run check --all, all 29 passed in 103 s on the final code with main 0.12.1 merged. The two commits after that change only OPEN.md.
- Beginning of 1950, small region, RAYON_NUM_THREADS=4, in turn with plain main 2494cc16 which I built from its sources: mine 50.9 and 67.9 s, main 66.9 and 66.6 s. The computer was shared and the times swing by a third. Laying the ways took 28.9 and 40.1 s against 38.1 and 37.9 s. Memory asked for in that step is about 26 % higher than main (40.5M against 32.0M), so there is somewhat more work in it. Mine also has 0.12.1 merged and main 2494cc16 does not.
- Pace of a year, luck 3, 1750 to 1751, three runs each: main 7.35, 7.60, 8.34 s; mine 8.02, 8.11, 6.52 s. No difference that can be told from noise.
- Four kinds of luck, small region, figures of 1752, main 2494cc16 against my build with the same main merged: hungry 70, 47, 41, 143 against 0, 73, 35, 43; without work 0.218, 0.221, 0.267, 0.197 against 0.242, 0.251, 0.239, 0.223; output 1.15, 1.15, 1.47, 1.49M against 0.82, 1.58, 0.99, 1.70M; works 168, 129, 137, 127 against 170, 141, 167, 121. I read no direction in it, but four runs of three years could hide a small one. This was the build of 12:42; later changes touch openings, canal plans, airfields and, a little, how roads are drawn, and were not compared again.
- What lies on the small region on the first day, final code: 99 km of railway in 1850, 34 km in 1900, 42 km in 1950, none in 1990 with 63 km of motorway. Main in 1950: 124 km of railway and 172 km of canal.

**still wrong**

- Hardly anybody flies: the three airways of 1990 carry 0, 0 and 27 people a day, while the sums for such pairs of towns have 4,000 to 136,000 a year.
- Hardly a railway is left in 1950. Lorries take nearly all loads from the 1930s, because a lorry costs about 0.02 hours a tonne-km in the facts, where I believe about 0.06 is real (from memory). I left the facts alone.
- The 97 km railway was reckoned to bring £53,141 a year and brought £23. Nobody has looked why the sum was so wrong.
- Many links of the motorways of 1990 carry nothing, and a road round a town laid in 1910 can lie empty by 1950.
- Lines of the years before may run through streets built after them.
- Throwing away a canal that crosses itself means no canal there; a flight of locks would be right.
- One rope for each line, at one of its ends, on rails only. In the picture there is the engine house, but no rope and no wagon hanging on one.
- Raising land by hand leaves the roads at their old height, in a trench as deep as the hill. Not mine; written in OPEN.md.
- Most bores still stop because iron pipe is asked for over the whole depth (facts). Not touched.

**other crates**

- Mine: ways (+441 lines), building (+869), and the search for ores in knowing (+73)
- world: laid.rs, leavings.rs, by_the_gate and why_laid
- cost: STREET_KMH, ROPE_M, price of a rope
- trade: keeps and posts who travels where; rates among houses
- board: Travel and Board::travels
- scene: rope and engine house, paving of roads among houses
- screens, drawn, words, facts, matter: small lines for the rope incline and the new reasons
- planet and land: SHOWS_TO_M made public
- app: iso-run ways, two more small landscapes, name of one smoke test

**pictures**

- D:/WS/isostate-work/scratch/ways-rest/pics/town29b-1950-1949.png
- D:/WS/isostate-work/scratch/ways-rest/pics/rope2-1750.png
- D:/WS/isostate-work/scratch/ways-rest/pics/air29-1989.png
- D:/WS/isostate-work/scratch/ways-rest/pics/branch-1757.png
- D:/WS/isostate-work/scratch/ways-rest/pics/dead-1949.png
- D:/WS/isostate-work/scratch/ways-rest/pics/t90-now17-1989.png
- D:/WS/isostate-work/scratch/ways-rest/pics/town29-1950-1949.png
- D:/WS/isostate-work/scratch/ways-rest/pics/motor-1989.png
- D:/WS/isostate-work/scratch/ways-rest/pics/sten-1930.png
- D:/WS/isostate-work/scratch/ways-rest/pics/loop-1949.png

**for the manager**

- Changes what is kept, so world::FORM has to be raised; I left it alone. New or changed: Link::among, the rates among houses, PieceWhat::Rope, the holes in knowing, Trade::travels, Board::travels, Building::rounds, Tolling::asked.
- Six new treaties stand at the end of the table in TREATIES.md with names and no numbers: Ways among houses; Who goes where; What is left of a way; Wagons on a rope; Dry holes; Lines of the years before.
- Main is merged up to f3064b4e (0.12.1). 28 commits are ahead of main, 25 of them not merges. Several earlier ones lack the Co-Authored-By line.
- A rule that everybody meets has changed: getting into a coach or bus now costs its wait, as for a train, and carriers that go on every road count as 25 years older before a later first day (knowing::GOES_EVERYWHERE).
- Worth a look by whoever has the facts: the hours of a lorry for a tonne-km. It decides whether any railway lives past 1930.
- My next step would be the airways: why the route finder sends nobody by air when the promoter's sum says it is cheaper.
- loop-1949.png shows the canal fault before it was mended. air-1989.png shows the runway with the road across it.
- I deleted my trial planets, my copies of the program and the unpacked main sources from the scratch folder. Pictures, printouts and small scripts are kept (183 MB).

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

c5d388d5d721f1f1e6953da3e2fb9f9585b67316

**smoke**

passed   21.8 s  a picture of the land and one of a page are made: 40160 and 21786 colours
passed   25.4 s  rivers freeze, goods go another way, and in the thaw the boats go again: 41 waters shut, 24 ways from town to town that were not the usual ones, 274 goods dear in some months; open again by 1750-07-29
passed   41.8 s  an earlier day is told alike on card, tooltip, line and map: 5292 people in April and 4962 ten months later, in four places each; 660 prices and the hands of 198 works are the same on the board and in the record
All of the 31 passed, in 194 s
(commit c5d388d5, with main merged up to its last commit at 16:07)

**refuted**

- 'The 97 km railway was reckoned to bring £53,141 and brought £23. Nobody has looked why the sum was so wrong', and 'neither had ever had real traffic'. The sum was not wrong. It stood on the 400 t and 400 people a day that the trial sends. In the builder's own printout (rail18.txt) a whole chain of roads loses 370 to 400 t a day between the ends of 1754 and 1755, and those loads are on no rail either. Most likely the trial was run with --stops 1755; I infer that from the printout and did not see the command. So this railway did lose its traffic and close, which is what the task asked to see once. The canal's part of the claim is true: no road led to its quay. OPEN.md is corrected.
- 'Three airways lie in 1990 and hardly anybody flies; the route finder may be at fault'. The fault was in the promoter's sum, which took everybody on the quietest stretch of the road between two towns. For one pair it had 90,900 travellers a year where nobody travels between the two. With an honest count nobody lays an airfield on 200 by 240 km. The three airways were already gone once main's new plan of the first day was merged, before my mend.
- 'No company chose a rope by itself in a region.' On the merged code one did in a live trial (750 m, 75 m up, on the branch to Oakridge), and the openings of 1900, 1911, 1931 and 1950 that I looked through each had one or two. That same rope showed a fault, see mended.
- '8.9 km with a rope against 13.2 km for the old railway slope landscape without one' compares two different landscapes. On the rope's own landscape no line at all is found without a rope.
- OPEN.md said a rope is 500 m long at the least. The code looks from 120 m.
- The treaty 'whoever reckons what a way costs asks Rate::among' was not kept by its own branch: the better road where it lies, the road from town to town, and the toll left the slow pace between houses out.
- 'Hardly a railway is left in 1950', and the lengths of railway given for each opening, were true of the builder's commit. With main merged, 1950 had 178 km and then 192 km in two later builds, and the lines of the 178 km build carried 36 to 1,790 t a day. None is left in 1990.
- The report's evidence for a road round a town (Greyclearing 1950, 387 t a day) came out the same on the builder's commit but not after the merges. In the last opening of 1950 the one round Greyclearing carries 98 t a day and the one round Stenwood nothing.

**held**

- Boring: three years of planet 7, small region, with main 9254df93 and with the branch. Main sank 323 dry holes for peat and 40 for cassiterite; the branch none for peat, 4 for cassiterite and 7 for native gold. I read the sum for dry holes: a hole on the same spot to the same depth leaves a chance of nought. I did not watch it act by itself.
- A road round a town is really used. I printed what one round Wulfcote was reckoned for and what went on it: 171 t a day reckoned, 218 t as soon as it lay in 1910, 247 t in 1920, then half, then nothing in 1930 once other roads were better.
- I suspected that no houses stand yet when the ways of the years before are laid, so that the pace between houses would never act. Not so: in 1990 on the large region 904 km of dirt road and 66 km of paved road run between houses.
- Branches into a yard: watched again on nearly final code. Oakridge, 1.5 km, opened 1754 (162, 12 and 61 t a day at the ends of 1754 to 1756) and Ludley, 4 km, opened 1757 (117, 222, 145, 116 t a day). The Selford figures of the report stand in its printout as told.
- A dead line leaves a path: seen in the small landscape and in a picture of 1911 with a railway given up that year.
- The opening of 1950 on the builder's commit came out the same, line by line, as the builder's own printout.
- Motorways lie in the openings of 1990: 295 km on the small region and 223 km on the large one, in builds made on the way.
- A day is no slower: stopwatch by thread time, one thread, two years, main 9254df93 against the branch at the same main: act 15.43 against 15.51 s a year, building 7.33 against 7.43 s.
- The figures for four kinds of luck match the printouts, and the main they were held against had been merged into the branch.
- All ten pictures looked at. They show what the report says; loop-1949 is the fault before its mend, as the report says.

**mended**

- Merge with main's water branch: every way is now judged by what went on it in a whole year, and nobody told a country of a later year what that was. Every tolled line of the years before would have taken in nothing and been given up, and no traveller would have counted for a new one. Main alone has the second half of this fault. Link::carries tells it now.
- An airfield counts only those who go from the one town to the other (traffic::case_by_air), and an airway is not cut into pieces at the towns under it.
- The pace between houses is counted by the better road where it lies, by the road from town to town and by the toll.
- A line that crossed a rope halfway up joined it there: the rope was cut in two, each half with an engine and the whole rise, and loads got on in the middle of the slope. Such a line goes over or under now. Seen before and after in the same trial, and added to the small landscape.
- The path left of a dead railway kept its rope: whoever walked there waited as for four kilometres, and an engine house smoked at the head of a footpath. Added to the small landscape.
- A rope was laid by its length and kept up as if each were 600 m long.
- A road round a town that was refused its ground was looked for again without keeping off the streets, so it could have become the old road through the town. A runway moved for the same reason could have lain over a lane. Mended by reading the code; not seen in a run.
- The stopwatch counted looking for a line twice, which made every other share too small.
- Ways cut and closed on one evening of the years before had the last evening as their date: 21 in a country of 1911, now 1.
- iso-run ways also prints who travels from town to town and by what, and how much of each kind of way runs between houses.
- OPEN.md and two treaties brought in line with the code. Main merged seven times in all; clashes in 20 files settled at the largest of them.

**left**

- Roads round a town are few and soon empty. Nothing takes them back or stops them being kept up, and nobody asks again whether they are needed.
- In the opening of 1950 a tramway of 30 km lay across the country from town to town and carried nobody (one build, since changed by merges). The search for lines of the years before treats a tram like any railway.
- Electric railways of 1900 and 1911 still have wagons wound up on ropes. Nobody ever asks whether a rope is still worth having once a line is bettered.
- Two lines that cross on a slope with a rope are drawn at one height, though the code says one goes over the other.
- Canals run through the middle of towns (Wulfcote in the openings of 1911 and 1950), since a town grows without looking what lies there.
- A borehole that stops half way for want of pipes or coin is not remembered, though it has told something. Most of them stop so.
- One station of an opening of 1950 had no road to it, at the end of a line of 42 km with 930 t a day. The last opening had none.
- One railway of 1911 still has the evening before the first day as its day of closing.
- The hours of a lorry for a tonne-kilometre in the facts, which the builder doubts, were not looked at. No railway lives to 1990.
- After the later merges the building part takes 10.5 s a year where it took 7.4. Projects that stand went from about 2,000 to 7,900 in the same runs. That came with main's merges as far as I can tell; I did not build the newest main to be sure.
- world::FORM has to be raised by whoever merges. Six treaties wait for numbers, and row G of ROADMAP.md is left for the merge.

**missing**

- No airfield is to be seen in any opening any more, though the task asked to watch one. On ground of this size too few travel far enough, and nobody travels beyond its edge.
- No motorway and no road round a town has been watched being laid in a live year. I lived 1950 once: two bridges were opened and nothing else.
- No ring made of several roads round one town has been seen, and long roads do not pass a town with a branch to it.
- No live line that had good traffic of the country's own, and not of a trial, was seen to lose it and close.
- A rope for a quay under a cliff, or for a road or canal: only railways have them, one for each line, at one of its ends.
- No rope and no wagon hanging on it in the picture, only the engine house.

**pictures**

- D:/WS/isostate-work/scratch/ways-rest-eyes/pics/rope56-1756.png
- D:/WS/isostate-work/scratch/ways-rest-eyes/pics/branch56-1756.png
- D:/WS/isostate-work/scratch/ways-rest-eyes/pics/deadline-1910.png
- D:/WS/isostate-work/scratch/ways-rest-eyes/pics/round11-1910.png
- D:/WS/isostate-work/scratch/ways-rest-eyes/pics/last50-1949.png
- D:/WS/isostate-work/scratch/ways-rest-eyes/pics/eyes50-1950.png
- D:/WS/isostate-work/scratch/ways-rest-eyes/pics/sten50-1950.png
- D:/WS/isostate-work/scratch/ways-rest-eyes/pics/motor50-1950.png

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

* A railway between towns has a station at both ends. Roads to a works are laid. A branch of rails into its yard is reckoned
  without a cart at that end since the night of 24 December. In four trials such a branch was laid, of 1.3 to 3.9 km
  (`iso-run ways --trial railway`). Works change what they do and rest often: one of the four carried half a tonne a day,
  since its works had come to rest before it opened, another 126. With all that came in on 24 December two were laid in eleven years: to Oakridge (1.5 km,
  with a rope; 162, 12 and 61 tonnes a day) and to Ludley (4 km; 117, 222, 145 and 116).
* **Sidings are few in a country left alone**, because nobody there can pay for rails before it is richer.
* A canal and a railway were seen to be given up, six and a half and seven years after they opened. The canal never had any traffic,
  because no road led to its quay (mended since). The railway of 97 km lost its traffic: its £53,141 a year stood on the 400 tonnes and
  400 people a day that the trial sends, and those are on no road or rail any more at the end of 1755, a year after it opened: all along the old
  road 370 to 400 tonnes a day are gone at once. (So the printout says; most likely the trial was run with `--stops 1755`.) In its last year it brought
  £23, and it was closed in November 1761.
* **Wagons on a rope**: one slope for each line, at one of its ends, on rails only, and 120 m long at the least. In a trial a company laid
  one of 750 m by itself, on a branch to a works, and each opening from 1900 to 1950 that was looked at has one or two of 500 to 1,100 m where a line comes to a town: also under
  electric trains, of which nobody has asked whether they were still wound up on ropes. What goes up it counts it as four kilometres; in the
  picture there is the engine house, and no rope and no wagon that hangs on one, and where another line crosses the slope both are drawn at one height.

* **No railway is left in 1990.** Lines of the years before ask tolls and are given up like any other since 24 December. Those of 1950
  carry 36 to 1,790 tonnes a day, and forty years later all have been given up for the lorry. With another plan of the first day most were gone by 1940. A lorry costs
  about 0.02 hours of work for a tonne-kilometre here, and really cost about 0.06 in 1950: that is a matter of the facts (`facts/ways.toml`) and was left alone.

* **Roads round a town are few and short-lived.** One round Wulfcote was reckoned for 171 tonnes a day, carried 218 as soon as it lay in 1910 and
  247 in 1920; then better roads came elsewhere, half of it went another way, and in 1930 no load goes there. In the last opening of 1950 that was
  looked at one round Greyclearing carries 98 tonnes a day and one round Stenwood nothing. None has been watched in a live year, and no ring.

* **Nobody lays an airfield on a region of this size.** Stella is content with that; what might be done about such things one day stands at the end of `TOY.md`. Three airways lay in the opening of 1990 and carried 0, 0 and 27 people a day, because
  the sum took everybody who passes on the quietest stretch of the road between two towns. It takes those now who go from the one to
  the other (`Board::travels`, `traffic::case_by_air`), and between towns more than 100 km apart that is some 45 a month.
  Really people fly further than the ground reaches, and nobody here travels beyond its edge.
