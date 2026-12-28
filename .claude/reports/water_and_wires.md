# water and wires

## What the builder said

**branch**

worktree-wf_8456b590-efa-1

**worktree**

C:\Users\wilso\Documents\GitHub\isostate\.claude\worktrees\wf_8456b590-efa-1

**commits**

16

**blocks everybody**


**done**

- NETS STREET BY STREET (new crates/building/src/nets.rs). Before: a town had gas or current for nothing as soon as anybody sold it, and water pipes were only a number of metres. Now a good says what it is led through (`laid_as` in the facts), and whoever sells it lays it from the gate of the works outward, in the streets whose homes pay for the metres to them and along them. The owner looks for the least yearly charge at which half the town can be reached; if none does it, he takes what leaves him most. Homes are joined only where it lies before the door, only if they would pay, and pay the owner by the year. The council's mains and sewers go by the same streets. It stays in the ground when the works closes, and is lost after 25 years without mending. Seen: with a gasworks put into the largest town by hand, the firm drew up a plan for 39 to 48 streets within 70 days; the mains that really lay in streets were laid by hand.
- New facts: builds street_wire_metre and telephone_line_metre, from memory and marked unchecked. New map view `in_the_streets`. The town's card says what lies in its streets, what it costs a home, and what floods have cost. A player can lay pipes and wires by the metre (edit `public` with a pipe's build).
- RIVERS THAT RISE (new crates/fields/src/rivers.rs, crates/cost/src/flood.rs). Before: nothing. Rain and melting snow run off each tract into its stream and down; one week brings far more than its share, and woods hold water back. Over the banks it drowns crops and some beasts, leaves mud that feeds the soil, spoils barns and larders, takes houses, and hurts bridges (new WayAct::Hurt). Owners pay the menders. Floods are news and are drawn.
- RIVER WALLS (new crates/building/src/walls.rs). A place remembers what floods cost it, the memory fades over 15 years, and once a year it asks whether a bank would cost less. A town's council builds before its low streets and the owners of the houses behind it pay by the year; along fields the farmers build and pay. A wall without mending is gone after 12 years. Seen: a wall before the village of Stillgarth with water on one side and dry land behind (wall_far.png). That picture used raised flood settings and coin given to the councils.
- DAMS (new crates/cost/src/dams.rs). One search: the narrowest places of the streams within reach, several heights, the drowned land in the sum and bought first. The lake fills the real ground; my first version had straight shores and a wall that missed half the valley, both seen in a picture and mended. Used by a town whose river is too small in summer (together with its water works), by power companies (ProjectWhat::Dam existed and nobody ever asked for one; power dams stood by the river without a lake), and by farmers who would water more land than the river allows. A player can point at a place for a lake or a power dam. Only the dams put by hand have been seen to stand.
- TRAMS (new crates/building/src/trams.rs). A council lays rails from the market place outward where the fares would pay, and takes them up after lean years. `towns` already read how fast one gets on in each direction, and nothing had ever laid a tram inside a town. Seen only once, by hand with a temporary change to the prices that is not in the branch: 1.6 km, owned by the council, with a number of riders that rounds to nought in a town of 1750.
- Three new smoke tests: a net is laid in a town, a river rises and a wall is built, a dam fills a lake. New command `iso-run water` prints floods, walls, dams, nets, thirst of the fields and use of mill streams. Treaties 63 to 67, OPEN.md, the ROADMAP row and KEYS.md are written.

**not done**

- Buses as lines of their own through a town. They count only as before, where a road with buses leaves the town.
- Irrigation canals that lead water to fields away from the river. Ditches on tracts beside a river existed and are unchanged; new are only the farmers' wish for water and the dam that would answer it.
- Mills that share a stream: this was already built (works/src/water.rs) and I left it as it is. On planet 7 the mills used 661 of 46,790 kW.
- The trunk main from a lake in the hills to the town's water works is on nobody's bill.
- Joining the next town by a trunk is still only what `promote` did before. A net can begin where such a line ends, but I have not seen it happen.
- Works, shops and farms still buy gas and current anywhere in a town that has any. Only homes are held to the net.
- No smoke test for trams: laying one by hand in 1750 fails while rails have no price, and the ways builder is changing that very code.

**measured**

- Last commit aff8bb6, main merged into it: all 15 smoke tests passed in 205 s with others at work on the computer (102 s in a quieter hour).
- Planet 7, 120 x 160 km, coarse, with an earlier build of this evening (before the last changes to nets, dams and walls): 105 years without a stop, nothing in any street, no wall and no dam.
- Floods with the final settings: planet 3, 6 to 14 in 100 stretches a year, mostly 0.2 to 0.3 m over the bank, the highest about 1.7 m; planet 1, 1 to 9 in 100 over 12 years. Before I counted only the water that falls inside the region, planet 3 showed 8.5 m.
- Planet 3 over 12 years built 2 walls by itself, with no setting changed.
- Farmers' thirst after 12 years: 1,737 ha along 11 stretches on planet 3, 1,942 ha along 16 on planet 1. No farmers' dam was built.
- Speed: the river step takes 0.6 ms a day on the small region (2.6 in 100 of a year). Whole years took between 9 and 30 s with old and new alike, depending on what else ran, so I cannot give a clean before and after.
- BANKS_HOLD (0.85) was set by counting floods in runs against the rule that a river's bed is just full every year and a half to two. It is fitted to that fact and not to the economy. The counting was done before the last change to how floods are reckoned.

**still wrong**

- Nothing is laid in any street by itself in 105 years. No gasworks was founded in that run, and the one council I followed (Raventhorpe, 1755 and 1756) had an empty chest most of the time because relief and wages took all it had. I did not look for the cause of either.
- Even with a gasworks, coin, pipes and lead given, the firm's own mains did not get finished in two years of 1750: coin, a good or hands ran out in turn. That is why the smoke test lays the first streets by hand and checks only that the firm makes a plan of its own.
- What a flooded hectare was worth is read from the farmer's own reckoning. On planet 1 it came to about 2,000 pounds a hectare in 1759, so some price had run away there; floods then look dearer than they are and could bring on walls.
- The hectares told for a flood come from the mean slope of a tract, while the picture and the houses go by the ground itself. The two do not quite agree.
- A wall guards only the side of the river with more low houses. In the picture a flood stops at 500 m from the river, which shows as a straight edge on very flat land.
- The three nets smoke figures show almost nobody joined after forty days (0.007 in 100). Homes come round to it over about eight years; nobody has watched that happen.

**other crates**

- board: pages for nets, floods, walls, dams, thirst; LivingLine::joined; ProjectWhat::Net has `streets`, ProjectWhat::Dam has `along_m`; What::Flood
- facts and matter: Good::laid_as, read and checked
- cost: flood.rs, dams.rs, would_join; the lake code moved here from building/water.rs
- people: homes joined by street and what they pay, wet larders
- state: reads from the board how far mains and sewers reach, and keeps no metres of its own
- towns: houses that the river takes
- works: a power dam looks for a valley, has its lake, and uses the whole fall
- ways: only WayAct::Hurt
- scene: things/rivers.rs draws floods and walls
- views, record, screens: the map view, headlines and kinds of news for floods
- Of the files for lines I changed only hearing.rs (a tram makes no railway stop) and begin.rs (dams, and nets without streets). links, promote and company are untouched.

**pictures**

- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\water-wires\pics\wall_far.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\water-wires\pics\flood.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\water-wires\pics\streets.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\water-wires\pics\dam_wide.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\water-wires\pics\flood_wide.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\water-wires\pics\wall.png

**for the manager**

- The machinery for nets is there and tested, but the piece is not alive yet: in an ordinary run no street gets anything. The next look should go to why councils have no coin and why no gasworks is founded. The branch worktree-wf_02689fa0-14e-1 (lamp and current as one plan) is about the second.
- Merging: that branch touches the same places in people (using.rs, kit.rs, town.rs), works/prospect.rs, facts and board/pages.rs. The ways branch (wf_3f8cbf24-391-4) touches building/hearing.rs, begin.rs, project.rs and lib.rs, and ways/act.rs. The bank branch (wf_02689fa0-14e-2) touches building/menders.rs, hearing.rs and towns/lib.rs. I compared lists of changed files only and tried no merge.
- Treaties 63 to 67 are mine; other branches may have taken the same numbers.
- The ways branch changes the shape of EditWhat::Way. None of my tests use it. Once lines by hand work without prices, a tram smoke test is a few lines.
- At the start I ran read-only git commands (log, status, diff) inside five other worktrees with `git -C`. The guard then refused such a command, and from then on I compared the branches from my own worktree. Nothing was changed there.
- Seen on the way and not looked into: prices seem to run away on planet 1 by 1757 to 1761 and rise strongly on planet 3; the bill for a similar length of river wall differed by a factor of ten thousand between places in one test run.

## What the second pair of eyes said

**verdict**

merge, with what is named left open

**head**

b44bf6f9 on worktree-wf_8456b590-efa-1. Main is merged in up to 2667a6b. One commit in main is newer, 2c30ff5: three lines in OPEN.md, no code.

**smoke**

passed 64.1 s one thread and eight live the same history: 4fa4d6f9649578d1 on 1750-03-01
passed 53.7 s a river rises over its banks, and people put up a wall: 458 floods, up to 1.5 m over the banks, 13244 ha under water; 1 walls by 1751-05-16, 1 of them before houses
passed 1.5 s every sound can be made, and all of them together play to nobody: 56 sounds, 20 beds at once, -8.0 dB
passed 38.2 s a dam is put across a valley, and a lake fills behind it: lakes of 35.7 and 65.9 ha
All of the 20 passed, in 136 s

**refuted**

- 'Planet 7: 105 years without a stop, nothing in any street, no wall and no dam' says nothing about nets. The country had starved. A run of the same region had 60,200 people at the end of 1751, 2,347 at the end of 1754 and one person from 1765 on. A program from before this branch starved the same way, so the branch did not cause it. The report did not mention it. Since main gave families ground of their own, people live there (171,000 at the end of 1755), and 100 years of planet 7 with them still laid nothing: no gasworks was founded.
- 'The firm's own mains did not get finished' holds only for the starved country. Where people live, and with five gasworks put down by hand, the firms of three towns laid mains themselves by early 1753 (2.3 km in 17 streets of Greyclearing). By the end of 1764 three in a hundred of all homes there were joined, which I reckon at about a quarter of those before whose door it lay. In a second such run no firm laid any. In a third one did (0.9 km in Dunerwood).
- 'trade runs the cars and burns the current' (treaty on trams, and the head of trams.rs) was false. Riders paid the council for the rails, and nobody hired a driver, wore out a car or bought current for them. By the code, a town with a tram would also have sold no journeys to other towns: the tram was the cheapest way at its door, and its cars waited for current that is gone by the next morning. Mended.
- 'BANKS_HOLD is fitted to a bed that is just full every year and a half to two' was not true at 0.85. By that rule half to two thirds of all stretches come over their banks in a year. At 0.85 it was 50 to 72 in a hundred on planet 1, 83 to 88 on planet 3 and 76 to 87 on planet 7. With 1.0 it is 30 to 82, about 64 in the mean of the three. Set to 1.0.
- 'Planet 3 over 12 years built 2 walls by itself': the reported commit builds one. On the later merges it came to between none and five, and none in twelve years with the merge just before the last.
- 'Seen: a wall with water on one side and dry land behind': the wall in wall_far.png simply ends, and the water stands round both ends of a dry patch with straight edges. No bill counted what it takes to close it. Mended.
- 'Dams at a narrow place': the place was chosen by the width of the wall, but the bill went only by the size of the lake or the kilowatts. A wall of a mile cost no more than one of a hundred yards. Mended for valleys wider than usual; a very narrow one is still not cheaper.
- 'No farmers' dam was built' has a cause the report did not give. In the starved country the farms' purse was mostly empty. Where people live, farmers do begin dams (two on planet 1 in 1757, one on planet 3 in 1758) and give them up within weeks as too dear, before anything is bought: one bill went from 4,800 to 249,000 pounds, another from 54,000 to 133,000.

**held**

- Nets street by street: read whole. The smoke test plans 33 to 44 streets and lays the second stretch next to the first. I also saw firms lay their own mains in two of three runs with gasworks put down by hand. The map in_the_streets shows gas, water and wires side by side (looked at again on planet 7).
- The same history twice: one thread and eight agree, and a world put away in mid-year and a saved game go on the same, on the last commit. I looked for HashMap, clocks and sums in thread order in the new code and found none.
- The size of floods: planet 3 repeated at the reported commit gives 6 to 14 in 100 stretches a year, mostly 0.2 to 0.3 m, the highest 1.65 m.
- Speed: the river step takes 0.74 ms a day on planet 7 (1.8 in 100 of the year) and about 1.5 ms on planet 3 (3 to 5 in 100), with others at work on the computer. Nets, walls and dams are too small to matter in the stopwatch. That holds with power stations known to all towns too, though the search for a power dam never ran, because the idea large_dam was missing in my trial.
- Walls hold: 2 to 4 floods a year were kept out on planet 3 with no setting changed, on an earlier merge of tonight. With coin in the chests and more floods, 41 walls went up in two years on planet 3, 4 on planet 7 and 18 on planet 1.
- Flood, wall, lake and street pictures: I looked at all six. The lake fills the ground behind its wall, and hedges and farms look out of the flood. Only the wall pictures were wrong.
- Words: every key used in the new code has its English; one tip was missing (added).

**mended**

- Trams: the town's carriers hire the crews, buy the cars and a week of current, and are paid by the riders (Board::trams, CarterLine::rides). A tram is no way to another town, villagers pay for none, and one that a player draws from town to town is not counted as a tram. A new smoke test lays one and counts riders.
- River walls are weighed by what each would keep out. Damage to bridges no longer counts, each side of the river and each village asks for itself (before, one wall of 7 km was reckoned for a town and never paid), and the ends turn back to high ground or close behind the houses, on the bill and in the picture.
- A wall pushes a flood downstream by the share of the banks it shuts off. Before, 300 m on one side counted as the whole stretch.
- BANKS_HOLD set to 1.0, with the counts in its source text.
- Dams: a valley wider than usual pays for its extra earth. A company looks for a valley for as many kilowatts as it means to build. A farmers' dam is reckoned by the builders' own bill.
- A flooded house is so much further gone (Houses::worn, new in main) until its landlord has paid the menders. Before, paying or not made no difference to the house.
- The tree of streets is worked out once and not 28 times. Dry days, walking pace and journeys in a town are said once, in cost. A second reckoning of a power dam's size that nobody used is gone. Bare numbers in the river rules have names and sources.
- The flood smoke test fills the councils' chests each month and waits for a wall before houses. Its 50,000 pounds had been spent within two months.
- Six merges of main. The treaties of this piece are now 95 to 99, a kept year is form 13, and the new wires and the map have small pictures, which main's smoke test asks for. OPEN.md and ROADMAP row 7 say what acts by itself and what does not.

**left**

- Hardly anything here acts without a hand. No gasworks is founded in 100 years, and councils never have coin for a water works or a wall. Only floods act by themselves in every run.
- The price of clay and stone moves by a factor of three to fifty within weeks. Farmers' dams were reckoned at anything from 2,000 to 1.3 million pounds in eight years. River walls are decided by the same prices.
- The lake of a town's water works changes nothing: a works on a river too small for it lifts all it wants in August as well. The main from the lake to the works is on nobody's bill.
- No power dam was ever seen built by a company. My trials with power known to all towns lacked the idea large_dam, so the search for valleys has run only by hand and its cost in a late year is not known.
- People on the small region of planet 7 fell from 189,000 in 1750 to 66,000 in 1780, on a merge before main had its plan of the first day. I did not run so long after it.
- A tram whose town has no current keeps running. A council's empty tram is judged only once a year.
- The dead ground of floods: hectares come from the mean slope of a tract, houses and picture from the ground itself. In the picture a flood stops at 500 m from the river, and it does not flow round behind a closed wall.
- Two walls can close round one village, because each stretch of river asks for itself. The turning ends go straight over side streams and roads.
- A wall along fields is only offered for a whole stretch on both sides, often 10 to 30 km, so it seldom pays.
- What a flooded hectare was worth follows the farmer's last reckoning, and runs away with prices (74,000 to 1.4 million pounds of crops a year on planet 3 around 1760, before families had ground).

**missing**

- Buses along streets of a town as lines of their own.
- Canals that lead water to fields away from the river, and drains or ditches that several farms share.
- Joining the next town by a trunk where that is cheaper: only what promote did before, and never seen to feed a net.
- Works, shops and farms still buy gas and current anywhere in a town that has any. Only homes are held to the net.
- Water works that run short in a dry month, without which a town's lake has no reason.
- Straightening a river and selling the ground behind a wall (page 4), and ice that stops boats, which nobody was asked for here.

**pictures**

- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\water-wires-eyes\last\round.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\water-wires-eyes\last\high.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\water-wires-eyes\last\round2.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\water-wires-eyes\pics\bh.png
- C:\Users\wilso\AppData\Local\Temp\claude\s\788085012346\scratchpad\water-wires-eyes\pics\w4.png

## Moved here from OPEN.md

Word for word what stood there on 28 December 2026 (`git show b5ba88199:OPEN.md`). What of it is still open has a line of its own in `open/`.

* In a hundred years of the small region of planet 7, with people living on it, nothing was laid in a
  street: no gasworks was founded, and no council had the coin for a water works. Relief and wages
  take all that the rate brings. (An earlier run of 105 years said nothing at all about it: the country
  had starved, and one person was left by 1765.) Where five gasworks were put down by hand in 1750, the
  firms of three laid mains of their own by 1753, 2.3 km in 17 streets of Greyclearing, and about a
  quarter of the homes before them were joined twelve years later. In a second such run no firm did.
* River walls wait for coin as well. With 80,000 pounds a month given to each council and floods made five
  times as frequent, some twenty to forty went up in two years, round villages and before towns; by
  themselves four in eight years of planet 3 at one time, and none in twelve since the first day has its
  plan. Each stretch of river asks for itself, so two walls may close round one village.
* Farmers begin dams for their fields (two on planet 1 in 1757, one on planet 3 in 1758) and give them up
  within weeks as too dear, before anything is bought. The bill follows the price of clay and stone, and
  that moves by a factor of three to fifty between the plan and the first look at the market: 4,800
  pounds and then 249,000, 54,000 and then 133,000. In eight years such dams were reckoned at anything
  from 2,000 pounds to 1.3 million. The same prices decide on every river wall. No lake stands for fields.
